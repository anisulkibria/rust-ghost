//! Tools → Social Networking: the admin screens.
//!
//! The rules are [`vuuut_core::community`], the queries
//! [`vuuut_db::repos::community`], the shared flow (publishing, messages)
//! [`vuuut_api::community`], and the community itself is
//! `vuuut_front::community` at `/community/`. Here, for staff:
//!
//! * **Overview** (`/vuuut/networks/`) — how big and how lively it is,
//!   what needs attention (posts awaiting approval, open reports), the
//!   latest activity, the busiest groups.
//! * **Activity** — every post: approve, hide, restore, pin, delete.
//! * **Members** — community profiles: suspend, restore, remove.
//! * **Groups** (`community/groups.rs`) — create, edit, feature, archive,
//!   delete.
//! * **Reports** — Tools → Moderation & Reports since 0081: what members flagged, with the
//!   action to take beside each.
//! * **Settings** (`community/settings.rs`, Administrator) — on/off,
//!   address, who can read and join, moderation, groups, messaging, blocked
//!   words, profile fields, guidelines.
//!
//! Editor and above for the rest. Every write is origin-checked; ids are
//! checked before use; filters are reduced to known values; everything
//! members wrote is escaped on output.

use super::*;
use chrono::{Duration, Utc};
use vuuut_core::community::{self as rules, Settings};
use vuuut_db::repos::community as repo;

mod groups;
mod sample;
mod settings;
pub(crate) use groups::*;
pub(crate) use sample::community_sample_load;
pub use sample::{load_sample, seed_sample_community};
pub(crate) use settings::*;

const BASE: &str = "/vuuut/networks/";
const ACTIVITY: &str = "/vuuut/networks/activity/";
const MEMBERS: &str = "/vuuut/networks/members/";

async fn guard(state: &AppState, headers: &HeaderMap, role: Role, writes: bool) -> Result<Actor, Response> {
    let actor = require_role(state, headers, role).await?;
    if writes && !vuuut_api::forms::same_origin(headers, &state.site_url()) {
        return Err((StatusCode::FORBIDDEN, "This request did not come from the admin.").into_response());
    }
    Ok(actor)
}

fn flash_to(path: &str, kind: &str, message: &str) -> Response {
    let encoded: String = form_urlencoded::Serializer::new(String::new()).append_pair(kind, message).finish();
    let joiner = if path.contains('?') { '&' } else { '?' };
    Redirect::to(&format!("{path}{joiner}{encoded}")).into_response()
}

pub(crate) fn community_settings(state: &AppState) -> Settings {
    vuuut_api::community::settings(state)
}

fn public_href(s: &Settings, path: &str) -> String {
    vuuut_core::url::base(&s.paths.public_path(path))
}

