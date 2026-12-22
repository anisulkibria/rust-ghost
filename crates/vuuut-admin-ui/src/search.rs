//! Admin-wide search: one box that finds anything in the admin.
//!
//! The trigger sits in the rail, under the brand and above the first nav item,
//! so it is in the same place on every screen. Clicking it (or pressing `/`,
//! `⌘K` or `Ctrl-K`) opens a modal whose results come from here.
//!
//! ## Why the server renders the rows
//!
//! The obvious shape is a JSON endpoint and a client-side template. This
//! returns an **HTML fragment** instead, for two reasons:
//!
//! - Every title on this screen is user content — a post title, a member's
//!   name, a tag. Rendering here means it passes through `esc` on the way out,
//!   next to every other piece of admin HTML, rather than relying on a
//!   hand-written JS template to escape correctly forever.
//! - The static half of the index (modules, tools, settings) is already Rust
//!   data. Shipping it to the browser would mean serialising ~250 rows into
//!   every admin page, or a second endpoint and a cache; matching it here
//!   costs a string compare per row on a list that is a few hundred long.
//!
//! ## How a row is found and placed
//!
//! Every word typed has to be found, in any order, accents and case aside: a
//! word matches the start of any word ("adv" finds Advertisement, and "ads"
//! does not find "downloads"), or the middle of one in a title. [`rank`] puts
//! what a thing is *called* above what is merely said about it, and the kinds
//! of result are listed by their best row, so typing a screen's name leads
//! with that screen and typing a headline leads with the post.
//!
//! ## Who sees what
//!
//! The handler is open to any signed-in role, and each *source* is gated by
//! the role its own page requires, so a result never leads to a refusal:
//!
//! | source | needs |
//! |---|---|
//! | modules, tools, settings | Administrator |
//! | members | Administrator |
//! | tags | Editor |
//! | posts, pages | any role, narrowed to the viewer's own below Editor |
//!
//! That narrowing is `Role::can_edit_any_post`, the same test the posts list
//! and the dashboard use.

use super::*;

/// How many of each kind of result to show. Small on purpose: this is a
/// jump-to box, not a report. Someone who wants the twelfth matching post
/// wants the posts list, and the footer row says so.
const PER_KIND: usize = 5;

/// A matched row, ready to render.
struct Hit {
    /// How well it answers, from [`rank`].
    rank: u32,
    url: String,
    title: String,
    detail: String,
    icon: &'static str,
    tint: &'static str,
}

/// Whether a list's own search box finds a row: every word typed is somewhere
/// in what the row says, in any order, accents and case aside. Nothing typed
/// finds everything.
pub(crate) fn finds(typed: &str, fields: &[&str]) -> bool {
    use vuuut_core::site_search::normalize;
    let typed = normalize(typed);
    let mut words = typed.split_whitespace().peekable();
    if words.peek().is_none() {
        return true;
    }
    let row = normalize(&fields.join("\n"));
    words.all(|w| row.contains(w))
}

/// "bookings" is also asking for Booking, and "theme" for Themes.
fn stem(word: &str) -> String {
    match word.strip_suffix('s') {
        Some(one) if one.chars().count() > 2 => one.to_string(),
        _ => word.to_string(),
    }
}

/// How well a row called `title` answers, or `None` if a word is missing from
/// it altogether. `about` is everything else it may be found by.
fn rank(words: &[String], title: &str, about: &[&str]) -> Option<u32> {
    use vuuut_core::site_search::normalize;
    let split = |s: &str| -> Vec<String> {
        normalize(s).split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_string).collect()
    };
    let named = split(title);
    let mut told: Option<Vec<String>> = None;
    let mut total = 0;
    for word in words {
        let stem = stem(word);
        total += if named.iter().any(|w| self::stem(w) == stem) {
            40
        } else if named.iter().any(|w| w.starts_with(&stem)) {
            30
        } else if stem.chars().count() > 3 && named.iter().any(|w| w.contains(&stem)) {
            14
        } else if told
            .get_or_insert_with(|| about.iter().flat_map(|a| split(a)).collect())
            .iter()
            .any(|w| w.starts_with(&stem))
        {
            8
        } else {
            return None;
        };
    }
    let average = total / words.len().max(1) as u32;
    let whole = match (named.join(" "), words.join(" ")) {
        (name, asked) if name == asked => 60,
        (name, asked) if name.starts_with(&asked) => 20,
        _ => 0,
    };
    Some(average + whole)
}

