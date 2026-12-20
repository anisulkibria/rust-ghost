//! Settings → Comments: the moderation screen.
//!
//! Ghost's equivalent is a React route at `/vuuut/#/comments`. This is the
//! same job in Vuuut's own idiom: a flat list of every comment on the
//! site, newest first, filterable by what a moderator actually goes looking
//! for — reported comments, hidden ones, or everything by one member.
//!
//! The two actions are hide and restore, and neither destroys anything.
//! Editing a comment's text is not offered, here or in Ghost: a comment
//! carries its author's name, and rewriting it would make that attribution a
//! lie. The reversible, visible action is hiding it.
//!
//! Reader-facing deletion (a member retracting their own comment) is a
//! separate status that only the member can set, through the widget — so a
//! `deleted` comment shows here as removed-by-its-author and cannot be
//! brought back by staff.

use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use axum::Form;
use std::collections::HashMap;
use vuuut_api::AppState;
use vuuut_db::repos::comments as repo;

use crate::{esc, flash_banner, page_for_role, require_role, svg, Role};

/// What the filter dropdown offers, as `(query value, label, NQL)`.
///
/// `reported` is first because it is the only one that implies something
/// needs doing.
const FILTERS: &[(&str, &str, &str)] = &[
    ("reported", "Reported", "count.reports:>0"),
    ("all", "All comments", ""),
    ("published", "Visible", "status:published"),
    ("hidden", "Hidden", "status:hidden"),
    ("deleted", "Deleted by author", "status:deleted"),
];

const PER_PAGE: i64 = 50;

