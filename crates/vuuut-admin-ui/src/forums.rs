//! Tools → Forums & Discussion Boards: the admin screens.
//!
//! The rules are [`vuuut_core::forums`], the queries
//! [`vuuut_db::repos::forums`], the shared flow (posting, approving,
//! notifying) [`vuuut_api::forums`], and the board itself is
//! `vuuut_front::forums` at `/forums/`. Here, for staff:
//!
//! * **Overview** (`/vuuut/forums/`) — how big and how lively the board is,
//!   what needs attention (held posts, open reports, unanswered topics),
//!   the latest topics and the busiest forums.
//! * **Structure** (`forums/boards.rs`) — categories, forums and subforums:
//!   order, access, Q&A layout, locking, per-forum moderation.
//! * **Topics** — every topic: approve, pin, announce, close, hide, delete.
//! * **Queue** — posts awaiting approval (and hidden ones): approve, hide,
//!   restore, delete.
//! * **Reports** — Tools → Moderation & Reports since 0081: posts members flagged, with the
//!   action beside each.
//! * **Members** — forum profiles: make moderator, give a title, suspend.
//! * **Settings** (`forums/settings.rs`, Administrator) — on/off, address,
//!   who reads and posts, moderation, edit window, page size, signatures,
//!   reply emails, blocked words, guidelines.
//!
//! Editor and above for the rest. Every write is origin-checked; ids are
//! checked before use; filters are reduced to known values; everything
//! members wrote is escaped on output.

use super::*;
use chrono::{Duration, Utc};
use vuuut_core::community::ago;
use vuuut_core::forums::{self as rules, Settings};
use vuuut_db::repos::forums as repo;

mod boards;
mod sample;
mod settings;
pub(crate) use boards::*;
pub(crate) use sample::forums_sample_load;
pub use sample::{load_sample, seed_sample_forums};
pub(crate) use settings::*;

const BASE: &str = "/vuuut/forums/";
const TOPICS: &str = "/vuuut/forums/topics/";
const QUEUE: &str = "/vuuut/forums/queue/";
const MEMBERS: &str = "/vuuut/forums/members/";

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

pub(crate) fn forum_settings(state: &AppState) -> Settings {
    vuuut_api::forums::settings(state)
}

fn public_href(s: &Settings, path: &str) -> String {
    vuuut_core::url::base(&s.paths.public_path(path))
}

async fn tabs_for(state: &AppState, active: &str, actor: &Actor) -> String {
    let pending = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM forum_posts WHERE status = 'pending'")
        .fetch_one(&state.db)
        .await
        .unwrap_or(0);
    let reports =
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM network_reports WHERE app = 'forums' AND status = 'open'")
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
    out.push_str(&tab("boards", "Structure", "/vuuut/forums/boards/", 0));
    out.push_str(&tab("topics", "Topics", TOPICS, 0));
    out.push_str(&tab("queue", "Queue", QUEUE, pending));
    out.push_str(&tab("reports", "Reports", "/vuuut/moderation/?source=forums", reports));
    out.push_str(&tab("members", "Members", MEMBERS, 0));
    if actor.role.is_admin() {
        out.push_str(&tab("settings", "Settings", "/vuuut/forums/settings/", 0));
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
        Some(p) => format!(
            r#"<span class="cm-av cm-av-init">{}</span>"#,
            esc(&vuuut_core::community::initials(&p.display_name))
        ),
        None => r#"<span class="cm-av cm-av-init">?</span>"#.to_string(),
    }
}

fn when(t: &str) -> String {
    repo::parse_time(t).map(|d| ago(d, Utc::now())).unwrap_or_default()
}

