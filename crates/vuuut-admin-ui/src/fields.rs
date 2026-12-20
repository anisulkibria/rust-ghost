//! Tools → Custom fields: named values on the posts and pages a site already
//! has, for when a new content type would be too much.
//!
//! Screens, under `/vuuut/fields/`:
//!
//! * the list — every **field group**, what it holds, where it shows, how
//!   many entries fill it in, and how a theme reads it; plus the groups the
//!   installed themes ship in `demo/custom-fields.json`, one click to add;
//!   and the values left behind by deleted groups, to delete later;
//! * a group's editor — name, where it shows (posts, pages, both; optionally
//!   only posts with one tag) and its fields, in order.
//!
//! Values are written in the post editor: each group that applies is a panel
//! in the settings column ([`editor_panels`]), and the editor's save checks
//! them with [`saved_values`] before they reach `posts.custom_fields`.
//! Rules (keys, types, validation) are `vuuut_core::custom_fields`; queries
//! are `vuuut_db::repos::custom_fields`.
//!
//! ## The security contract
//!
//! Defining fields is Administrator and above, every write origin-checked;
//! filling them in is whoever may edit the post, through the editor's own
//! guard. A group id from a URL is checked to be an object id and to exist.
//! Every value a theme will print has been through `read_value`, so a link
//! is a web address, a colour is a hex code and a choice is one of its
//! options; text is printed escaped by Handlebars like any other field.

use super::*;
use vuuut_core::custom_fields::{self as rules, FieldDef, FieldType, GroupDef, Location};
use vuuut_db::repos::custom_fields as repo;

const BASE: &str = "/vuuut/fields/";

static SCRIPT_HASH: std::sync::LazyLock<String> =
    std::sync::LazyLock::new(|| crate::asset_hash(include_str!("../assets/custom-fields.js")));

pub(crate) fn script_tag() -> String {
    format!(r#"<script src="{ASSETS}/custom-fields.js?v={}" defer></script>"#, *SCRIPT_HASH)
}

async fn guard(state: &AppState, headers: &HeaderMap, writes: bool) -> Result<Actor, Response> {
    let actor = require_role(state, headers, Role::Administrator).await?;
    if writes && !vuuut_api::forms::same_origin(headers, &state.site_url()) {
        return Err((StatusCode::FORBIDDEN, "This request did not come from the admin.").into_response());
    }
    Ok(actor)
}

fn flash_to(path: &str, kind: &str, message: &str) -> Response {
    crate::tools::tool_flash(path, kind, message)
}

/// A short glyph per type, for the lists.
fn glyph(t: FieldType) -> &'static str {
    match t {
        FieldType::Text => "Aa",
        FieldType::Textarea => "¶",
        FieldType::Number => "#",
        FieldType::Url => "↗",
        FieldType::Email => "@",
        FieldType::Date => "31",
        FieldType::Select => "▾",
        FieldType::Toggle => "◐",
        FieldType::Color => "●",
        FieldType::Image => "▣",
        FieldType::List => "≡",
    }
}

fn tint(i: usize) -> &'static str {
    ["amber", "teal", "pink", "blue", "green", "purple"][i % 6]
}

// ---------------------------------------------------------------------------
// The theme's own groups
// ---------------------------------------------------------------------------

#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct ThemeFile {
    groups: Vec<GroupDef>,
}

/// The installed themes, by folder name, A–Z: every folder with a
/// `package.json`.
pub(crate) fn installed_themes(themes_dir: &std::path::Path) -> Vec<String> {
    let mut out: Vec<String> = std::fs::read_dir(themes_dir)
        .map(|rd| {
            rd.flatten()
                .filter(|e| e.path().join("package.json").is_file())
                .filter_map(|e| e.file_name().to_str().map(str::to_string))
                .filter(|n| rules::valid_theme_name(n))
                .collect()
        })
        .unwrap_or_default();
    out.sort();
    out
}