async fn tabs_for(state: &AppState, active: &str, actor: &Actor) -> String {
    let pending = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM community_posts WHERE status = 'pending'")
        .fetch_one(&state.db)
        .await
        .unwrap_or(0);
    let reports = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM network_reports WHERE app = 'community' AND status = 'open'",
    )
    .fetch_one(&state.db)
    .await
    .unwrap_or(0);
    let tab = |key: &str, label: &str, href: &str, badge: i64| {
        format!(
            r#"<a class="seg{on}" href="{href}">{label}{b}<span style="width:8px"></span></a>"#,
            on = if key == active { " on" } else { "" },
            label = esc(label),
            b = if badge > 0 { format!(r#" <span class="lm-badge">{badge}</span>"#) } else { String::new() },
        )
    };
    let mut out = String::from(r#"<div class="seg-bar rise" style="--i:1">"#);
    out.push_str(&tab("overview", "Overview", BASE, 0));
    out.push_str(&tab("activity", "Activity", ACTIVITY, pending));
    out.push_str(&tab("members", "Members", MEMBERS, 0));
    out.push_str(&tab("groups", "Groups", "/vuuut/networks/groups/", 0));
    out.push_str(&tab("reports", "Reports", "/vuuut/moderation/?source=networks", reports));
    if actor.role.is_admin() {
        out.push_str(&tab("settings", "Settings", "/vuuut/networks/settings/", 0));
    }
    out.push_str("</div>");
    out
}

fn tile(label: &str, value: &str, detail: &str, href: Option<&str>, icon: &str, tint: &str) -> String {
    let body = format!(
        r#"<span class="ic tint-{tint}">{ic}</span><span class="dr-tile-value">{value}</span><span class="dr-tile-label">{label}</span><span class="dr-tile-detail">{detail}</span>"#,
        ic = svg(icon),
        value = esc(value),
        label = esc(label),
        detail = esc(detail),
    );
    match href {
        Some(h) => format!(r#"<a class="card padded dr-tile" href="{h}">{body}</a>"#),
        None => format!(r#"<div class="card padded dr-tile">{body}</div>"#),
    }
}

pub(crate) fn avatar(p: Option<&repo::Profile>) -> String {
    match p {
        Some(p) if !p.avatar.is_empty() => {
            format!(r#"<img class="cm-av" src="{}" alt="" loading="lazy">"#, esc(&p.avatar))
        }
        Some(p) => format!(r#"<span class="cm-av cm-av-init">{}</span>"#, esc(&rules::initials(&p.display_name))),
        None => r#"<span class="cm-av cm-av-init">?</span>"#.to_string(),
    }
}

pub(crate) fn excerpt(text: &str, n: usize) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() > n {
        format!("{}…", flat.chars().take(n).collect::<String>())
    } else {
        flat
    }
}

/// One post in a staff list, with its actions. `back` is where actions return.
pub(crate) fn post_row(
    s: &Settings,
    p: &repo::Post,
    author: Option<&repo::Profile>,
    group: Option<&repo::Group>,
    back: &str,
) -> String {
    let now = Utc::now();
    let act = |action: &str, label: &str, style: &str, confirm: &str| {
        format!(
            r#"<form method="post" action="{ACTIVITY}{id}/"{c}><input type="hidden" name="action" value="{action}"><input type="hidden" name="back" value="{b}"><button class="btn {style} small" type="submit">{label}</button></form>"#,
            id = esc(&p.id),
            b = esc(back),
            c = if confirm.is_empty() { String::new() } else { format!(r#" data-confirm="{}""#, esc(confirm)) },
        )
    };
    let mut actions = Vec::new();
    match p.status.as_str() {
        "pending" => {
            actions.push(act("approve", "Approve", "tonal", ""));
            actions.push(act("hide", "Reject", "text", ""));
        }
        "hidden" => actions.push(act("restore", "Restore", "tonal", "")),
        _ => {
            if p.parent_id.is_none() {
                actions.push(act(
                    if p.pinned != 0 { "unpin" } else { "pin" },
                    if p.pinned != 0 { "Unpin" } else { "Pin" },
                    "text",
                    "",
                ));
            }
            actions.push(act("hide", "Hide", "text", ""));
        }
    }
    actions.push(act("delete", "Delete", "text danger", "Delete this for good?|Its comments and likes go with it."));
    let (chip, label) = match p.status.as_str() {
        "pending" => ("scheduled", "Awaiting approval"),
        "hidden" => ("error", "Hidden"),
        _ => ("published", "Published"),
    };
    format!(
        r#"<div class="row dr-listing cm-post">{av}<div class="body"><span class="title">{name} <span class="muted">@{handle}</span> <span class="chip {chip}">{label}</span>{kind}{pin}</span>
<span class="cm-body">{body}</span><span class="detail">{when}{grp} · ♥ {likes} · 💬 {comments}{img} · <a href="{view}" target="_blank" rel="noopener">View</a></span></div>
<div class="trailing dr-actions">{actions}</div></div>"#,
        av = avatar(author),
        name = esc(author.map(|a| a.display_name.as_str()).unwrap_or("Former member")),
        handle = esc(author.map(|a| a.handle.as_str()).unwrap_or("")),
        kind = if p.parent_id.is_some() { r#" <span class="chip tonal">Comment</span>"# } else { "" },
        pin = if p.pinned != 0 { r#" <span class="chip tonal">Pinned</span>"# } else { "" },
        body = esc(&excerpt(&p.body, 280)),
        when = esc(&rules::ago(p.created(), now)),
        grp = group.map(|g| format!(" · in {}", esc(&g.name))).unwrap_or_default(),
        likes = p.like_count,
        comments = p.comment_count,
        img = if p.image.is_empty() { "" } else { " · 🖼 picture" },
        view = public_href(s, &format!("/community/p/{}/", p.parent_id.as_deref().unwrap_or(&p.id))),
        actions = actions.join(""),
    )
}

/// Authors and groups for a list of posts.
pub(crate) async fn names_for(
    state: &AppState,
    posts: &[repo::Post],
) -> (std::collections::HashMap<String, repo::Profile>, std::collections::HashMap<String, repo::Group>) {
    let ids: Vec<String> = posts.iter().map(|p| p.member_id.clone()).collect();
    let people = repo::profiles_by_ids(&state.db, &ids).await;
    let mut groups = std::collections::HashMap::new();
    for g in posts.iter().filter_map(|p| p.group_id.clone()) {
        if let std::collections::hash_map::Entry::Vacant(e) = groups.entry(g) {
            if let Some(found) = repo::find_group(&state.db, e.key()).await {
                e.insert(found);
            }
        }
    }
    (people, groups)
}

// ---------------------------------------------------------------------------
// Overview
// ---------------------------------------------------------------------------

pub(crate) async fn communities_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = community_settings(&state);
    let st = repo::stats(&state.db).await;
    let live = if s.enabled {
        format!(
            r#"<div class="card padded dr-live rise" style="--i:2"><span class="ic tint-green">{ic}</span><div><b>Your community is open</b>
<p class="muted">At <a href="{href}" target="_blank" rel="noopener">{site}{path}</a> · {who} · {mod_}.</p></div></div>"#,
            ic = svg("globe"),
            href = public_href(&s, "/community/"),
            site = esc(state.site_url().trim_end_matches('/')),
            path = esc(&s.paths.public_path("/community/")),
            who = if s.visibility == "members" { "readable by signed-in members" } else { "readable by everyone" },
            mod_ = esc(&s.moderation.label().to_lowercase()),
        )
    } else {
        format!(
            r#"<div class="card padded dr-live dr-off rise" style="--i:2"><span class="ic tint-amber">{ic}</span><div><b>Your community is not open yet.</b>
<p class="muted">Members sign in with their site account, choose a @handle and start posting. Switch it on in Settings.</p></div>{btn}</div>"#,
            ic = svg("hide"),
            btn = if actor.role.is_admin() {
                format!(r#"<a class="btn" href="/vuuut/networks/settings/">{} Settings</a>"#, svg("settings"))
            } else {
                String::new()
            },
        )
    };
    let empty = if st.members == 0 {
        format!(
            r#"<div class="card padded lm-empty rise" style="--i:3"><span class="ic tint-purple">{ic}</span><h3>Start your community</h3>
<p class="muted">Profiles, an activity feed, groups, following, private messages and notifications — for your members, on your own site. Load a sample community to see it working, then remove or keep it.</p>
<div class="lm-empty-actions">{sample}<a class="btn tonal" href="/vuuut/networks/groups/new/">{add} New group</a></div></div>"#,
            ic = svg("group"),
            add = svg("add"),
            sample = if actor.role.is_admin() {
                format!(
                    r#"<form method="post" action="/vuuut/networks/sample/"><button class="btn" type="submit">{} Load a sample community</button></form>"#,
                    svg("box")
                )
            } else {
                String::new()
            },
        )
    } else {
        String::new()
    };
    let attention = {
        let mut v = Vec::new();
        if st.pending > 0 {
            v.push(format!(r#"<a class="row dr-listing" href="{ACTIVITY}?status=pending"><span class="ic tint-amber">{}</span><div class="body"><span class="title">{} awaiting approval</span><span class="detail">Held by your moderation setting</span></div></a>"#, svg("check"), countable(st.pending, "post")));
        }
        if st.open_reports > 0 {
            v.push(format!(r#"<a class="row dr-listing" href="/vuuut/moderation/?source=networks"><span class="ic tint-red">{}</span><div class="body"><span class="title">{} to review</span><span class="detail">Flagged by members</span></div></a>"#, svg("flag"), countable(st.open_reports, "report")));
        }
        if v.is_empty() {
            r#"<div class="card padded"><p class="muted" style="margin:0">Nothing needs you right now.</p></div>"#
                .to_string()
        } else {
            format!(r#"<div class="card rows">{}</div>"#, v.join(""))
        }
    };
    let (recent, _) = repo::admin_posts(&state.db, None, None, 6, 0).await;
    let (people, groups_map) = names_for(&state, &recent).await;
    let recent_html = if recent.is_empty() {
        r#"<div class="card padded"><p class="muted" style="margin:0">No posts yet.</p></div>"#.to_string()
    } else {
        format!(
            r#"<div class="card rows">{}</div>"#,
            recent
                .iter()
                .map(|p| post_row(
                    &s,
                    p,
                    people.get(&p.member_id),
                    p.group_id.as_ref().and_then(|g| groups_map.get(g)),
                    BASE
                ))
                .collect::<String>()
        )
    };
    let top = repo::groups(&state.db, None, false, None).await;
    let top_html = if top.is_empty() {
        r#"<div class="card padded"><p class="muted" style="margin:0">No groups yet.</p></div>"#.to_string()
    } else {
        format!(r#"<div class="card rows">{}</div>"#, top.iter().take(5).map(|g| format!(
            r#"<a class="row dr-listing" href="/vuuut/networks/groups/{id}/"><span class="ic tint-{t}">{ic}</span><div class="body"><span class="title">{n}</span><span class="detail">{p} · {m} · {c}</span></div></a>"#,
            id = esc(&g.id), t = esc(&g.tint), ic = svg("group"), n = esc(&g.name), p = esc(&g.privacy), m = countable(g.member_count, "member"), c = countable(g.post_count, "post"),
        )).collect::<String>())
    };
    let now = Utc::now();
    let since = vuuut_core::dates::to_db_string(&(now - Duration::days(30)));
    let per: HashMap<String, i64> = repo::per_day(&state.db, &since).await.into_iter().collect();
    let days: Vec<(String, i64)> = (0..30)
        .rev()
        .map(|i| {
            let d = (now - Duration::days(i)).format("%Y-%m-%d").to_string();
            let v = per.get(&d).copied().unwrap_or(0);
            (d, v)
        })
        .collect();
    let peak = days.iter().map(|(_, v)| *v).max().unwrap_or(0).max(1);
    let made: i64 = days.iter().map(|(_, v)| v).sum();
    let chart = format!(
        r#"<div class="card padded lm-chart-card"><div class="lm-chart-head"><b>{made}</b><span class="muted">posts and comments in the last 30 days</span></div><div class="lm-chart">{}</div></div>"#,
        days.iter()
            .map(|(d, v)| format!(
                r#"<span title="{d}: {v}" style="--h:{}%"></span>"#,
                (v * 100 / peak).max(if *v > 0 { 6 } else { 2 })
            ))
            .collect::<String>()
    );
    page_for_role(
        actor.role,
        "Social Networking",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}{live}{empty}
<div class="dr-tiles rise" style="--i:3">{a}{b}{c}{d}{e}</div>
<div class="lm-overview rise" style="--i:4"><div><div class="section">Latest activity</div>{recent_html}</div>
<div><div class="section">Needs attention</div>{attention}<div class="section">Activity</div>{chart}<div class="section">Groups</div>{top_html}</div></div>"#,
            head = crate::tools::tool_head("communities", None, &format!(
                r#"{view}<a class="btn" href="/vuuut/networks/groups/new/">{add} New group</a>"#,
                view = if s.enabled { format!(r#"<a class="btn text" href="{}" target="_blank" rel="noopener">{} Open the community</a>"#, public_href(&s, "/community/"), svg("open")) } else { String::new() },
                add = svg("add"),
            )),
            tabs = tabs_for(&state, "overview", &actor).await,
            banner = flash_banner(&q),
            a = tile("Members", &st.members.to_string(), &format!("{} new in 30 days", st.new_members_30d), Some(MEMBERS), "group", "purple"),
            b = tile("Active this week", &st.active_7d.to_string(), "Posted, liked or read", Some(MEMBERS), "trending", "green"),
            c = tile("Posts", &st.posts_30d.to_string(), &format!("{} comments in 30 days", st.comments_30d), Some(ACTIVITY), "comment", "blue"),
            d = tile("Groups", &st.groups.to_string(), "Public, private and hidden", Some("/vuuut/networks/groups/"), "folder", "teal"),
            e = tile("Messages", &st.messages_30d.to_string(), "Sent privately in 30 days", None, "mail", "pink"),
        ),
        true,
    )
    .into_response()
}

// ---------------------------------------------------------------------------
// Activity
// ---------------------------------------------------------------------------

fn status_filter(q: &HashMap<String, String>) -> &'static str {
    match q.get("status").map(String::as_str) {
        Some("pending") => "pending",
        Some("hidden") => "hidden",
        Some("published") => "published",
        _ => "",
    }
}

pub(crate) async fn activity_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = community_settings(&state);
    let status = status_filter(&q);
    let search = vuuut_core::directory::clean(q.get("q").map(String::as_str).unwrap_or(""), 80);
    let page_n = q.get("page").and_then(|p| p.parse::<i64>().ok()).unwrap_or(1).clamp(1, 10_000);
    let (posts, total) =
        repo::admin_posts(&state.db, Some(status).filter(|s| !s.is_empty()), Some(&search), 50, (page_n - 1) * 50)
            .await;
    let (people, groups) = names_for(&state, &posts).await;
    let back = format!("{ACTIVITY}?status={status}&q={}&page={page_n}", vuuut_core::social_media::encode(&search));
    let seg = |k: &str, l: &str| {
        format!(r#"<a class="seg{on}" href="{ACTIVITY}?status={k}">{l}</a>"#, on = if k == status { " on" } else { "" })
    };
    let pager = if total > 50 {
        let last = (total + 49) / 50;
        let u = |n: i64| {
            format!("{ACTIVITY}?status={status}&amp;q={}&amp;page={n}", vuuut_core::social_media::encode(&search))
        };
        format!(
            r#"<div class="ev-pager">{}<span class="muted">Page {page_n} of {last}</span>{}</div>"#,
            if page_n > 1 {
                format!(r#"<a class="btn text small" href="{}">← Newer</a>"#, u(page_n - 1))
            } else {
                String::new()
            },
            if page_n < last {
                format!(r#"<a class="btn text small" href="{}">Older →</a>"#, u(page_n + 1))
            } else {
                String::new()
            }
        )
    } else {
        String::new()
    };
    page_for_role(
        actor.role,
        "Community activity",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}
<div class="ev-toolbar rise" style="--i:2"><div class="seg-bar">{a}{b}{c}{d}</div>
<form class="ev-search" method="get" action="{ACTIVITY}"><input type="hidden" name="status" value="{status}"><label class="field" style="margin:0"><input name="q" value="{qv}" placeholder=" " maxlength="80"><span>Search posts and comments</span></label></form></div>
<p class="muted dr-lead">{count}</p><div class="rise" style="--i:3">{list}</div>{pager}"#,
            head = crate::tools::tool_head_back("communities", BASE, None, ""),
            tabs = tabs_for(&state, "activity", &actor).await,
            banner = flash_banner(&q),
            a = seg("", "All"),
            b = seg("pending", "Awaiting approval"),
            c = seg("published", "Published"),
            d = seg("hidden", "Hidden"),
            qv = esc(&search),
            count = esc(&countable(total, "post")),
            list = if posts.is_empty() { r#"<div class="card padded"><p class="muted" style="margin:0">Nothing here.</p></div>"#.to_string() } else { format!(r#"<div class="card rows">{}</div>"#, posts.iter().map(|p| post_row(&s, p, people.get(&p.member_id), p.group_id.as_ref().and_then(|g| groups.get(g)), &back)).collect::<String>()) },
        ),
        true,
    )
    .into_response()
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(crate) struct ActionForm {
    action: String,
    back: String,
    note: String,
}

/// Where an action returns: one of this tool's pages, else Activity.
pub(crate) fn safe_back(back: &str) -> String {
    if (back.starts_with("/vuuut/networks/") || back.starts_with("/vuuut/moderation/"))
        && !back.contains("//")
        && !back.contains('\\')
        && !back.contains('"')
        && !back.contains('<')
    {
        back.to_string()
    } else {
        ACTIVITY.to_string()
    }
}

pub(crate) async fn post_action(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<ActionForm>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let back = safe_back(&f.back);
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(&back, "error", "That post could not be found.");
    }
    let Some(p) = repo::find_post(&state.db, &id).await else {
        return flash_to(&back, "error", "That post could not be found.");
    };
    let r = match f.action.as_str() {
        "approve" => vuuut_api::community::approve(&state, &p).await.map(|_| "Approved and published."),
        "hide" => repo::set_post_status(&state.db, &p.id, "hidden")
            .await
            .map(|_| "Hidden from the community.")
            .map_err(|_| String::new()),
        "restore" => {
            repo::set_post_status(&state.db, &p.id, "published").await.map(|_| "Restored.").map_err(|_| String::new())
        }
        "pin" => repo::set_pinned(&state.db, &p.id, true).await.map(|_| "Pinned.").map_err(|_| String::new()),
        "unpin" => repo::set_pinned(&state.db, &p.id, false).await.map(|_| "Unpinned.").map_err(|_| String::new()),
        "delete" => repo::delete_post(&state.db, &p.id).await.map(|_| "Deleted.").map_err(|_| String::new()),
        _ => Err("Unknown action.".to_string()),
    };
    if matches!(f.action.as_str(), "hide" | "delete") {
        let _ = repo::close_reports(
            &state.db,
            "post",
            &p.id,
            "resolved",
            if f.action == "hide" { "Post hidden" } else { "Post deleted" },
        )
        .await;
    }
    let _ = f.note;
    match r {
        Ok(m) => flash_to(&back, "ok", m),
        Err(m) => flash_to(&back, "error", if m.is_empty() { "That did not work." } else { &m }),
    }
}

// ---------------------------------------------------------------------------
// Members
// ---------------------------------------------------------------------------

pub(crate) async fn members_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = community_settings(&state);
    let search = vuuut_core::directory::clean(q.get("q").map(String::as_str).unwrap_or(""), 80);
    let status = match q.get("status").map(String::as_str) {
        Some("suspended") => Some("suspended"),
        Some("active") => Some("active"),
        _ => None,
    };
    let page_n = q.get("page").and_then(|p| p.parse::<i64>().ok()).unwrap_or(1).clamp(1, 10_000);
    let (list, total) = repo::profiles(
        &state.db,
        &repo::Browse { search: Some(&search), order: "new", status, limit: 50, offset: (page_n - 1) * 50 },
    )
    .await;
    let now = Utc::now();
    let rows: String = list.iter().map(|p| {
        let act = |a: &str, l: &str, style: &str, confirm: &str| format!(
            r#"<form method="post" action="{MEMBERS}{id}/"{c}><input type="hidden" name="action" value="{a}"><button class="btn {style} small" type="submit">{l}</button></form>"#,
            id = esc(&p.member_id),
            c = if confirm.is_empty() { String::new() } else { format!(r#" data-confirm="{}""#, esc(confirm)) },
        );
        format!(
            r#"<div class="row dr-listing">{av}<div class="body"><span class="title">{n} <span class="muted">@{h}</span>{susp}</span>
<span class="detail">{head}Joined {joined} · active {active} · {pc} · {fc}</span></div>
<div class="trailing dr-actions"><a class="btn text small" href="{view}" target="_blank" rel="noopener">{open}</a><a class="btn text small" href="/vuuut/members/{id}/">Member</a>{toggle}{remove}</div></div>"#,
            av = avatar(Some(p)),
            n = esc(&p.display_name),
            h = esc(&p.handle),
            susp = if p.status == "suspended" { r#" <span class="chip error">Suspended</span>"# } else { "" },
            head = if p.headline.is_empty() { String::new() } else { format!("{} · ", esc(&p.headline)) },
            joined = esc(&repo::parse_time(&p.created_at).map(|d| d.format("%-d %b %Y").to_string()).unwrap_or_default()),
            active = esc(&p.last_active_at.as_deref().and_then(repo::parse_time).map(|d| rules::ago(d, now)).unwrap_or_else(|| "never".into())),
            pc = countable(p.post_count, "post"),
            fc = countable(p.follower_count, "follower"),
            view = public_href(&s, &format!("/community/members/{}/", p.handle)),
            open = svg("open"),
            id = esc(&p.member_id),
            toggle = if p.status == "suspended" { act("restore", "Restore", "tonal", "") } else { act("suspend", "Suspend", "text", &format!("Suspend @{}?|They can still read, but cannot post, comment, message, follow or join groups.", p.handle)) },
            remove = act("remove", "Remove", "text danger", &format!("Remove @{} from the community?|Their profile, posts, comments, likes, follows and messages are deleted. Their site membership stays.", p.handle)),
        )
    }).collect();
    let seg = |k: &str, l: &str| {
        format!(
            r#"<a class="seg{on}" href="{MEMBERS}?status={k}">{l}</a>"#,
            on = if Some(k) == status || (k.is_empty() && status.is_none()) { " on" } else { "" }
        )
    };
    page_for_role(
        actor.role,
        "Community members",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}
<div class="ev-toolbar rise" style="--i:2"><div class="seg-bar">{a}{b}{c}</div>
<form class="ev-search" method="get" action="{MEMBERS}"><label class="field" style="margin:0"><input name="q" value="{qv}" placeholder=" " maxlength="80"><span>Name or @handle</span></label></form></div>
<p class="muted dr-lead">{count}. Everyone here is also a site member; their sign-in, plan and newsletters are in Members.</p><div class="rise" style="--i:3">{list}</div>"#,
            head = crate::tools::tool_head_back("communities", BASE, None, ""),
            tabs = tabs_for(&state, "members", &actor).await,
            banner = flash_banner(&q),
            a = seg("", "Everyone"),
            b = seg("active", "Active"),
            c = seg("suspended", "Suspended"),
            qv = esc(&search),
            count = esc(&countable(total, "community member")),
            list = if rows.is_empty() { r#"<div class="card padded"><p class="muted" style="margin:0">Nobody here yet. Members join from the community page.</p></div>"#.to_string() } else { format!(r#"<div class="card rows">{rows}</div>"#) },
        ),
        true,
    )
    .into_response()
}

pub(crate) async fn member_action(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<ActionForm>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let back = if f.back.is_empty() { MEMBERS.to_string() } else { safe_back(&f.back) };
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(&back, "error", "That member could not be found.");
    }
    let Some(p) = repo::profile(&state.db, &id).await else {
        return flash_to(&back, "error", "That member could not be found.");
    };
    let r = match f.action.as_str() {
        "suspend" => {
            repo::set_profile_status(&state.db, &id, "suspended").await.map(|_| format!("@{} is suspended.", p.handle))
        }
        "restore" => {
            repo::set_profile_status(&state.db, &id, "active").await.map(|_| format!("@{} is active again.", p.handle))
        }
        "remove" => repo::delete_profile(&state.db, &id)
            .await
            .map(|_| format!("@{} has been removed from the community.", p.handle)),
        _ => return flash_to(&back, "error", "Unknown action."),
    };
    if matches!(f.action.as_str(), "suspend" | "remove") {
        let _ = repo::close_reports(
            &state.db,
            "member",
            &id,
            "resolved",
            if f.action == "suspend" { "Member suspended" } else { "Member removed" },
        )
        .await;
    }
    match r {
        Ok(m) => flash_to(&back, "ok", &m),
        Err(_) => flash_to(&back, "error", "That did not work."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actions_only_return_to_this_tools_pages_and_rows_escape() {
        assert_eq!(safe_back("/vuuut/networks/activity/?status=pending"), "/vuuut/networks/activity/?status=pending");
        for bad in
            ["https://evil.example/", "//evil", "/vuuut/members/", "/vuuut/networks//x", "/vuuut/networks/\"><b>"]
        {
            assert_eq!(safe_back(bad), ACTIVITY, "{bad}");
        }
        let q: HashMap<String, String> = [("status".to_string(), "<x>".to_string())].into_iter().collect();
        assert_eq!(status_filter(&q), "");
        let p = repo::Post {
            id: "a".repeat(24),
            body: "<script>alert(1)</script>".into(),
            status: "published".into(),
            created_at: "2026-01-01 00:00:00".into(),
            ..Default::default()
        };
        let a = repo::Profile { handle: "h".into(), display_name: "<b>x</b>".into(), ..Default::default() };
        let html = post_row(&Settings::default(), &p, Some(&a), None, ACTIVITY);
        assert!(!html.contains("<script>") && !html.contains("<b>x</b>"));
        assert_eq!(excerpt("a  b\n c", 3), "a b…");
    }
}
