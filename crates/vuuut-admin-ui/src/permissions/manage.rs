//! The rest of User Roles & Permissions, beside the role editor:
//!
//! * **Custom roles** — create one (from scratch or cloned from any role),
//!   rename it, rebase it, delete it.
//! * **Users** — every staff member, the role they hold, and one person's
//!   page: assign a built-in or custom role, give them personal overrides,
//!   and see their effective access with where each answer comes from.
//! * **Compare** — every role side by side, answer by answer.
//! * **Activity** — who changed what.
//! * **Backup** — the whole set as JSON, and restoring it.
//!
//! Owner only, like the editor, and every write is origin-checked and
//! logged. The Owner's own access cannot be changed here: they are not
//! assignable, not overridable, and always reach everything — the one
//! person who can repair a mistake on these screens must not be able to make
//! one that locks them out.

use super::*;
use vuuut_db::repos::staff as staff_repo;
use vuuut_db::repos::staff_roles as repo;

fn go(path: &str, kind: &str, message: &str) -> Response {
    let encoded: String = form_urlencoded::Serializer::new(String::new()).append_pair(kind, message).finish();
    let joiner = if path.contains('?') { '&' } else { '?' };
    Redirect::to(&format!("{path}{joiner}{encoded}")).into_response()
}

fn access_chip(a: Access) -> &'static str {
    match a {
        Access::Edit => r#"<span class="pm-cell pm-edit" title="Edit">Edit</span>"#,
        Access::View => r#"<span class="pm-cell pm-view" title="View">View</span>"#,
        Access::None => r#"<span class="pm-cell pm-none" title="No access">—</span>"#,
    }
}

// ---------------------------------------------------------------------------
// custom roles
// ---------------------------------------------------------------------------

/// Ready-made custom roles: name, base, colour, what it is for, and the
/// tools (or settings groups) it reaches on top of its base. Created with one click, then
/// adjusted on the Roles screen like any other.
pub(crate) const PRESETS: &[(&str, &str, &str, &str, &str, &[(&str, Access)])] = &[
    (
        "shop-manager",
        "Shop manager",
        "Editor",
        "green",
        "Runs the store, its orders and customer questions; no site settings.",
        &[
            ("ecom", Access::Edit),
            ("support", Access::Edit),
            ("enquiries", Access::Edit),
            ("crm", Access::View),
            ("memberships", Access::View),
            ("analytics", Access::View),
        ],
    ),
    (
        "marketing-manager",
        "Marketing manager",
        "Editor",
        "pink",
        "Campaigns, contacts, journeys, social sharing, popups and forms.",
        &[
            ("crm", Access::Edit),
            ("enquiries", Access::Edit),
            ("social", Access::Edit),
            ("newsletters", Access::Edit),
            ("popups", Access::Edit),
            ("forms", Access::Edit),
            ("announcement", Access::Edit),
            ("ads", Access::Edit),
            ("affiliates", Access::Edit),
            ("seo", Access::Edit),
            ("analytics", Access::View),
        ],
    ),
    (
        "seo-editor",
        "SEO editor",
        "Editor",
        "blue",
        "Edits every post, plus SEO, routes and redirects, and site search.",
        &[("seo", Access::Edit), ("routes", Access::Edit), ("search", Access::Edit), ("analytics", Access::View)],
    ),
    (
        "moderator",
        "Community moderator",
        "Author",
        "purple",
        "Comments, forums, social networking and the help desk — not the store.",
        &[
            ("comments", Access::Edit),
            ("moderation", Access::Edit),
            ("forums", Access::Edit),
            ("communities", Access::Edit),
            ("support", Access::View),
        ],
    ),
    (
        "support-agent",
        "Support agent",
        "Contributor",
        "teal",
        "Answers tickets; reads contacts, orders and members to help customers.",
        &[("support", Access::Edit), ("crm", Access::View), ("ecom", Access::View), ("memberships", Access::View)],
    ),
    (
        "bookings-coordinator",
        "Bookings & events coordinator",
        "Editor",
        "amber",
        "Appointments, classes and events, and the contacts who book them.",
        &[("booking", Access::Edit), ("events", Access::Edit), ("crm", Access::View)],
    ),
    (
        "instructor",
        "Course instructor",
        "Author",
        "slate",
        "Builds and runs courses and their media.",
        &[("lms", Access::Edit), ("media", Access::Edit)],
    ),
    (
        "producer",
        "Media producer",
        "Author",
        "red",
        "Podcast episodes, portfolio work, sliders and the media library.",
        &[("podcast", Access::Edit), ("portfolio", Access::Edit), ("sliders", Access::Edit), ("media", Access::Edit)],
    ),
];