/// The best few, best first. Ties keep the order they were gathered in.
fn best(mut hits: Vec<Hit>, few: usize) -> Vec<Hit> {
    hits.sort_by_key(|h| std::cmp::Reverse(h.rank));
    hits.truncate(few);
    hits
}

fn row(h: &Hit, kind: &str) -> String {
    format!(
        r#"<a class="omni-hit" href="{url}" data-kind="{kind}">
<span class="ic tint-{tint}">{ic}</span>
<span class="omni-text"><span class="omni-title">{title}</span><span class="omni-detail">{detail}</span></span>
<span class="omni-go">{chev}</span></a>"#,
        url = esc(&h.url),
        kind = esc(kind),
        tint = h.tint,
        ic = svg(h.icon),
        title = esc(&h.title),
        detail = esc(&h.detail),
        chev = svg("chevron"),
    )
}

fn section(label: &str, hits: &[Hit], more: Option<(&str, &str)>) -> String {
    if hits.is_empty() {
        return String::new();
    }
    let rows: String = hits.iter().map(|h| row(h, label)).collect();
    // "See all 42 posts" — the way out of a deliberately short list.
    let tail = more
        .map(
            |(text, url)| format!(r#"<a class="omni-more" href="{url}">{text}</a>"#, url = esc(url), text = esc(text),),
        )
        .unwrap_or_default();
    format!(r#"<div class="omni-group"><p class="omni-label">{label}</p>{rows}{tail}</div>"#, label = esc(label),)
}

/// `GET /vuuut/omnisearch/?q=…` — the modal's result list, as HTML.
///
/// It was `/vuuut/search/` until 2026-11-21, when that address went to
/// Tools → Search and Filtering (the public site's search). The palette is
/// staff-only chrome, so it moved rather than the tool.
pub(crate) async fn search_results(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    // Any signed-in staff member may search; the sources are gated below,
    // each by the role its own page requires. Read-only, so there is no
    // state-changing request for an origin check to protect.
    let actor = match require_actor(&state, &headers).await {
        Ok(actor) => actor,
        Err(response) => return response,
    };
    let role = actor.role;
    let term = q.get("q").map(|s| s.trim()).unwrap_or("");
    // One character matches most of the admin, which is noise rather than an
    // answer. The modal says what to do instead.
    if term.chars().count() < 2 {
        return html_fragment(String::new());
    }
    let words = vuuut_core::site_search::terms(term);
    if words.is_empty() {
        return html_fragment(format!(r#"<p class="omni-empty">Nothing matches <b>{}</b>.</p>"#, esc(term)));
    }
    let query_value = url_value(term);

    // Each kind of result with its best rank; they are listed by it.
    let mut groups: Vec<(u32, String)> = Vec::new();
    let mut put = |label: &str, hits: &[Hit], more: Option<(&str, &str)>| {
        if let Some(top) = hits.iter().map(|h| h.rank).max() {
            groups.push((top, section(label, hits, more)));
        }
    };

    // ---- the static half: apps, tools and settings ----
    // Only what this viewer may actually open, as the Permissions module has
    // it. A search result is a door: offering one that answers "Not allowed"
    // is the same mistake as a rail item that does.
    let grants = crate::permissions::grants_for(&state, role);
    let may_open = |t: &crate::tools::Tool| match crate::permissions::UNGRANTABLE.contains(&t.key) {
        // Owner-only and outside the matrix — see
        // `crate::permissions::UNGRANTABLE`.
        true => role == Role::Owner,
        false => grants.tools.access(t.key).may_read(),
    };

    // ---- screens, and the things people start ----
    {
        let mut hits: Vec<Hit> = Vec::new();
        for (may, title, url, about, icon, tint) in [
            (true, "Dashboard", ADMIN_HOME, "Home, what needs you today", "dashboard", "purple"),
            (
                grants.posts.may_read(),
                "Posts",
                "/vuuut/posts/",
                "Every post, draft and scheduled entry",
                "posts",
                "blue",
            ),
            (grants.posts.may_read(), "New post", "/vuuut/posts/new/", "Write, add or create a post", "add", "blue"),
            (
                grants.posts.may_read(),
                "Drafts",
                "/vuuut/posts/?filter=draft",
                "Posts not published yet",
                "posts",
                "slate",
            ),
            (
                grants.pages.may_read(),
                "Pages",
                "/vuuut/pages/",
                "About, contact and other standing pages",
                "pages",
                "green",
            ),
            (grants.pages.may_read(), "New page", "/vuuut/pages/new/", "Add or create a page", "add", "green"),
            (grants.tags.may_read(), "Tags", "/vuuut/tags/", "Every tag and how many posts it has", "tags", "amber"),
            (grants.tags.may_write(), "New tag", "/vuuut/tags/new/", "Add or create a tag", "add", "amber"),
            (
                role.is_admin(),
                "Themes",
                "/vuuut/themes/",
                "Install, activate or edit a theme, design",
                "themes",
                "slate",
            ),
            (role.is_admin(), "Members", "/vuuut/members/", "Readers, subscribers and paid members", "group", "purple"),
            (role.is_admin(), "New member", "/vuuut/members/new/", "Add or invite a member", "add", "purple"),
            (
                grants.settings.access("analytics").may_read(),
                "Analytics",
                "/vuuut/analytics/",
                "Visitors, views, sources and newsletters, the traffic report",
                "chart",
                "green",
            ),
            (
                grants.settings.access("staff").may_read(),
                "Staffs",
                "/vuuut/staffs/",
                "People who work here, invitations, users and roles",
                "person",
                "teal",
            ),
        ] {
            if let (true, Some(rank)) = (may, rank(&words, title, &[about])) {
                hits.push(Hit { rank, url: url.into(), title: title.into(), detail: about.into(), icon, tint });
            }
        }
        // A person's own account, by any name they might give it.
        if let Some(slug) = actor.user.slug.as_deref() {
            if let Some(rank) = rank(&words, "Your profile", &["my account password photo sign in security"]) {
                hits.push(Hit {
                    rank,
                    url: format!("/vuuut/staffs/{slug}/"),
                    title: "Your profile".into(),
                    detail: "Your name, photo, password and notifications".into(),
                    icon: "person",
                    tint: "slate",
                });
            }
        }
        // The sections of every app and tool: "Contacts" in CRM. Found by the
        // section's own name, with the tool's to narrow it.
        for t in crate::tools::TOOLS.iter().filter(|t| may_open(t)) {
            for (label, href) in crate::app_nav::sections(&state, t.key, &actor).await {
                if href == t.href || !words.iter().any(|w| rank(std::slice::from_ref(w), &label, &[]).is_some()) {
                    continue;
                }
                if let Some(rank) = rank(&words, &label, &[t.title]) {
                    hits.push(Hit {
                        // After a page of the same name, not before it.
                        rank: if words.len() == 1 { rank.saturating_sub(5) } else { rank },
                        url: href.to_string(),
                        title: label,
                        detail: t.title.to_string(),
                        icon: t.icon,
                        tint: t.tint,
                    });
                }
            }
        }
        for (g, label, href) in crate::app_nav::settings_sections(&state, &actor) {
            if !words.iter().any(|w| rank(std::slice::from_ref(w), &label, &[]).is_some()) {
                continue;
            }
            // "Settings" of a page is the page, which the Settings half finds.
            if let (Some(rank), true) = (rank(&words, &label, &[g.title]), label != "Settings") {
                if !hits.iter().any(|h| h.url == href) {
                    hits.push(Hit {
                        rank: if words.len() == 1 { rank.saturating_sub(5) } else { rank },
                        url: href.to_string(),
                        title: label,
                        detail: g.title.to_string(),
                        icon: g.icon,
                        tint: g.tint,
                    });
                }
            }
        }
        put("Go to", &best(hits, PER_KIND + 1), None);
    }

    {
        // Every tool this viewer may open and the query names — by title,
        // description, what is on its screens or what staff made in it (the
        // same phrases the hubs' own boxes search, `crate::tool_finder`,
        // which also carries the names of the tools merged away in 2026-12:
        // "migrations", "redirects", "automations", "growth", "permissions").
        let inside = crate::tool_finder::things_inside(&state).await;
        let (mut app_hits, mut tool_hits): (Vec<Hit>, Vec<Hit>) = Default::default();
        for t in crate::tools::TOOLS.iter().filter(|t| may_open(t)) {
            let made = inside.get(t.key).map(Vec::as_slice).unwrap_or_default();
            let content = crate::tool_finder::content_of(t.key);
            let mut about: Vec<&str> = vec![t.description];
            about.extend(content.iter().copied());
            // One phrase has to answer the whole query, or "red contact" finds
            // every tool with either word somewhere on its screens.
            let found = rank(&words, t.title, &[t.description])
                .or_else(|| about.iter().find_map(|p| rank(&words, p, &[t.title]).map(|_| 8)))
                .map(|rank| (rank, t.description.to_string()))
                .or_else(|| {
                    made.iter().find_map(|m| rank(&words, m, &[]).map(|r| (r.min(38), format!("Inside: {m}"))))
                });
            if let Some((rank, detail)) = found {
                let hit = Hit { rank, url: t.href.into(), title: t.title.into(), detail, icon: t.icon, tint: t.tint };
                if crate::tools::is_app(t.key) { &mut app_hits } else { &mut tool_hits }.push(hit);
            }
        }
        let hub = |name: &str, url: &str, detail: &str, icon: &'static str, tint: &'static str| {
            rank(&words, name, &[]).map(|rank| Hit {
                rank,
                url: url.to_string(),
                title: name.to_string(),
                detail: detail.to_string(),
                icon,
                tint,
            })
        };

        // Apps (`/vuuut/apps/`): whole applications, listed apart from Tools
        // since 2026-12-10, in the same order as the rail.
        if crate::tools::APPS.iter().any(|k| grants.tools.access(k).may_read()) {
            app_hits.extend(hub(
                "Apps",
                "/vuuut/apps/",
                "Every app: shop, courses, bookings, events, forums and more",
                "dashboard",
                "purple",
            ));
        }
        let all = format!("/vuuut/apps/?q={query_value}");
        let more = (app_hits.len() > PER_KIND).then_some(("See all matching apps", all.as_str()));
        put("Apps", &best(app_hits, PER_KIND), more);

        if crate::permissions::any_readable(&grants, crate::permissions::Family::Tool) || role == Role::Owner {
            tool_hits.extend(hub(
                "Tools",
                "/vuuut/tools/",
                "Every tool for building and running the site",
                "tune",
                "teal",
            ));
        }
        // The permission screens are no longer a card of their own (they sit
        // inside Staffs, Roles & Permissions) but keep their Owner-only
        // address, so the Owner is offered the door directly.
        if role == Role::Owner {
            if let Some(rank) = rank(&words, "User roles & permissions", &["custom capabilities access"]) {
                tool_hits.push(Hit {
                    rank,
                    url: "/vuuut/permissions/".to_string(),
                    title: "User roles & permissions".to_string(),
                    detail: "What each role — or one person — may reach across every tool and setting".to_string(),
                    icon: "person",
                    tint: "slate",
                });
            }
        }
        for g in crate::settings::SETTINGS_GROUPS
            .iter()
            .filter(|g| g.tool.is_some() && grants.settings.access(g.slug).may_read())
        {
            let title = format!("{} settings", g.title);
            let found = rank(&words, &title, &[]).or_else(|| {
                crate::settings::settings_entries(g.tool)
                    .iter()
                    .find_map(|e| rank(&words, &e.title, &[&e.haystack]).map(|r| r.min(30)))
            });
            if let Some(rank) = found {
                tool_hits.push(Hit {
                    rank,
                    url: g.path(),
                    title,
                    detail: g.items.join(" · "),
                    icon: g.icon,
                    tint: g.tint,
                });
            }
        }
        let all = format!("/vuuut/tools/?q={query_value}");
        let more = (tool_hits.len() > PER_KIND).then_some(("See all matching tools", all.as_str()));
        put("Tools", &best(tool_hits, PER_KIND), more);

        // The settings index, matched on the same haystack the settings hub's
        // own box matches — see `settings::settings_entries`.
        let settings: Vec<Hit> = crate::settings::settings_entries(None)
            .into_iter()
            .filter(|e| grants.settings.access(e.group).may_read())
            .filter_map(|e| {
                let rank = rank(&words, &e.title, &[&e.haystack])?;
                Some(Hit { rank, url: e.url, title: e.title, detail: e.detail, icon: e.icon, tint: e.tint })
            })
            .collect();
        // Only when there is actually more to see: a "see all" under three
        // results is an invitation to a page that shows the same three.
        let all = format!("/vuuut/settings/?q={query_value}");
        let more = (settings.len() > PER_KIND).then_some(("See all matching settings", all.as_str()));
        put("Settings", &best(settings, PER_KIND), more);
    }

    // Installed themes, by name.
    if role.is_admin() {
        let active = vuuut_api::themes::active_theme_name(&state);
        let hits: Vec<Hit> = vuuut_render::list_themes(&state.config.themes_dir())
            .into_iter()
            .filter_map(|(name, _)| {
                let rank = rank(&words, &name, &[])?;
                Some(Hit {
                    rank,
                    url: "/vuuut/themes/".to_string(),
                    detail: if name == active { "Theme · active" } else { "Theme · installed" }.to_string(),
                    title: name,
                    icon: "themes",
                    tint: "slate",
                })
            })
            .collect();
        put("Themes", &best(hits, PER_KIND), None);
    }

    // ---- the content half ----
    // An Author or Contributor sees their own entries, the same narrowing the
    // posts list and the dashboard apply.
    for (post_type, label, list_url) in [("post", "Posts", "/vuuut/posts/"), ("page", "Pages", "/vuuut/pages/")] {
        let content = if post_type == "page" { grants.pages } else { grants.posts };
        if !content.may_read() {
            continue;
        }
        let mine = (!content.any_author()).then_some(actor.user.id.clone());
        let query = repos::posts::AdminBrowsePosts {
            filter: None,
            post_type: post_type.to_string(),
            author_id: mine.clone(),
            search: term.to_string(),
            status: None,
            sort: String::new(),
            page: 1,
            // More than are shown: a title that says it beats a newer post
            // that only mentions it, and only this side can tell them apart.
            limit: 40,
        };
        // A failed read costs that section, not the search: the rest of the
        // results are still worth showing.
        let Ok(found) = repos::posts::browse_admin(&state.db, &query).await else {
            continue;
        };
        let total: i64 = found.counts.values().sum();
        let hits: Vec<Hit> = found
            .listing
            .posts
            .iter()
            .map(|p| Hit {
                // Found by its text or its author, when not by its title.
                rank: rank(&words, p.title.as_deref().unwrap_or(""), &[]).unwrap_or(6),
                url: format!("/vuuut/{post_type}s/{}/", p.id),
                // An entry with no title is a real draft somebody started and
                // has to be able to find again, so it gets a stand-in rather
                // than being dropped from the list.
                title: match p.title.as_deref().map(str::trim) {
                    Some(t) if !t.is_empty() => t.to_string(),
                    _ => "(untitled)".to_string(),
                },
                detail: format!("{} · {}", label.trim_end_matches('s'), p.status),
                icon: if post_type == "post" { "posts" } else { "pages" },
                tint: if post_type == "post" { "blue" } else { "green" },
            })
            .collect();
        let hits = best(hits, PER_KIND);
        let more = (total > hits.len() as i64)
            .then(|| (format!("See all {total} {}", label.to_lowercase()), format!("{list_url}?search={query_value}")));
        put(label, &hits, more.as_ref().map(|(t, u)| (t.as_str(), u.as_str())));
    }

    // Tags are an Editor's screen and there are rarely many, so they are read
    // whole and filtered here rather than in SQL.
    if grants.tags.may_read() {
        let tags = repos::tags::all(&state.db).await.unwrap_or_default();
        let hits: Vec<Hit> = tags
            .iter()
            .filter_map(|t| {
                let rank = rank(
                    &words,
                    t.name.as_deref().unwrap_or(""),
                    &[t.slug.as_deref().unwrap_or(""), t.description.as_deref().unwrap_or("")],
                )?;
                Some((rank, t))
            })
            .map(|(rank, t)| Hit {
                rank,
                url: format!("/vuuut/tags/{}/", t.id),
                title: match t.name.as_deref().map(str::trim) {
                    Some(n) if !n.is_empty() => n.to_string(),
                    _ => t.slug.clone().unwrap_or_else(|| "(untitled)".into()),
                },
                detail: match t.visibility.as_str() {
                    "internal" => "Tag · internal".to_string(),
                    _ => "Tag".to_string(),
                },
                icon: "tags",
                tint: "amber",
            })
            .collect();
        put("Tags", &best(hits, PER_KIND), None);
    }

    if role.is_admin() {
        let filter = crate::members::members_nql("", term, "");
        let (members, total) =
            repos::members::browse(&state.db, filter.as_deref(), PER_KIND as i64, 1).await.unwrap_or_default();
        let hits: Vec<Hit> = members
            .iter()
            .map(|m| Hit {
                rank: rank(&words, m.name.as_deref().unwrap_or(""), &[&m.email]).unwrap_or(6),
                url: format!("/vuuut/members/{}/", m.id),
                title: match m.name.as_deref().map(str::trim) {
                    Some(name) if !name.is_empty() => name.to_string(),
                    _ => m.email.clone(),
                },
                detail: m.email.clone(),
                icon: "group",
                tint: "purple",
            })
            .collect();
        let more = (total > hits.len() as i64)
            .then(|| (format!("See all {total} members"), format!("/vuuut/members/?search={query_value}")));
        put("Members", &hits, more.as_ref().map(|(t, u)| (t.as_str(), u.as_str())));
    }

    // Best kind first; equals keep the order above.
    groups.sort_by_key(|(top, _)| std::cmp::Reverse(*top));
    let mut out: String = groups.into_iter().map(|(_, html)| html).collect();
    if out.is_empty() {
        out = format!(r#"<p class="omni-empty">Nothing matches <b>{}</b>.</p>"#, esc(term));
    }
    html_fragment(out)
}

/// A fragment, not a document: no shell, and never cached — a result list is
/// about content that changes under it.
fn html_fragment(body: String) -> Response {
    (
        [
            (axum::http::header::CONTENT_TYPE, "text/html; charset=utf-8"),
            (axum::http::header::CACHE_CONTROL, "no-store"),
        ],
        body,
    )
        .into_response()
}

/// The rail's trigger: a button shaped like a search field, between the brand
/// and the first nav item. A button rather than an `<input>` because the real
/// input is the one inside the modal — two focusable boxes that look alike,
/// one of which silently does nothing, is the worse version of this.
pub(crate) fn rail_trigger() -> String {
    format!(
        r#"<button type="button" class="rail-search" data-omni-open aria-label="Search the admin">
{ic}<span class="rail-search-label">Search</span><kbd class="rail-search-key">/</kbd>
</button>"#,
        ic = svg("search"),
    )
}

/// The modal itself, rendered once per page into the shell.
///
/// Empty until it is opened: the rows arrive from `search_results`. The
/// `<dialog>` is the platform's own — it brings the top layer, the backdrop,
/// focus trapping and Escape without any of it being written here.
pub(crate) fn modal() -> String {
    format!(
        r#"<dialog class="omni" id="omni" aria-label="Search the admin">
<div class="omni-box">
<label class="omni-field">{ic}
<input type="search" id="omni-input" autocomplete="off" spellcheck="false"
 placeholder="Search posts, pages, apps, tools, settings…" aria-label="Search the admin">
<kbd class="omni-esc">esc</kbd></label>
<div class="omni-results" id="omni-results" role="listbox" aria-label="Results">
<p class="omni-empty">Type to search posts, pages, tags, members, apps, tools and settings.</p>
</div>
</div>
</dialog>"#,
        ic = svg("search"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(q: &str, title: &str, about: &[&str]) -> Option<u32> {
        rank(&vuuut_core::site_search::terms(q), title, about)
    }

    #[test]
    fn a_name_beats_a_mention_and_every_word_must_be_found() {
        let named = asked("ads", "Ads", &[]).unwrap();
        assert!(named > asked("ads", "Advertisement", &["banners ads"]).unwrap());
        // the middle of a word nobody was asking about
        assert_eq!(asked("ads", "E-commerce", &["digital downloads"]), None);
        assert_eq!(asked("rust", "Moderation", &["members you trust"]), None);
        // words in any order, across the name and what it is about
        assert!(asked("crm contacts", "Contacts", &["CRM & Automations"]).is_some());
        assert!(asked("bookings settings", "Settings", &["Booking & Appointment"]).is_some());
        assert_eq!(asked("crm invoices", "Contacts", &["CRM & Automations"]), None);
        assert_eq!(asked("theme", "Themes", &[]), asked("themes", "Themes", &[]).map(|r| r - 40));
        assert!(finds("mehta ARJUN", &["Arjun Mehta", "a@example.com"]) && finds("  ", &["x"]));
        assert!(!finds("mehta kara", &["Arjun Mehta"]));
        // accents and case aside, and the middle of a word in a title
        assert!(asked("CAFE", "Café Culture", &[]).is_some());
        assert!(asked("script", "Transcripts", &[]).is_some());
    }
}