fn small_form(action: &str, fields: &[(&str, &str)], label: &str, style: &str, confirm: &str) -> String {
    format!(
        r#"<form method="post" action="{action}"{c}>{f}<button class="btn {style} small" type="submit">{label}</button></form>"#,
        c = if confirm.is_empty() { String::new() } else { format!(r#" data-confirm="{}""#, esc(confirm)) },
        f = fields
            .iter()
            .map(|(k, v)| format!(r#"<input type="hidden" name="{k}" value="{}">"#, esc(v)))
            .collect::<String>(),
    )
}

/// Where an action returns: one of this tool's pages, else `fallback`.
pub(crate) fn safe_back(back: &str, fallback: &str) -> String {
    if (back.starts_with("/vuuut/forums/") || back.starts_with("/vuuut/moderation/"))
        && !back.contains("//")
        && !back.contains('\\')
        && !back.contains('"')
        && !back.contains('<')
    {
        back.to_string()
    } else {
        fallback.to_string()
    }
}

/// One post in a staff list, with its actions.
pub(crate) fn post_row(
    s: &Settings,
    p: &repo::Post,
    author: Option<&repo::Profile>,
    topic: Option<&repo::Topic>,
    back: &str,
) -> String {
    let act = |action: &str, label: &str, style: &str, confirm: &str| {
        small_form(
            &format!("/vuuut/forums/posts/{}/", esc(&p.id)),
            &[("action", action), ("back", back)],
            label,
            style,
            confirm,
        )
    };
    let mut actions = Vec::new();
    match p.status.as_str() {
        "pending" => {
            actions.push(act("approve", "Approve", "tonal", ""));
            actions.push(act("hide", "Reject", "text", ""));
        }
        "hidden" => actions.push(act("restore", "Restore", "tonal", "")),
        _ => actions.push(act("hide", "Hide", "text", "")),
    }
    actions.push(act(
        "delete",
        "Delete",
        "text danger",
        if p.number == 1 {
            "Delete this topic?|It is the opening post, so the whole topic and its replies go."
        } else {
            "Delete this post for good?"
        },
    ));
    let (chip, label) = match p.status.as_str() {
        "pending" => ("scheduled", "Awaiting approval"),
        "hidden" => ("error", "Hidden"),
        _ => ("published", "Published"),
    };
    format!(
        r#"<div class="row dr-listing cm-post">{av}<div class="body"><span class="title">{name} <span class="muted">@{handle}</span> <span class="chip {chip}">{label}</span>{kind}</span>
<span class="detail">in <b>{topic}</b> · {when} · ♥ {likes}</span><span class="cm-body">{body}</span><span class="detail"><a href="{view}" target="_blank" rel="noopener">View on the board</a></span></div>
<div class="trailing dr-actions">{actions}</div></div>"#,
        av = avatar(author),
        name = esc(author.map(|a| a.display_name.as_str()).unwrap_or("Former member")),
        handle = esc(author.map(|a| a.username.as_str()).unwrap_or("")),
        kind = if p.number == 1 { r#" <span class="chip tonal">New topic</span>"# } else { "" },
        topic = esc(topic.map(|t| t.title.as_str()).unwrap_or("a deleted topic")),
        when = esc(&when(&p.created_at)),
        likes = p.like_count,
        body = esc(&rules::excerpt(&p.body, 320)),
        view = public_href(s, &format!("/forums/p/{}/", p.id)),
        actions = actions.join(""),
    )
}

/// Authors and topics for a list of posts.
pub(crate) async fn names_for(
    state: &AppState,
    posts: &[repo::Post],
) -> (HashMap<String, repo::Profile>, HashMap<String, repo::Topic>) {
    let ids: Vec<String> = posts.iter().map(|p| p.member_id.clone()).collect();
    let tids: Vec<String> = posts.iter().map(|p| p.topic_id.clone()).collect();
    (repo::profiles_by_ids(&state.db, &ids).await, repo::topics_by_ids(&state.db, &tids).await)
}

fn pager(base: &str, page_n: i64, total: i64, per: i64) -> String {
    if total <= per {
        return String::new();
    }
    let last = rules::pages(total, per);
    let j = if base.contains('?') { "&amp;" } else { "?" };
    format!(
        r#"<div class="ev-pager">{}<span class="muted">Page {page_n} of {last}</span>{}</div>"#,
        if page_n > 1 {
            format!(r#"<a class="btn text small" href="{base}{j}page={}">← Newer</a>"#, page_n - 1)
        } else {
            String::new()
        },
        if page_n < last {
            format!(r#"<a class="btn text small" href="{base}{j}page={}">Older →</a>"#, page_n + 1)
        } else {
            String::new()
        },
    )
}

// ---------------------------------------------------------------------------
// Overview
// ---------------------------------------------------------------------------

pub(crate) async fn forums_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = forum_settings(&state);
    let st = repo::stats(&state.db).await;
    let live = if s.enabled {
        format!(
            r#"<div class="card padded dr-live rise" style="--i:2"><span class="ic tint-green">{ic}</span><div><b>Your forums are open</b>
<p class="muted">At <a href="{href}" target="_blank" rel="noopener">{site}{path}</a> · {who} · {mod_}.</p></div></div>"#,
            ic = svg("globe"),
            href = public_href(&s, "/forums/"),
            site = esc(state.site_url().trim_end_matches('/')),
            path = esc(&s.paths.public_path("/forums/")),
            who = if s.visibility == "members" {
                "readable by signed-in members"
            } else {
                "public forums readable by everyone"
            },
            mod_ = esc(&s.moderation.label().to_lowercase()),
        )
    } else {
        format!(
            r#"<div class="card padded dr-live dr-off rise" style="--i:2"><span class="ic tint-amber">{ic}</span><div><b>Your forums are not open yet.</b>
<p class="muted">Set up categories and forums under Structure, then switch the board on in Settings. Members sign in with their site account.</p></div>{btn}</div>"#,
            ic = svg("hide"),
            btn = if actor.role.is_admin() {
                format!(r#"<a class="btn" href="/vuuut/forums/settings/">{} Settings</a>"#, svg("settings"))
            } else {
                String::new()
            },
        )
    };
    let empty = if st.forums == 0 {
        format!(
            r#"<div class="card padded lm-empty rise" style="--i:3"><span class="ic tint-blue">{ic}</span><h3>Start your discussion board</h3>
<p class="muted">Categories and forums, topics and threaded replies in Markdown, Q&amp;A with accepted answers, likes, mentions, watching, unread tracking, ranks and moderation — on your own site, for your members. Load a sample board to see it working, then keep or remove it.</p>
<div class="lm-empty-actions">{sample}<a class="btn tonal" href="/vuuut/forums/boards/new/?kind=category">{add} New category</a><a class="btn tonal" href="/vuuut/forums/boards/new/">{add} New forum</a></div></div>"#,
            ic = svg("forum"),
            add = svg("add"),
            sample = if actor.role.is_admin() {
                format!(
                    r#"<form method="post" action="/vuuut/forums/sample/"><button class="btn" type="submit">{} Load a sample board</button></form>"#,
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
            v.push(format!(r#"<a class="row dr-listing" href="{QUEUE}"><span class="ic tint-amber">{}</span><div class="body"><span class="title">{} awaiting approval</span><span class="detail">Held by your moderation settings</span></div></a>"#, svg("check"), countable(st.pending, "post")));
        }
        if st.open_reports > 0 {
            v.push(format!(r#"<a class="row dr-listing" href="/vuuut/moderation/?source=forums"><span class="ic tint-red">{}</span><div class="body"><span class="title">{} to review</span><span class="detail">Flagged by members</span></div></a>"#, svg("flag"), countable(st.open_reports, "report")));
        }
        if st.unanswered > 0 {
            v.push(format!(r#"<a class="row dr-listing" href="{}" target="_blank" rel="noopener"><span class="ic tint-blue">{}</span><div class="body"><span class="title">{} without a reply</span><span class="detail">A friendly first answer keeps people coming back</span></div></a>"#, public_href(&s, "/forums/latest/?view=unanswered"), svg("comment"), countable(st.unanswered, "topic")));
        }
        if v.is_empty() {
            r#"<div class="card padded"><p class="muted" style="margin:0">Nothing needs you right now.</p></div>"#
                .to_string()
        } else {
            format!(r#"<div class="card rows">{}</div>"#, v.join(""))
        }
    };
    let (recent, _) = repo::topics(
        &state.db,
        &repo::TopicQuery { status: Some("any"), order: "latest", limit: 7, ..Default::default() },
    )
    .await;
    let tree = repo::all_forums(&state.db).await;
    let people: Vec<String> = recent.iter().filter_map(|t| t.last_member_id.clone()).collect();
    let people = repo::profiles_by_ids(&state.db, &people).await;
    let recent_html = if recent.is_empty() {
        r#"<div class="card padded"><p class="muted" style="margin:0">No topics yet.</p></div>"#.to_string()
    } else {
        format!(r#"<div class="card rows">{}</div>"#, recent.iter().map(|t| {
            let last = t.last_member_id.as_ref().and_then(|m| people.get(m));
            format!(
                r#"<a class="row dr-listing" href="{u}" target="_blank" rel="noopener">{av}<div class="body"><span class="title">{title}{chip}</span><span class="detail">{forum} · {r} · last post {w} by {who}</span></div></a>"#,
                u = public_href(&s, &format!("/forums/t/{}/", t.slug)),
                av = avatar(last),
                title = esc(&t.title),
                chip = match t.status.as_str() { "pending" => r#" <span class="chip scheduled">Awaiting approval</span>"#, "hidden" => r#" <span class="chip error">Hidden</span>"#, _ => "" },
                forum = esc(tree.iter().find(|f| f.id == t.forum_id).map(|f| f.name.as_str()).unwrap_or("")),
                r = countable(t.reply_count, "reply"),
                w = esc(&when(&t.last_post_at)),
                who = esc(last.map(|p| p.display_name.as_str()).unwrap_or("a former member")),
            )
        }).collect::<String>())
    };
    let mut busiest: Vec<&repo::Forum> = tree.iter().filter(|f| !f.is_category()).collect();
    busiest.sort_by(|a, b| b.post_count.cmp(&a.post_count));
    let top_html = if busiest.is_empty() {
        r#"<div class="card padded"><p class="muted" style="margin:0">No forums yet.</p></div>"#.to_string()
    } else {
        format!(r#"<div class="card rows">{}</div>"#, busiest.iter().take(5).map(|f| format!(
            r#"<a class="row dr-listing" href="/vuuut/forums/boards/{id}/"><span class="ic tint-{t}">{ic}</span><div class="body"><span class="title">{n}</span><span class="detail">{tc} · {pc}</span></div></a>"#,
            id = esc(&f.id), t = esc(&f.tint), ic = if f.icon.is_empty() { svg("forum").to_string() } else { esc(&f.icon) }, n = esc(&f.name), tc = countable(f.topic_count, "topic"), pc = countable(f.post_count, "post"),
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
        r#"<div class="card padded lm-chart-card"><div class="lm-chart-head"><b>{made}</b><span class="muted">posts in the last 30 days</span></div><div class="lm-chart">{}</div></div>"#,
        days.iter()
            .map(|(d, v)| format!(
                r#"<span title="{d}: {v}" style="--h:{}%"></span>"#,
                (v * 100 / peak).max(if *v > 0 { 6 } else { 2 })
            ))
            .collect::<String>()
    );
    page_for_role(
        actor.role,
        "Forums & Discussion Boards",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}{live}{empty}
<div class="dr-tiles rise" style="--i:3">{a}{b}{c}{d}{e}</div>
<div class="lm-overview rise" style="--i:4"><div><div class="section">Latest topics</div>{recent_html}</div>
<div><div class="section">Needs attention</div>{attention}<div class="section">Activity</div>{chart}<div class="section">Busiest forums</div>{top_html}</div></div>"#,
            head = crate::tools::tool_head("forums", None, &format!(
                r#"{view}<a class="btn" href="/vuuut/forums/boards/new/">{add} New forum</a>"#,
                view = if s.enabled { format!(r#"<a class="btn text" href="{}" target="_blank" rel="noopener">{} Open the board</a>"#, public_href(&s, "/forums/"), svg("open")) } else { String::new() },
                add = svg("add"),
            )),
            tabs = tabs_for(&state, "overview", &actor).await,
            banner = flash_banner(&q),
            a = tile("Topics", &st.topics.to_string(), &format!("{} new in 30 days", st.topics_30d), Some(TOPICS), "forum", "blue"),
            b = tile("Posts", &st.posts.to_string(), &format!("{} in 30 days", st.posts_30d), Some(QUEUE), "comment", "purple"),
            c = tile("Members", &st.members.to_string(), &format!("{} active this week", st.active_7d), Some(MEMBERS), "group", "green"),
            d = tile("Forums", &st.forums.to_string(), "Across your categories", Some("/vuuut/forums/boards/"), "folder", "teal"),
            e = tile("Unanswered", &st.unanswered.to_string(), "Topics waiting for a reply", None, "trending", "amber"),
        ),
        true,
    )
    .into_response()
}

// ---------------------------------------------------------------------------
// Topics
// ---------------------------------------------------------------------------

pub(crate) async fn topics_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = forum_settings(&state);
    let tree = repo::all_forums(&state.db).await;
    let status = match q.get("status").map(String::as_str) {
        Some(v @ ("published" | "pending" | "hidden")) => v,
        _ => "any",
    };
    let forum = q.get("forum").filter(|f| tree.iter().any(|x| &x.id == *f)).cloned();
    let search = vuuut_core::directory::clean(q.get("q").map(String::as_str).unwrap_or(""), 80);
    let page_n = q.get("page").and_then(|p| p.parse::<i64>().ok()).unwrap_or(1).clamp(1, 10_000);
    let (topics, total) = repo::topics(
        &state.db,
        &repo::TopicQuery {
            status: Some(status),
            forum_id: forum.as_deref(),
            search: Some(&search),
            order: "latest",
            limit: 40,
            offset: (page_n - 1) * 40,
            ..Default::default()
        },
    )
    .await;
    let ids: Vec<String> = topics.iter().map(|t| t.member_id.clone()).collect();
    let people = repo::profiles_by_ids(&state.db, &ids).await;
    let base = format!(
        "{TOPICS}?status={status}&amp;forum={}&amp;q={}",
        esc(forum.as_deref().unwrap_or("")),
        vuuut_core::social_media::encode(&search)
    );
    let back = format!("{}&page={page_n}", base.replace("&amp;", "&"));
    let rows: String = topics.iter().map(|t| {
        let a = people.get(&t.member_id);
        let act = |action: &str, label: &str, style: &str, confirm: &str| small_form(&format!("{TOPICS}{}/", esc(&t.id)), &[("action", action), ("back", &back)], label, style, confirm);
        let mut acts = Vec::new();
        match t.status.as_str() {
            "pending" => acts.push(act("approve", "Approve", "tonal", "")),
            "hidden" => acts.push(act("approve", "Restore", "tonal", "")),
            _ => {
                acts.push(if t.sticky > 0 { act("unpin", "Unpin", "text", "") } else { act("pin", "Pin", "text", "") });
                acts.push(if t.locked != 0 { act("open", "Reopen", "text", "") } else { act("close", "Close", "text", "") });
                acts.push(act("hide", "Hide", "text", ""));
            }
        }
        acts.push(act("delete", "Delete", "text danger", "Delete this topic?|Every reply, like and bookmark in it goes too."));
        format!(
            r#"<div class="row dr-listing">{av}<div class="body"><span class="title"><a href="{u}" target="_blank" rel="noopener">{title}</a>{chips}</span>
<span class="detail">{forum} · by {who} · {created} · {r} · {v} · last post {last}</span></div><div class="trailing dr-actions">{acts}</div></div>"#,
            av = avatar(a),
            u = public_href(&s, &format!("/forums/t/{}/", t.slug)),
            title = esc(&t.title),
            chips = format!(
                "{}{}{}{}{}",
                match t.status.as_str() { "pending" => r#" <span class="chip scheduled">Awaiting approval</span>"#, "hidden" => r#" <span class="chip error">Hidden</span>"#, _ => "" },
                if t.sticky == 2 { r#" <span class="chip published">Announcement</span>"# } else if t.sticky == 1 { r#" <span class="chip tonal">Pinned</span>"# } else { "" },
                if t.locked != 0 { r#" <span class="chip draft">Closed</span>"# } else { "" },
                if t.solved_post_id.is_some() { r#" <span class="chip published">Solved</span>"# } else { "" },
                "",
            ),
            forum = esc(tree.iter().find(|f| f.id == t.forum_id).map(|f| f.name.as_str()).unwrap_or("")),
            who = esc(a.map(|a| a.display_name.as_str()).unwrap_or("a former member")),
            created = esc(&when(&t.created_at)),
            r = countable(t.reply_count, "reply"),
            v = countable(t.view_count, "view"),
            last = esc(&when(&t.last_post_at)),
            acts = acts.join(""),
        )
    }).collect();
    let seg = |k: &str, l: &str| {
        format!(
            r#"<a class="seg{on}" href="{TOPICS}?status={k}&amp;forum={f}">{l}</a>"#,
            on = if k == status { " on" } else { "" },
            f = esc(forum.as_deref().unwrap_or(""))
        )
    };
    let forum_opts: String = tree
        .iter()
        .filter(|f| !f.is_category())
        .map(|f| {
            format!(
                r#"<option value="{}"{}>{}</option>"#,
                esc(&f.id),
                if forum.as_deref() == Some(f.id.as_str()) { " selected" } else { "" },
                esc(&f.name)
            )
        })
        .collect();
    page_for_role(
        actor.role,
        "Forum topics",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}
<div class="ev-toolbar rise" style="--i:2"><div class="seg-bar">{a}{b}{c}{d}</div>
<form class="ev-search" method="get" action="{TOPICS}" style="display:flex;gap:8px"><input type="hidden" name="status" value="{status}"><label class="field fixed" style="margin:0;min-width:180px"><select name="forum" onchange="this.form.submit()"><option value="">All forums</option>{forum_opts}</select>{SELECT_CARET}</label>
<label class="field" style="margin:0"><input name="q" value="{qv}" placeholder=" " maxlength="80"><span>Search titles</span></label></form></div>
<p class="muted dr-lead">{count}</p><div class="rise" style="--i:3">{list}</div>{pager}"#,
            head = crate::tools::tool_head_back("forums", BASE, None, ""),
            tabs = tabs_for(&state, "topics", &actor).await,
            banner = flash_banner(&q),
            a = seg("any", "All"),
            b = seg("published", "Published"),
            c = seg("pending", "Awaiting approval"),
            d = seg("hidden", "Hidden"),
            qv = esc(&search),
            count = esc(&countable(total, "topic")),
            list = if rows.is_empty() { r#"<div class="card padded"><p class="muted" style="margin:0">No topics here.</p></div>"#.to_string() } else { format!(r#"<div class="card rows">{rows}</div>"#) },
            pager = pager(&base, page_n, total, 40),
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
    title: String,
}

pub(crate) async fn topic_action(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<ActionForm>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let back = safe_back(&f.back, TOPICS);
    let Some(t) = (if vuuut_core::ids::is_objectid(&id) { repo::find_topic(&state.db, &id).await } else { None })
    else {
        return flash_to(&back, "error", "That topic could not be found.");
    };
    let r = match f.action.as_str() {
        "approve" => match t.first_post_id.as_ref() {
            Some(p) => match repo::find_post(&state.db, p).await {
                Some(post) => vuuut_api::forums::approve(&state, &post).await.map(|_| "Published."),
                None => Err(String::new()),
            },
            None => Err(String::new()),
        },
        "hide" => repo::set_topic_status(&state.db, &t.id, "hidden")
            .await
            .map(|_| "Hidden from the board.")
            .map_err(|_| String::new()),
        "pin" => repo::set_topic_flags(&state.db, &t.id, 1, t.locked != 0)
            .await
            .map(|_| "Pinned.")
            .map_err(|_| String::new()),
        "unpin" => repo::set_topic_flags(&state.db, &t.id, 0, t.locked != 0)
            .await
            .map(|_| "Unpinned.")
            .map_err(|_| String::new()),
        "close" => repo::set_topic_flags(&state.db, &t.id, t.sticky, true)
            .await
            .map(|_| "Closed to new replies.")
            .map_err(|_| String::new()),
        "open" => repo::set_topic_flags(&state.db, &t.id, t.sticky, false)
            .await
            .map(|_| "Reopened.")
            .map_err(|_| String::new()),
        "delete" => repo::delete_topic(&state.db, &t.id).await.map(|_| "Deleted.").map_err(|_| String::new()),
        _ => Err("Unknown action.".to_string()),
    };
    match r {
        Ok(m) => flash_to(&back, "ok", m),
        Err(m) => flash_to(&back, "error", if m.is_empty() { "That did not work." } else { &m }),
    }
}

// ---------------------------------------------------------------------------
// Queue: posts by status
// ---------------------------------------------------------------------------

pub(crate) async fn queue_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = forum_settings(&state);
    let status = match q.get("status").map(String::as_str) {
        Some(v @ ("hidden" | "published" | "all")) => v,
        _ => "pending",
    };
    let search = vuuut_core::directory::clean(q.get("q").map(String::as_str).unwrap_or(""), 80);
    let page_n = q.get("page").and_then(|p| p.parse::<i64>().ok()).unwrap_or(1).clamp(1, 10_000);
    let (posts, total) =
        repo::admin_posts(&state.db, Some(status).filter(|s| *s != "all"), Some(&search), 40, (page_n - 1) * 40).await;
    let (people, topics) = names_for(&state, &posts).await;
    let base = format!("{QUEUE}?status={status}&amp;q={}", vuuut_core::social_media::encode(&search));
    let back = format!("{}&page={page_n}", base.replace("&amp;", "&"));
    let seg = |k: &str, l: &str| {
        format!(r#"<a class="seg{on}" href="{QUEUE}?status={k}">{l}</a>"#, on = if k == status { " on" } else { "" })
    };
    page_for_role(
        actor.role,
        "Forum queue",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}
<div class="ev-toolbar rise" style="--i:2"><div class="seg-bar">{a}{b}{c}{d}</div>
<form class="ev-search" method="get" action="{QUEUE}"><input type="hidden" name="status" value="{status}"><label class="field" style="margin:0"><input name="q" value="{qv}" placeholder=" " maxlength="80"><span>Search posts</span></label></form></div>
<p class="muted dr-lead">{count}{hint}</p><div class="rise" style="--i:3">{list}</div>{pager}"#,
            head = crate::tools::tool_head_back("forums", BASE, None, ""),
            tabs = tabs_for(&state, "queue", &actor).await,
            banner = flash_banner(&q),
            a = seg("pending", "Awaiting approval"),
            b = seg("hidden", "Hidden"),
            c = seg("published", "Published"),
            d = seg("all", "All posts"),
            qv = esc(&search),
            count = esc(&countable(total, "post")),
            hint = if status == "pending" { ". Approving publishes the post and sends its notifications." } else { "." },
            list = if posts.is_empty() { r#"<div class="card padded"><p class="muted" style="margin:0">Nothing waiting. 🎉</p></div>"#.to_string() } else { format!(r#"<div class="card rows">{}</div>"#, posts.iter().map(|p| post_row(&s, p, people.get(&p.member_id), topics.get(&p.topic_id), &back)).collect::<String>()) },
            pager = pager(&base, page_n, total, 40),
        ),
        true,
    )
    .into_response()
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
    let back = safe_back(&f.back, QUEUE);
    let Some(p) = (if vuuut_core::ids::is_objectid(&id) { repo::find_post(&state.db, &id).await } else { None }) else {
        return flash_to(&back, "error", "That post could not be found.");
    };
    let r = match f.action.as_str() {
        "approve" => vuuut_api::forums::approve(&state, &p).await.map(|_| "Approved and published."),
        "hide" => repo::set_post_status(&state.db, &p.id, "hidden")
            .await
            .map(|_| "Hidden from the board.")
            .map_err(|_| String::new()),
        "restore" => {
            repo::set_post_status(&state.db, &p.id, "published").await.map(|_| "Restored.").map_err(|_| String::new())
        }
        "delete" => repo::delete_post(&state.db, &p.id)
            .await
            .map(|_| if p.number == 1 { "Topic deleted." } else { "Deleted." })
            .map_err(|_| String::new()),
        _ => Err("Unknown action.".to_string()),
    };
    if matches!(f.action.as_str(), "hide" | "delete") {
        let _ = repo::close_reports(
            &state.db,
            &p.id,
            "resolved",
            if f.action == "hide" { "Post hidden" } else { "Post deleted" },
        )
        .await;
    }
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
    let s = forum_settings(&state);
    let search = vuuut_core::directory::clean(q.get("q").map(String::as_str).unwrap_or(""), 80);
    let filter = match q.get("filter").map(String::as_str) {
        Some(v @ ("moderators" | "suspended")) => v,
        _ => "",
    };
    let page_n = q.get("page").and_then(|p| p.parse::<i64>().ok()).unwrap_or(1).clamp(1, 10_000);
    let (list, total) = repo::profiles(
        &state.db,
        &repo::Browse {
            search: Some(&search),
            order: "new",
            status: (filter == "suspended").then_some("suspended"),
            role: (filter == "moderators").then_some("moderator"),
            limit: 50,
            offset: (page_n - 1) * 50,
        },
    )
    .await;
    let rows: String = list.iter().map(|p| {
        let action = format!("{MEMBERS}{}/", esc(&p.member_id));
        let title_form = format!(
            r#"<form method="post" action="{action}" class="fo-title-form"><input type="hidden" name="action" value="title"><input name="title" value="{t}" maxlength="40" placeholder="Custom title" aria-label="Custom title"><button class="btn text small" type="submit">Set</button></form>"#,
            t = esc(&p.title),
        );
        format!(
            r#"<div class="row dr-listing">{av}<div class="body"><span class="title">{n} <span class="muted">@{h}</span>{m}{susp}</span>
<span class="detail">{rank} · joined {joined} · seen {seen} · {tc} · {pc} · {lc} · {sc}</span>{title_form}</div>
<div class="trailing dr-actions"><a class="btn text small" href="{view}" target="_blank" rel="noopener">{open}</a><a class="btn text small" href="/vuuut/members/{id}/">Member</a>{modr}{toggle}</div></div>"#,
            av = avatar(Some(p)),
            n = esc(&p.display_name),
            h = esc(&p.username),
            m = if p.moderator() { r#" <span class="chip published">Moderator</span>"# } else { "" },
            susp = if p.active() { "" } else { r#" <span class="chip error">Suspended</span>"# },
            rank = esc(rules::rank(p.post_count)),
            joined = esc(&repo::parse_time(&p.created_at).map(|d| d.format("%-d %b %Y").to_string()).unwrap_or_default()),
            seen = esc(&p.last_seen_at.as_deref().map(when).unwrap_or_else(|| "never".into())),
            tc = countable(p.topic_count, "topic"),
            pc = countable(p.post_count, "post"),
            lc = countable(p.likes_received, "like"),
            sc = countable(p.solutions, "solution"),
            view = public_href(&s, &format!("/forums/u/{}/", p.username)),
            open = svg("open"),
            id = esc(&p.member_id),
            modr = if p.moderator() { small_form(&action, &[("action", "unmod")], "Remove moderator", "text", "") } else { small_form(&action, &[("action", "mod")], "Make moderator", "text", &format!("Make @{} a moderator?|They can pin, close, move, hide and delete any topic or post, and approve held posts.", p.username)) },
            toggle = if p.active() { small_form(&action, &[("action", "suspend")], "Suspend", "text danger", &format!("Suspend @{}?|They can still read, but cannot post, like or report.", p.username)) } else { small_form(&action, &[("action", "restore")], "Restore", "tonal", "") },
        )
    }).collect();
    let seg = |k: &str, l: &str| {
        format!(r#"<a class="seg{on}" href="{MEMBERS}?filter={k}">{l}</a>"#, on = if k == filter { " on" } else { "" })
    };
    page_for_role(
        actor.role,
        "Forum members",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}
<div class="ev-toolbar rise" style="--i:2"><div class="seg-bar">{a}{b}{c}</div>
<form class="ev-search" method="get" action="{MEMBERS}"><input type="hidden" name="filter" value="{filter}"><label class="field" style="margin:0"><input name="q" value="{qv}" placeholder=" " maxlength="80"><span>Name or @username</span></label></form></div>
<p class="muted dr-lead">{count}. A forum profile is made the first time a member posts; their sign-in and plan are in Members.</p><div class="rise" style="--i:3">{list}</div>{pager}"#,
            head = crate::tools::tool_head_back("forums", BASE, None, ""),
            tabs = tabs_for(&state, "members", &actor).await,
            banner = flash_banner(&q),
            a = seg("", "Everyone"),
            b = seg("moderators", "Moderators"),
            c = seg("suspended", "Suspended"),
            qv = esc(&search),
            count = esc(&countable(total, "forum member")),
            list = if rows.is_empty() { r#"<div class="card padded"><p class="muted" style="margin:0">Nobody here yet.</p></div>"#.to_string() } else { format!(r#"<div class="card rows">{rows}</div>"#) },
            pager = pager(&format!("{MEMBERS}?filter={filter}&amp;q={}", vuuut_core::social_media::encode(&search)), page_n, total, 50),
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
    let back = safe_back(&f.back, MEMBERS);
    let Some(p) = (if vuuut_core::ids::is_objectid(&id) { repo::profile(&state.db, &id).await } else { None }) else {
        return flash_to(&back, "error", "That member could not be found.");
    };
    let r = match f.action.as_str() {
        "suspend" => repo::set_profile_status(&state.db, &id, "suspended")
            .await
            .map(|_| format!("@{} is suspended.", p.username)),
        "restore" => {
            repo::set_profile_status(&state.db, &id, "active").await.map(|_| format!("@{} can post again.", p.username))
        }
        "mod" => repo::set_profile_role(&state.db, &id, "moderator", &p.title)
            .await
            .map(|_| format!("@{} is now a moderator.", p.username)),
        "unmod" => repo::set_profile_role(&state.db, &id, "member", &p.title)
            .await
            .map(|_| format!("@{} is no longer a moderator.", p.username)),
        "title" => repo::set_profile_role(&state.db, &id, &p.role, &vuuut_core::directory::clean(&f.title, 40))
            .await
            .map(|_| format!("Title saved for @{}.", p.username)),
        _ => return flash_to(&back, "error", "Unknown action."),
    };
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
        assert_eq!(safe_back("/vuuut/forums/queue/?status=pending", QUEUE), "/vuuut/forums/queue/?status=pending");
        for bad in ["https://evil.example/", "//evil", "/vuuut/members/", "/vuuut/forums//x", "/vuuut/forums/\"><b>"] {
            assert_eq!(safe_back(bad, QUEUE), QUEUE, "{bad}");
        }
        let p = repo::Post {
            id: "a".repeat(24),
            number: 2,
            body: "<script>alert(1)</script>".into(),
            status: "published".into(),
            created_at: "2026-01-01 00:00:00".into(),
            ..Default::default()
        };
        let a = repo::Profile { username: "h".into(), display_name: "<b>x</b>".into(), ..Default::default() };
        let html = post_row(&Settings::default(), &p, Some(&a), None, QUEUE);
        assert!(!html.contains("<script>") && !html.contains("<b>x</b>"));
    }
}