/// The groups a theme ships in `demo/custom-fields.json`, as written.
pub(crate) fn theme_groups(themes_dir: &std::path::Path, theme: &str) -> Vec<GroupDef> {
    if theme.contains(['/', '\\']) || theme.starts_with('.') {
        return Vec::new();
    }
    std::fs::read_to_string(themes_dir.join(theme).join("demo").join("custom-fields.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<ThemeFile>(&t).ok())
        .map(|f| f.groups)
        .unwrap_or_default()
}

/// Add every group of `theme`'s that the site does not have yet (by name),
/// skipping any whose keys another group already uses. Returns the names
/// added. Also used by Dummy content when a theme's demo is installed.
pub(crate) async fn add_theme_groups(
    db: &vuuut_db::Db,
    themes_dir: &std::path::Path,
    theme: &str,
) -> vuuut_core::Result<Vec<String>> {
    let existing: Vec<String> = repo::groups(db).await.into_iter().map(|g| g.def.name.to_lowercase()).collect();
    let mut added = Vec::new();
    for mut def in theme_groups(themes_dir, theme) {
        if existing.contains(&def.name.trim().to_lowercase()) {
            continue;
        }
        // A theme's own fields are for that theme, unless its file says
        // otherwise; the owner can widen it on the group's screen.
        if def.themes.is_empty() {
            def.themes = vec![theme.to_string()];
        }
        let taken = repo::keys_taken(db, None).await;
        match rules::clean_group(def, &taken) {
            Ok(clean) => {
                repo::insert(db, &clean, theme).await?;
                added.push(clean.name);
            }
            Err(e) => tracing::warn!("custom fields: a {theme} group was skipped: {e}"),
        }
    }
    Ok(added)
}

// ---------------------------------------------------------------------------
// The list
// ---------------------------------------------------------------------------

pub(crate) async fn fields_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let groups = repo::groups(&state.db).await;
    let theme = state.theme.read().await.name.clone();
    let names: Vec<String> = groups.iter().map(|g| g.def.name.to_lowercase()).collect();

    // Field groups the installed themes ship, active theme first.
    let mut shipped: Vec<(String, Vec<GroupDef>)> = installed_themes(&state.config.themes_dir())
        .into_iter()
        .map(|t| {
            let g = theme_groups(&state.config.themes_dir(), &t);
            (t, g)
        })
        .filter(|(_, g)| !g.is_empty())
        .collect();
    shipped.sort_by_key(|(t, _)| *t != theme);
    let theme_rows: String = shipped
        .iter()
        .map(|(t, defs)| {
            let missing = defs.iter().filter(|g| !names.contains(&g.name.trim().to_lowercase())).count();
            let list: String = defs
                .iter()
                .map(|g| {
                    let here = names.contains(&g.name.trim().to_lowercase());
                    format!(
                        r#"<li class="{cls}"><b>{name}</b><span>{n} · {loc}</span></li>"#,
                        cls = if here { "is-here" } else { "" },
                        name = esc(&g.name),
                        n = plural(g.fields.len() as i64, "field", "fields"),
                        loc = g.location.label(),
                    )
                })
                .collect();
            let action = if missing == 0 {
                r#"<span class="chip success">Added</span>"#.to_string()
            } else {
                format!(
                    r#"<form method="post" action="{BASE}theme/"><input type="hidden" name="theme" value="{t}"><button class="btn{tonal} small" type="submit">{add} Add {what}</button></form>"#,
                    t = esc(t),
                    tonal = if *t == theme { "" } else { " tonal" },
                    add = svg("add"),
                    what = if missing == 1 { "1 group".to_string() } else { format!("{missing} groups") },
                )
            };
            format!(
                r#"<div class="cf-ship{pending}"><span class="ic tint-pink">{ic}</span><div class="cf-ship-copy"><h3>{name}{active}</h3><ul class="cf-ship-list">{list}</ul></div><div class="cf-ship-action">{action}</div></div>"#,
                pending = if missing > 0 && *t == theme { " is-pending" } else { "" },
                ic = svg("themes"),
                name = esc(&title_case(t)),
                active = if *t == theme { r#" <span class="chip tonal">Active</span>"# } else { "" },
            )
        })
        .collect();
    let themes_section = if shipped.is_empty() {
        String::new()
    } else {
        format!(
            r#"<section class="cf-section rise" style="--i:6" aria-labelledby="cf-themes-title"><div class="dm-section-head"><h2 id="cf-themes-title">Field groups in your themes</h2><a href="/vuuut/themes/">Manage themes</a></div>
<p class="dm-detail dm-intro">Themes that read custom fields ship their groups in <code>demo/custom-fields.json</code>. Add them here instead of building them field by field; a theme's groups are used with that theme until you widen them.</p>
<div class="card cf-ships">{theme_rows}</div></section>"#
        )
    };

    // Values whose group is gone: kept on the posts until somebody deletes them.
    let orphans = repo::orphans(&state.db).await;
    let orphan_section = if orphans.is_empty() {
        String::new()
    } else {
        let rows: String = orphans
            .iter()
            .map(|(key, n)| {
                format!(
                    r#"<li><code>fields.{k}</code><span>{n}</span><form method="post" action="{BASE}orphans/delete/" data-confirm="Delete this data?|Removes fields.{k} from {n}. This cannot be undone."><input type="hidden" name="key" value="{k}"><button class="btn tonal small danger" type="submit">Delete data</button></form></li>"#,
                    k = esc(key),
                    n = esc(&plural(*n, "entry", "entries")),
                )
            })
            .collect();
        format!(
            r#"<section class="cf-section rise" style="--i:7" aria-labelledby="cf-orphans-title"><div class="dm-section-head"><h2 id="cf-orphans-title">Data without a field</h2>
<form method="post" action="{BASE}orphans/delete/" data-confirm="Delete all of it?|Removes every value below from every post. This cannot be undone."><input type="hidden" name="key" value="all"><button class="btn tonal small danger" type="submit">{del} Delete all</button></form></div>
<p class="dm-detail dm-intro">Values still on posts from groups that were deleted. Make a field with the same key to use them again, or delete them.</p>
<div class="card cf-orphans"><ul>{rows}</ul></div></section>"#,
            del = svg("delete"),
        )
    };

    let mut cards = String::new();
    for (i, g) in groups.iter().enumerate() {
        let keys: Vec<String> = g.def.fields.iter().map(|f| f.key.clone()).collect();
        let used = repo::usage_any(&state.db, &keys).await;
        let fields: String = g
            .def
            .fields
            .iter()
            .map(|f| {
                format!(
                    r#"<li><span class="cf-type" title="{tl}">{gl}</span><span class="cf-label">{label}</span>{req}<code>fields.{key}</code></li>"#,
                    tl = f.field_type.label(),
                    gl = glyph(f.field_type),
                    label = esc(&f.label),
                    req = if f.required { r#"<span class="cf-req">Required</span>"# } else { "" },
                    key = esc(&f.key),
                )
            })
            .collect();
        let mut chips = format!(r#"<span class="chip">{}</span>"#, g.def.location.label());
        chips.push_str(&if g.def.themes.is_empty() {
            r#"<span class="chip">All themes</span>"#.to_string()
        } else {
            let names: Vec<String> = g.def.themes.iter().map(|t| title_case(t)).collect();
            format!(
                r#"<span class="chip" title="Used with these themes">{} {}</span>"#,
                svg("themes"),
                esc(&names.join(", "))
            )
        });
        if g.active && !g.def.used_by(&theme) {
            chips.push_str(&format!(r#"<span class="chip warn">Hidden with {}</span>"#, esc(&title_case(&theme))));
        }
        if !g.def.tag.is_empty() {
            chips.push_str(&format!(r#"<span class="chip">Tagged #{}</span>"#, esc(&g.def.tag)));
        }
        if !g.active {
            chips.push_str(r#"<span class="chip warn">Hidden</span>"#);
        }
        if !g.source.is_empty() {
            chips.push_str(&format!(r#"<span class="chip tonal">From {}</span>"#, esc(&title_case(&g.source))));
        }
        let mover = |dir: &str, icon: &str, off: bool| {
            format!(
                r#"<form method="post" action="{BASE}{id}/move/"><input type="hidden" name="dir" value="{dir}"><button class="icon-btn" type="submit" title="Move {dir}" aria-label="Move {dir}"{dis}>{ic}</button></form>"#,
                id = esc(&g.id),
                ic = svg(icon),
                dis = if off { " disabled" } else { "" },
            )
        };
        cards.push_str(&format!(
            r#"<article class="card cf-group rise{off}" style="--i:{n}">
<header class="cf-group-head"><span class="ic tint-{tint}">{ic}</span>
<div class="cf-group-title"><h2><a href="{BASE}{id}/">{name}</a></h2>{desc}<div class="cf-chips">{chips}</div></div>
<div class="cf-group-actions">{up}{down}<a class="btn tonal small" href="{BASE}{id}/">{edit} Edit</a></div></header>
<ul class="cf-fields">{fields}</ul>
<footer class="cf-foot"><span>{count}</span><span>{used}</span></footer></article>"#,
            off = if g.active && g.def.used_by(&theme) { "" } else { " is-off" },
            n = i + 2,
            tint = tint(i),
            ic = svg("tune"),
            id = esc(&g.id),
            name = esc(&g.def.name),
            desc = if g.def.description.is_empty() {
                String::new()
            } else {
                format!(r#"<p class="dm-detail">{}</p>"#, esc(&g.def.description))
            },
            up = mover("up", "up", i == 0),
            down = mover("down", "down", i + 1 == groups.len()),
            edit = svg("edit"),
            count = plural(g.def.fields.len() as i64, "field", "fields"),
            used = match used {
                0 => "Not filled in yet".to_string(),
                n => format!("Filled in on {}", plural(n, "entry", "entries")),
            },
        ));
    }
    if groups.is_empty() {
        cards = format!(
            r#"<section class="card cf-empty rise" style="--i:2">
<div class="cf-empty-art" aria-hidden="true"><span>Aa</span><span>#</span><span>≡</span><span>◐</span></div>
<h2>Give your posts a few more fields</h2>
<p>A cooking time, a rating, an event date, a price. Make a group of fields, choose where it shows, and fill them in beside the editor — your theme prints them with <code>{{{{fields.key}}}}</code>.</p>
<a class="btn" href="{BASE}new/">{add} Create a field group</a></section>"#,
            add = svg("add"),
        );
    }

    let example = groups
        .iter()
        .flat_map(|g| g.def.fields.iter())
        .find(|f| f.field_type == FieldType::Number)
        .or_else(|| groups.iter().flat_map(|g| g.def.fields.iter()).next())
        .map(|f| f.key.clone())
        .unwrap_or_else(|| "cook_time".into());
    let list_key = groups
        .iter()
        .flat_map(|g| g.def.fields.iter())
        .find(|f| f.field_type == FieldType::List)
        .map(|f| f.key.clone())
        .unwrap_or_else(|| "ingredients".into());
    let toggle_key = groups
        .iter()
        .flat_map(|g| g.def.fields.iter())
        .find(|f| f.field_type == FieldType::Toggle)
        .map(|f| f.key.clone())
        .unwrap_or_else(|| "vegetarian".into());
    let howto = format!(
        r#"<section class="card padded cf-howto rise" style="--i:3"><h2>{ic} In your theme</h2>
<p class="dm-detail">Every post and page carries its values as <code>fields</code> — on its own page, in <code>{{{{#foreach posts}}}}</code> and in <code>{{{{#get}}}}</code>.</p>
<pre class="cf-code"><span class="c">{{{{!-- a value --}}}}</span>
{{{{fields.{example}}}}}

<span class="c">{{{{!-- only when filled in --}}}}</span>
{{{{#if fields.{toggle}}}}}Vegetarian{{{{/if}}}}

<span class="c">{{{{!-- a list, one per line --}}}}</span>
{{{{#foreach fields.{list}}}}}
  &lt;li&gt;{{{{this}}}}&lt;/li&gt;
{{{{/foreach}}}}</pre>
<p class="dm-detail">The Content API returns them as <code>fields</code> too. A number is a number, a switch that is on is <code>true</code>, a list is an array; an empty field is absent.</p></section>"#,
        ic = svg("code"),
        example = esc(&example),
        toggle = esc(&toggle_key),
        list = esc(&list_key),
    );

    page_for_role(
        actor.role,
        "Custom fields",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{banner}<div class="cf-layout"><div class="cf-main">{cards}{themes_section}{orphan_section}</div><aside class="cf-aside">{howto}</aside></div>"#,
            head = crate::tools::tool_head("fields", None, &format!(r#"<a class="btn" href="{BASE}new/">{} New field group</a>"#, svg("add"))),
            banner = flash_banner(&q),
        ),
        true,
    )
    .into_response()
}

fn title_case(s: &str) -> String {
    s.split(['-', '_'])
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut c = w.chars();
            c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn plural(n: i64, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

// ---------------------------------------------------------------------------
// A group's editor
// ---------------------------------------------------------------------------

pub(crate) async fn group_new(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let def = GroupDef { fields: vec![FieldDef::default()], ..Default::default() };
    editor(&state, &actor, None, &def, true, &q, None).await
}

pub(crate) async fn group_edit(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(g) = load(&state, &id).await else {
        return flash_to(BASE, "error", "That field group is not on this site any more.");
    };
    editor(&state, &actor, Some(&g.id), &g.def, g.active, &q, None).await
}

async fn load(state: &AppState, id: &str) -> Option<repo::Group> {
    if !vuuut_core::ids::is_objectid(id) {
        return None;
    }
    repo::find(&state.db, id).await
}

async fn editor(
    state: &AppState,
    actor: &Actor,
    id: Option<&str>,
    def: &GroupDef,
    active: bool,
    q: &HashMap<String, String>,
    error: Option<&str>,
) -> Response {
    let tags = repo::tag_choices(&state.db).await;
    let action = format!("{BASE}{}/", id.unwrap_or("new"));
    let location: String =
        Location::ALL.into_iter().map(|l| option_row(l.key(), l.label(), def.location == l)).collect();
    let mut tag_options = option_row("", "Every post", def.tag.is_empty());
    for (slug, name) in &tags {
        tag_options.push_str(&option_row(slug, &format!("Tagged {name}"), *slug == def.tag));
    }
    if !def.tag.is_empty() && !tags.iter().any(|(s, _)| *s == def.tag) {
        tag_options.push_str(&option_row(&def.tag, &format!("Tagged #{} (no such tag yet)", def.tag), true));
    }
    let active_theme = state.theme.read().await.name.clone();
    let mut installed = installed_themes(&state.config.themes_dir());
    for t in &def.themes {
        if !installed.contains(t) {
            installed.push(t.clone());
        }
    }
    let theme_boxes: String = installed
        .iter()
        .map(|t| {
            format!(
                r#"<label class="cf-theme{on}"><input type="checkbox" name="themes" value="{v}"{checked}><span>{name}</span>{badge}</label>"#,
                on = if def.themes.contains(t) { " is-on" } else { "" },
                v = esc(t),
                checked = if def.themes.contains(t) { " checked" } else { "" },
                name = esc(&title_case(t)),
                badge = if *t == active_theme { r#"<small>Active</small>"# } else { "" },
            )
        })
        .collect();
    let all = def.themes.is_empty();
    let use_with = format!(
        r#"<fieldset class="cf-use" data-cf-use><legend class="cf-h">Use with</legend>
<p class="dm-detail">A group for one theme stays out of the editor while another theme is active. Values stay on the posts.</p>
<div class="cf-use-modes">
<label class="cf-mode"><input type="radio" name="themes_mode" value="all"{all_on}><span><b>All themes</b><small>Shown whatever theme is active</small></span></label>
<label class="cf-mode"><input type="radio" name="themes_mode" value="some"{some_on}><span><b>Only these themes</b><small>Hidden with any other</small></span></label>
</div>
<div class="cf-themes" data-cf-themes{themes_hidden}>{theme_boxes}</div>
</fieldset>"#,
        all_on = if all { " checked" } else { "" },
        some_on = if all { "" } else { " checked" },
        themes_hidden = if all { " data-cf-off" } else { "" },
    );
    let mut rows: String = def.fields.iter().enumerate().map(|(i, f)| field_row(&i.to_string(), f)).collect();
    // Without the script, one blank row is always there to add a field with.
    rows.push_str(&format!(
        r#"<noscript>{}</noscript>"#,
        field_row(&def.fields.len().to_string(), &FieldDef::default())
    ));
    let template = field_row("__i__", &FieldDef::default());

    let snippet: String = def
        .fields
        .iter()
        .filter(|f| !f.key.is_empty())
        .map(|f| {
            format!(
                r#"<li><code>{{{{fields.{}}}}}</code><span>{}</span></li>"#,
                esc(&f.key),
                esc(&f.field_type.theme_hint().replace("KEY", &f.key))
            )
        })
        .collect();
    let delete = match id {
        Some(id) => format!(
            r#"<section class="card padded cf-danger rise" style="--i:4"><h2>Delete this group</h2>
<p class="dm-detail">The fields leave the editor. Keep the data and it waits under <b>Data without a field</b> — a field with the same key brings it back — or delete it from every post now.</p>
<div class="cf-danger-actions"><button class="btn tonal small" type="submit" form="cf-delete-keep">{del} Delete, keep the data</button>
<button class="btn tonal danger small" type="submit" form="cf-delete-all">{del} Delete with all its data</button></div></section>
<form id="cf-delete-keep" method="post" action="{BASE}{id}/delete/" data-confirm="Delete this field group?|Its fields leave the editor. The values stay on the posts until you delete them."><input type="hidden" name="data" value="keep"></form>
<form id="cf-delete-all" method="post" action="{BASE}{id}/delete/" data-confirm="Delete the group and its data?|Its fields leave the editor and their values are removed from every post. This cannot be undone."><input type="hidden" name="data" value="delete"></form>"#,
            id = esc(id),
            del = svg("delete"),
        ),
        None => String::new(),
    };
    let banner = match error {
        Some(e) => format!(r#"<div class="banner error rise">{}</div>"#, esc(e)),
        None => flash_banner(q),
    };
    let body = format!(
        r#"{head}{banner}
<form id="cf-form" method="post" action="{action}" class="cf-edit" data-cf-group>
<div class="cf-layout"><div class="cf-main">
<section class="card padded rise" style="--i:1"><h2 class="cf-h">Group</h2>
<div class="cf-grid2">{name}{location}</div>
{description}
<div class="cf-grid2">{tag}<div class="cf-active">{active}</div></div>
{use_with}
</section>
<section class="card padded cf-fieldset rise" style="--i:2">
<header class="cf-fieldset-head"><div><h2 class="cf-h">Fields</h2><p class="dm-detail">In the order the editor shows them. Leave a key blank to make one from the label.</p></div>
<button type="button" class="btn tonal small" id="cf-add" hidden>{add} Add field</button></header>
<div id="cf-rows">{rows}</div>
<template id="cf-row-template">{template}</template>
</section>
</div>
<aside class="cf-aside">
<section class="card padded cf-howto rise" style="--i:3"><h2>{code} In your theme</h2>
<ul class="cf-snippets">{snippet}</ul>
<p class="dm-detail">Inside any post: its page, <code>{{{{#foreach posts}}}}</code> or <code>{{{{#get}}}}</code>.</p></section>
{delete}
</aside></div>
</form>
{script}"#,
        head = crate::tools::tool_head_back("fields", BASE, Some("cf-form"), ""),
        name = text_field("name", "Group name", &def.name),
        location = select_field("location", "Show on", &location),
        description = text_field("description", "Description (shown in the editor)", &def.description),
        tag = select_field("tag", "Only for posts", &tag_options),
        active = toggle_row("active", "Show in the editor", "Off hides the panel; values stay on the posts.", active),
        add = svg("add"),
        code = svg("code"),
        snippet = if snippet.is_empty() {
            r#"<li class="muted">Add a field to see how a theme reads it.</li>"#.to_string()
        } else {
            snippet
        },
        script = script_tag(),
    );
    let status = if error.is_some() { StatusCode::UNPROCESSABLE_ENTITY } else { StatusCode::OK };
    (
        status,
        page_for_role(
            actor.role,
            if id.is_some() { "Edit field group" } else { "New field group" },
            "tools",
            Some(&actor.user),
            &body,
            true,
        ),
    )
        .into_response()
}

/// One field's row in the group editor. `i` names its inputs; the script
/// renumbers them in screen order before the form is sent.
fn field_row(i: &str, f: &FieldDef) -> String {
    let n = |part: &str| format!("f.{i}.{part}");
    let types: String = FieldType::ALL
        .into_iter()
        .map(|t| option_row(t.key(), &format!("{}  {}", glyph(t), t.label()), f.field_type == t))
        .collect();
    let more_open = !f.help.is_empty() || !f.placeholder.is_empty();
    let mut badges = String::new();
    if f.required {
        badges.push_str(r#"<span class="cf-req">Required</span>"#);
    }
    if !f.unit.is_empty() {
        badges.push_str(&format!(r#"<span class="cf-badge">{}</span>"#, esc(&f.unit)));
    }
    format!(
        r#"<div class="cf-row" data-cf-row>
<div class="cf-row-move"><button type="button" class="icon-btn" data-cf-up title="Move up" aria-label="Move up">{up}</button><button type="button" class="icon-btn" data-cf-down title="Move down" aria-label="Move down">{down}</button></div>
<div class="cf-row-main">
<div class="cf-row-top">{label}{key}<span data-cf-type>{type_}</span></div>
<div class="cf-choices" data-cf-choices{choices_hidden}>{options}</div>
<details class="cf-row-more"{open}><summary>Help, placeholder, unit &amp; required {badges}</summary>
<div class="cf-grid3">{help}{placeholder}{unit}</div>
{required}
</details>
</div>
<button type="button" class="icon-btn danger" data-cf-remove title="Remove field" aria-label="Remove field">{close}</button>
</div>"#,
        up = svg("up"),
        down = svg("down"),
        label = text_field(&n("label"), "Label", &f.label),
        key = format_args!(
            r#"<label class="field cf-key"><input name="{name}" value="{value}" placeholder=" " pattern="[a-z][a-z0-9_]{{0,39}}" spellcheck="false" autocomplete="off" data-cf-key><span>Key</span></label>"#,
            name = esc(&n("key")),
            value = esc(&f.key),
        ),
        type_ = select_field(&n("type"), "Type", &types),
        choices_hidden = if f.field_type == FieldType::Select { "" } else { " hidden" },
        options = textarea_field(&n("options"), "Choices, one per line", &f.options.join("\n"), 3, false),
        open = if more_open { " open" } else { "" },
        help = text_field(&n("help"), "Help text", &f.help),
        placeholder = text_field(&n("placeholder"), "Placeholder", &f.placeholder),
        unit = text_field(&n("unit"), "Unit (e.g. min)", &f.unit),
        required = toggle_row(
            &n("required"),
            "Required to publish",
            "A draft saves without it; publishing asks for it.",
            f.required
        ),
        close = svg("close"),
    )
}

/// The group the form describes. Fields come as `f.<n>.<part>`, ordered by n.
fn read_form(fields: &[(String, String)]) -> (GroupDef, bool) {
    let get = |k: &str| fields.iter().rev().find(|(n, _)| n == k).map(|(_, v)| v.clone()).unwrap_or_default();
    let mut rows: std::collections::BTreeMap<u32, FieldDef> = std::collections::BTreeMap::new();
    for (name, value) in fields {
        let Some(rest) = name.strip_prefix("f.") else { continue };
        let Some((idx, part)) = rest.split_once('.') else { continue };
        let Ok(idx) = idx.parse::<u32>() else { continue };
        if rows.len() > rules::MAX_FIELDS && !rows.contains_key(&idx) {
            continue;
        }
        let f = rows.entry(idx).or_default();
        match part {
            "label" => f.label = value.clone(),
            "key" => f.key = value.clone(),
            "type" => f.field_type = FieldType::from_key(value).unwrap_or_default(),
            "help" => f.help = value.clone(),
            "placeholder" => f.placeholder = value.clone(),
            "unit" => f.unit = value.clone(),
            "options" => f.options = value.lines().map(str::to_string).collect(),
            "required" => f.required = matches!(value.as_str(), "1" | "on" | "true"),
            _ => {}
        }
    }
    let def = GroupDef {
        name: get("name"),
        description: get("description"),
        location: Location::from_key(&get("location")).unwrap_or_default(),
        tag: get("tag"),
        // "All themes" wins over any boxes left ticked underneath it.
        themes: if get("themes_mode") == "some" {
            fields.iter().filter(|(k, _)| k == "themes").map(|(_, v)| v.clone()).collect()
        } else {
            Vec::new()
        },
        fields: rows.into_values().collect(),
    };
    (def, matches!(get("active").as_str(), "1" | "on" | "true"))
}

pub(crate) async fn group_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(fields): Form<Vec<(String, String)>>,
) -> Response {
    let actor = match guard(&state, &headers, true).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let (def, _) = read_form(&fields);
    let taken = repo::keys_taken(&state.db, None).await;
    match rules::clean_group(def.clone(), &taken) {
        Ok(clean) => match repo::insert(&state.db, &clean, "").await {
            Ok(id) => crate::tools::tool_saved(
                &state,
                &format!("{BASE}{id}/"),
                &format!("“{}” is ready. Its fields now show in the editor.", clean.name),
            ),
            Err(e) => flash_to(BASE, "error", &e.message()),
        },
        Err(message) => editor(&state, &actor, None, &with_blank(def), true, &HashMap::new(), Some(&message)).await,
    }
}

pub(crate) async fn group_update(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(fields): Form<Vec<(String, String)>>,
) -> Response {
    let actor = match guard(&state, &headers, true).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(g) = load(&state, &id).await else {
        return flash_to(BASE, "error", "That field group is not on this site any more.");
    };
    let (def, active) = read_form(&fields);
    let taken = repo::keys_taken(&state.db, Some(&g.id)).await;
    match rules::clean_group(def.clone(), &taken) {
        Ok(clean) => match repo::update(&state.db, &g.id, &clean, active).await {
            Ok(()) => crate::tools::tool_saved(&state, &format!("{BASE}{}/", g.id), "Field group saved."),
            Err(e) => flash_to(BASE, "error", &e.message()),
        },
        Err(message) => {
            editor(&state, &actor, Some(&g.id), &with_blank(def), active, &HashMap::new(), Some(&message)).await
        }
    }
}

/// A form sent back with an error keeps its rows, and at least one.
fn with_blank(mut def: GroupDef) -> GroupDef {
    def.fields.retain(|f| !f.label.trim().is_empty() || !f.key.trim().is_empty());
    if def.fields.is_empty() {
        def.fields.push(FieldDef::default());
    }
    def
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(crate) struct DeleteForm {
    /// `keep` (the default) or `delete`.
    data: String,
}

pub(crate) async fn group_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<DeleteForm>,
) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    let Some(g) = load(&state, &id).await else {
        return flash_to(BASE, "error", "That field group is not on this site any more.");
    };
    if let Err(e) = repo::delete(&state.db, &g.id).await {
        return flash_to(BASE, "error", &e.message());
    }
    if form.data != "delete" {
        return crate::tools::tool_saved(
            &state,
            BASE,
            &format!("Deleted “{}”. Its data is kept under Data without a field.", g.def.name),
        );
    }
    // A key another group now uses is that group's data, not this one's.
    let taken = repo::keys_taken(&state.db, None).await;
    let keys: Vec<String> = g.def.fields.iter().map(|f| f.key.clone()).filter(|k| !taken.contains(k)).collect();
    match repo::delete_values(&state.db, &keys).await {
        Ok(n) => crate::tools::tool_saved(
            &state,
            BASE,
            &format!("Deleted “{}” and its data from {}.", g.def.name, plural(n, "entry", "entries")),
        ),
        Err(e) => flash_to(BASE, "error", &format!("The group is deleted, but its data could not be: {}", e.message())),
    }
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(crate) struct OrphanForm {
    /// A key, or `all`.
    key: String,
}

/// Delete values no group defines — one key, or every such key.
pub(crate) async fn orphans_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<OrphanForm>,
) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    let orphans: Vec<String> = repo::orphans(&state.db).await.into_iter().map(|(k, _)| k).collect();
    let keys: Vec<String> =
        if form.key == "all" { orphans } else { orphans.into_iter().filter(|k| *k == form.key).collect() };
    if keys.is_empty() {
        return flash_to(BASE, "error", "There is no data like that to delete: a field may use that key again.");
    }
    match repo::delete_values(&state.db, &keys).await {
        Ok(n) => crate::tools::tool_saved(
            &state,
            BASE,
            &format!("Deleted {} from {}.", plural(keys.len() as i64, "key", "keys"), plural(n, "entry", "entries")),
        ),
        Err(e) => flash_to(BASE, "error", &e.message()),
    }
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(crate) struct MoveForm {
    dir: String,
}

pub(crate) async fn group_move(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<MoveForm>,
) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    let Some(g) = load(&state, &id).await else {
        return flash_to(BASE, "error", "That field group is not on this site any more.");
    };
    let by = if form.dir == "up" { -1 } else { 1 };
    match repo::shift(&state.db, &g.id, by).await {
        Ok(()) => Redirect::to(BASE).into_response(),
        Err(e) => flash_to(BASE, "error", &e.message()),
    }
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(crate) struct ThemeForm {
    theme: String,
}

pub(crate) async fn theme_add(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<ThemeForm>,
) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    // Looked up among the installed themes, never joined onto a path as sent.
    let theme = if form.theme.is_empty() { state.theme.read().await.name.clone() } else { form.theme.clone() };
    if !installed_themes(&state.config.themes_dir()).contains(&theme) {
        return flash_to(BASE, "error", "That theme is not installed.");
    }
    match add_theme_groups(&state.db, &state.config.themes_dir(), &theme).await {
        Ok(added) if added.is_empty() => {
            flash_to(BASE, "error", "Nothing to add: the theme's groups are already here, or their keys are taken.")
        }
        Ok(added) => crate::tools::tool_saved(
            &state,
            BASE,
            &format!(
                "Added {}.",
                vuuut_core::demos::join_and(&added.iter().map(|n| format!("“{n}”")).collect::<Vec<_>>())
            ),
        ),
        Err(e) => flash_to(BASE, "error", &e.message()),
    }
}

// ---------------------------------------------------------------------------
// In the post editor
// ---------------------------------------------------------------------------

/// The groups the editor offers for an entry of `post_type`, every one that
/// could apply — a tag-only group is drawn hidden and shown by the script
/// when its tag is ticked, so ticking a tag needs no reload.
pub(crate) async fn editor_groups(db: &vuuut_db::Db, post_type: &str, theme: &str) -> Vec<repo::Group> {
    repo::groups(db)
        .await
        .into_iter()
        .filter(|g| g.active && g.def.used_by(theme) && g.def.location.covers(post_type))
        .collect()
}

/// One settings panel per group, for the editor's right-hand column.
/// `tag_ids` maps a tag slug to its id (the tag chips post ids);
/// `post_tags` are the entry's tag slugs now.
pub(crate) fn editor_panels(
    groups: &[repo::Group],
    values: &serde_json::Value,
    post_type: &str,
    tag_ids: &[(String, String)],
    post_tags: &[String],
) -> String {
    let mut out = String::new();
    for (i, g) in groups.iter().enumerate() {
        let conditional = post_type == "post" && !g.def.tag.is_empty();
        let tag_id = tag_ids.iter().find(|(slug, _)| *slug == g.def.tag).map(|(_, id)| id.clone()).unwrap_or_default();
        let shown = !conditional || post_tags.contains(&g.def.tag);
        let inputs: String = g.def.fields.iter().map(|f| editor_input(f, values.get(&f.key))).collect();
        let body = format!(
            r#"<input type="hidden" name="_cfg" value="{id}">{desc}<div class="cf-inputs">{inputs}</div>"#,
            id = esc(&g.id),
            desc = if g.def.description.is_empty() {
                String::new()
            } else {
                format!(r#"<p class="hint">{}</p>"#, esc(&g.def.description))
            },
        );
        let panel = crate::editor::panel("tune", tint(i), &g.def.name, &body, true);
        let attrs = if conditional {
            format!(
                r#" data-cf-tag="{}" data-cf-tag-id="{}"{}"#,
                esc(&g.def.tag),
                esc(&tag_id),
                if shown { "" } else { " hidden" }
            )
        } else {
            String::new()
        };
        out.push_str(&format!(r#"<div class="cf-panel"{attrs}>{panel}</div>"#));
    }
    if !out.is_empty() {
        out.push_str(r#"<input type="hidden" name="_cf" value="1">"#);
    }
    out
}

fn editor_input(f: &FieldDef, value: Option<&serde_json::Value>) -> String {
    let name = format!("cf__{}", f.key);
    let v = rules::form_value(value);
    let label = if f.required { format!("{} *", f.label) } else { f.label.clone() };
    let help = if f.help.is_empty() { String::new() } else { format!(r#"<p class="hint">{}</p>"#, esc(&f.help)) };
    let unit = if f.unit.is_empty() { String::new() } else { format!(r#"<i class="cf-unit">{}</i>"#, esc(&f.unit)) };
    let input = |kind: &str, extra: &str| {
        format!(
            r#"<label class="field{fixed}"><input type="{kind}" name="{name}" value="{v}" placeholder="{ph}"{extra}><span>{label}</span>{unit}</label>"#,
            fixed = if matches!(kind, "date") { " fixed" } else { "" },
            name = esc(&name),
            v = esc(&v),
            ph = if f.placeholder.is_empty() { " ".to_string() } else { esc(&f.placeholder) },
            label = esc(&label),
        )
    };
    let control = match f.field_type {
        FieldType::Text => input("text", &format!(r#" maxlength="{}""#, rules::MAX_TEXT)),
        FieldType::Number => input("number", r#" step="any" inputmode="decimal""#),
        FieldType::Url => input("url", ""),
        FieldType::Email => input("email", ""),
        FieldType::Date => input("date", ""),
        FieldType::Textarea | FieldType::List => {
            let rows = if f.field_type == FieldType::List { 5 } else { 3 };
            let mut t = textarea_field(&name, &label, &v, rows, false);
            if !f.placeholder.is_empty() {
                t = t.replacen(r#"placeholder=" ""#, &format!(r#"placeholder="{}""#, esc(&f.placeholder)), 1);
            }
            if f.field_type == FieldType::List && f.help.is_empty() {
                t.push_str(r#"<p class="hint">One per line.</p>"#);
            }
            t
        }
        FieldType::Select => {
            let mut options = option_row("", "—", v.is_empty());
            for o in &f.options {
                options.push_str(&option_row(o, o, *o == v));
            }
            select_field(&name, &label, &options)
        }
        FieldType::Toggle => {
            return toggle_row(&name, &f.label, &f.help, value.and_then(|v| v.as_bool()).unwrap_or(false))
        }
        FieldType::Color => format!(
            r#"<div class="cf-color" data-cf-color><input type="color" value="{c}" aria-label="{label}" data-cf-swatch>{text}</div>"#,
            c = esc(if v.is_empty() { "#000000" } else { &v }),
            label = esc(&label),
            text = input("text", r##" pattern="#?[0-9a-fA-F]{3}([0-9a-fA-F]{3})?" spellcheck="false""##),
        ),
        FieldType::Image => format!(
            r#"<div class="cf-image" data-cf-image><div class="cf-image-preview" data-cf-preview>{img}</div><div class="cf-image-side">{url}<label class="btn tonal small cf-upload">{up} Upload<input type="file" accept="image/*" data-cf-file hidden></label></div></div>"#,
            img = if v.is_empty() { String::new() } else { format!(r#"<img src="{}" alt="">"#, esc(&v)) },
            url = input("text", r#" data-cf-url spellcheck="false""#),
            up = svg("upload"),
        ),
    };
    format!(r#"<div class="cf-input" data-cf-type="{}">{control}{help}</div>"#, f.field_type.key())
}

/// What the editor's form makes of the entry's values: `Ok(None)` when the
/// form carried no field panels (leave the column alone), the merged object
/// otherwise. `going_out` is whether the entry will be published or
/// scheduled after this save, which is when required fields are asked for.
pub(crate) async fn saved_values(
    db: &vuuut_db::Db,
    post_type: &str,
    existing: &serde_json::Value,
    form_groups: &[String],
    form_values: &[(String, String)],
    going_out: bool,
) -> Result<Option<serde_json::Value>, String> {
    if form_groups.is_empty() {
        return Ok(None);
    }
    // Every group the form carried, whichever theme is active now: the
    // panels were drawn for the theme active when the editor opened.
    let groups: Vec<repo::Group> = repo::groups(db)
        .await
        .into_iter()
        .filter(|g| g.active && g.def.location.covers(post_type) && form_groups.contains(&g.id))
        .collect();
    let defs: Vec<&FieldDef> = groups.iter().flat_map(|g| g.def.fields.iter()).collect();
    let value_of = |key: &str| form_values.iter().rev().find(|(k, _)| k == key).map(|(_, v)| v.clone());
    let merged = rules::apply(existing, &defs, value_of).map_err(|errors| errors.join(" "))?;
    if going_out {
        let missing = rules::missing_required(&merged, &defs);
        if !missing.is_empty() {
            return Err(format!("Fill in {} before publishing.", vuuut_core::demos::join_and(&missing)));
        }
    }
    Ok(Some(merged))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_form_reads_rows_in_index_order_and_skips_strays() {
        let fields: Vec<(String, String)> = [
            ("name", "Recipe"),
            ("location", "both"),
            ("f.10.label", "Second"),
            ("f.2.label", "First"),
            ("f.2.type", "number"),
            ("f.2.required", "1"),
            ("f.10.type", "select"),
            ("f.10.options", "A\nB"),
            ("f.x.label", "stray"),
            ("active", "1"),
        ]
        .into_iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect();
        let (def, active) = read_form(&fields);
        assert!(active);
        assert_eq!(def.location, Location::Both);
        assert_eq!(def.fields.len(), 2);
        assert_eq!(def.fields[0].label, "First");
        assert!(def.fields[0].required);
        assert_eq!(def.fields[1].options, vec!["A", "B"]);
        assert!(def.themes.is_empty(), "no themes_mode is every theme");
        let some: Vec<(String, String)> = [("themes_mode", "some"), ("themes", "sorrel"), ("themes", "atrium")]
            .into_iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect();
        assert_eq!(read_form(&some).0.themes, vec!["sorrel", "atrium"]);
        let all: Vec<(String, String)> = [("themes_mode", "all"), ("themes", "sorrel")]
            .into_iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect();
        assert!(read_form(&all).0.themes.is_empty());
    }

    #[test]
    fn editor_inputs_escape_what_they_show() {
        let f = FieldDef { key: "x".into(), label: "<b>".into(), help: "\"h\"".into(), ..Default::default() };
        let html = editor_input(&f, Some(&serde_json::json!("<script>")));
        assert!(!html.contains("<script>") && !html.contains("<b>"));
        assert!(html.contains(r#"name="cf__x""#));
    }
}
