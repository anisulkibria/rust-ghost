//! The tags list and the tag editor.

use super::*;

// ---------------------------------------------------------------------------
// tags
// ---------------------------------------------------------------------------

/// The visibility filters along the top. `None` is "everything"; internal
/// tags are the `#`-prefixed ones Ghost keeps out of the site's tag lists.
pub(crate) const TAG_FILTERS: &[(&str, &str, Option<&str>)] =
    &[("all", "All", None), ("public", "Public", Some("public")), ("internal", "Internal", Some("internal"))];

pub(crate) async fn tags_list(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    // Tags are the Permissions matrix's call now, not a fixed role: "view
    // only" opens this screen read-only, and "no access" is refused.
    let actor = match require_actor(&state, &headers).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let tag_access = crate::permissions::tags_for(&state, actor.role);
    if !tag_access.may_read() {
        return crate::permissions::content_refused(&actor, &headers, "Tags");
    }
    let (user, actor_role) = (actor.user, actor.role);
    let writable = tag_access.may_write();
    let mut tags = repos::tags::all(&state.db).await.unwrap_or_default();
    let used = tag_post_counts(&state).await;
    // The tabs count the whole list, then the selected one narrows it, so a
    // tab's number does not change when you click a different tab.
    let mut counts: HashMap<String, i64> = HashMap::new();
    for t in &tags {
        *counts.entry(t.visibility.clone()).or_insert(0) += 1;
    }
    let total = tags.len();
    let selected = q.get("filter").map(String::as_str).unwrap_or("all");
    let selected = TAG_FILTERS.iter().find(|(key, _, _)| *key == selected).unwrap_or(&TAG_FILTERS[0]);
    if let Some(visibility) = selected.2 {
        tags.retain(|t| t.visibility == visibility);
    }
    let sort = q.get("sort").and_then(|s| TAG_SORTS.iter().find(|(key, _)| key == s)).unwrap_or(&TAG_SORTS[0]).0;
    // `all` comes back in name order, and these sorts are stable, so equals
    // stay alphabetical.
    match sort {
        "posts" => tags.sort_by_key(|t| std::cmp::Reverse(used.get(&t.id).copied().unwrap_or(0))),
        "newest" => tags.sort_by(|a, b| b.created_at.cmp(&a.created_at)),
        _ => {}
    }
    let sees_posts = crate::permissions::content_for(&state, actor_role, "post").may_read();
    let mut rows = String::new();
    for (i, tag) in tags.iter().enumerate() {
        let path = if tag.visibility == "public" { tag_archive_url(&state, tag).await } else { None };
        rows.push_str(&tag_row(
            tag,
            i,
            used.get(&tag.id).copied().unwrap_or(0),
            path.map(|path| public_address(&state, tag, &path)).as_deref(),
            sees_posts,
            writable,
        ));
    }
    let list = if total == 0 {
        format!(
            r#"<div class="card padded post-empty rise" style="--i:1">{art}<h2>Your first tag goes here</h2><p>Tags group posts together, and each one gets a page of its own on the site.</p>{action}</div>"#,
            art = crate::posts::empty_art(true),
            action = if writable {
                format!(r#"<a class="btn" href="/vuuut/tags/new/">{} New tag</a>"#, svg("add"))
            } else {
                String::new()
            },
        )
    } else {
        format!(
            r#"<div class="post-list tags{readonly}">
<div class="list-head">{select_all}<span class="lh-spacer" aria-hidden="true"></span>
<div class="lh-main"><span class="lh-label">Tag</span></div>
<div class="lh-side"><span class="lh-label">Slug</span></div>
<div class="lh-stats"><div class="lh-stat"><span class="lh-label">Posts</span></div></div></div>
{rows}
<div class="filter-empty" data-filter-empty><p>No tags match &#8220;<b data-query></b>&#8221;.</p>
<button class="btn tonal small" type="button" data-filter-clear>Clear search</button></div>
</div>
{bar}"#,
            readonly = if writable { "" } else { " readonly" },
            select_all = if writable {
                format!(
                    r#"<label class="row-check" title="Select all tags"><input type="checkbox" data-select-all form="batch-list" aria-label="Select all tags"><span class="box">{}</span></label>"#,
                    svg("check")
                )
            } else {
                String::new()
            },
            bar = if writable {
                crate::posts::batch_bar("/vuuut/tags/", "tag", "tags", "", Some(TAG_FATE))
            } else {
                String::new()
            },
        )
    };
    let tools = if total == 0 {
        String::new()
    } else {
        format!(
            r#"<div class="list-bar rise" style="--i:0">
{filters}
<div class="list-tools"><div class="search">{icon}<input data-filter type="search" placeholder="Search tags" aria-label="Search tags"></div>
{sorter}{quick}</div>
</div>"#,
            filters = seg_filter_bar(TAG_FILTERS, "/vuuut/tags/", selected.0, &format!("&amp;sort={sort}"), &counts),
            icon = svg("search"),
            sorter =
                crate::posts::sort_menu("tags", TAG_SORTS, sort, &format!("/vuuut/tags/?filter={}", selected.0), ""),
            // Making a tag by name alone. The button above is for one with
            // everything filled in.
            quick = if writable {
                r#"<form method="post" action="/vuuut/tags/" class="tag-quick" title="Start with # for an internal tag"><input name="name" placeholder="Quick add a tag" aria-label="Name of a new tag" maxlength="191" autocomplete="off" required><button class="btn tonal small" type="submit">Add</button></form>"#
            } else {
                ""
            },
        )
    };
    page_for_role(
        actor_role,
        "Tags",
        "tags",
        Some(&user),
        &format!(
            r#"<header class="page-head rise"><div><h1>Tags</h1><p class="sub">{total} {tag_word}</p></div>{new}</header>
{banner}
<div data-batch>
{tools}
{list}</div>"#,
            tag_word = if total == 1 { "tag" } else { "tags" },
            new = if writable {
                format!(
                    r#"<div class="actions"><a class="btn" href="/vuuut/tags/new/">{} New tag</a></div>"#,
                    svg("add")
                )
            } else {
                String::new()
            },
            banner = flash_banner(&q),
        ),
        true,
    )
    .into_response()
}

/// How the list can be ordered.
const TAG_SORTS: &[(&str, &str)] = &[("name", "Name A–Z"), ("posts", "Most posts"), ("newest", "Newest first")];

/// What a delete does, as the end of "This tag will be …".
const TAG_FATE: &str = "deleted and taken off every post. The posts stay";

/// One tag, in the posts list's own row: its picture, its name and what it is
/// for, its slug, and how many posts carry it.
fn tag_row(
    t: &vuuut_core::models::Tag,
    index: usize,
    count: i64,
    url: Option<&str>,
    sees_posts: bool,
    writable: bool,
) -> String {
    let id = esc(&t.id);
    let name = esc(t.name.as_deref().unwrap_or(""));
    let slug = t.slug.as_deref().unwrap_or("");
    let noun = if count == 1 { "post" } else { "posts" };
    let check = if writable {
        format!(
            r#"<label class="row-check"><input type="checkbox" form="batch-list" name="ids" value="{id}" aria-label="Select {name}"><span class="box">{}</span></label>"#,
            svg("check")
        )
    } else {
        String::new()
    };
    let internal = if t.visibility == "internal" {
        r#"<span class="post-row-access" title="Never shown on the site">Internal</span>"#
    } else {
        ""
    };
    let meta = match t.description.as_deref().map(str::trim).filter(|d| !d.is_empty()) {
        Some(d) => format!(r#"<p class="post-row-meta">{}</p>"#, esc(d)),
        None => String::new(),
    };
    // Straight to those posts, where that is somewhere this person may go and
    // there is something to see.
    let posts = if count > 0 && sees_posts {
        format!(
            r#"<a class="post-stat" href="{}" title="Show these posts" aria-label="Show {count} {noun} tagged {name}"><b>{count}</b><span>{noun}</span></a>"#,
            tag_posts_url(slug)
        )
    } else {
        let none = if count == 0 { " none" } else { "" };
        format!(r#"<span class="post-stat{none}"><b>{count}</b><span>{noun}</span></span>"#)
    };
    let view = match url {
        Some(url) => format!(
            r#"<a class="post-row-action icon-btn" href="{}" target="_blank" rel="noopener" title="View on the site" aria-label="View {name} on the site">{}</a>"#,
            esc(url),
            svg("open")
        ),
        None => String::new(),
    };
    let delete = if writable {
        format!(
            r#"<form class="post-row-action" method="post" action="/vuuut/tags/{id}/delete/" data-confirm="Delete tag|&#8220;{name}&#8221; will be {TAG_FATE}."><button class="icon-btn danger" title="Delete" aria-label="Delete {name}">{}</button></form>"#,
            svg("delete")
        )
    } else {
        String::new()
    };
    format!(
        r#"<article class="post-row rise" style="--i:{delay}" data-filterable>
{check}
<a class="post-row-link" href="/vuuut/tags/{id}/">
{face}
<div class="post-row-main">
<h2 class="post-row-title"><span>{name}</span>{internal}</h2>
{meta}
</div>
<div class="post-row-side"><code title="{slug}">{slug}</code></div>
</a>
<div class="post-row-stats">{posts}</div>
<div class="row-end">{view}{delete}</div>
</article>"#,
        delay = index.min(14),
        face = tag_face(t),
        slug = esc(slug),
    )
}

/// A tag's page on the site. One that belongs to a language is under that
/// language's prefix.
fn public_address(state: &AppState, tag: &vuuut_core::models::Tag, path: &str) -> String {
    let locales = crate::settings::site_locales(state);
    let site = state.site_url();
    let site = site.trim_end_matches('/');
    match tag.locale.as_deref().filter(|c| !c.is_empty()) {
        Some(own) if locales.multilingual() => format!("{site}{}", locales.localise(path, &locales.resolve(Some(own)))),
        _ => format!("{site}{path}"),
    }
}

/// How many posts carry each tag, drafts included — the same posts the count
/// links to.
async fn tag_post_counts(state: &AppState) -> HashMap<String, i64> {
    sqlx::query_as::<_, (String, i64)>(
        "SELECT pt.tag_id, COUNT(*) FROM posts_tags pt JOIN posts p ON p.id = pt.post_id WHERE p.type = 'post' GROUP BY pt.tag_id",
    )
    .fetch_all(&state.db)
    .await
    .unwrap_or_default()
    .into_iter()
    .collect()
}

/// The posts list, filtered to one tag.
fn tag_posts_url(slug: &str) -> String {
    let filters = crate::posts::PostFilters { tag: Some(slug.into()), ..Default::default() };
    format!("/vuuut/posts/?nql={}", url_value(&filters.to_nql()))
}

/// A tag's picture, or its initial: on its own colour when it has one, and on
/// a tint of its own when it does not, as a post without an image gets.
fn tag_face(t: &vuuut_core::models::Tag) -> String {
    let inner = match t.feature_image.as_deref().filter(|i| !i.trim().is_empty()) {
        Some(image) => format!(
            r#"<img class="post-row-img" src="{}" alt="" loading="lazy" decoding="async">"#,
            esc(&vuuut_core::url::base_asset(image))
        ),
        None => {
            let name = t.name.as_deref().unwrap_or("").trim();
            let initial = name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
            let (own, style) = match t.accent_color.as_deref().and_then(hex_colour) {
                Some(c) => (" own", format!("--tag:{c}")),
                None => ("", format!("--h:{}", crate::posts::hue_for(&t.id))),
            };
            format!(
                r#"<span class="post-row-blank{own}" style="{style}" aria-hidden="true"><span>{}</span></span>"#,
                esc(&initial)
            )
        }
    };
    format!(r#"<span class="post-row-thumb">{inner}</span>"#)
}

/// `#rrggbb` out of a colour typed with or without its hash, in three digits
/// or six. `None` for anything else.
fn hex_colour(raw: &str) -> Option<String> {
    let hex = raw.trim().trim_start_matches('#');
    if !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    match hex.len() {
        3 => Some(format!("#{}", hex.chars().flat_map(|c| [c, c]).collect::<String>().to_lowercase())),
        6 => Some(format!("#{}", hex.to_lowercase())),
        _ => None,
    }
}

/// Ghost's tag editor, field for field: the basics, then the metadata and
/// social cards that `ghost_head` emits on the tag's archive page, then code
/// injection.
#[derive(Debug, Deserialize, Default)]
#[serde(default)]
pub(crate) struct TagEditForm {
    name: String,
    slug: String,
    description: String,
    accent_color: String,
    feature_image: String,
    meta_title: String,
    meta_description: String,
    canonical_url: String,
    og_title: String,
    og_description: String,
    og_image: String,
    twitter_title: String,
    twitter_description: String,
    twitter_image: String,
    codeinjection_head: String,
    codeinjection_foot: String,
    /// Empty means "every language", which is what every tag on a site that
    /// has not enabled a second language is.
    #[serde(default)]
    locale: String,
}

/// An author's public archive URL, resolved through the router so it follows
/// routes.yaml (`/author/{slug}/` by default) instead of assuming a path.
pub(crate) async fn author_archive_url(state: &AppState, user: &vuuut_core::models::User) -> String {
    let router = state.router.read().await.clone();
    let j = vuuut_core::models::user_public_json(user, None);
    match router.permalink_for(&j) {
        Some((_, permalink)) => vuuut_routing::tree::build_permalink(&permalink, &j),
        None => vuuut_core::url::encode_path(&format!("/author/{}/", user.slug.as_deref().unwrap_or_default())),
    }
}

/// The tag's public archive URL, resolved through the same router the
/// frontend uses so it always matches routes.yaml.
/// The tag's public archive in every language that uses it.
///
/// A tag with no language of its own belongs to every language, and each
/// language has its own archive of it — `/tag/news/`, `/bn/tag/news/` —
/// listing that language's posts. So the tag screen links each language
/// that has published posts with the tag, with how many. A tag that
/// belongs to one language links that language's archive only; a
/// single-language site gets the one link it always had.
async fn tag_archive_links(state: &AppState, tag: &vuuut_core::models::Tag, path: &str) -> String {
    let locales = crate::settings::site_locales(state);
    let link = |url: &str| format!(r#"<a href="{u}" target="_blank" rel="noopener">{u}</a>"#, u = esc(url));
    if !locales.multilingual() {
        return format!("Public archive: {}", link(path));
    }
    if let Some(own) = tag.locale.as_deref().filter(|c| !c.is_empty()) {
        let code = locales.resolve(Some(own));
        return format!(
            r#"Public archive, in {}: {}"#,
            esc(&crate::settings::locale_label(&code)),
            link(&locales.localise(path, &code))
        );
    }
    let usage = repos::locales::tag_usage(&state.db, &tag.id, locales.default_locale()).await.unwrap_or_default();
    let rows: String = locales
        .enabled()
        .iter()
        .filter_map(|code| {
            let count = usage.iter().find(|(c, _)| c.eq_ignore_ascii_case(code)).map(|(_, n)| *n)?;
            Some(format!(
                r#"<span class="tag-archive"><span class="chip tonal">{code}</span> {link} <span class="muted">{count} post{s}</span></span>"#,
                code = esc(code),
                link = link(&locales.localise(path, code)),
                count = count,
                s = if count == 1 { "" } else { "s" },
            ))
        })
        .collect();
    if rows.is_empty() {
        return format!(
            "Public archive: {} — no published posts carry this tag yet. Every language gets its own archive of it once one does.",
            link(path)
        );
    }
    format!(r#"Public archives, in each language that uses this tag:<span class="tag-archives">{rows}</span>"#)
}

pub(crate) async fn tag_archive_url(state: &AppState, tag: &vuuut_core::models::Tag) -> Option<String> {
    let router = state.router.read().await.clone();
    let j = vuuut_core::models::tag_to_json(tag, None);
    let (_, permalink) = router.permalink_for(&j)?;
    Some(vuuut_routing::tree::build_permalink(&permalink, &j))
}

pub(crate) fn tag_flash(id: &str, kind: &str, message: &str) -> Response {
    let encoded: String = form_urlencoded::Serializer::new(String::new()).append_pair(kind, message).finish();
    Redirect::to(&format!("/vuuut/tags/{id}/?{encoded}")).into_response()
}

pub(crate) async fn tag_new_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match require_actor(&state, &headers).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    if !crate::permissions::tags_for(&state, actor.role).may_write() {
        return crate::permissions::content_refused(&actor, &headers, "Tags");
    }
    tag_editor(&state, &actor, None, true, &q).await
}

pub(crate) async fn tag_edit_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    // Tags are the Permissions matrix's call now, not a fixed role: "view
    // only" opens this screen read-only, and "no access" is refused.
    let actor = match require_actor(&state, &headers).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let tag_access = crate::permissions::tags_for(&state, actor.role);
    if !tag_access.may_read() {
        return crate::permissions::content_refused(&actor, &headers, "Tags");
    }
    let Ok(Some(tag)) = repos::tags::find_by_id(&state.db, &id).await else {
        return not_found_page(&actor.user, "That tag could not be found.");
    };
    tag_editor(&state, &actor, Some(tag), tag_access.may_write(), &q).await
}

/// A picture: upload it, pick it from Unsplash or the library, or paste a
/// link. The link field is what is posted, so it all works from that alone;
/// `tag-editor.js` fills it in from the other three.
fn image_box(name: &str, label: &str, value: &str) -> String {
    format!(
        r#"<div class="tag-image" data-image-box>
<input type="file" accept="image/gif,image/jpeg,image/png,image/svg+xml,image/webp" hidden data-image-file>
<div class="fimg-drop{set}" data-image-drop>
<div class="fimg-empty"><div class="fimg-btns">
<button type="button" class="btn tonal small" data-image-upload>{upload} Upload</button>
<button type="button" class="btn small ghosted" data-image-unsplash>{search} Unsplash</button>
<button type="button" class="btn small ghosted" data-image-library>{library} Library</button>
</div></div>
<img src="{src}" alt="" data-image-preview>
<div class="fimg-acts">
<button type="button" class="btn small ghosted" data-image-upload>Replace</button>
<button type="button" class="btn small ghosted" data-image-unsplash>Unsplash</button>
<button type="button" class="btn small ghosted danger" data-image-remove>Remove</button>
</div>
</div>
<p class="hint tag-image-msg" role="status" hidden data-image-message></p>
<label class="field"><input name="{name}" value="{value}" placeholder=" " autocomplete="off" data-image-link><span>{label}</span></label>
</div>"#,
        set = if value.trim().is_empty() { "" } else { " is-set" },
        src = esc(&vuuut_core::url::base_asset(value)),
        value = esc(value),
        upload = svg("upload"),
        search = svg("search"),
        library = svg("library"),
    )
}

/// The tag screen, laid out like the post editor: what the tag is on the
/// left, with how it looks elsewhere under it, and its settings on the right.
/// `None` is a tag that does not exist yet.
async fn tag_editor(
    state: &AppState,
    actor: &Actor,
    tag: Option<vuuut_core::models::Tag>,
    writable: bool,
    flash: &HashMap<String, String>,
) -> Response {
    let is_new = tag.is_none();
    let tag = tag.unwrap_or_default();
    let locales = crate::settings::site_locales(state);
    fn v(s: &Option<String>) -> &str {
        s.as_deref().unwrap_or("")
    }
    let (name, slug) = (v(&tag.name), v(&tag.slug));
    let internal = tag.visibility == "internal";
    let first = |options: &[&str]| options.iter().find(|s| !s.trim().is_empty()).copied().unwrap_or("").to_string();

    // Where the tag will live, with `{slug}` standing in for the slug, asked
    // of the router because routes.yaml decides it.
    let site = state.site_url();
    let site = site.trim_end_matches('/');
    const STAND_IN: &str = "vuuut-slug-goes-here";
    let probe = vuuut_core::models::Tag {
        name: Some("x".into()),
        slug: Some(STAND_IN.into()),
        visibility: "public".into(),
        ..Default::default()
    };
    let pattern = tag_archive_url(state, &probe)
        .await
        .map(|u| format!("{site}{}", u.replace(STAND_IN, "{slug}")))
        .unwrap_or_default();

    let site_title = state.settings.get_str("title").unwrap_or_default();
    let icon = state.settings.get_str("icon").unwrap_or_default();
    let icon = vuuut_core::url::base_asset(&icon);
    let search_title = first(&[
        v(&tag.meta_title),
        &if name.is_empty() { String::new() } else { format!("{name} - {site_title}") },
        "Tag name",
    ]);
    let search_text = first(&[v(&tag.meta_description), v(&tag.description)]);
    let card = |network: &str, title: &str, text: &str, image: &str| {
        crate::settings::social_card_preview(
            network,
            site,
            &site_title,
            &icon,
            &vuuut_core::url::base_asset(&first(&[image, v(&tag.feature_image)])),
            &first(&[title, v(&tag.meta_title), name, "Tag name"]),
            &first(&[text, v(&tag.meta_description), v(&tag.description)]),
        )
    };
    let limited = |field: &str, label: &str, value: &str, rows: u32, max: u32| {
        format!(
            r#"<label class="field"><textarea name="{field}" rows="{rows}" maxlength="{max}" placeholder=" " data-count>{value}</textarea><span>{label}</span></label>"#,
            value = esc(value),
        )
    };

    // --- the main column ----------------------------------------------------
    let main = format!(
        r#"<div class="tag-main">
<section class="editor-main tag-sheet">
<input class="editor-title" name="name" value="{name}" placeholder="Tag name" aria-label="Tag name" maxlength="191" required autocomplete="off"{focus}>
<textarea class="tag-about" name="description" rows="3" maxlength="500" placeholder="Describe what this tag is about. Themes show it at the top of the tag's page." aria-label="Description" data-count>{description}</textarea>
<p class="tag-note">Start the name with <code>#</code> for an internal tag: it groups posts for you and stays off the site.</p>
</section>
{meta}{x}{facebook}{code}
</div>"#,
        name = esc(name),
        focus = if is_new { " autofocus" } else { "" },
        description = esc(v(&tag.description)),
        meta = panel(
            "search",
            "blue",
            "Search engines",
            &format!(
                r#"{preview}<div class="tag-fields"><label class="field"><input name="meta_title" value="{title}" placeholder=" " maxlength="300" data-count data-best="70"><span>Meta title</span></label>
{text}{canonical}</div>"#,
                preview = crate::settings::search_preview(site, &icon, &search_title, &search_text),
                title = esc(v(&tag.meta_title)),
                text = limited("meta_description", "Meta description", v(&tag.meta_description), 3, 500)
                    .replace(" data-count>", r#" data-count data-best="156">"#),
                canonical = text_field("canonical_url", "Canonical URL", v(&tag.canonical_url)),
            ),
            true,
        ),
        x = panel(
            "share",
            "slate",
            "X card",
            &format!(
                r#"{preview}<div class="tag-fields">{image}{title}{text}</div>"#,
                preview = card("twitter", v(&tag.twitter_title), v(&tag.twitter_description), v(&tag.twitter_image)),
                image = image_box("twitter_image", "X image link", v(&tag.twitter_image)),
                title = text_field("twitter_title", "X title", v(&tag.twitter_title)),
                text = limited("twitter_description", "X description", v(&tag.twitter_description), 2, 500),
            ),
            false,
        ),
        facebook = panel(
            "share",
            "blue",
            "Facebook card",
            &format!(
                r#"{preview}<div class="tag-fields">{image}{title}{text}</div>"#,
                preview = card("og", v(&tag.og_title), v(&tag.og_description), v(&tag.og_image)),
                image = image_box("og_image", "Facebook image link", v(&tag.og_image)),
                title = text_field("og_title", "Facebook title", v(&tag.og_title)),
                text = limited("og_description", "Facebook description", v(&tag.og_description), 2, 500),
            ),
            false,
        ),
        code = panel(
            "code",
            "red",
            "Code injection",
            &format!(
                r#"<p class="hint">Styles and scripts for this tag's page only.</p>{head}{foot}"#,
                head = textarea_field("codeinjection_head", "Tag header", v(&tag.codeinjection_head), 5, true),
                foot = textarea_field("codeinjection_foot", "Tag footer", v(&tag.codeinjection_foot), 5, true),
            ),
            false,
        ),
    );

    // --- the settings column ------------------------------------------------
    let mut side =
        panel("image", "green", "Tag image", &image_box("feature_image", "Image link", v(&tag.feature_image)), true);
    let accent = v(&tag.accent_color);
    side.push_str(&panel(
        "tune",
        "blue",
        "Tag settings",
        &format!(
            r#"<label class="field"><input name="slug" value="{slug}" placeholder=" " maxlength="191" autocomplete="off" spellcheck="false" data-slug><span>Slug</span></label>
<p class="hint" data-slug-preview data-pattern="{pattern}">{address}</p>
<div class="tag-colour"><input type="color" value="{swatch}" aria-label="Pick a colour" data-colour-pick><label class="field"><input name="accent_color" value="{accent}" placeholder=" " maxlength="7" pattern="[#]?([0-9A-Fa-f]{{3}}|[0-9A-Fa-f]{{6}})" title="A hex colour, such as #1f4e79" autocomplete="off" spellcheck="false" data-colour><span>Colour</span></label></div>
{language}"#,
            slug = esc(slug),
            pattern = esc(&pattern),
            address = if slug.is_empty() || internal { String::new() } else { esc(&pattern.replace("{slug}", slug)) },
            swatch = hex_colour(accent).unwrap_or_else(|| "#ff1a75".into()),
            accent = esc(accent),
            // Only on a site that publishes in more than one language —
            // otherwise it is a picker with one option, which reads as a
            // decision somebody has to make and is not one.
            language = if locales.multilingual() {
                format!(
                    r#"{}<p class="hint">A tag with a language appears only in that language's archives and tag pickers. Leave it on <b>Every language</b> for something like a brand name or an internal tag.</p>"#,
                    select_field(
                        "locale",
                        "Language",
                        &crate::settings::locale_options(&locales, v(&tag.locale), Some("Every language")),
                    ),
                )
            } else {
                String::new()
            },
        ),
        true,
    ));
    if !is_new {
        let links = if internal {
            "Internal tags have no public page.".to_string()
        } else {
            // Ask the router rather than assuming `/{slug}/`: the archive
            // path comes from routes.yaml, which defaults to /tag/{slug}/
            // and can be changed.
            match tag_archive_url(state, &tag).await {
                Some(u) => tag_archive_links(state, &tag, &u).await,
                None => "This tag has no public page.".to_string(),
            }
        };
        side.push_str(&panel("globe", "teal", "On the site", &format!(r#"<div class="hint">{links}</div>"#), true));
    }
    if !is_new && writable {
        side.push_str(&format!(
            r#"<div class="card panel"><div class="panel-body"><button class="btn text danger" type="submit" form="delete-form">{} Delete tag</button></div></div>"#,
            svg("delete")
        ));
    }

    // --- the head, and the page around both ---------------------------------
    let used = if is_new { 0 } else { tag_post_counts(state).await.get(&tag.id).copied().unwrap_or(0) };
    let sees_posts = crate::permissions::content_for(state, actor.role, "post").may_read();
    let chip = if is_new {
        r#"<span class="chip tonal">New</span>"#
    } else if internal {
        r#"<span class="chip draft">Internal</span>"#
    } else {
        r#"<span class="chip published">Public</span>"#
    };
    page_for_role(
        actor.role,
        if is_new { "New tag" } else { "Tag" },
        "tags",
        Some(&actor.user),
        &format!(
            r#"<header class="page-head ed-head"><a class="icon-btn" href="/vuuut/tags/" title="Back to tags">{back}</a>
<div class="ed-head-title"><h1>{heading}</h1>{chip}</div>
<div class="actions">{posts}{save}</div></header>
{banner}
{delete}
<form method="post" action="/vuuut/tags/{path}/" id="tag-form" class="editor-shell tag-shell" data-unsplash="{unsplash}" data-site-title="{site_title}">
{main}
<aside class="editor-side">{side}</aside>
</form>
<script src="{assets}/unsplash-picker.js" defer></script>
<script src="{assets}/media-picker.js?v={mp}" defer></script>
<script src="{assets}/tag-editor.js?v={te}" defer></script>"#,
            back = svg("chevron"),
            heading = if is_new { "New tag" } else { "Edit tag" },
            posts = if used > 0 && sees_posts {
                format!(
                    r#"<a class="btn text" href="{url}" title="Show the posts with this tag">{icon}<span class="lbl"> {used} {word}</span></a>"#,
                    url = tag_posts_url(slug),
                    icon = svg("posts"),
                    word = if used == 1 { "post" } else { "posts" },
                )
            } else {
                String::new()
            },
            save = if writable {
                format!(
                    r#"<button class="btn" type="submit" form="tag-form">{} {}</button>"#,
                    svg("check"),
                    if is_new { "Create tag" } else { "Save" }
                )
            } else {
                r#"<span class="chip tonal">View only</span>"#.to_string()
            },
            banner = flash_banner(flash),
            delete = if is_new || !writable {
                String::new()
            } else {
                format!(
                    r#"<form method="post" action="/vuuut/tags/{id}/delete/" id="delete-form" data-confirm="Delete tag|&#8220;{name}&#8221; will be removed from every post. The posts themselves are kept."></form>"#,
                    id = esc(&tag.id),
                    name = esc(name),
                )
            },
            path = if is_new { "new".to_string() } else { esc(&tag.id) },
            unsplash = esc(&unsplash_headers(state).to_string()),
            site_title = esc(&site_title),
            assets = ASSETS,
            mp = crate::asset_hash(include_str!("../assets/media-picker.js")),
            te = crate::asset_hash(include_str!("../assets/tag-editor.js")),
        ),
        true,
    )
    .into_response()
}

/// What a posted tag form asks for, or why it cannot be had.
fn tag_changes(state: &AppState, form: &TagEditForm) -> std::result::Result<repos::tags::TagChanges, &'static str> {
    let name = form.name.trim();
    if name.is_empty() {
        return Err("A tag needs a name.");
    }
    // Ghost's rule: a comma separates tags wherever they are typed.
    if name.starts_with(',') {
        return Err("Tag names can't start with commas.");
    }
    if name.chars().count() > 191 {
        return Err("Tag names cannot be longer than 191 characters.");
    }
    if form.description.trim().chars().count() > 500 {
        return Err("Description cannot be longer than 500 characters.");
    }
    // Ghost accepts a colour with or without the leading hash; store it the
    // way themes expect to read it.
    let accent = match form.accent_color.trim() {
        "" => String::new(),
        typed => hex_colour(typed).ok_or("The colour should be a hex colour, such as #1f4e79.")?,
    };
    let t = |s: &str| Some(s.trim().to_string());
    Ok(repos::tags::TagChanges {
        name: Some(name.to_string()),
        slug: t(&form.slug),
        description: t(&form.description),
        feature_image: t(&form.feature_image),
        accent_color: Some(accent),
        meta_title: t(&form.meta_title),
        meta_description: t(&form.meta_description),
        canonical_url: t(&form.canonical_url),
        og_title: t(&form.og_title),
        og_description: t(&form.og_description),
        og_image: t(&form.og_image),
        twitter_title: t(&form.twitter_title),
        twitter_description: t(&form.twitter_description),
        twitter_image: t(&form.twitter_image),
        // code injection is markup — keep it byte for byte
        codeinjection_head: Some(form.codeinjection_head.clone()),
        codeinjection_foot: Some(form.codeinjection_foot.clone()),
        visibility: None,
        // Reduced to a language this site actually publishes in: the value
        // comes off a form, and a tag locked to a language that does not
        // exist would vanish from every archive and every picker.
        locale: Some(match form.locale.trim() {
            "" => String::new(),
            raw => {
                if crate::settings::site_locales(state).is_enabled(raw) {
                    vuuut_core::locales::normalise(raw).unwrap_or_default()
                } else {
                    Default::default()
                }
            }
        }),
    })
}

/// Make a tag with everything on its form filled in at once.
pub(crate) async fn tag_new_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<TagEditForm>,
) -> Response {
    let actor = match require_actor(&state, &headers).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    if !crate::permissions::tags_for(&state, actor.role).may_write() {
        return crate::permissions::content_refused(&actor, &headers, "Tags");
    }
    let changes = match tag_changes(&state, &form) {
        Ok(changes) => changes,
        Err(why) => return tag_flash("new", "error", why),
    };
    let name = changes.name.clone().unwrap_or_default();
    // Made by name, then filled in the way an edit is, so there is one place
    // that knows how a slug is kept unique and what each field stores.
    let made = match repos::tags::insert(&state.db, &repos::tags::NewTag { name, ..Default::default() }).await {
        Ok(tag) => tag,
        Err(e) => return tag_flash("new", "error", &e.message()),
    };
    match repos::tags::update(&state.db, &made.id, &changes).await {
        Ok(tag) => {
            fire_tag_webhook(&state, "tag.added", &tag);
            tag_flash(&tag.id, "ok", "Tag created.")
        }
        Err(e) => {
            fire_tag_webhook(&state, "tag.added", &made);
            tag_flash(&made.id, "error", &format!("The tag was created, but not its details: {}", e.message()))
        }
    }
}

pub(crate) async fn tag_edit_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<TagEditForm>,
) -> Response {
    // Creating, editing and deleting a tag all need "create & edit"; a role
    // the Owner left on "view only" reaches the list and none of these.
    let actor = match require_actor(&state, &headers).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    if !crate::permissions::tags_for(&state, actor.role).may_write() {
        return crate::permissions::content_refused(&actor, &headers, "Tags");
    }
    let changes = match tag_changes(&state, &form) {
        Ok(changes) => changes,
        Err(why) => return tag_flash(&id, "error", why),
    };
    match repos::tags::update(&state.db, &id, &changes).await {
        Ok(tag) => {
            fire_tag_webhook(&state, "tag.edited", &tag);
            tag_flash(&id, "ok", "Tag saved.")
        }
        Err(e) => tag_flash(&id, "error", &e.message()),
    }
}

#[derive(Deserialize)]
pub(crate) struct TagForm {
    name: String,
}

pub(crate) async fn tag_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<TagForm>,
) -> Response {
    // Creating, editing and deleting a tag all need "create & edit"; a role
    // the Owner left on "view only" reaches the list and none of these.
    let actor = match require_actor(&state, &headers).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    if !crate::permissions::tags_for(&state, actor.role).may_write() {
        return crate::permissions::content_refused(&actor, &headers, "Tags");
    }
    let name = form.name.trim().to_string();
    if name.is_empty() {
        return Redirect::to(&with_flash("/vuuut/tags/", "error", "A tag needs a name.")).into_response();
    }
    match repos::tags::insert(&state.db, &repos::tags::NewTag { name, ..Default::default() }).await {
        Ok(tag) => {
            fire_tag_webhook(&state, "tag.added", &tag);
            Redirect::to(&with_flash("/vuuut/tags/", "ok", "Tag added.")).into_response()
        }
        Err(e) => Redirect::to(&with_flash("/vuuut/tags/", "error", &e.message())).into_response(),
    }
}

pub(crate) async fn tag_delete(State(state): State<AppState>, Path(id): Path<String>, headers: HeaderMap) -> Response {
    // Creating, editing and deleting a tag all need "create & edit"; a role
    // the Owner left on "view only" reaches the list and none of these.
    let actor = match require_actor(&state, &headers).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    if !crate::permissions::tags_for(&state, actor.role).may_write() {
        return crate::permissions::content_refused(&actor, &headers, "Tags");
    }
    let (kind, message) = match destroy_tag(&state, &id).await {
        true => ("ok", "Tag deleted."),
        false => ("error", "That tag could not be deleted."),
    };
    Redirect::to(&with_flash("/vuuut/tags/", kind, message)).into_response()
}

/// Delete one tag and tell the webhooks. The tag is read first: once the row
/// is gone there is nothing to describe, and a delete webhook that carries
/// only an id is close to useless.
async fn destroy_tag(state: &AppState, id: &str) -> bool {
    let Some(tag) = repos::tags::find_by_id(&state.db, id).await.ok().flatten() else { return false };
    let destroyed = repos::tags::destroy(&state.db, id).await.is_ok();
    if destroyed {
        fire_tag_webhook(state, "tag.deleted", &tag);
    }
    destroyed
}

/// The selection bar on the tags list. Deleting is the one thing it does.
pub(crate) async fn tags_bulk(State(state): State<AppState>, headers: HeaderMap, form: BulkPostsForm) -> Response {
    let actor = match require_actor(&state, &headers).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    if !crate::permissions::tags_for(&state, actor.role).may_write() {
        return crate::permissions::content_refused(&actor, &headers, "Tags");
    }
    let back = |kind: &str, message: &str| Redirect::to(&with_flash("/vuuut/tags/", kind, message)).into_response();
    if form.action != "delete" {
        return back("error", "Unknown batch action.");
    }
    if form.ids.is_empty() {
        return back("error", "Nothing was selected.");
    }
    let mut done = 0usize;
    for id in &form.ids {
        done += usize::from(destroy_tag(&state, id).await);
    }
    match (done, form.ids.len() - done) {
        (0, _) => back("error", "None of those tags could be deleted."),
        (1, 0) => back("ok", "Deleted 1 tag."),
        (n, 0) => back("ok", &format!("Deleted {n} tags.")),
        (n, left) => back("ok", &format!("Deleted {n} of {}. {left} could not be deleted.", n + left)),
    }
}
