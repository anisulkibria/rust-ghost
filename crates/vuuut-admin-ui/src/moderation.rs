//! Tools → Moderation & Reports: one queue for what readers report.
//!
//! The rules and queries are [`vuuut_db::repos::moderation`]. Before 0081
//! the Forums and Social Networking each had a Reports tab and reported
//! comments were a filter in Comments; now they are one list, newest first,
//! with the thing itself and its actions beside each report:
//!
//! * a forum or network **post** — Hide, Delete, or suspend its author
//!   (the apps' own actions, which come back here and close every open
//!   report about the post);
//! * a network **member** — Suspend;
//! * a **comment** — Hide or Show; administrators only, as in Comments.
//!
//! "Dismiss" closes a report without acting, "Mark handled" after acting
//! elsewhere. Nothing here owns the content.

use super::*;
use crate::reviews::{flash_to, guard, tile, usage_card_titled};
use vuuut_db::repos::moderation::{self as repo, SOURCES, STATUSES};
use vuuut_db::repos::{community as nets, forums};

pub(crate) const BASE: &str = "/vuuut/moderation/";

fn ago(t: &str) -> String {
    nets::parse_time(t).map(|d| vuuut_core::community::ago(d, chrono::Utc::now())).unwrap_or_default()
}

fn plain(html: &str, n: usize) -> String {
    let text = vuuut_core::content_import::strip_tags(html);
    crate::community::excerpt(&text, n)
}

/// Whether this viewer moderates comments: what the Comments tool allows
/// them (administrators always; anyone the Owner granted Comments, like the
/// "Community moderator" role). `write` asks for Edit rather than View.
fn comments_allowed(state: &AppState, actor: &Actor, write: bool) -> bool {
    use crate::permissions::{access_to, grants_for, Family, Resource};
    use vuuut_core::permissions::Access;
    if actor.role.is_admin() {
        return true;
    }
    let a = access_to(&grants_for(state, actor.role), &Resource::One(Family::Tool, "comments".to_string()));
    if write {
        a >= Access::Edit
    } else {
        a >= Access::View
    }
}

fn qs(source: &str, status: &str) -> String {
    let mut parts = Vec::new();
    if !source.is_empty() {
        parts.push(format!("source={source}"));
    }
    if status != "open" {
        parts.push(format!("status={status}"));
    }
    if parts.is_empty() {
        BASE.to_string()
    } else {
        format!("{BASE}?{}", parts.join("&"))
    }
}