pub(crate) async fn role_new_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let custom = repo::roles(&state.db).await;
    let from = q.get("from").cloned().unwrap_or_default();
    let clones: String =
        std::iter::once(r#"<option value="">Start from the base role's defaults</option>"#.to_string())
            .chain(rules::EDITABLE_ROLES.iter().map(|r| {
                format!(
                    r#"<option value="builtin:{r}"{s}>Copy {r}</option>"#,
                    s = if from == format!("builtin:{r}") { " selected" } else { "" }
                )
            }))
            .chain(custom.iter().map(|c| {
                format!(
                    r#"<option value="custom:{s}"{sel}>Copy {n}</option>"#,
                    s = esc(&c.slug),
                    sel = if from == format!("custom:{}", c.slug) { " selected" } else { "" },
                    n = esc(&c.name)
                )
            }))
            .collect();
    let bases: String = rules::EDITABLE_ROLES
        .iter()
        .map(|b| format!(r#"<option value="{b}"{s}>{b}</option>"#, s = if *b == "Editor" { " selected" } else { "" }))
        .collect();
    let colors: String = rules::ROLE_COLORS.iter().map(|t| format!(r#"<option value="{t}">{t}</option>"#)).collect();
    let taken: Vec<String> = custom.iter().map(|c| c.slug.clone()).collect();
    let body = format!(
        r#"{nav}{banner}
<div class="dr-split"><form class="card padded rise" style="--i:2" method="post" action="/vuuut/permissions/roles/new/">
<div class="section" style="margin-top:0">New role</div>
<label class="field"><input name="name" required maxlength="80" placeholder=" " value="{name}"><span>Name — e.g. Shop manager</span></label>
<label class="field"><input name="description" maxlength="300" placeholder=" "><span>What it is for (only staff see this)</span></label>
<div class="ec-grid2"><label class="field fixed"><select name="base">{bases}</select><span>Based on</span>{car}</label>
<label class="field fixed"><select name="color">{colors}</select><span>Colour</span>{car}</label></div>
<label class="field fixed"><select name="clone">{clones}</select><span>Starting access</span>{car}</label>
<p class="muted ec-hint">The <b>base</b> is the built-in role its holders really have underneath — it decides everything this tool does not, like who can manage staff or use the Admin API. Pick the closest one; this role then sets exactly which tools, settings and content they reach.</p>
<div class="pr-form-actions"><button class="btn" type="submit">{add} Create role</button></div></form>
<div class="rise" style="--i:3"><div class="section" style="margin-top:0">Start from a ready-made role</div><div class="card rows pm-presets">{ideas}</div>
<p class="muted ec-hint" style="margin:10px 4px 0">Each one is created with the tools listed, on top of its base role. Adjust anything afterwards.</p></div></div>"#,
        nav = nav("roles"),
        banner = flash_banner(&q),
        name = esc(q.get("name").map(String::as_str).unwrap_or("")),
        car = SELECT_CARET,
        add = svg("add"),
        ideas = PRESETS
            .iter()
            .map(|(key, n, b, color, d, tools)| {
                let names: Vec<String> = tools
                    .iter()
                    .filter_map(|(k, a)| crate::tools::TOOLS.iter().find(|t| t.key == *k).map(|t| format!("{}{}", t.title, if *a == Access::View { " (view)" } else { "" })))
                    .collect();
                let exists = taken.iter().any(|t| rules::role_slug(n).as_deref() == Some(t.as_str()));
                format!(
                    r#"<form class="row" method="post" action="/vuuut/permissions/roles/new/"><span class="pm-dot tint-{color} pm-preset-dot"></span>
<div class="body"><span class="title">{n} <span class="chip tonal">{b}</span></span><span class="detail">{d}</span><span class="detail pm-preset-tools">{tools}</span></div>
<input type="hidden" name="preset" value="{key}"><input type="hidden" name="name" value="{n}"><input type="hidden" name="description" value="{d}"><input type="hidden" name="base" value="{b}"><input type="hidden" name="color" value="{color}">
<div class="trailing">{button}</div></form>"#,
                    n = esc(n), d = esc(d), b = esc(b), tools = esc(&names.join(" · ")),
                    button = if exists { r#"<span class="chip published">Added</span>"#.to_string() } else { format!(r#"<button class="btn tonal small" type="submit">{} Add</button>"#, svg("add")) },
                )
            })
            .collect::<String>(),
    );
    page_for_role(actor.role, "New role", "permissions", Some(&actor.user), &body, true).into_response()
}

pub(crate) async fn role_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, true).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let back = "/vuuut/permissions/roles/new/";
    let input = match rules::RoleInput::from_form(|k| form.get(k).cloned()) {
        Ok(i) => i,
        Err(m) => return go(back, "error", &m),
    };
    if repo::role(&state.db, &input.slug).await.is_some() {
        return go(back, "error", "A role with that name already exists.");
    }
    let clone = form.get("clone").map(String::as_str).unwrap_or("");
    let grants = if let Some(r) = clone.strip_prefix("builtin:").filter(|r| rules::EDITABLE_ROLES.contains(r)) {
        all_grants(&state).get(r).cloned().unwrap_or_else(|| rules::defaults(r))
    } else if let Some(c) = match clone.strip_prefix("custom:") {
        Some(slug) => repo::role(&state.db, slug).await,
        None => None,
    } {
        c.grants
    } else {
        rules::defaults(&input.base)
    };
    // A ready-made role: its tools on top of whatever it started from.
    let mut grants = grants;
    let preset = form.get("preset").and_then(|k| PRESETS.iter().find(|p| p.0 == k));
    if let Some((_, _, _, _, _, tools)) = preset {
        for (key, access) in tools.iter() {
            // A preset may name a settings group too — Search and Filtering
            // was a tool until 2026-12-10, and the SEO editor still gets it.
            let rules = if crate::tools::TOOLS.iter().any(|t| t.key == *key) {
                &mut grants.tools
            } else {
                &mut grants.settings
            };
            if rules.access(key) < *access {
                rules.set(key, *access);
            }
        }
    }
    match repo::create(&state.db, &input, &grants).await {
        Ok(()) => {
            repo::log(
                &state.db,
                &actor.user.id,
                actor.user.name.as_deref().unwrap_or(""),
                "role.create",
                &input.name,
                &format!(
                    "Based on {}{}",
                    input.base,
                    if clone.is_empty() {
                        String::new()
                    } else {
                        format!(", copied from {}", clone.split(':').nth(1).unwrap_or(""))
                    }
                ),
            )
            .await;
            flash_for(&input.slug, "ok", &format!("Created {}. Now choose what it may reach.", input.name))
        }
        Err(_) => go(back, "error", "That role could not be created."),
    }
}

pub(crate) async fn role_details(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, true).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(old) = repo::role(&state.db, &slug).await else { return flash("error", "That role no longer exists.") };
    let input = match rules::RoleInput::from_form(|k| {
        if k == "slug" {
            Some(old.slug.clone())
        } else {
            form.get(k).cloned()
        }
    }) {
        Ok(i) => i,
        Err(m) => return flash_for(&slug, "error", &m),
    };
    if repo::update_details(&state.db, &slug, &input).await.is_err() {
        return flash_for(&slug, "error", "That could not be saved.");
    }
    // A new base moves the holders with it, so their assignment stays valid.
    let mut moved = 0;
    if input.base != old.base {
        let assigned = repo::assignments(&state.db).await;
        for (user, s) in assigned {
            if s == slug && staff_repo::set_role(&state.db, &user, &input.base).await.is_ok() {
                moved += 1;
            }
        }
    }
    repo::log(
        &state.db,
        &actor.user.id,
        actor.user.name.as_deref().unwrap_or(""),
        "role.details",
        &input.name,
        &if input.base != old.base {
            format!("Base {} → {}; {} holders moved", old.base, input.base, moved)
        } else {
            "Name, description or colour".into()
        },
    )
    .await;
    fire_site_changed(&state);
    flash_for(&slug, "ok", "Saved.")
}

pub(crate) async fn role_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
) -> Response {
    let actor = match guard(&state, &headers, true).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(old) = repo::role(&state.db, &slug).await else { return flash("error", "That role no longer exists.") };
    let n = repo::holder_counts(&state.db).await.get(&slug).copied().unwrap_or(0);
    if repo::delete(&state.db, &slug).await.is_err() {
        return flash_for(&slug, "error", "That could not be deleted.");
    }
    repo::log(
        &state.db,
        &actor.user.id,
        actor.user.name.as_deref().unwrap_or(""),
        "role.delete",
        &old.name,
        &format!("{n} holders back to {}", old.base),
    )
    .await;
    fire_site_changed(&state);
    flash_for(&old.base, "ok", &format!("Deleted {}. Its holders keep their {} role.", old.name, old.base))
}

// ---------------------------------------------------------------------------
// users
// ---------------------------------------------------------------------------

/// What a person's role reads as on the Users screen.
fn role_label(
    member_role: &str,
    assigned: Option<&String>,
    custom: &[rules::CustomRole],
) -> (String, Option<String>, bool) {
    match assigned.and_then(|s| custom.iter().find(|c| &c.slug == s)) {
        Some(c) if c.base == member_role => (c.name.clone(), Some(c.color.clone()), false),
        Some(c) => (c.name.clone(), Some(c.color.clone()), true),
        None => (member_role.to_string(), None, false),
    }
}

pub(crate) async fn users_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let staff = staff_repo::list_staff(&state.db).await.unwrap_or_default();
    let custom = repo::roles(&state.db).await;
    let assigned = repo::assignments(&state.db).await;
    let overrides = repo::all_overrides(&state.db).await;
    let stored = state.settings.get(rules::SETTING_KEY);
    let tools = entries(Family::Tool);
    let settings = entries(Family::Settings);
    let rows: String = staff
        .iter()
        .map(|m| {
            let (label, tint, stale) = role_label(&m.role, assigned.get(&m.id), &custom);
            let ov = overrides.get(&m.id).cloned().unwrap_or_default();
            let c = assigned.get(&m.id).and_then(|s| custom.iter().find(|c| &c.slug == s));
            let (g, _) = rules::effective(stored.as_ref(), &m.role, c, &ov);
            let reach_tools = tools.iter().filter(|e| g.tools.access(&e.key).may_read()).count();
            let reach_settings = settings.iter().filter(|e| g.settings.access(&e.key).may_read()).count();
            let initial = m.name.as_deref().and_then(|n| n.chars().next()).map(|c| c.to_uppercase().to_string()).unwrap_or_default();
            format!(
                r#"<a class="row dr-listing pm-user" href="/vuuut/permissions/users/{id}/"><span class="lm-avatar">{initial}</span>
<div class="body"><span class="title">{name} {role}{stale}{ov}{suspended}</span><span class="detail">{email}</span></div>
<div class="trailing af-nums"><span>{t}<small>tools</small></span><span>{s}<small>settings</small></span><span>{posts}<small>posts</small></span></div></a>"#,
                id = esc(&m.id),
                name = esc(m.name.as_deref().unwrap_or("Unnamed")),
                role = match &tint {
                    Some(t) => format!(r#"<span class="chip pm-role-chip tint-{}">{}</span>"#, esc(t), esc(&label)),
                    None if label.is_empty() => r#"<span class="chip draft" title="No role row — treated as the least privileged role.">No role</span>"#.to_string(),
                    None => format!(r#"<span class="chip tonal">{}</span>"#, esc(&label)),
                },
                stale = if stale { r#" <span class="chip error" title="Their built-in role was changed elsewhere; this custom role is not applied.">Not applied</span>"# } else { "" },
                ov = if ov.is_empty() { String::new() } else { format!(r#" <span class="chip scheduled">{}</span>"#, esc(&countable(ov.count() as i64, "override"))) },
                suspended = if m.status.as_deref() == Some("inactive") { r#" <span class="chip draft">Suspended</span>"# } else { "" },
                email = esc(m.email.as_deref().unwrap_or("")),
                t = if m.role == "Owner" { "All".to_string() } else { reach_tools.to_string() },
                s = if m.role == "Owner" { "All".to_string() } else { reach_settings.to_string() },
                posts = esc(match g.posts {
                    Content::EditAll => "All",
                    Content::EditOwn => "Own",
                    Content::DraftOwn => "Drafts",
                    Content::ViewAll => "Read",
                    Content::ViewOwn => "Read own",
                    Content::None => "—",
                }),
            )
        })
        .collect();
    let body = format!(
        r#"{nav}{banner}<p class="muted dr-lead">{count}. Open someone to change their role, give them personal exceptions, or see exactly what they can reach and why.</p>
<div class="card rows rise" style="--i:2">{rows}</div>"#,
        nav = nav("users"),
        banner = flash_banner(&q),
        count = esc(&countable(staff.len() as i64, "staff member")),
    );
    page_for_role(actor.role, "Users", "permissions", Some(&actor.user), &body, true).into_response()
}

/// A select for one override: "As their role (Edit)", or a level.
fn override_select(name: &str, current: Option<Access>, role: Access) -> String {
    let opt = |v: &str, l: String, on: bool| {
        format!(r#"<option value="{v}"{s}>{l}</option>"#, s = if on { " selected" } else { "" }, l = esc(&l))
    };
    format!(
        r#"<label class="field fixed pm-pick{cls}"><select name="{name}">{a}{b}{c}{d}</select><span class="sr-only">Override</span>{car}</label>"#,
        cls = if current.is_some() { " pm-overridden" } else { "" },
        name = esc(name),
        a = opt("", format!("As role ({})", role.label()), current.is_none()),
        b = opt("none", "No access".into(), current == Some(Access::None)),
        c = opt("view", "View".into(), current == Some(Access::View)),
        d = opt("edit", "Edit".into(), current == Some(Access::Edit)),
        car = SELECT_CARET,
    )
}

pub(crate) async fn user_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let staff = staff_repo::list_staff(&state.db).await.unwrap_or_default();
    let Some(m) = staff.iter().find(|s| s.id == id).cloned() else {
        return not_found_page_for(actor.role, &actor.user, "That staff member could not be found.");
    };
    let custom = repo::roles(&state.db).await;
    let assigned = repo::assignment(&state.db, &m.id).await;
    let (ov, note) = repo::overrides(&state.db, &m.id).await;
    let stored = state.settings.get(rules::SETTING_KEY);
    let c = assigned.as_ref().and_then(|s| custom.iter().find(|c| &c.slug == s));
    let (effective, source) = rules::effective(stored.as_ref(), &m.role, c, &ov);
    let (role_only, _) = rules::effective(stored.as_ref(), &m.role, c, &rules::Overrides::default());
    let is_owner = m.role == "Owner";
    let name = m.name.clone().unwrap_or_else(|| "Unnamed".into());

    let source_line = match &source {
        rules::RoleSource::Owner => "The Owner reaches everything, always. Nothing here can change that.".to_string(),
        rules::RoleSource::BuiltIn(r) => format!("Holds the built-in {r} role."),
        rules::RoleSource::Custom { name, base, .. } => format!("Holds the custom {name} role (based on {base})."),
        rules::RoleSource::Stale { builtin, .. } => format!("Holds a custom role built on another base — their built-in role was changed to {builtin} elsewhere, so the custom role is not applied. Assign a role again to fix it."),
    };

    // Assign a role.
    let current = match &source {
        rules::RoleSource::Custom { slug, .. } => format!("custom:{slug}"),
        _ => format!("builtin:{}", m.role),
    };
    let opts: String = rules::EDITABLE_ROLES
        .iter()
        .map(|r| {
            format!(
                r#"<option value="builtin:{r}"{s}>{r}</option>"#,
                s = if current == format!("builtin:{r}") { " selected" } else { "" }
            )
        })
        .chain(custom.iter().map(|c| {
            format!(
                r#"<option value="custom:{s}"{sel}>{n} (based on {b})</option>"#,
                s = esc(&c.slug),
                sel = if current == format!("custom:{}", c.slug) { " selected" } else { "" },
                n = esc(&c.name),
                b = esc(&c.base)
            )
        }))
        .collect();
    let assign = if is_owner {
        String::new()
    } else {
        format!(
            r#"<form class="card padded rise" style="--i:2" method="post" action="/vuuut/permissions/users/{id}/"><input type="hidden" name="action" value="assign">
<div class="section" style="margin-top:0">Role</div>
<label class="field fixed"><select name="role">{opts}</select><span>Role</span>{car}</label>
<p class="muted ec-hint">A custom role also sets their built-in role to its base.</p>
<button class="btn tonal" type="submit">{check} Change role</button></form>"#,
            id = esc(&m.id),
            car = SELECT_CARET,
            check = svg("check"),
        )
    };

    // Overrides + the explanation, one row per answer.
    let row = |title: &str, detail: &str, control: String, eff: &str, src: rules::Source| {
        format!(
            r#"<div class="row"><div class="body"><span class="title">{t}</span><span class="detail">{d}</span></div><div class="trailing pm-explain">{control}<span class="pm-eff">{eff}<small>{src}</small></span></div></div>"#,
            t = esc(title),
            d = esc(detail),
            src = match src {
                rules::Source::Role => "from role",
                rules::Source::Override => "personal",
            },
        )
    };
    let content_pick = |name: &str, cur: Option<Content>, role: Content| {
        let opts: String = std::iter::once(format!(
            r#"<option value=""{}>As role ({})</option>"#,
            if cur.is_none() { " selected" } else { "" },
            esc(role.label())
        ))
        .chain(Content::LADDER.iter().map(|c| {
            format!(
                r#"<option value="{v}"{s}>{l}</option>"#,
                v = c.name(),
                s = if cur == Some(*c) { " selected" } else { "" },
                l = esc(c.label())
            )
        }))
        .collect();
        format!(
            r#"<label class="field fixed pm-pick{cls}"><select name="{name}">{opts}</select><span class="sr-only">Override</span>{SELECT_CARET}</label>"#,
            cls = if cur.is_some() { " pm-overridden" } else { "" }
        )
    };
    let tag_opts: String = std::iter::once(format!(
        r#"<option value=""{}>As role ({})</option>"#,
        if ov.tags.is_none() { " selected" } else { "" },
        esc(role_only.tags.label())
    ))
    .chain([Tags::None, Tags::View, Tags::Manage].iter().map(|t| {
        format!(
            r#"<option value="{v}"{s}>{l}</option>"#,
            v = t.name(),
            s = if ov.tags == Some(*t) { " selected" } else { "" },
            l = esc(t.label())
        )
    }))
    .collect();
    let src = |has: bool| if has { rules::Source::Override } else { rules::Source::Role };
    let content_rows = format!(
        "{}{}{}",
        row(
            "Posts",
            "Whose posts, and whether they may publish.",
            content_pick("posts", ov.posts, role_only.posts),
            effective.posts.label(),
            src(ov.posts.is_some())
        ),
        row(
            "Pages",
            "The same for pages.",
            content_pick("pages", ov.pages, role_only.pages),
            effective.pages.label(),
            src(ov.pages.is_some())
        ),
        row(
            "Tags",
            "The tag list, and creating or editing tags.",
            format!(
                r#"<label class="field fixed pm-pick{}"><select name="tags">{tag_opts}</select><span class="sr-only">Override</span>{SELECT_CARET}</label>"#,
                if ov.tags.is_some() { " pm-overridden" } else { "" }
            ),
            effective.tags.label(),
            src(ov.tags.is_some())
        ),
    );
    let family_rows = |family: Family, prefix: &str| -> String {
        let set = if family == Family::Tool { &ov.tools } else { &ov.settings };
        entries(family)
            .iter()
            .map(|e| {
                let role_a = family_rules(&role_only, family).access(&e.key);
                let eff = family_rules(&effective, family).access(&e.key);
                row(
                    &e.title,
                    "",
                    override_select(&format!("{prefix}:{}", e.key), set.get(&e.key).copied(), role_a),
                    access_chip_text(eff),
                    rules::source_of(&ov, prefix, &e.key),
                )
            })
            .collect()
    };
    let overrides_form = if is_owner {
        String::new()
    } else {
        format!(
            r#"<form method="post" action="/vuuut/permissions/users/{id}/" id="pm-overrides"><input type="hidden" name="action" value="overrides">
<div class="pm-savebar"><p class="muted pm-intro">Personal exceptions for <b>{name}</b> on top of their role. “As role” follows the role, including later changes to it.</p>
<span><button class="btn text" type="submit" name="clear" value="1" data-confirm="Clear {name}'s exceptions|They go back to exactly what their role allows.">{undo} Clear all</button><button class="btn" type="submit">{check} Save exceptions</button></span></div>
<div class="section">Content</div><div class="card rows">{content_rows}</div>
<div class="section">Tools</div><div class="card rows">{tools}</div>
<div class="section">Settings</div><div class="card rows">{settings}</div>
<label class="field" style="margin-top:16px"><input name="note" value="{note}" maxlength="500" placeholder=" "><span>Why — a note for whoever looks at this next</span></label>
</form>"#,
            id = esc(&m.id),
            name = esc(&name),
            undo = svg("history"),
            check = svg("check"),
            tools = family_rows(Family::Tool, "tools"),
            settings = family_rows(Family::Settings, "settings"),
            note = esc(&note),
        )
    };
    let body = format!(
        r#"{nav}{banner}
<div class="dr-split"><div class="card padded rise pm-person" style="--i:1"><span class="lm-avatar lm-avatar-lg">{initial}</span><div><h2>{name}</h2><p class="muted">{email}</p><p>{source_line}</p>{ovn}</div></div>{assign}</div>
{overrides_form}"#,
        nav = nav("users"),
        banner = flash_banner(&q),
        initial = esc(&name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default()),
        name = esc(&name),
        email = esc(m.email.as_deref().unwrap_or("")),
        source_line = esc(&source_line),
        ovn = if ov.is_empty() {
            String::new()
        } else {
            format!(
                r#"<p><span class="chip scheduled">{}</span></p>"#,
                esc(&countable(ov.count() as i64, "personal exception"))
            )
        },
    );
    page_for_role(actor.role, &name, "permissions", Some(&actor.user), &body, true).into_response()
}

fn access_chip_text(a: Access) -> &'static str {
    a.label()
}

pub(crate) async fn user_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, true).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let back = format!("/vuuut/permissions/users/{id}/");
    let staff = staff_repo::list_staff(&state.db).await.unwrap_or_default();
    let Some(m) = staff.iter().find(|s| s.id == id).cloned() else {
        return go("/vuuut/permissions/users/", "error", "That staff member could not be found.");
    };
    if m.role == "Owner" {
        return go(&back, "error", "The Owner's access cannot be changed.");
    }
    let name = m.name.clone().unwrap_or_default();
    match form.get("action").map(String::as_str) {
        Some("assign") => {
            let choice = form.get("role").map(String::as_str).unwrap_or("");
            let (builtin, slug, label) =
                if let Some(r) = choice.strip_prefix("builtin:").filter(|r| rules::EDITABLE_ROLES.contains(r)) {
                    (r.to_string(), None, r.to_string())
                } else if let Some(c) = match choice.strip_prefix("custom:") {
                    Some(s) => repo::role(&state.db, s).await,
                    None => None,
                } {
                    (c.base.clone(), Some(c.slug.clone()), c.name.clone())
                } else {
                    return go(&back, "error", "Choose a role.");
                };
            // The last Administrator other than the Owner may still be moved:
            // the Owner always remains.
            if staff_repo::set_role(&state.db, &m.id, &builtin).await.is_err()
                || repo::assign(&state.db, &m.id, slug.as_deref()).await.is_err()
            {
                return go(&back, "error", "That role could not be assigned.");
            }
            repo::log(
                &state.db,
                &actor.user.id,
                actor.user.name.as_deref().unwrap_or(""),
                "user.role",
                &name,
                &format!("{} → {label}", m.role),
            )
            .await;
            fire_site_changed(&state);
            go(&back, "ok", &format!("{name} is now {label}."))
        }
        Some("overrides") => {
            let o = if form.contains_key("clear") {
                rules::Overrides::default()
            } else {
                let mut o = rules::Overrides::default();
                for (family, prefix) in [(Family::Tool, "tools"), (Family::Settings, "settings")] {
                    for e in entries(family) {
                        if let Some(v @ ("none" | "view" | "edit")) =
                            form.get(&format!("{prefix}:{}", e.key)).map(String::as_str)
                        {
                            let set = if family == Family::Tool { &mut o.tools } else { &mut o.settings };
                            set.insert(e.key.clone(), Access::from_name(v));
                        }
                    }
                }
                let content = |k: &str| {
                    form.get(k)
                        .map(String::as_str)
                        .filter(|v| Content::LADDER.iter().any(|c| c.name() == *v))
                        .map(Content::from_name)
                };
                o.posts = content("posts");
                o.pages = content("pages");
                o.tags = form
                    .get("tags")
                    .map(String::as_str)
                    .filter(|v| matches!(*v, "none" | "view" | "manage"))
                    .map(Tags::from_name);
                o
            };
            let note = form
                .get("note")
                .map(|n| n.trim().chars().filter(|c| !c.is_control()).take(500).collect::<String>())
                .unwrap_or_default();
            if repo::set_overrides(&state.db, &m.id, &o, if form.contains_key("clear") { "" } else { &note })
                .await
                .is_err()
            {
                return go(&back, "error", "That could not be saved.");
            }
            repo::log(
                &state.db,
                &actor.user.id,
                actor.user.name.as_deref().unwrap_or(""),
                "user.overrides",
                &name,
                &if o.is_empty() { "Cleared".to_string() } else { format!("{} exceptions", o.count()) },
            )
            .await;
            fire_site_changed(&state);
            go(&back, "ok", if o.is_empty() { "Exceptions cleared." } else { "Exceptions saved." })
        }
        _ => go(&back, "error", "Unknown action."),
    }
}

// ---------------------------------------------------------------------------
// compare, activity, backup
// ---------------------------------------------------------------------------

pub(crate) async fn compare_page(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let actor = match guard(&state, &headers, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let builtin = all_grants(&state);
    let custom = repo::roles(&state.db).await;
    let mut cols: Vec<(String, Option<String>, Grants)> = vec![("Owner".into(), None, Grants::owner())];
    for r in rules::EDITABLE_ROLES {
        cols.push((r.to_string(), None, builtin.get(*r).cloned().unwrap_or_else(|| rules::defaults(r))));
    }
    for c in &custom {
        cols.push((c.name.clone(), Some(c.color.clone()), c.grants.clone()));
    }
    let head: String = cols
        .iter()
        .map(|(n, t, _)| {
            format!(
                r#"<th>{dot}{n}</th>"#,
                dot =
                    t.as_ref().map(|t| format!(r#"<span class="pm-dot tint-{}"></span>"#, esc(t))).unwrap_or_default(),
                n = esc(n)
            )
        })
        .collect();
    let content_row = |label: &str, f: &dyn Fn(&Grants) -> String| {
        format!(
            "<tr><th>{}</th>{}</tr>",
            esc(label),
            cols.iter()
                .map(|(_, _, g)| format!(r#"<td><span class="pm-cell pm-level">{}</span></td>"#, esc(&f(g))))
                .collect::<String>()
        )
    };
    let family_rows = |family: Family| -> String {
        entries(family)
            .iter()
            .map(|e| {
                let cells: Vec<Access> = cols.iter().map(|(_, _, g)| family_rules(g, family).access(&e.key)).collect();
                // Interesting rows: somebody below Administrator reaches it,
                // or Administrators have been held back from it.
                let differs = cells[1] != Access::Edit || cells.iter().skip(2).any(|a| *a != Access::None);
                format!(
                    r#"<tr class="{c}"><th>{t}</th>{cells}</tr>"#,
                    c = if differs { "pm-differs" } else { "" },
                    t = esc(&e.title),
                    cells = cells.iter().map(|a| format!("<td>{}</td>", access_chip(*a))).collect::<String>()
                )
            })
            .collect()
    };
    let body = format!(
        r#"{nav}<p class="muted dr-lead">Every role side by side. Rows where a role below Administrator has access — or Administrators do not — are highlighted. <label class="pm-only"><input type="checkbox" data-pm-only> Only show differences</label></p>
<div class="card padded pm-compare rise" style="--i:2"><table class="pm-table"><thead><tr><th></th>{head}</tr></thead><tbody>
<tr class="pm-group"><th colspan="{span}">Content</th></tr>{posts}{pages}{tags}
<tr class="pm-group"><th colspan="{span}">Tools</th></tr>{tools}
<tr class="pm-group"><th colspan="{span}">Settings</th></tr>{settings}
</tbody></table></div>
<script src="{ASSETS}/permissions-admin.js?v={hash}" defer></script>"#,
        nav = nav("compare"),
        span = cols.len() + 1,
        posts = content_row("Posts", &|g| g.posts.label().to_string()),
        pages = content_row("Pages", &|g| g.pages.label().to_string()),
        tags = content_row("Tags", &|g| g.tags.label().to_string()),
        tools = family_rows(Family::Tool),
        settings = family_rows(Family::Settings),
        hash = script_hash(),
    );
    page_for_role(actor.role, "Compare roles", "permissions", Some(&actor.user), &body, true).into_response()
}

pub(crate) fn script_hash() -> &'static str {
    static HASH: std::sync::LazyLock<String> =
        std::sync::LazyLock::new(|| crate::asset_hash(include_str!("../../assets/permissions-admin.js")));
    &HASH
}

pub(crate) async fn activity_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let page: i64 = q.get("page").and_then(|p| p.parse().ok()).unwrap_or(1).clamp(1, 10_000);
    let per = 50;
    let (rows, total) = repo::events(&state.db, per, (page - 1) * per).await;
    let label = |a: &str| match a {
        "role.create" => "Created a role",
        "role.grants" => "Changed a role's access",
        "role.reset" => "Reset a role",
        "role.details" => "Edited a role",
        "role.delete" => "Deleted a role",
        "user.role" => "Changed someone's role",
        "user.overrides" => "Changed someone's exceptions",
        "backup.import" => "Restored a backup",
        _ => "Changed permissions",
    };
    let list: String = rows
        .iter()
        .map(|e| format!(r#"<div class="row dr-listing"><span class="ic tint-slate">{ic}</span><div class="body"><span class="title">{what}: <b>{subject}</b></span><span class="detail">{who} · {when}{detail}</span></div></div>"#,
            ic = svg("history"),
            what = esc(label(&e.action)),
            subject = esc(&e.subject),
            who = esc(&e.actor_name),
            when = esc(e.created_at.get(..16).unwrap_or("")),
            detail = if e.detail.is_empty() { String::new() } else { format!(" · {}", esc(&e.detail)) },
        ))
        .collect();
    let pages = (total + per - 1) / per;
    let pager = if pages > 1 {
        format!(
            r#"<nav class="pr-pager">{}<span class="muted">Page {page} of {pages}</span>{}</nav>"#,
            if page > 1 {
                format!(r#"<a class="btn text small" href="?page={}">← Newer</a>"#, page - 1)
            } else {
                String::new()
            },
            if page < pages {
                format!(r#"<a class="btn text small" href="?page={}">Older →</a>"#, page + 1)
            } else {
                String::new()
            },
        )
    } else {
        String::new()
    };
    let body = format!(
        r#"{nav}<p class="muted dr-lead">{count}</p><div class="rise" style="--i:2">{list}</div>{pager}"#,
        nav = nav("activity"),
        count = esc(&countable(total, "change")),
        list = if rows.is_empty() {
            r#"<div class="card padded"><p class="muted" style="margin:0">No changes yet. Every change to a role, someone's role or their exceptions is recorded here.</p></div>"#.to_string()
        } else {
            format!(r#"<div class="card rows">{list}</div>"#)
        },
    );
    page_for_role(actor.role, "Permission activity", "permissions", Some(&actor.user), &body, true).into_response()
}

async fn backup_doc(state: &AppState) -> serde_json::Value {
    let staff = staff_repo::list_staff(&state.db).await.unwrap_or_default();
    let email_of = |id: &str| staff.iter().find(|s| s.id == id).and_then(|s| s.email.clone());
    let assignments: Vec<(String, String)> =
        repo::assignments(&state.db).await.into_iter().filter_map(|(u, r)| email_of(&u).map(|e| (e, r))).collect();
    let overrides: Vec<(String, rules::Overrides)> =
        repo::all_overrides(&state.db).await.into_iter().filter_map(|(u, o)| email_of(&u).map(|e| (e, o))).collect();
    rules::export(&all_grants(state), &repo::roles(&state.db).await, &assignments, &overrides)
}

pub(crate) async fn backup_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let body = format!(
        r#"{nav}{banner}
<div class="dr-split"><div class="card padded rise" style="--i:2"><div class="section" style="margin-top:0">Back up</div>
<p class="muted">Every role's access, your custom roles, who holds them and everyone's exceptions, as one JSON file. People are named by email, so it restores onto another site too.</p>
<a class="btn" href="/vuuut/permissions/export.json">{dl} Download backup</a></div>
<form class="card padded rise" style="--i:3" method="post" action="/vuuut/permissions/import/"><div class="section" style="margin-top:0">Restore</div>
<label class="field"><textarea name="backup" rows="8" required placeholder=" " spellcheck="false"></textarea><span>Paste a backup file's contents</span></label>
<label class="ec-check"><input type="checkbox" name="confirm" value="1" required> Replace the built-in roles' access and update custom roles with the backup's</label>
<p class="muted ec-hint">Custom roles not in the backup are kept. Assignments and exceptions are applied to staff whose email matches; the Owner is never changed.</p>
<button class="btn tonal" type="submit">{up} Restore</button></form></div>"#,
        nav = nav("backup"),
        banner = flash_banner(&q),
        dl = svg("import"),
        up = svg("upload"),
    );
    page_for_role(actor.role, "Roles backup", "permissions", Some(&actor.user), &body, true).into_response()
}

pub(crate) async fn export_json(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = guard(&state, &headers, false).await {
        return r;
    }
    let doc = backup_doc(&state).await;
    (
        [
            (header::CONTENT_TYPE, "application/json; charset=utf-8".to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"roles-{}.json\"", crate::export_date_stamp()),
            ),
        ],
        serde_json::to_string_pretty(&doc).unwrap_or_default(),
    )
        .into_response()
}

pub(crate) async fn import_json(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, true).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let back = "/vuuut/permissions/backup/";
    if form.get("confirm").map(String::as_str) != Some("1") {
        return go(back, "error", "Tick the box to confirm the restore.");
    }
    let raw = form.get("backup").map(String::as_str).unwrap_or("");
    if raw.len() > 2_000_000 {
        return go(back, "error", "That file is too large to be a roles backup.");
    }
    let Ok(doc) = serde_json::from_str::<serde_json::Value>(raw) else {
        return go(back, "error", "That is not valid JSON.");
    };
    let imp = match rules::import(&doc) {
        Ok(i) => i,
        Err(m) => return go(back, "error", &m),
    };
    if state.settings.set(&state.db, rules::SETTING_KEY, &rules::write(&imp.builtin)).await.is_err() {
        return go(back, "error", "The backup could not be restored.");
    }
    for c in &imp.custom {
        let _ = repo::upsert(&state.db, c).await;
    }
    let staff = staff_repo::list_staff(&state.db).await.unwrap_or_default();
    let by_email = |e: &str| {
        staff.iter().find(|s| s.email.as_deref().map(str::to_lowercase).as_deref() == Some(e) && s.role != "Owner")
    };
    let mut applied = 0;
    for (email, slug) in &imp.assignments {
        if let (Some(m), Some(c)) = (by_email(email), imp.custom.iter().find(|c| &c.slug == slug)) {
            if staff_repo::set_role(&state.db, &m.id, &c.base).await.is_ok()
                && repo::assign(&state.db, &m.id, Some(slug)).await.is_ok()
            {
                applied += 1;
            }
        }
    }
    for (email, o) in &imp.overrides {
        if let Some(m) = by_email(email) {
            if repo::set_overrides(&state.db, &m.id, o, "Restored from a backup").await.is_ok() {
                applied += 1;
            }
        }
    }
    repo::log(
        &state.db,
        &actor.user.id,
        actor.user.name.as_deref().unwrap_or(""),
        "backup.import",
        "Backup",
        &format!("{} custom roles, {applied} people", imp.custom.len()),
    )
    .await;
    fire_site_changed(&state);
    go(
        back,
        "ok",
        &format!(
            "Restored: the built-in roles, {}, and changes for {}.",
            countable(imp.custom.len() as i64, "custom role"),
            countable(applied as i64, "person")
        ),
    )
}