pub async fn comments_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let (user, actor_role) = match require_role(&state, &headers, Role::Administrator).await {
        Ok(a) => (a.user, a.role),
        Err(r) => return r,
    };

    // Default to "all" rather than "reported": an empty reported list on a
    // site with comments reads as though the screen is broken.
    let selected = q.get("filter").map(String::as_str).unwrap_or("all");
    let selected = FILTERS.iter().find(|(v, _, _)| *v == selected).unwrap_or(&FILTERS[1]);
    let page = q.get("page").and_then(|p| p.parse::<i64>().ok()).unwrap_or(1).max(1);

    // `?id=` is how the report notification email deep-links straight to the
    // comment that was reported.
    let focus = q.get("id").map(String::as_str).filter(|s| !s.is_empty());
    let member_filter = q.get("member").map(String::as_str).filter(|s| !s.is_empty());

    let mut clauses: Vec<String> = Vec::new();
    if !selected.2.is_empty() {
        clauses.push(selected.2.to_string());
    }
    if let Some(id) = focus {
        clauses.push(format!("id:'{}'", id.replace('\'', "")));
    }
    if let Some(member) = member_filter {
        clauses.push(format!("member_id:'{}'", member.replace('\'', "")));
    }
    // A filter that will not parse is dropped rather than refused: it is
    // built from this screen's own dropdown and query string, so a failure
    // means a bug here, and showing every comment beats showing an error.
    let filter = match clauses.join("+") {
        f if f.is_empty() => None,
        f => vuuut_nql::parse(&f).ok(),
    };

    let browse = repo::BrowseComments {
        filter,
        order: Some("created_at desc".into()),
        limit: PER_PAGE,
        page,
        // No parent constraint: a reply needs moderating whether or not its
        // parent does, so it appears as its own row.
        parent_id: None,
        is_admin: true,
        browse_all: true,
        member_id: None,
        with_replies: false,
        with_post: true,
    };
    let result = match repo::browse(&state.db, &browse).await {
        Ok(r) => r,
        Err(e) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, e.message()).into_response();
        }
    };
    let (visible, hidden, reported) = repo::moderation_totals(&state.db).await.unwrap_or((0, 0, 0));

    let rows: String = result.comments.iter().map(|c| comment_row(c, focus)).collect();
    let list = if result.comments.is_empty() {
        format!(
            r#"<div class="card padded rise" style="--i:3;text-align:center"><p class="muted" style="margin:8px 0">{}</p></div>"#,
            match selected.0 {
                "reported" => "No comments have been reported.",
                "hidden" => "Nothing is hidden.",
                "deleted" => "No comments have been deleted by their authors.",
                _ => "No comments yet. They appear here as soon as readers start posting.",
            }
        )
    } else {
        format!(r#"<div class="card rows rise" style="--i:3">{rows}</div>"#)
    };

    let deleted: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM comments WHERE status = 'deleted'")
        .fetch_one(&state.db)
        .await
        .unwrap_or(0);

    let focus_notice = focus
        .map(|id| {
            format!(
                r#"<div class="banner ok rise" style="--i:1">{check}Showing one comment. <a href="/vuuut/comments/">Show all comments</a> <span class="muted">({id})</span></div>"#,
                check = svg("check"),
                id = esc(id),
            )
        })
        .unwrap_or_default();

    let member_notice = member_filter
        .map(|id| {
            format!(
                r#"<div class="banner ok rise" style="--i:1">{check}Showing one member's comments. <a href="/vuuut/comments/">Show all comments</a> · <a href="/vuuut/members/{id}/">Open their profile</a></div>"#,
                check = svg("check"),
                id = esc(id),
            )
        })
        .unwrap_or_default();

    let tiles = format!(
        r#"<div class="dr-tiles rise" style="--i:1">{}{}{}{}</div>"#,
        crate::crm::tile(
            "Visible",
            &visible.to_string(),
            "Shown under posts",
            Some("/vuuut/comments/?filter=published"),
            "eye",
            "green"
        ),
        crate::crm::tile(
            "Reported",
            &reported.to_string(),
            if reported > 0 { "Waiting for a look" } else { "Nothing flagged" },
            Some("/vuuut/comments/?filter=reported"),
            "flag",
            if reported > 0 { "red" } else { "slate" },
        ),
        crate::crm::tile(
            "Hidden",
            &hidden.to_string(),
            if state.settings.get_str("comments_moderation").as_deref() == Some("review") {
                "Includes those held for review"
            } else {
                "Hidden by staff"
            },
            Some("/vuuut/comments/?filter=hidden"),
            "hide",
            "amber",
        ),
        crate::crm::tile(
            "All time",
            &(visible + hidden + deleted).to_string(),
            &format!("{deleted} deleted by their authors"),
            None,
            "comment",
            "purple"
        ),
    );

    let counts = |v: &str| match v {
        "reported" => Some(reported),
        "all" => Some(visible + hidden + deleted),
        "published" => Some(visible),
        "hidden" => Some(hidden),
        "deleted" => Some(deleted),
        _ => None,
    };
    let segs: String = FILTERS
        .iter()
        .map(|(v, l, _)| {
            format!(
                r#"<a class="seg{on}" href="/vuuut/comments/?filter={v}">{l}{count}</a>"#,
                on = if *v == selected.0 && focus.is_none() && member_filter.is_none() { " on" } else { "" },
                count = counts(v).map(|n| format!(r#"<span class="seg-count">{n}</span>"#)).unwrap_or_default(),
            )
        })
        .collect();

    page_for_role(
        actor_role,
        "Comments",
        "comments",
        Some(&user),
        &format!(
            r#"{head}{banner}{status}{tiles}{tabs}{focus_notice}{member_notice}
<nav class="seg-bar rise" style="--i:2" aria-label="Show">{segs}</nav>
{list}
{pager}"#,
            head = crate::tools::tool_head("comments", None, ""),
            banner = flash_banner(&q),
            status = status_strip(&state).await,
            tabs = tabs("moderation", visible + hidden + deleted),
            list = list,
            pager = pager(selected.0, page, result.total),
        ),
        true,
    )
    .into_response()
}

/// The tool's two tabs.
fn tabs(active: &str, total: i64) -> String {
    let tab = |key: &str, icon: &str, label: &str, href: &str, count: Option<i64>| {
        let on = key == active;
        format!(
            r#"<a class="tt-tab{on}" href="{href}"{cur}>{ic}<span>{label}</span>{count}</a>"#,
            on = if on { " on" } else { "" },
            cur = if on { r#" aria-current="page""# } else { "" },
            ic = svg(icon),
            count = count.map(|n| format!(r#"<span class="tt-count">{n}</span>"#)).unwrap_or_default(),
        )
    };
    format!(
        r#"<nav class="tool-tabs rise" style="--i:1" aria-label="Comments">{}{}</nav>"#,
        tab("moderation", "comment", "Moderation", "/vuuut/comments/", Some(total)),
        tab("settings", "settings", "Settings", "/vuuut/comments/settings/", None),
    )
}

/// One line saying who can comment, who can read, and how new comments
/// arrive — the three things that decide what readers see.
async fn status_strip(state: &AppState) -> String {
    let enabled = state.settings.get_str("comments_enabled").unwrap_or_else(|| "off".into());
    let tiers = vuuut_api::comments::allowed_tiers(state);
    let write = match enabled.as_str() {
        "all" => "All members can comment".to_string(),
        "paid" if !tiers.is_empty() => {
            format!("Members of {} chosen {} can comment", tiers.len(), if tiers.len() == 1 { "tier" } else { "tiers" })
        }
        "paid" => "Paid members can comment".to_string(),
        _ => "Commenting is off".to_string(),
    };
    let read = match vuuut_api::comments::visibility(state).as_str() {
        "members" => "signed-in members can read",
        "paid" => "paid members can read",
        _ => "everyone can read",
    };
    let review = if state.settings.get_str("comments_moderation").as_deref() == Some("review") {
        "new comments wait for review"
    } else {
        "new comments publish at once"
    };
    let on = enabled != "off";
    format!(
        r#"<a class="cs-status {cls} rise" style="--i:1" href="/vuuut/comments/settings/">
<span class="cs-dot"></span><span class="cs-status-text"><b>{write}</b> · {read} · {review}</span>
<span class="cs-status-go">{gear} Change</span></a>"#,
        cls = if on { "on" } else { "off" },
        write = esc(&write),
        read = read,
        review = review,
        gear = svg("settings"),
    )
}

// ---------------------------------------------------------------------------
// Settings
// ---------------------------------------------------------------------------

pub async fn settings_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let (user, actor_role) = match require_role(&state, &headers, Role::Administrator).await {
        Ok(a) => (a.user, a.role),
        Err(r) => return r,
    };
    let enabled = state.settings.get_str("comments_enabled").unwrap_or_else(|| "off".into());
    let chosen = vuuut_api::comments::allowed_tiers(&state);
    // When commenting is off the last audience is remembered in
    // `comments_last_audience` so turning it back on restores it.
    let audience = match enabled.as_str() {
        "all" => "all".to_string(),
        "paid" if !chosen.is_empty() => "tiers".to_string(),
        "paid" => "paid".to_string(),
        _ => state
            .settings
            .get_str("comments_last_audience")
            .filter(|a| ["all", "paid", "tiers"].contains(&a.as_str()))
            .unwrap_or_else(|| if chosen.is_empty() { "all".into() } else { "tiers".into() }),
    };
    let see = vuuut_api::comments::visibility(&state);
    let moderation = state.settings.get_str("comments_moderation").unwrap_or_else(|| "immediate".into());
    let paid_tiers: Vec<(String, String)> =
        sqlx::query_as("SELECT id, name FROM products WHERE type = 'paid' AND active = 1 ORDER BY name")
            .fetch_all(&state.db)
            .await
            .unwrap_or_default();
    let (visible, hidden, reported) = repo::moderation_totals(&state.db).await.unwrap_or((0, 0, 0));
    let deleted: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM comments WHERE status = 'deleted'")
        .fetch_one(&state.db)
        .await
        .unwrap_or(0);
    let _ = reported;

    let choice = |name: &str, value: &str, current: &str, icon: &str, tint: &str, title: &str, detail: &str| {
        format!(
            r#"<label class="cs-choice"><input type="radio" name="{name}" value="{value}" {ck}>
<span class="ic tint-{tint}">{ic}</span><span class="cs-choice-body"><span class="title">{title}</span><span class="detail">{detail}</span></span><span class="cs-tick">{check}</span></label>"#,
            ck = if value == current { "checked" } else { "" },
            ic = svg(icon),
            check = svg("check"),
        )
    };
    let tier_boxes: String = if paid_tiers.is_empty() {
        r#"<p class="muted" style="margin:0">No paid tiers yet — add one in <a href="/vuuut/memberships/settings/">Memberships</a>.</p>"#.to_string()
    } else {
        paid_tiers
            .iter()
            .map(|(id, name)| {
                format!(
                    r#"<label class="fchip"><input type="checkbox" name="tier" value="{id}" {ck}><span class="ck">{check}</span>{name}</label>"#,
                    id = esc(id),
                    ck = if chosen.contains(id) { "checked" } else { "" },
                    check = svg("check"),
                    name = esc(name),
                )
            })
            .collect()
    };

    let body = format!(
        r#"{head}{banner}{status}{tabs}
<form method="post" action="/vuuut/comments/settings/" id="comments-settings" class="cs-form">
<div class="card rows rise cs-master" style="--i:2">
<div class="row"><span class="ic tint-purple">{comment}</span>
<div class="body"><span class="title">Comments on posts</span><span class="detail">Off closes every comment box. Existing comments stay where they are{existing}.</span></div>
<div class="trailing"><label class="switch" title="Comments on posts"><input type="checkbox" name="on" value="1" {on}><span class="track"><span class="thumb"></span></span></label></div></div>
</div>

<div class="cs-when-on">
<div class="section">Who can comment</div>
<div class="cs-choices rise" style="--i:3">
{w_all}{w_paid}{w_tiers}
</div>
<div class="card padded cs-tiers"><span class="title">Tiers that can comment</span><div class="chips">{tier_boxes}</div>
<p class="muted" style="margin:8px 0 0">Comped and gift members count as the tier they were given. Pick none to allow every paid tier.</p></div>
<p class="muted cs-hint">Visitors always need an account to comment — the box asks them to sign up or sign in.</p>

<div class="section">Who can read comments</div>
<div class="cs-choices rise" style="--i:4">
{s_every}{s_members}{s_paid}
</div>
<p class="muted cs-hint">Readers outside this group see no comment section at all. Anyone who may comment can always read.</p>

<div class="section">New comments</div>
<div class="cs-choices two rise" style="--i:5">
{m_now}{m_review}
</div>
</div>
</form>"#,
        head = crate::tools::tool_head("comments", Some("comments-settings"), ""),
        banner = flash_banner(&q),
        status = status_strip(&state).await,
        tabs = tabs("settings", visible + hidden + deleted),
        comment = svg("comment"),
        existing = if visible > 0 { format!(" ({visible} visible)") } else { String::new() },
        on = if enabled != "off" { "checked" } else { "" },
        w_all = choice("write", "all", &audience, "group", "blue", "All members", "Anyone signed in, free or paid."),
        w_paid = choice(
            "write",
            "paid",
            &audience,
            "star",
            "green",
            "Paid members",
            "Every paid tier, plus comped and gift members."
        ),
        w_tiers = choice(
            "write",
            "tiers",
            &audience,
            "badge",
            "purple",
            "Chosen tiers",
            "Only members of the tiers ticked below."
        ),
        tier_boxes = tier_boxes,
        s_every = choice("see", "everyone", &see, "globe", "blue", "Everyone", "Visitors included — the usual choice."),
        s_members = choice(
            "see",
            "members",
            &see,
            "group",
            "teal",
            "Signed-in members",
            "Free and paid; visitors see nothing."
        ),
        s_paid = choice("see", "paid", &see, "lock", "amber", "Paid members", "A members-only discussion."),
        m_now = choice(
            "moderation",
            "immediate",
            &moderation,
            "check",
            "green",
            "Publish at once",
            "Comments appear as soon as they are posted; hide any that slip through."
        ),
        m_review = choice(
            "moderation",
            "review",
            &moderation,
            "eye",
            "amber",
            "Hold for review",
            "Comments arrive hidden until you restore them under Moderation → Hidden."
        ),
    );
    page_for_role(actor_role, "Comment settings", "comments", Some(&user), &body, true).into_response()
}

pub async fn settings_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = require_role(&state, &headers, Role::Administrator).await {
        return r;
    }
    if !vuuut_api::forms::same_origin(&headers, &state.site_url()) {
        return (StatusCode::FORBIDDEN, "This request did not come from the admin.").into_response();
    }
    let last = |k: &str| form.iter().rev().find(|(key, _)| key == k).map(|(_, v)| v.as_str()).unwrap_or("");
    let on = last("on") == "1";
    let write = match last("write") {
        w @ ("all" | "paid" | "tiers") => w,
        _ => "all",
    };
    let see = match last("see") {
        s @ ("everyone" | "members" | "paid") => s,
        _ => "everyone",
    };
    let moderation = if last("moderation") == "review" { "review" } else { "immediate" };
    let paid: Vec<String> = sqlx::query_scalar("SELECT id FROM products WHERE type = 'paid'")
        .fetch_all(&state.db)
        .await
        .unwrap_or_default();
    let tiers: Vec<String> = if write == "tiers" {
        form.iter().filter(|(k, v)| k == "tier" && paid.contains(v)).map(|(_, v)| v.clone()).collect()
    } else {
        Vec::new()
    };
    let mut enabled = match (on, write) {
        (false, _) => "off",
        (true, "all") => "all",
        (true, _) => "paid",
    };
    let mut note = "";
    // Someone who may write but not read would post into a thread they
    // cannot see; narrow the writers to match.
    if see == "paid" && enabled == "all" {
        enabled = "paid";
        note = " Commenting was narrowed to paid members, since only they can read comments.";
    }
    let mut ok = true;
    for (key, value) in [
        ("comments_enabled", serde_json::json!(enabled)),
        ("comments_tiers", serde_json::json!(tiers)),
        ("comments_visibility", serde_json::json!(see)),
        ("comments_moderation", serde_json::json!(moderation)),
    ] {
        ok &= state.settings.set(&state.db, key, &value).await.is_ok();
    }
    // Remembered so switching back on restores the same audience; a site
    // without the row simply forgets, which is harmless.
    let _ = state.settings.set(&state.db, "comments_last_audience", &serde_json::json!(write)).await;
    if !ok {
        return crate::tools::tool_flash("/vuuut/comments/settings/", "error", "Saving failed — check the logs.");
    }
    let message = format!("{}{}", if enabled == "off" { "Comments are off." } else { "Comment settings saved." }, note);
    crate::tools::tool_saved(&state, "/vuuut/comments/settings/", &message)
}

/// One comment as a row: who said it, on what, and what can be done about it.
fn comment_row(c: &repo::CommentWithRelations, focus: Option<&str>) -> String {
    let member_name = c
        .member
        .as_ref()
        .and_then(|m| m.name.clone())
        .filter(|n| !n.trim().is_empty())
        .or_else(|| c.member.as_ref().map(|m| m.email.clone()))
        // A comment whose member was deleted keeps its text; the FK is
        // `ON DELETE SET NULL` precisely so the thread survives.
        .unwrap_or_else(|| "Deleted member".into());
    let initial = member_name.chars().next().unwrap_or('?').to_uppercase().to_string();

    // Deleted comments have no body to show at all — not even to staff, since
    // the author retracted it.
    let body = match c.comment.status.as_str() {
        "deleted" => r#"<em class="muted">Deleted by its author</em>"#.to_string(),
        _ => vuuut_core::comments::snippet(c.comment.html.as_deref().unwrap_or_default()),
    };
    let body =
        if body.chars().count() > 280 { format!("{}…", body.chars().take(280).collect::<String>()) } else { body };

    let (chip_class, chip) = match c.comment.status.as_str() {
        "published" => ("published", "visible"),
        "hidden" => ("draft", "hidden"),
        _ => ("draft", "deleted"),
    };

    // The action offered is whichever one this comment is not already in.
    // A deleted comment gets neither: staff did not remove it.
    let action = match c.comment.status.as_str() {
        "published" => format!(
            r#"<form method="post" action="/vuuut/comments/{id}/hide/">
<button class="btn tonal small" type="submit" title="Hide from readers">{ic} Hide</button></form>"#,
            id = esc(&c.comment.id),
            ic = svg("hide"),
        ),
        "hidden" => format!(
            r#"<form method="post" action="/vuuut/comments/{id}/show/">
<button class="btn tonal small" type="submit" title="Show to readers">{ic} Restore</button></form>"#,
            id = esc(&c.comment.id),
            ic = svg("check"),
        ),
        _ => String::new(),
    };

    // Delete is offered on every row, including an author-retracted husk —
    // removing one of those is cleanup, and the cascade takes replies too.
    let del_form = format!(
        r#"<form method="post" action="/vuuut/comments/{id}/delete/" data-confirm="Delete comment|The comment and any replies to it will be removed. This cannot be undone.">
<button class="icon-btn danger" title="Delete" aria-label="Delete">{del}</button></form>
<a class="icon-btn" href="/vuuut/comments/{id}/" title="Details">{open}</a>"#,
        id = esc(&c.comment.id),
        del = svg("delete"),
        open = svg("chevron"),
    );

    let reports = if c.counts.reports > 0 {
        format!(
            r#"<span class="chip draft" title="Reported by {n} {word}">{flag} {n}</span>"#,
            n = c.counts.reports,
            word = if c.counts.reports == 1 { "reader" } else { "readers" },
            flag = svg("flag"),
        )
    } else {
        String::new()
    };

    let post_link = match &c.post {
        Some(p) => format!(
            r#"<a href="/{slug}/#ghost-comments-{id}" target="_blank" rel="noopener">{title}</a>"#,
            slug = esc(p.slug.as_deref().unwrap_or_default()),
            id = esc(&c.comment.id),
            title = esc(p.title.as_deref().unwrap_or("(untitled)")),
        ),
        None => "(post deleted)".to_string(),
    };

    // A reply says so, and says what it is answering — a reported reply read
    // without its parent is usually impossible to judge.
    let context = match (&c.comment.parent_id, &c.in_reply_to, &c.parent) {
        (Some(_), Some(target), _) | (Some(_), None, Some(target)) => format!(
            r#"<p class="muted" style="margin:6px 0 0;font-size:13px">↪ reply to “{}”</p>"#,
            esc(&truncate(&vuuut_core::comments::snippet(target.html.as_deref().unwrap_or_default()), 90)),
        ),
        (Some(_), _, _) => r#"<p class="muted" style="margin:6px 0 0;font-size:13px">↪ reply</p>"#.to_string(),
        _ => String::new(),
    };

    let member_link = c
        .member
        .as_ref()
        .map(|m| format!(r#" · <a href="/vuuut/comments/?member={id}">their comments</a>"#, id = esc(&m.id)))
        .unwrap_or_default();

    let suspended = c
        .member
        .as_ref()
        .map(|m| vuuut_api::comments::Commenting::parse(m.commenting.as_deref()))
        .filter(|c| !c.can_comment())
        .map(|_| r#"<span class="chip draft" title="This member's commenting is suspended">suspended</span>"#)
        .unwrap_or_default();

    format!(
        r#"<div class="row" style="align-items:flex-start"{highlight}>
<span class="avatar">{initial}</span>
<div class="body" style="width:100%">
<a class="title" style="color:inherit;text-decoration:none" href="/vuuut/comments/{id}/">{member_name}</a>
<span class="detail">{date} · on {post_link}{member_link}</span>
<p style="margin:8px 0 0">{body}</p>
{context}
</div>
<div class="trailing" style="align-items:flex-start">{suspended}{reports}<span class="chip {chip_class}">{chip}</span>{action}{del_form}</div>
</div>"#,
        id = esc(&c.comment.id),
        // the deep-linked comment is marked so it is findable in a long list
        highlight = if focus == Some(c.comment.id.as_str()) {
            r#" style="align-items:flex-start;background:var(--secondary-container)""#
        } else {
            ""
        },
        initial = esc(&initial),
        member_name = esc(&member_name),
        date = esc(&c.comment.created_at),
        post_link = post_link,
        member_link = member_link,
        body = esc(&body),
        context = context,
        suspended = suspended,
        reports = reports,
        chip_class = chip_class,
        chip = chip,
        action = action,
        del_form = del_form,
    )
}

fn truncate(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        return s.to_string();
    }
    format!("{}…", s.chars().take(n).collect::<String>())
}

fn pager(filter: &str, page: i64, total: i64) -> String {
    let pages = ((total + PER_PAGE - 1) / PER_PAGE).max(1);
    if pages <= 1 {
        return String::new();
    }
    let link = |p: i64, label: &str| {
        format!(r#"<a class="btn tonal small" href="/vuuut/comments/?filter={filter}&page={p}">{label}</a>"#)
    };
    format!(
        r#"<div style="display:flex;gap:10px;align-items:center;padding:14px 4px">
{prev}<span class="muted">Page {page} of {pages}</span>{next}</div>"#,
        prev = if page > 1 { link(page - 1, "← Newer") } else { String::new() },
        next = if page < pages { link(page + 1, "Older →") } else { String::new() },
        page = page,
        pages = pages,
    )
}

// ---------------------------------------------------------------------------
// actions
// ---------------------------------------------------------------------------

pub async fn comment_hide(State(state): State<AppState>, Path(id): Path<String>, headers: HeaderMap) -> Response {
    set_status(state, headers, &id, "hidden", "Comment hidden from readers.").await
}

pub async fn comment_show(State(state): State<AppState>, Path(id): Path<String>, headers: HeaderMap) -> Response {
    set_status(state, headers, &id, "published", "Comment is visible again.").await
}

/// One comment in full: the whole text, who wrote it and where, and every
/// action. The list clips bodies to a snippet because a moderator scans it;
/// judging a reported comment needs the whole thing.
pub async fn comment_page(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let (user, actor_role) = match require_role(&state, &headers, Role::Administrator).await {
        Ok(a) => (a.user, a.role),
        Err(r) => return r,
    };
    let Ok(Some(c)) = repo::find_with_relations(&state.db, &id, true, None, true).await else {
        return crate::not_found_page(&user, "That comment could not be found.");
    };

    let member_name = c
        .member
        .as_ref()
        .and_then(|m| m.name.clone())
        .filter(|n| !n.trim().is_empty())
        .or_else(|| c.member.as_ref().map(|m| m.email.clone()))
        .unwrap_or_else(|| "Deleted member".into());
    let initial = member_name.chars().next().unwrap_or('?').to_uppercase().to_string();

    // Same withholding rule as the list: the author retracted it, so nobody
    // reads it back — not even to confirm a report about it.
    let body = match c.comment.status.as_str() {
        "deleted" => r#"<em class="muted">Deleted by its author — the text is gone.</em>"#.to_string(),
        _ => c.comment.html.clone().unwrap_or_default(),
    };
    let edited = c
        .comment
        .edited_at
        .as_deref()
        .map(|at| format!(r#"<span class="chip tonal">edited {at}</span>"#, at = esc(at)))
        .unwrap_or_default();

    let (chip_class, chip) = match c.comment.status.as_str() {
        "published" => ("published", "visible"),
        "hidden" => ("draft", "hidden"),
        _ => ("draft", "deleted"),
    };
    let action = match c.comment.status.as_str() {
        "published" => format!(
            r#"<form method="post" action="/vuuut/comments/{id}/hide/">
<button class="btn tonal small" type="submit">{ic} Hide from readers</button></form>"#,
            id = esc(&c.comment.id),
            ic = svg("hide"),
        ),
        "hidden" => format!(
            r#"<form method="post" action="/vuuut/comments/{id}/show/">
<button class="btn tonal small" type="submit">{ic} Publish again</button></form>"#,
            id = esc(&c.comment.id),
            ic = svg("check"),
        ),
        _ => String::new(),
    };

    let post_row = match &c.post {
        Some(p) => format!(
            r#"<div class="row"><span class="ic tint-purple">{comment_ic}</span>
<div class="body"><span class="title">On</span><span class="detail"><a href="/{slug}/#ghost-comments-{id}" target="_blank" rel="noopener">{title}</a> · open the thread</span></div></div>"#,
            slug = esc(p.slug.as_deref().unwrap_or_default()),
            id = esc(&c.comment.id),
            title = esc(p.title.as_deref().unwrap_or("(untitled)")),
            comment_ic = svg("comment"),
        ),
        None => r#"<div class="row"><span class="ic tint-purple"></span><div class="body"><span class="title">On</span><span class="detail">The post has been deleted</span></div></div>"#.to_string(),
    };
    let member_row = match &c.member {
        Some(m) => format!(
            r#"<div class="row"><span class="avatar">{initial}</span>
<div class="body"><span class="title">{name}</span><span class="detail">{email} · <a href="/vuuut/members/{id}/">profile</a> · <a href="/vuuut/comments/?member={id}">their comments</a></span></div></div>"#,
            initial = esc(&initial),
            name = esc(&member_name),
            email = esc(&m.email),
            id = esc(&m.id),
        ),
        None => r#"<div class="row"><span class="avatar">?</span><div class="body"><span class="title">Deleted member</span><span class="detail">The account is gone; the comment remains</span></div></div>"#.to_string(),
    };
    let reports_row = if c.counts.reports > 0 {
        format!(
            r#"<div class="row"><span class="ic tint-red">{flag}</span>
<div class="body"><span class="title">Reported</span><span class="detail">By {n} {word}</span></div></div>"#,
            n = c.counts.reports,
            word = if c.counts.reports == 1 { "reader" } else { "readers" },
            flag = svg("flag"),
        )
    } else {
        String::new()
    };
    let reply_row = match (&c.comment.parent_id, &c.in_reply_to) {
        (Some(_), Some(target)) => format!(
            r#"<div class="row"><span class="ic tint-slate">{reply_ic}</span>
<div class="body"><span class="title">Reply to</span><span class="detail">“{}”</span></div></div>"#,
            esc(&truncate(&vuuut_core::comments::snippet(target.html.as_deref().unwrap_or_default()), 120)),
            reply_ic = svg("share"),
        ),
        (Some(_), _) => r#"<div class="row"><span class="ic tint-slate"></span><div class="body"><span class="title">Reply</span><span class="detail">Its parent is gone</span></div></div>"#.to_string(),
        _ => String::new(),
    };

    page_for_role(
        actor_role,
        "Comment",
        "comments",
        Some(&user),
        &format!(
            r#"<header class="page-head rise">
<a class="icon-btn" style="transform:rotate(180deg)" href="/vuuut/comments/" title="Back to comments">{back}</a>
<div><h1>{name}</h1><p class="sub">{chip_label} · posted {created}</p></div></header>
{banner}
<div class="section">The comment</div>
<div class="card padded rise" style="--i:1">
<div style="display:flex;gap:8px;align-items:center;margin-bottom:10px"><span class="chip {chip_class}">{chip}</span>{edited}</div>
<div class="comment-body" style="line-height:1.55">{body}</div>
<div style="display:flex;gap:10px;align-items:center;margin-top:16px;flex-wrap:wrap">
{action}
<form method="post" action="/vuuut/comments/{id}/delete/" data-confirm="Delete comment|The comment and any replies to it will be removed. This cannot be undone.">
<button class="btn tonal small danger" type="submit">{del} Delete comment</button></form>
</div></div>
<div class="section">Context</div>
<div class="card rows rise" style="--i:2">
{post_row}
{member_row}
{reply_row}
{reports_row}
<div class="row"><span class="ic tint-slate">{cal}</span>
<div class="body"><span class="title">Posted</span><span class="detail">{created} · id {id}</span></div></div>
</div>"#,
            back = svg("chevron"),
            name = esc(&member_name),
            chip_label = esc(chip),
            created = esc(&c.comment.created_at),
            banner = flash_banner(&q),
            chip_class = chip_class,
            chip = chip,
            edited = edited,
            body = body,
            action = action,
            id = esc(&c.comment.id),
            del = svg("delete"),
            post_row = post_row,
            member_row = member_row,
            reply_row = reply_row,
            reports_row = reports_row,
            cal = svg("calendar"),
        ),
        true,
    )
    .into_response()
}

/// Remove a comment for good. Hiding is the reversible action; this is the
/// permanent one, which is why it confirms — and says that replies go too,
/// because the database cascades them.
pub async fn comment_delete(State(state): State<AppState>, Path(id): Path<String>, headers: HeaderMap) -> Response {
    if let Err(r) = require_role(&state, &headers, Role::Administrator).await {
        return r;
    }
    match repo::find_raw(&state.db, &id).await {
        Ok(Some(_)) => {}
        Ok(None) => return flash("error", "That comment no longer exists."),
        Err(e) => return flash("error", &e.message()),
    }
    match repo::delete(&state.db, &id).await {
        Ok(true) => flash("ok", "Comment deleted."),
        Ok(false) => flash("error", "That comment no longer exists."),
        Err(e) => flash("error", &e.message()),
    }
}

async fn set_status(state: AppState, headers: HeaderMap, id: &str, status: &str, message: &str) -> Response {
    if let Err(r) = require_role(&state, &headers, Role::Administrator).await {
        return r;
    }
    // A comment its author deleted is not staff's to restore.
    match repo::find_raw(&state.db, id).await {
        Ok(Some(c)) if c.status == "deleted" => return flash("error", "That comment was deleted by its author."),
        Ok(None) => return flash("error", "That comment no longer exists."),
        Err(e) => return flash("error", &e.message()),
        Ok(Some(_)) => {}
    }
    match repo::set_status(&state.db, id, status).await {
        Ok(_) => flash("ok", message),
        Err(e) => flash("error", &e.message()),
    }
}

fn flash(kind: &str, message: &str) -> Response {
    let encoded: String = form_urlencoded::Serializer::new(String::new()).append_pair(kind, message).finish();
    Redirect::to(&format!("/vuuut/comments/?{encoded}")).into_response()
}

// ---------------------------------------------------------------------------
// per-member commenting suspension, from the member's own page
// ---------------------------------------------------------------------------

#[derive(serde::Deserialize)]
pub struct SuspendForm {
    reason: Option<String>,
    hide_existing: Option<String>,
}

/// Suspend a member's commenting.
///
/// The reason is required because the member is shown it in place of the
/// comment form — a suspension they cannot see the cause of just looks like
/// the site is broken.
pub async fn member_commenting_disable(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Form(form): Form<SuspendForm>,
) -> Response {
    if let Err(r) = require_role(&state, &headers, Role::Administrator).await {
        return r;
    }
    let reason = form.reason.unwrap_or_default().trim().to_string();
    if reason.is_empty() {
        return member_flash(&id, "error", "A reason is required when suspending commenting.");
    }
    if reason.chars().count() > 2000 {
        return member_flash(&id, "error", "That reason is longer than 2000 characters.");
    }

    let commenting = vuuut_api::comments::Commenting::disabled(&reason, None);
    let res = sqlx::query("UPDATE members SET commenting = ?, updated_at = ? WHERE id = ?")
        .bind(commenting.to_storage())
        .bind(vuuut_core::dates::now_db())
        .bind(&id)
        .execute(&state.db)
        .await;
    if res.map(|r| r.rows_affected() == 0).unwrap_or(true) {
        return member_flash(&id, "error", "Saving failed — check the logs.");
    }

    let mut message = "Commenting suspended for this member.".to_string();
    if form.hide_existing.as_deref() == Some("1") {
        match repo::hide_all_by_member(&state.db, &id).await {
            Ok(n) => {
                message = format!(
                    "Commenting suspended, and {n} existing {} hidden.",
                    if n == 1 { "comment" } else { "comments" }
                )
            }
            Err(e) => return member_flash(&id, "error", &e.message()),
        }
    }
    member_flash(&id, "ok", &message)
}

pub async fn member_commenting_enable(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Response {
    if let Err(r) = require_role(&state, &headers, Role::Administrator).await {
        return r;
    }
    let res = sqlx::query("UPDATE members SET commenting = ?, updated_at = ? WHERE id = ?")
        .bind(vuuut_api::comments::Commenting::default().to_storage())
        .bind(vuuut_core::dates::now_db())
        .bind(&id)
        .execute(&state.db)
        .await;
    if res.map(|r| r.rows_affected() == 0).unwrap_or(true) {
        return member_flash(&id, "error", "Saving failed — check the logs.");
    }
    // Comments hidden while they were suspended stay hidden: restoring them
    // wholesale would also un-hide anything hidden on its own merits.
    member_flash(&id, "ok", "Commenting restored for this member.")
}

fn member_flash(id: &str, kind: &str, message: &str) -> Response {
    let encoded: String = form_urlencoded::Serializer::new(String::new()).append_pair(kind, message).finish();
    Redirect::to(&format!("/vuuut/members/{id}/?{encoded}")).into_response()
}

/// The suspension controls for one member, rendered into their profile page.
pub fn member_commenting_card(
    member_id: &str,
    commenting: &vuuut_api::comments::Commenting,
    comment_count: i64,
) -> String {
    let counted = format!(
        r#"<a href="/vuuut/comments/?member={id}">{n} {word}</a>"#,
        id = esc(member_id),
        n = comment_count,
        word = if comment_count == 1 { "comment" } else { "comments" },
    );
    if commenting.can_comment() {
        return format!(
            r#"<div class="section">Commenting</div>
<div class="card padded rise" style="--i:7">
<p class="muted" style="margin:0 0 12px">This member can comment, and has posted {counted}.</p>
<form method="post" action="/vuuut/members/{id}/commenting/disable/">
<label class="field"><input name="reason" placeholder=" " required maxlength="2000"><span>Reason · shown to the member</span></label>
<label style="display:flex;gap:8px;align-items:center;margin:0 0 12px">
<input type="checkbox" name="hide_existing" value="1"><span class="muted">Also hide their existing comments</span></label>
<button class="btn tonal small danger" type="submit">{hide} Suspend commenting</button>
</form></div>"#,
            counted = counted,
            id = esc(member_id),
            hide = svg("hide"),
        );
    }
    format!(
        r#"<div class="section">Commenting</div>
<div class="card padded rise" style="--i:7">
<p class="muted" style="margin:0 0 6px"><b>Commenting is suspended.</b> They have posted {counted}.</p>
<p class="muted" style="margin:0 0 12px">Reason shown to them: “{reason}”</p>
<form method="post" action="/vuuut/members/{id}/commenting/enable/">
<button class="btn tonal small" type="submit">{check} Restore commenting</button>
</form></div>"#,
        counted = counted,
        reason = esc(commenting.disabled_reason.as_deref().unwrap_or("")),
        id = esc(member_id),
        check = svg("check"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_filter_compiles_against_the_comments_resource() {
        for (value, label, nql) in FILTERS {
            assert!(!label.is_empty(), "{value} has no label");
            if nql.is_empty() {
                continue;
            }
            let expr = vuuut_nql::parse(nql).unwrap_or_else(|e| panic!("{value}: {}", e.message()));
            vuuut_nql::compile(&expr, "comments").unwrap_or_else(|e| panic!("{value}: {}", e.message()));
        }
    }

    #[test]
    fn the_pager_only_appears_when_there_is_more_than_one_page() {
        assert_eq!(pager("all", 1, 10), "");
        assert_eq!(pager("all", 1, PER_PAGE), "");
        let two = pager("all", 1, PER_PAGE + 1);
        assert!(two.contains("Page 1 of 2"), "{two}");
        assert!(two.contains("Older"), "{two}");
        assert!(!two.contains("Newer"), "{two}");
        let last = pager("all", 2, PER_PAGE + 1);
        assert!(last.contains("Newer"), "{last}");
        assert!(!last.contains("Older"), "{last}");
    }

    #[test]
    fn truncation_is_on_characters_not_bytes() {
        assert_eq!(truncate("abc", 5), "abc");
        assert_eq!(truncate("abcdef", 3), "abc…");
        // a multi-byte string must not be cut mid-character
        assert_eq!(truncate("ééééé", 2), "éé…");
    }
}