pub(crate) async fn moderation_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let admin = comments_allowed(&state, &actor, false);
    let status = q.get("status").map(String::as_str).filter(|s| STATUSES.iter().any(|(k, _)| k == s)).unwrap_or("open");
    let source = q
        .get("source")
        .map(String::as_str)
        .filter(|s| SOURCES.iter().any(|(k, _)| k == s) && (admin || *s != "comments"))
        .unwrap_or("");
    let list = repo::queue(&state.db, status, if source.is_empty() { None } else { Some(source) }, admin).await;
    let (n_forums, n_nets, n_comments) = repo::open_counts(&state.db).await;
    let n_comments = if admin { n_comments } else { 0 };
    let here = qs(source, status);

    // What each report is about, fetched once.
    let mut f_posts = HashMap::new();
    let mut n_posts = HashMap::new();
    let mut f_people: Vec<String> = Vec::new();
    let mut n_people: Vec<String> = Vec::new();
    let mut member_ids: Vec<String> = Vec::new();
    for i in &list {
        match (i.source, i.target_kind.as_str()) {
            ("forums", _) => {
                f_people.extend(i.reporters.iter().cloned());
                if let Some(p) = forums::find_post(&state.db, &i.target_id).await {
                    f_people.push(p.member_id.clone());
                    f_posts.insert(i.target_id.clone(), p);
                }
            }
            ("networks", "post") => {
                n_people.extend(i.reporters.iter().cloned());
                if let Some(p) = nets::find_post(&state.db, &i.target_id).await {
                    n_people.push(p.member_id.clone());
                    n_posts.insert(i.target_id.clone(), p);
                }
            }
            ("networks", _) => {
                n_people.extend(i.reporters.iter().cloned());
                n_people.push(i.target_id.clone());
            }
            _ => member_ids.extend(i.reporters.iter().cloned()),
        }
    }
    let f_profiles = forums::profiles_by_ids(&state.db, &f_people).await;
    let topic_ids: Vec<String> = f_posts.values().map(|p: &forums::Post| p.topic_id.clone()).collect();
    let topics = forums::topics_by_ids(&state.db, &topic_ids).await;
    let n_profiles = nets::profiles_by_ids(&state.db, &n_people).await;
    let names = repo::member_names(&state.db, &member_ids).await;
    let fs = crate::forums::forum_settings(&state);
    let ns = crate::community::community_settings(&state);

    let mut cards = String::new();
    for i in &list {
        let (who, what, acts) = match i.source {
            "forums" => {
                let who = i
                    .reporters
                    .first()
                    .and_then(|r| f_profiles.get(r))
                    .map(|p| p.display_name.clone())
                    .unwrap_or_else(|| "a former member".into());
                match f_posts.get(&i.target_id) {
                    Some(p) => {
                        let author = f_profiles.get(&p.member_id);
                        let suspend = author.filter(|a| a.active()).map(|a| format!(
                            r#"<form method="post" action="/vuuut/forums/members/{}/" data-confirm="Suspend @{}?|They can still read, but cannot post, like or report."><input type="hidden" name="action" value="suspend"><input type="hidden" name="back" value="{}"><button class="btn text small" type="submit">Suspend the author</button></form>"#,
                            esc(&a.member_id), esc(&a.username), esc(&here),
                        )).unwrap_or_default();
                        (who, crate::forums::post_row(&fs, p, author, topics.get(&p.topic_id), &here), suspend)
                    }
                    None => {
                        (who, r#"<p class="muted">The post has since been deleted.</p>"#.to_string(), String::new())
                    }
                }
            }
            "networks" => {
                let who = i
                    .reporters
                    .first()
                    .and_then(|r| n_profiles.get(r))
                    .map(|p| p.display_name.clone())
                    .unwrap_or_else(|| "a former member".into());
                if i.target_kind == "post" {
                    match n_posts.get(&i.target_id) {
                        Some(p) => (
                            who,
                            crate::community::post_row(&ns, p, n_profiles.get(&p.member_id), None, &here),
                            String::new(),
                        ),
                        None => {
                            (who, r#"<p class="muted">The post has since been deleted.</p>"#.to_string(), String::new())
                        }
                    }
                } else {
                    match n_profiles.get(&i.target_id) {
                        Some(p) => (
                            who,
                            format!(
                                r#"<div class="row dr-listing">{av}<div class="body"><span class="title">{n} <span class="muted">@{h}</span></span><span class="detail">A member, reported as a person</span></div></div>"#,
                                av = crate::community::avatar(Some(p)),
                                n = esc(&p.display_name),
                                h = esc(&p.handle),
                            ),
                            if p.status == "active" {
                                format!(
                                    r#"<form method="post" action="/vuuut/networks/members/{}/" data-confirm="Suspend @{}?"><input type="hidden" name="action" value="suspend"><input type="hidden" name="back" value="{}"><button class="btn tonal small" type="submit">Suspend</button></form>"#,
                                    esc(&p.member_id),
                                    esc(&p.handle),
                                    esc(&here)
                                )
                            } else {
                                String::new()
                            },
                        ),
                        None => (
                            who,
                            r#"<p class="muted">That person has left the network.</p>"#.to_string(),
                            String::new(),
                        ),
                    }
                }
            }
            _ => {
                let mut by: Vec<String> = i.reporters.iter().filter_map(|r| names.get(r).cloned()).collect();
                by.dedup();
                let who = match by.len() {
                    0 => "a reader".to_string(),
                    1 => by[0].clone(),
                    n => format!("{} and {} more", by[0], n - 1),
                };
                match repo::comment(&state.db, &i.target_id).await {
                    Some(c) => {
                        let hidden = c.status == "hidden";
                        (
                            who,
                            format!(
                                r#"<div class="row dr-listing"><span class="ic tint-blue">{ic}</span><div class="body"><span class="title">{author} <span class="chip {chip}">{state}</span></span><span class="detail">on <b>{post}</b> · {when}</span><span class="cm-body">{body}</span><span class="detail"><a href="/vuuut/comments/{id}/">Open in Comments</a></span></div></div>"#,
                                ic = svg("comment"),
                                author = esc(if c.member_name.is_empty() { &c.member_email } else { &c.member_name }),
                                chip = if hidden { "error" } else { "published" },
                                state = if hidden { "Hidden" } else { "Visible" },
                                post = esc(if c.post_title.is_empty() { "a deleted post" } else { &c.post_title }),
                                when = esc(&ago(&c.created_at)),
                                body = esc(&plain(&c.html, 320)),
                                id = esc(&c.id),
                            ),
                            format!(
                                r#"<form method="post" action="{BASE}comments/{id}/{verb}/"><input type="hidden" name="back" value="{b}"><button class="btn {style} small" type="submit">{label}</button></form>"#,
                                id = esc(&c.id),
                                verb = if hidden { "show" } else { "hide" },
                                b = esc(&here),
                                style = if hidden { "text" } else { "tonal" },
                                label = if hidden { "Show again" } else { "Hide comment" },
                            ),
                        )
                    }
                    None => {
                        (who, r#"<p class="muted">The comment has since been deleted.</p>"#.to_string(), String::new())
                    }
                }
            }
        };
        let close = if i.status == "open" {
            let form = |action: &str, label: &str| {
                format!(
                    r#"<form method="post" action="{BASE}{src}/{id}/"><input type="hidden" name="status" value="{action}"><input type="hidden" name="back" value="{b}"><button class="btn text small" type="submit">{label}</button></form>"#,
                    src = i.source,
                    id = esc(&i.id),
                    b = esc(&here),
                )
            };
            format!("{}{}", form("dismissed", "Dismiss"), form("resolved", "Mark handled"))
        } else {
            format!(
                r#"<span class="chip tonal">{}{}</span><form method="post" action="{BASE}{src}/{id}/"><input type="hidden" name="status" value="open"><input type="hidden" name="back" value="{b}"><button class="btn text small" type="submit">Reopen</button></form>"#,
                esc(STATUSES.iter().find(|(k, _)| *k == i.status).map(|(_, l)| *l).unwrap_or("")),
                if i.note.is_empty() { String::new() } else { format!(" · {}", esc(&i.note)) },
                src = i.source,
                id = esc(&i.id),
                b = esc(&here),
            )
        };
        cards.push_str(&format!(
            r#"<div class="card padded cm-report md-item md-{src}"><div class="cm-report-head"><span><span class="chip md-src">{label}</span> Reported by <b>{who}</b>{times} · {ago}</span>{reason}</div><div class="rows">{what}</div>
<div class="cm-report-acts">{acts}{close}</div></div>"#,
            src = i.source,
            label = esc(repo::source_label(i.source)),
            who = esc(&who),
            times = if i.reports() > 1 { format!(" · {} reports", i.reports()) } else { String::new() },
            ago = esc(&ago(&i.created_at)),
            reason = if i.reason.is_empty() {
                if i.source == "comments" { String::new() } else { r#"<span class="muted">No reason given</span>"#.to_string() }
            } else {
                format!("<blockquote>{}</blockquote>", esc(&i.reason))
            },
        ));
    }

    let seg = |label: &str, n: i64, href: String, on: bool| {
        format!(
            r#"<a class="seg{}" href="{}">{label}{}<span style="width:8px"></span></a>"#,
            if on { " on" } else { "" },
            esc(&href),
            if n > 0 { format!(r#" <span class="lm-badge">{n}</span>"#) } else { String::new() }
        )
    };
    let mut sources = seg("Everything", n_forums + n_nets + n_comments, qs("", status), source.is_empty());
    for (key, label, n) in [
        ("forums", "Forums", n_forums),
        ("networks", "Social Networking", n_nets),
        ("comments", "Comments", n_comments),
    ] {
        if key == "comments" && !admin {
            continue;
        }
        sources.push_str(&seg(label, n, qs(key, status), source == key));
    }
    let statuses: String = STATUSES.iter().map(|(k, l)| seg(l, 0, qs(source, k), *k == status)).collect();
    let total_open = n_forums + n_nets + n_comments;
    let in_app = crate::app_nav::mounted().is_some();
    let body = format!(
        r#"{head}{banner}{tiles}
{sources}
<nav class="seg-bar md-status rise" style="--i:3" aria-label="Status">{statuses}</nav>
<div class="cm-reports rise" style="--i:4">{cards}</div>{usage}"#,
        head = crate::tools::tool_head("moderation", None, ""),
        banner = flash_banner(&q),
        // Inside an app there is one source, and its number is on the bar.
        tiles = if in_app {
            String::new()
        } else {
            format!(
                r#"<div class="dr-tiles rise" style="--i:2">{}{}{}{}</div>"#,
                tile("Open reports", &total_open.to_string(), if total_open == 0 { "nothing waiting" } else { "waiting for a look" }, "flag", if total_open > 0 { "red" } else { "slate" }),
                tile("Forums", &n_forums.to_string(), "open", "forum", "blue"),
                tile("Social Networking", &n_nets.to_string(), "open", "group", "purple"),
                if admin { tile("Comments", &n_comments.to_string(), "open", "comment", "teal") } else { String::new() },
            )
        },
        sources = if in_app {
            String::new()
        } else {
            format!(r#"<nav class="seg-bar rise" style="--i:3" aria-label="Where">{sources}</nav>"#)
        },
        cards = if cards.is_empty() {
            format!(r#"<div class="card padded md-empty"><p class="muted" style="margin:0">{}</p></div>"#, if status == "open" { "Nothing reported. When a reader flags a forum post, a network post or member, or a comment, it lands here." } else { "Nothing here." })
        } else {
            cards
        },
        usage = usage_card_titled("How it works", &[
            ("Acting closes it", "Hiding or deleting a reported post, or hiding a comment, closes every open report about it.", String::new()),
            ("Dismiss", "Closes a report without acting. A new report about a dismissed comment opens it again.", String::new()),
            ("Who sees what", "Whoever has this tool moderates the Forums and Social Networking; comment reports need the Comments tool too (Settings → Permissions).", String::new()),
        ]),
    );
    page_for_role(actor.role, "Moderation & Reports", "moderation", Some(&actor.user), &body, true).into_response()
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(crate) struct MarkForm {
    status: String,
    back: String,
}

fn back_to(b: &str) -> String {
    if b.starts_with(BASE) && !b.contains("//") && !b.contains(['"', '<', '>', '\\']) {
        b.to_string()
    } else {
        BASE.to_string()
    }
}

pub(crate) async fn mark(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((source, id)): Path<(String, String)>,
    Form(f): Form<MarkForm>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, true).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let back = back_to(&f.back);
    if source == "comments" && !comments_allowed(&state, &actor, true) {
        return flash_to(&back, "error", "Comments are moderated by administrators.");
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(&back, "error", "That report could not be found.");
    }
    match repo::set(&state.db, &source, &id, &f.status, "").await {
        Ok(()) => flash_to(
            &back,
            "ok",
            match f.status.as_str() {
                "dismissed" => "Dismissed.",
                "resolved" => "Marked as handled.",
                _ => "Open again.",
            },
        ),
        Err(e) => flash_to(&back, "error", &e.message()),
    }
}

/// Hide or show a reported comment from the queue (Comments' own action,
/// returning here).
pub(crate) async fn comment_visibility(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, verb)): Path<(String, String)>,
    Form(f): Form<MarkForm>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, true).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let back = back_to(&f.back);
    if !comments_allowed(&state, &actor, true) {
        return flash_to(&back, "error", "Comments are moderated by administrators.");
    }
    let status = match verb.as_str() {
        "hide" => "hidden",
        "show" => "published",
        _ => return flash_to(&back, "error", "Unknown action."),
    };
    match vuuut_db::repos::comments::find_raw(&state.db, &id).await {
        Ok(Some(c)) if c.status == "deleted" => {
            return flash_to(&back, "error", "That comment was deleted by its author.")
        }
        Ok(Some(_)) => {}
        _ => return flash_to(&back, "error", "That comment no longer exists."),
    }
    match vuuut_db::repos::comments::set_status(&state.db, &id, status).await {
        Ok(_) => {
            if status == "published" {
                // Shown again on purpose: the reports about it are settled.
                let _ = repo::set(&state.db, "comments", &id, "resolved", "Shown again").await;
            }
            flash_to(
                &back,
                "ok",
                if status == "hidden" { "Comment hidden from readers." } else { "Comment is visible again." },
            )
        }
        Err(e) => flash_to(&back, "error", &e.message()),
    }
}

pub(crate) async fn hub_state(state: &AppState) -> (bool, String) {
    let (a, b, c) = repo::open_counts(&state.db).await;
    let n = a + b + c;
    (n > 0, if n == 0 { "Nothing open".into() } else { format!("{n} open") })
}
