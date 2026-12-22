//! Tools → Reviews: the admin screens.
//!
//! The rules are [`vuuut_core::reviews`], the queries
//! [`vuuut_db::repos::reviews`], the public half `vuuut_front::reviews`.
//! One inbox holds every review on the site — of the business, and of the
//! courses, shows, projects, products, listings, properties, services and
//! events the apps own. Before migration 0079 the LMS, Podcast and Portfolio
//! each kept their own; they now read and write here.
//!
//! * **Reviews** (`/vuuut/reviews/`) — tiles, status tabs, filters, bulk
//!   approve / hide / spam / delete, a feature toggle per row.
//! * **The editor** (`/vuuut/reviews/new/`, `/vuuut/reviews/{id}/`) — staff
//!   add testimonials and reviews collected elsewhere, and reply to any.
//! * **Settings** (`/vuuut/reviews/settings/`) — who may write one on the
//!   site, which wait for approval, course reviews; and how to show them.
//!
//! Editors manage reviews; every write is origin-checked.

use super::*;
use vuuut_core::reviews::{self as rules, ReviewInput};
use vuuut_db::repos::reviews::{self as repo, Filter, Review};

pub(crate) const BASE: &str = "/vuuut/reviews/";
const PER_PAGE: i64 = 50;

// ---------------------------------------------------------------------------
// shared bits (Calendars and Maps use these too)
// ---------------------------------------------------------------------------

pub(crate) async fn guard(state: &AppState, headers: &HeaderMap, role: Role, writes: bool) -> Result<Actor, Response> {
    let actor = require_role(state, headers, role).await?;
    if writes && !vuuut_api::forms::same_origin(headers, &state.site_url()) {
        return Err((StatusCode::FORBIDDEN, "This request did not come from the admin.").into_response());
    }
    Ok(actor)
}

pub(crate) fn flash_to(path: &str, kind: &str, message: &str) -> Response {
    let (p, anchor) = path.split_once('#').map(|(p, a)| (p, format!("#{a}"))).unwrap_or((path, String::new()));
    let encoded: String = form_urlencoded::Serializer::new(String::new()).append_pair(kind, message).finish();
    let sep = if p.contains('?') { '&' } else { '?' };
    Redirect::to(&format!("{p}{sep}{encoded}{anchor}")).into_response()
}

pub(crate) fn select(name: &str, label: &str, options: &[(String, String)], current: &str) -> String {
    let opts: String = options
        .iter()
        .map(|(v, l)| {
            format!(
                r#"<option value="{v}"{s}>{l}</option>"#,
                v = esc(v),
                s = if v == current { " selected" } else { "" },
                l = esc(l)
            )
        })
        .collect();
    format!(
        r#"<label class="field fixed"><select name="{name}">{opts}</select><span>{l}</span>{SELECT_CARET}</label>"#,
        l = esc(label)
    )
}

pub(crate) fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter().map(|(k, l)| ((*k).to_string(), (*l).to_string())).collect()
}

pub(crate) fn input(name: &str, label: &str, value: &str, extra: &str) -> String {
    format!(
        r#"<label class="field"><input name="{name}" value="{v}" placeholder=" "{extra}><span>{l}</span></label>"#,
        v = esc(value),
        l = esc(label)
    )
}

pub(crate) fn textarea(name: &str, label: &str, value: &str, rows: u32, max: usize) -> String {
    format!(
        r#"<label class="field"><textarea name="{name}" rows="{rows}" maxlength="{max}" placeholder=" ">{v}</textarea><span>{l}</span></label>"#,
        v = esc(value),
        l = esc(label)
    )
}

pub(crate) fn switch(name: &str, on: bool) -> String {
    format!(
        r#"<label class="switch"><input type="checkbox" name="{name}" value="1"{c}><span class="track"><span class="thumb"></span></span></label>"#,
        c = if on { " checked" } else { "" }
    )
}

pub(crate) fn row(icon: &str, tint: &str, title: &str, detail: &str, control: &str) -> String {
    format!(
        r#"<div class="row tl-row"><span class="ic tint-{tint}">{ic}</span><div class="body"><span class="title">{title}</span><span class="detail">{detail}</span></div><div class="trailing">{control}</div></div>"#,
        ic = svg(icon),
        title = esc(title),
        detail = esc(detail),
    )
}

pub(crate) fn tile(label: &str, value: &str, detail: &str, icon: &str, tint: &str) -> String {
    format!(
        r#"<div class="card padded dr-tile"><span class="ic tint-{tint}">{ic}</span><span class="dr-tile-value">{value}</span><span class="dr-tile-label">{label}</span><span class="dr-tile-detail">{detail}</span></div>"#,
        ic = svg(icon),
        value = esc(value),
        label = esc(label),
        detail = esc(detail),
    )
}

pub(crate) fn seg_tabs(aria: &str, tabs: &[(&str, &str, String)], active: &str) -> String {
    let inner: String = tabs
        .iter()
        .map(|(k, label, href)| {
            let on = *k == active;
            format!(
                r#"<a class="seg{}" href="{}"{}>{label}<span style="width:8px"></span></a>"#,
                if on { " on" } else { "" },
                esc(href),
                if on { r#" aria-current="page""# } else { "" }
            )
        })
        .collect();
    format!(r#"<nav class="seg-bar rise" style="--i:1" aria-label="{}">{inner}</nav>"#, esc(aria))
}

/// The "use it anywhere" card every one of the three tools ends with.
pub(crate) fn usage_card(items: &[(&str, &str, String)]) -> String {
    usage_card_titled("Show it on the site", items)
}

/// [`usage_card`] under another heading, for tools with nothing to show on
/// the site.
pub(crate) fn usage_card_titled(heading: &str, items: &[(&str, &str, String)]) -> String {
    let inner: String = items
        .iter()
        .map(|(title, detail, code)| {
            format!(
                r#"<div class="tl-use"><b>{}</b><span class="muted">{}</span>{}</div>"#,
                esc(title),
                esc(detail),
                if code.is_empty() { String::new() } else { format!("<code>{}</code>", esc(code)) }
            )
        })
        .collect();
    format!(r#"<div class="section">{}</div><div class="card padded tl-uses">{inner}</div>"#, esc(heading))
}

fn screen(actor: &Actor, title: &str, body: String) -> Response {
    page_for_role(actor.role, title, "reviews", Some(&actor.user), &body, true).into_response()
}

fn is_id(v: &str) -> bool {
    vuuut_core::ids::is_objectid(v)
}

fn status_chip(s: &str) -> String {
    let kind = match s {
        "published" => "published",
        "pending" => "scheduled",
        "spam" => "error",
        _ => "draft",
    };
    let label = rules::STATUSES.iter().find(|(k, _)| *k == s).map(|(_, l)| *l).unwrap_or("Hidden");
    format!(r#"<span class="chip {kind}">{label}</span>"#)
}

fn stars_small(rating: i64) -> String {
    if rating <= 0 {
        return r#"<span class="muted">No stars</span>"#.into();
    }
    let r = rating.clamp(1, 5) as usize;
    format!(
        r#"<span class="rv-stars" aria-label="{r} out of 5">{}<span class="off">{}</span></span>"#,
        "★".repeat(r),
        "★".repeat(5 - r)
    )
}

fn when(stored: &str) -> String {
    chrono::NaiveDateTime::parse_from_str(stored, "%Y-%m-%d %H:%M:%S")
        .map(|n| n.format("%-d %b %Y").to_string())
        .unwrap_or_default()
}

/// Every thing a review can be about, grouped by kind, as `subject:id`.
/// Kinds whose app has nothing yet are left out.
async fn about_options(state: &AppState, current: &str) -> String {
    let mut out = format!(
        r#"<option value="site"{}>The business (testimonial)</option>"#,
        if current == "site" || current.is_empty() { " selected" } else { "" }
    );
    for (key, label, _) in rules::SUBJECTS.iter().filter(|(k, _, _)| *k != "site") {
        let names = repo::subject_names(&state.db, key).await;
        if names.is_empty() {
            continue;
        }
        let opts: String = names
            .iter()
            .map(|(id, name)| {
                let v = format!("{key}:{id}");
                format!(
                    r#"<option value="{v}"{s}>{n}</option>"#,
                    v = esc(&v),
                    s = if v == current { " selected" } else { "" },
                    n = esc(name)
                )
            })
            .collect();
        out.push_str(&format!(r#"<optgroup label="{}">{opts}</optgroup>"#, esc(label)));
    }
    out
}

/// The app editor a review's subject lives in, so a review links back to
/// it the way the app's editor links to its reviews.
pub(crate) fn subject_href(subject: &str, id: &str) -> Option<String> {
    if id.is_empty() || !is_id(id) {
        return None;
    }
    let base = match subject {
        "listing" => "/vuuut/directories/listings/",
        "service" => "/vuuut/booking/services/",
        "course" => "/vuuut/lms/courses/",
        "property" => "/vuuut/properties/listings/",
        "project" => "/vuuut/portfolio/projects/",
        "show" => "/vuuut/podcast/shows/",
        "event" => "/vuuut/events/",
        "product" => "/vuuut/ecom/products/",
        _ => return None,
    };
    Some(format!("{base}{id}/"))
}

/// "Courses · Intro to Rust", or "The business".
async fn about_label(state: &AppState, names: &mut HashMap<String, Vec<(String, String)>>, r: &Review) -> String {
    if r.subject == "site" {
        return "The business".into();
    }
    if !names.contains_key(&r.subject) {
        names.insert(r.subject.clone(), repo::subject_names(&state.db, &r.subject).await);
    }
    let name = names
        .get(&r.subject)
        .and_then(|l| l.iter().find(|(id, _)| id == &r.subject_id))
        .map(|(_, n)| n.clone())
        .unwrap_or_else(|| "(removed)".into());
    let kind = rules::subject_label(&r.subject);
    format!("{} · {name}", kind.trim_end_matches('s'))
}

// ---------------------------------------------------------------------------
// the inbox
// ---------------------------------------------------------------------------

pub(crate) async fn reviews_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let counts = repo::status_counts(&state.db).await;
    let status = q.get("status").filter(|s| rules::is_status(s)).cloned();
    let (subject, subject_id) = match q.get("about").map(String::as_str).unwrap_or("") {
        "" => (None, None),
        v => match v.split_once(':') {
            Some((s, id)) if rules::is_subject(s) => (Some(s.to_string()), Some(id.to_string())),
            _ if rules::is_subject(v) => (Some(v.to_string()), None),
            _ => (None, None),
        },
    };
    let rating = q.get("rating").and_then(|r| r.parse::<i64>().ok()).filter(|r| (0..=5).contains(r));
    let filter = Filter {
        subject: subject.clone(),
        subject_id: subject_id.clone(),
        status: status.clone(),
        rating,
        q: q.get("q").cloned().filter(|v| !v.trim().is_empty()),
    };
    // Inside an app the numbers are that app's reviews, not the whole site's.
    let own = crate::app_nav::mounted().is_some() && subject.is_some();
    let mut counts = counts;
    if own {
        for (key, n) in counts.iter_mut() {
            let f = Filter {
                subject: subject.clone(),
                subject_id: subject_id.clone(),
                status: Some(key.to_string()),
                ..Default::default()
            };
            *n = repo::count(&state.db, &f).await;
        }
    }
    let c = |k: &str| counts.get(k).copied().unwrap_or(0);
    let site =
        repo::summary(&state.db, subject.as_deref().filter(|_| own), subject_id.as_deref().filter(|_| own)).await;
    let page = q.get("page").and_then(|p| p.parse::<i64>().ok()).unwrap_or(1).max(1);
    let total = repo::count(&state.db, &filter).await;
    let list = repo::list(&state.db, &filter, PER_PAGE, (page - 1) * PER_PAGE).await.unwrap_or_default();
    let subject_counts = repo::subject_counts(&state.db).await;

    // Keep the other filters when a tab or a page changes.
    let keep = |drop: &[&str], add: &[(&str, String)]| -> String {
        let mut s = form_urlencoded::Serializer::new(String::new());
        for (k, v) in q.iter().filter(|(k, _)| {
            !drop.contains(&k.as_str()) && k.as_str() != "page" && !["ok", "error", "fs"].contains(&k.as_str())
        }) {
            s.append_pair(k, v);
        }
        for (k, v) in add {
            if !v.is_empty() {
                s.append_pair(k, v);
            }
        }
        let qs = s.finish();
        if qs.is_empty() {
            BASE.to_string()
        } else {
            format!("{BASE}?{qs}")
        }
    };
    let all_n: i64 = counts.values().sum();
    let seg = |key: &str, label: &str, n: i64| {
        let on = status.as_deref().unwrap_or("") == key;
        format!(
            r#"<a class="seg{}" href="{}">{label} <span class="muted">{n}</span><span style="width:8px"></span></a>"#,
            if on { " on" } else { "" },
            esc(&keep(&["status"], &[("status", key.to_string())]))
        )
    };
    let about_now = match (&subject, &subject_id) {
        (Some(s), Some(id)) => format!("{s}:{id}"),
        (Some(s), None) => s.clone(),
        _ => String::new(),
    };
    let mut about_kinds = r#"<option value="">Everything</option>"#.to_string();
    for (key, label, _) in rules::SUBJECTS {
        let n = subject_counts.get(*key).copied().unwrap_or(0);
        if n == 0 && *key != "site" && about_now != *key {
            continue;
        }
        about_kinds.push_str(&format!(
            r#"<option value="{key}"{s}>{label} ({n})</option>"#,
            s = if about_now == *key { " selected" } else { "" }
        ));
    }
    if subject_id.is_some() {
        about_kinds.push_str(&format!(r#"<option value="{v}" selected>This one only</option>"#, v = esc(&about_now)));
    }
    let rating_opts: Vec<(String, String)> = std::iter::once((String::new(), "Any rating".to_string()))
        .chain((1..=5).rev().map(|n| (n.to_string(), format!("{n} star{}", if n == 1 { "" } else { "s" }))))
        .chain(std::iter::once(("0".to_string(), "No stars".to_string())))
        .collect();
    let filters = format!(
        r#"<nav class="seg-bar rise" style="--i:3" aria-label="Show">{}{}{}{}{}</nav>
<form class="rv-filters rise list-form" style="--i:3" method="get" action="{BASE}">{status_in}<label class="field rv-search"><input type="search" name="q" value="{qv}" placeholder=" "><span>Search name, words, email</span></label>{about_pick}{rating}<button class="btn tonal" type="submit">Filter</button></form>"#,
        seg("", "All", all_n),
        seg("pending", "Waiting", c("pending")),
        seg("published", "Published", c("published")),
        seg("hidden", "Hidden", c("hidden")),
        seg("spam", "Spam", c("spam")),
        status_in = status
            .as_ref()
            .map(|s| format!(r#"<input type="hidden" name="status" value="{}">"#, esc(s)))
            .unwrap_or_default(),
        qv = esc(q.get("q").map(String::as_str).unwrap_or("")),
        about_pick = if own {
            format!(r#"<input type="hidden" name="about" value="{}">"#, esc(&about_now))
        } else {
            format!(
                r#"<label class="field fixed"><select name="about">{about_kinds}</select><span>About</span>{SELECT_CARET}</label>"#
            )
        },
        rating = select("rating", "Stars", &rating_opts, &rating.map(|r| r.to_string()).unwrap_or_default()),
    );

    // Choosing mode: an app's editor sent someone here to pick reviews for
    // one of its entries (`?attach=course:{id}&back=…`).
    let attach = match q.get("attach").and_then(|a| a.split_once(':')) {
        Some((s, id)) if rules::is_subject(s) && s != "site" && is_id(id) => {
            let name = repo::subject_name(&state.db, s, id).await;
            (!name.is_empty()).then(|| (s.to_string(), id.to_string(), name))
        }
        _ => None,
    };
    let back = q.get("back").filter(|b| safe_back(b)).cloned();
    let here = keep(&[], &[("page", page.to_string())]);
    let choosing = attach.as_ref().map(|(s, id, name)| {
        format!(
            r#"<div class="card padded rv-choosing rise" style="--i:2"><div><b>Choosing reviews for {kind} “{name}”</b><p class="muted">Add the ones about it. A review is about one thing, so adding one moves it here from what it was about.</p></div>
<div class="rv-choosing-actions"><a class="btn tonal" href="{new}">{add} Write a new one</a>{done}</div></div>"#,
            kind = esc(&rules::subject_label(s).to_lowercase()),
            name = esc(name),
            new = esc(&format!("{BASE}new/?about={s}:{id}{}", back.as_ref().map(|b| format!("&back={}", vuuut_core::social_media::encode(b))).unwrap_or_default())),
            add = svg("add"),
            done = back.as_ref().map(|b| format!(r#"<a class="btn" href="{}">{} Done</a>"#, esc(b), svg("check"))).unwrap_or_default(),
        )
    });
    let mut names: HashMap<String, Vec<(String, String)>> = HashMap::new();
    let mut rows = String::new();
    for r in &list {
        let about = about_label(&state, &mut names, r).await;
        let who = [r.role.as_str(), r.company.as_str()]
            .iter()
            .filter(|v| !v.is_empty())
            .copied()
            .collect::<Vec<_>>()
            .join(", ");
        let excerpt: String = r.body.chars().take(180).collect();
        let more = if r.body.chars().count() > 180 { "…" } else { "" };
        rows.push_str(&format!(
            r#"<tr><td class="rv-check"><input type="checkbox" name="id" value="{id}" form="rv-bulk" aria-label="Select"></td>
<td class="rv-who"><a href="{BASE}{id}/"><b>{author}</b></a><small class="muted">{who}</small>{member}</td>
<td>{stars}{title}<div class="rv-excerpt">{excerpt}{more}</div>{reply}</td>
<td class="rv-about"><small>{about}</small></td><td class="rv-from"><small>{source}</small><small class="muted">{date}</small></td>
<td>{chip}</td><td>{pick}</td></tr>"#,
            pick = match &attach {
                Some((s, sid, _)) if &r.subject == s && &r.subject_id == sid => r#"<span class="chip published">Added</span>"#.to_string(),
                Some((s, sid, _)) => format!(
                    r#"<form method="post" action="{BASE}{id}/attach/"><input type="hidden" name="about" value="{s}:{sid}"><input type="hidden" name="next" value="{next}"><button class="btn tonal small" type="submit">{add} Add</button></form>"#,
                    id = esc(&r.id),
                    s = esc(s),
                    sid = esc(sid),
                    next = esc(&here),
                    add = svg("add"),
                ),
                None => format!(
                    r#"<form method="post" action="{BASE}{id}/feature/"><button class="icon-btn rv-feature{fon}" type="submit" title="{ftitle}" aria-pressed="{fpress}">★</button></form>"#,
                    id = esc(&r.id),
                    fon = if r.featured != 0 { " on" } else { "" },
                    ftitle = if r.featured != 0 { "Featured — click to unfeature" } else { "Feature this review" },
                    fpress = r.featured != 0,
                ),
            },
            id = esc(&r.id),
            author = esc(&r.author),
            member = if r.member_id.is_empty() { "" } else { r#"<span class="rv-member">Member</span>"# },
            who = esc(&who),
            stars = stars_small(r.rating),
            title = if r.title.is_empty() { String::new() } else { format!(" <b>{}</b>", esc(&r.title)) },
            excerpt = esc(&excerpt),
            reply = if r.reply.is_empty() { String::new() } else { r#"<small class="rv-replied">Replied</small>"#.to_string() },
            about = esc(&about),
            source = esc(rules::source_label(&r.source)),
            date = esc(&when(&r.created_at)),
            chip = status_chip(&r.status),
        ));
    }
    let pages = (total + PER_PAGE - 1) / PER_PAGE;
    let pager = if pages > 1 {
        format!(
            r#"<div class="rv-pager">{}<span class="muted">Page {page} of {pages}</span>{}</div>"#,
            if page > 1 {
                format!(
                    r#"<a class="btn text" href="{}">← Newer</a>"#,
                    esc(&keep(&[], &[("page", (page - 1).to_string())]))
                )
            } else {
                String::new()
            },
            if page < pages {
                format!(
                    r#"<a class="btn text" href="{}">Older →</a>"#,
                    esc(&keep(&[], &[("page", (page + 1).to_string())]))
                )
            } else {
                String::new()
            },
        )
    } else {
        String::new()
    };
    let bulk = format!(
        r#"<form id="rv-bulk" class="rv-bulk" method="post" action="{BASE}bulk/"><input type="hidden" name="back" value="{back}"><label class="rv-all"><input type="checkbox" data-rv-all> Select all</label><label class="field fixed"><select name="action"><option value="published">Publish</option><option value="pending">Mark as waiting</option><option value="hidden">Hide</option><option value="spam">Mark as spam</option><option value="delete">Delete</option></select><span>With the selected</span>{SELECT_CARET}</label><button class="btn tonal" type="submit">Apply</button></form>"#,
        back = esc(&keep(&[], &[("page", page.to_string())])),
    );
    let empty = if all_n == 0 {
        format!(
            r#"<div class="rv-empty"><p class="muted">No reviews yet. Visitors can write one wherever a reviews block shows a form; add the ones you've collected elsewhere — Google, email, a thank-you card — with <b>Add a review</b>.</p><form method="post" action="{BASE}sample/"><label class="field fixed"><select name="kind"><option value="">A shop or studio</option><option value="dental">A dental practice</option><option value="law">A law firm</option><option value="trades">A trade business</option><option value="studio">A design studio</option></select><span>Sample reviews for</span>{SELECT_CARET}</label><button class="btn tonal" type="submit">Add sample reviews</button></form></div>"#
        )
    } else {
        r#"<div class="rv-empty"><p class="muted">Nothing matches.</p></div>"#.to_string()
    };
    let body = format!(
        r#"{head}{banner}{choosing}<div class="dr-tiles rise" style="--i:2">{a}{b}{c}{d}</div>{filters}
<div class="card ec-table-card rise" style="--i:4">{table}</div>{pager}{script}"#,
        head = crate::tools::tool_head(
            "reviews",
            None,
            &format!(r#"<a class="btn" href="{BASE}new/">{} Add a review</a>"#, svg("add"))
        ),
        banner = flash_banner(&q),
        choosing = choosing.unwrap_or_default(),
        a = tile(
            "Average rating",
            &if site.count > 0 { format!("{} / 5", site.average_label()) } else { "—".into() },
            &format!("from {}", rules::count_label(site.count)),
            "star",
            "amber"
        ),
        b = tile("Waiting", &c("pending").to_string(), "for an editor to approve", "inbox", "blue"),
        c = tile("Published", &c("published").to_string(), "showing on the site", "check", "green"),
        d = tile("Spam", &c("spam").to_string(), "never shown", "block", "slate"),
        table = if rows.is_empty() {
            empty
        } else {
            format!(
                r#"{bulk}<table class="ec-table rv-table"><thead><tr><th></th><th>Reviewer</th><th>Review</th><th>About</th><th>From</th><th>Status</th><th><span class="sr-only">Featured</span></th></tr></thead><tbody>{rows}</tbody></table>"#
            )
        },
        script = r#"<script>(()=>{const a=document.querySelector('[data-rv-all]');if(a)a.addEventListener('change',()=>document.querySelectorAll('input[form=rv-bulk][name=id]').forEach(c=>c.checked=a.checked));const f=document.getElementById('rv-bulk');if(f)f.addEventListener('submit',e=>{if(!document.querySelector('input[form=rv-bulk][name=id]:checked')){e.preventDefault();alert('Select one or more reviews first.');return;}if(f.action.value==='delete'&&!confirm('Delete the selected reviews? This cannot be undone.'))e.preventDefault();});})();</script>"#,
    );
    screen(&actor, "Reviews", body)
}

pub(crate) async fn reviews_bulk(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let ids: Vec<String> = f.iter().filter(|(k, v)| k == "id" && is_id(v)).map(|(_, v)| v.clone()).collect();
    let action = f.iter().find(|(k, _)| k == "action").map(|(_, v)| v.as_str()).unwrap_or("");
    let back = f
        .iter()
        .find(|(k, _)| k == "back")
        .map(|(_, v)| v.as_str())
        .filter(|b| b.starts_with(BASE))
        .unwrap_or(BASE)
        .to_string();
    if ids.is_empty() {
        return flash_to(&back, "error", "Select one or more reviews first.");
    }
    let done = if action == "delete" {
        repo::delete(&state.db, &ids).await
    } else {
        repo::set_status(&state.db, &ids, action).await
    };
    match done {
        Ok(n) => {
            let verb = match action {
                "delete" => "deleted",
                "published" => "published",
                "pending" => "marked as waiting",
                "hidden" => "hidden",
                "spam" => "marked as spam",
                _ => "unchanged",
            };
            flash_to(&back, "ok", &format!("{} {verb}.", rules::count_label(n as i64)))
        }
        Err(e) => flash_to(&back, "error", &e.message()),
    }
}

pub(crate) async fn review_feature(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let back = headers
        .get(header::REFERER)
        .and_then(|v| v.to_str().ok())
        .and_then(|r| r.find(BASE).map(|i| r[i..].to_string()))
        .unwrap_or_else(|| BASE.to_string());
    let Some(r) = (if is_id(&id) { repo::find(&state.db, &id).await.ok().flatten() } else { None }) else {
        return flash_to(&back, "error", "That review could not be found.");
    };
    match repo::set_featured(&state.db, &r.id, r.featured == 0).await {
        Ok(()) => flash_to(
            &back,
            "ok",
            if r.featured == 0 {
                "Featured — it leads every block that shows featured reviews."
            } else {
                "No longer featured."
            },
        ),
        Err(e) => flash_to(&back, "error", &e.message()),
    }
}

pub(crate) async fn reviews_sample(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    match repo::seed_sample(&state.db, f.get("kind").map(String::as_str).unwrap_or("")).await {
        Ok(0) => flash_to(BASE, "error", "The site already has reviews of the business."),
        Ok(n) => flash_to(BASE, "ok", &format!("{n} sample reviews added.")),
        Err(e) => flash_to(BASE, "error", &e.message()),
    }
}

// ---------------------------------------------------------------------------
// the editor
// ---------------------------------------------------------------------------

async fn editor(state: &AppState, r: &Review, action: &str) -> String {
    let about_now = if r.subject == "site" || r.subject.is_empty() {
        "site".to_string()
    } else {
        format!("{}:{}", r.subject, r.subject_id)
    };
    let written = r.created_at.get(..10).unwrap_or("").to_string();
    let rating_opts: String = (0..=5)
        .rev()
        .map(|n| {
            let label = if n == 0 { "No stars".to_string() } else { format!("{} {}", "★".repeat(n as usize), n) };
            format!(r#"<option value="{n}"{s}>{label}</option>"#, s = if r.rating == n { " selected" } else { "" })
        })
        .collect();
    let member_note = if r.member_id.is_empty() {
        String::new()
    } else {
        r#"<p class="muted rv-hint">Written by a signed-in member. Their name and words are theirs — edit only to remove something that shouldn't be public.</p>"#.to_string()
    };
    format!(
        r#"<form id="rv-review" method="post" action="{action}" class="dr-split">
<div><div class="card padded"><label class="field fixed"><select name="rating">{rating_opts}</select><span>Stars</span>{SELECT_CARET}</label>{title}{body}{member_note}</div>
<div class="section">Who wrote it</div><div class="card padded"><div class="wf-two">{author}{email}</div><div class="wf-two">{role}{company}</div>{photo}</div>
<div class="section">Your reply</div><div class="card padded">{reply}<p class="muted rv-hint">Shown under the review, as the business's answer. Leave blank for none.</p></div></div>
<div><div class="section">Publish</div><div class="card padded">{status}<div class="nb-switch-row"><span><b>Featured</b><br><small class="muted">Featured reviews lead every block, and blocks set to “featured” show only these.</small></span>{featured}</div></div>
<div class="section">About</div><div class="card padded"><label class="field fixed"><select name="about">{about}</select><span>What it's about</span>{SELECT_CARET}</label>{open_in}{source}<label class="field fixed"><input type="date" name="written_on" value="{written}"><span>Written on</span></label>{order}</div></div></form>"#,
        title = input("title", "Headline (optional)", &r.title, r#" maxlength="160""#),
        body = textarea("body", "The review", &r.body, 8, rules::MAX_BODY),
        author = input("author", "Name", &r.author, r#" required maxlength="120""#),
        email = input("email", "Email (never shown)", &r.email, r#" type="email" maxlength="190""#),
        role = input("role", "Role or detail (“Patient since 2021”)", &r.role, r#" maxlength="120""#),
        company = input("company", "Company", &r.company, r#" maxlength="120""#),
        photo = input("photo", "Photo address (optional)", &r.photo, r#" maxlength="500""#),
        reply = textarea("reply", "Reply", &r.reply, 4, rules::MAX_REPLY),
        status = select(
            "status",
            "Status",
            &pairs(rules::STATUSES),
            if r.status.is_empty() { "published" } else { &r.status }
        ),
        featured = switch("featured", r.featured != 0),
        about = about_options(state, &about_now).await,
        open_in = subject_href(&r.subject, &r.subject_id)
            .map(|h| format!(
                r#"<p class="muted rv-hint rv-open"><a href="{}">{} Open the {} in its app</a></p>"#,
                esc(&h),
                svg("open"),
                esc(&rules::subject_label(&r.subject).trim_end_matches('s').to_lowercase())
            ))
            .unwrap_or_default(),
        source = select(
            "source",
            "Where it was written",
            &pairs(rules::SOURCES),
            if r.source.is_empty() { "direct" } else { &r.source }
        ),
        order = input(
            "sort_order",
            "Order (lower first among featured)",
            &r.sort_order.to_string(),
            r#" type="number" min="-9999" max="9999""#
        ),
    )
}

pub(crate) async fn review_new(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let (subject, subject_id) = q
        .get("about")
        .and_then(|a| a.split_once(':'))
        .map(|(s, i)| (s.to_string(), i.to_string()))
        .unwrap_or(("site".into(), String::new()));
    let r = Review {
        subject,
        subject_id,
        status: "published".into(),
        source: "direct".into(),
        rating: 5,
        ..Default::default()
    };
    // From an app's editor: back there once it is saved.
    let action = match q.get("back").filter(|b| safe_back(b)) {
        Some(b) => format!("{BASE}new/?back={}", vuuut_core::social_media::encode(b)),
        None => format!("{BASE}new/"),
    };
    let body = format!(
        "{}{}{}",
        crate::tools::item_head(
            "reviews",
            BASE,
            "Add a review",
            "One you've collected elsewhere — Google, email, a thank-you card.",
            Some("rv-review"),
            ""
        ),
        flash_banner(&q),
        editor(&state, &r, &action).await
    );
    screen(&actor, "Add a review", body)
}

pub(crate) async fn review_edit(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(r) = (if is_id(&id) { repo::find(&state.db, &id).await.ok().flatten() } else { None }) else {
        return not_found_page_for(actor.role, &actor.user, "That review could not be found.");
    };
    let about = about_label(&state, &mut HashMap::new(), &r).await;
    let sub = [about, rules::source_label(&r.source).to_string(), when(&r.created_at)]
        .into_iter()
        .filter(|v| !v.is_empty())
        .map(|v| esc(&v))
        .collect::<Vec<_>>()
        .join(" · ");
    let body = format!(
        r#"{}{}{}<div class="nb-danger"><form method="post" action="{BASE}{id}/delete/" data-confirm="Delete this review|It is deleted for good. This cannot be undone."><button class="btn tonal danger small" type="submit">{del} Delete</button></form></div>"#,
        crate::tools::item_head(
            "reviews",
            BASE,
            &format!("Review by {}", if r.author.is_empty() { "someone" } else { &r.author }),
            &sub,
            Some("rv-review"),
            &status_chip(&r.status)
        ),
        flash_banner(&q),
        editor(&state, &r, &format!("{BASE}{}/", r.id)).await,
        id = esc(&r.id),
        del = svg("delete"),
    );
    screen(&actor, &format!("Review by {}", r.author), body)
}

/// The posted form, with "About" split into the subject and its id.
fn posted(f: &HashMap<String, String>) -> Result<ReviewInput, String> {
    let mut form = f.clone();
    let about = f.get("about").cloned().unwrap_or_default();
    match about.split_once(':') {
        Some((s, id)) => {
            form.insert("subject".into(), s.into());
            form.insert("subject_id".into(), id.into());
        }
        None => {
            form.insert("subject".into(), "site".into());
            form.insert("subject_id".into(), String::new());
        }
    }
    ReviewInput::from_form(&form)
}

pub(crate) async fn review_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let back = q.get("back").filter(|b| safe_back(b)).cloned();
    let i = match posted(&f) {
        Ok(i) => i,
        Err(e) => return flash_to(&format!("{BASE}new/"), "error", &e),
    };
    if i.subject != "site" && repo::subject_name(&state.db, &i.subject, &i.subject_id).await.is_empty() {
        return flash_to(&format!("{BASE}new/"), "error", "That item no longer exists.");
    }
    match repo::insert(&state.db, &i).await {
        Ok(id) => flash_to(&back.unwrap_or_else(|| format!("{BASE}{id}/")), "ok", "Review added."),
        Err(e) => flash_to(&format!("{BASE}new/"), "error", &e.message()),
    }
}

pub(crate) async fn review_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !is_id(&id) || repo::find(&state.db, &id).await.ok().flatten().is_none() {
        return flash_to(BASE, "error", "That review could not be found.");
    }
    let back = format!("{BASE}{id}/");
    let i = match posted(&f) {
        Ok(i) => i,
        Err(e) => return flash_to(&back, "error", &e),
    };
    match repo::update(&state.db, &id, &i).await {
        Ok(()) => flash_to(&back, "ok", "Saved."),
        Err(e) => flash_to(&back, "error", &e.message()),
    }
}

pub(crate) async fn review_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !is_id(&id) {
        return flash_to(BASE, "error", "That review could not be found.");
    }
    match repo::delete(&state.db, &[id]).await {
        Ok(_) => flash_to(BASE, "ok", "Review deleted."),
        Err(e) => flash_to(BASE, "error", &e.message()),
    }
}

// ---------------------------------------------------------------------------
// settings
// ---------------------------------------------------------------------------

pub(crate) async fn settings_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = vuuut_front::reviews::settings(&state);
    let collect = [
        ("anyone", "Anyone — visitors and members"),
        ("members", "Signed-in members only"),
        ("off", "Nobody — staff add them"),
    ];
    let moderate = [
        ("visitors", "Visitors' reviews wait; members' publish at once"),
        ("all", "Every new review waits"),
        ("none", "Publish them all at once"),
    ];
    let lms = vuuut_core::lms::Settings::read(|k| state.settings.get_str(k)).enabled;
    let body = format!(
        r#"{head}{banner}<form id="rv-settings" method="post" action="{BASE}settings/" class="rise" style="--i:2">
<div class="section">Writing a review</div><div class="card padded">{collect}{moderate}<p class="muted rv-hint">A reviews block shows a form only when it's about one thing — the business, or one product, listing, service or event. Every form has a hidden trap field and a timer for bots, and one address can send three a day.</p></div>
{courses}</form>{usage}"#,
        head = crate::tools::tool_head("reviews", Some("rv-settings"), ""),
        banner = flash_banner(&q),
        collect = select(rules::SETTING_COLLECT, "Who may write one", &pairs(&collect), &s.collect),
        moderate = select(rules::SETTING_MODERATE, "Approval", &pairs(&moderate), &s.moderate),
        courses = if lms {
            format!(r#"<div class="section">Courses</div><div class="card rows">{}</div>"#, row("school", "purple", "Course reviews", "Enrolled students can rate a course and write a review on its page. They follow the approval rule above.", &switch(rules::SETTING_COURSES, s.courses)))
        } else {
            format!(r#"<input type="hidden" name="{}" value="{}">"#, rules::SETTING_COURSES, if s.courses { "1" } else { "" })
        },
        usage = usage_card(&[
            ("In a post or page", "Type / in the editor and choose Reviews: pick what they're about, a layout, and whether to show the summary and the form.", String::new()),
            ("In the page builder", "Drag the Reviews widget into any section.", String::new()),
            ("In a theme", "Draw a block, or loop over them yourself.", r#"{{review_list of="site" layout="grid" limit="6"}}  ·  {{#get "reviews" filter="subject:site" limit="6"}}…{{/get}}  ·  {{#get "review_summary"}}"#.into()),
        ]),
    );
    screen(&actor, "Reviews settings", body)
}

pub(crate) async fn settings_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let back = format!("{BASE}settings/");
    let pick = |k: &str, allowed: &[&str], fallback: &str| {
        f.get(k).filter(|v| allowed.contains(&v.as_str())).cloned().unwrap_or_else(|| fallback.into())
    };
    let writes = [
        (
            rules::SETTING_COLLECT,
            serde_json::json!(pick(rules::SETTING_COLLECT, &["anyone", "members", "off"], "anyone")),
        ),
        (
            rules::SETTING_MODERATE,
            serde_json::json!(pick(rules::SETTING_MODERATE, &["visitors", "all", "none"], "visitors")),
        ),
        (
            rules::SETTING_COURSES,
            serde_json::json!(if f.get(rules::SETTING_COURSES).is_some_and(|v| !v.is_empty()) {
                "true"
            } else {
                "false"
            }),
        ),
    ];
    match state.settings.set_many(&state.db, &writes).await {
        Ok(()) => flash_to(&back, "ok", "Saved."),
        Err(e) => flash_to(&back, "error", &e.message()),
    }
}

/// The Tools hub's line: what's waiting.
pub(crate) async fn hub_state(state: &AppState) -> (bool, String) {
    let counts = repo::status_counts(&state.db).await;
    let waiting = counts.get("pending").copied().unwrap_or(0);
    let published = counts.get("published").copied().unwrap_or(0);
    if waiting > 0 {
        (true, format!("{waiting} waiting"))
    } else if published > 0 {
        (true, rules::count_label(published))
    } else {
        (false, "None yet".into())
    }
}

/// What the editor's Reviews card offers: the business, featured, all, each
/// kind with reviews, and each reviewed thing. `single` marks the targets a
/// visitor's form can go with.
pub(crate) async fn editor_choices(state: &AppState) -> serde_json::Value {
    let counts = repo::subject_counts(&state.db).await;
    let site = counts.get("site").copied().unwrap_or(0);
    let mut out = vec![
        serde_json::json!({"value": "site", "label": "About the business", "single": true, "count": site}),
        serde_json::json!({"value": "featured", "label": "Featured, about anything", "single": false}),
        serde_json::json!({"value": "all", "label": "Everything", "single": false}),
    ];
    for (key, label, _) in rules::SUBJECTS.iter().filter(|(k, _, _)| *k != "site") {
        let names = repo::subject_names(&state.db, key).await;
        if names.is_empty() {
            continue;
        }
        out.push(serde_json::json!({"value": key, "label": format!("Every one of the {}", label.to_lowercase()), "single": false, "count": counts.get(*key).copied().unwrap_or(0)}));
        let one = label.trim_end_matches('s');
        for (id, name) in names.into_iter().take(150) {
            out.push(serde_json::json!({"value": format!("{key}:{id}"), "label": format!("{one} · {name}"), "single": *key != "course"}));
        }
    }
    serde_json::Value::Array(out)
}

/// A return address inside the admin, and nothing else.
fn safe_back(b: &str) -> bool {
    b.starts_with("/vuuut/") && !b.contains("//") && !b.contains('\\') && b.len() < 400
}

/// POST `/vuuut/reviews/{id}/attach/` — choosing mode's Add: the review is now
/// about the app's entry.
pub(crate) async fn review_attach(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let next = f.get("next").filter(|b| safe_back(b)).cloned().unwrap_or_else(|| BASE.to_string());
    let Some((subject, subject_id)) =
        f.get("about").and_then(|a| a.split_once(':')).map(|(s, i)| (s.to_string(), i.to_string()))
    else {
        return flash_to(&next, "error", "Choose what the review is about.");
    };
    if !rules::is_subject(&subject)
        || subject == "site"
        || repo::subject_name(&state.db, &subject, &subject_id).await.is_empty()
    {
        return flash_to(&next, "error", "That item no longer exists.");
    }
    if !is_id(&id) || repo::find(&state.db, &id).await.ok().flatten().is_none() {
        return flash_to(&next, "error", "That review could not be found.");
    }
    match repo::set_subject(&state.db, &id, &subject, &subject_id).await {
        Ok(()) => flash_to(&next, "ok", "Review added."),
        Err(e) => flash_to(&next, "error", &e.message()),
    }
}

/// The "Reviews" card for an app's editor: what is said about this entry,
/// and the way to add more — a review that exists (choosing mode in the
/// tool) or a new one. `subject` is the reviews' name for the app's kind
/// (`course`, `show`, `project`, `product`, `listing`, `property`,
/// `service`, `event`); `here` is the editor's own address, to come back to.
pub(crate) async fn about_card(state: &AppState, subject: &str, subject_id: Option<&str>, here: &str) -> String {
    let title = format!(r#"<h2 class="ec-card-title"><span class="ic tint-amber">{}</span>Reviews</h2>"#, svg("star"));
    let Some(id) = subject_id else {
        return format!(
            r#"<section class="card padded ec-card">{title}<p class="muted ec-hint" style="margin:0">Save it first, then add reviews from Tools → Reviews &amp; Testimonials — ones you have, or new ones.</p></section>"#
        );
    };
    let sum = repo::summary(&state.db, Some(subject), Some(id)).await;
    let latest = repo::list(
        &state.db,
        &Filter { subject: Some(subject.to_string()), subject_id: Some(id.to_string()), ..Default::default() },
        4,
        0,
    )
    .await
    .unwrap_or_default();
    let back = vuuut_core::social_media::encode(here);
    let rows: String = latest
        .iter()
        .map(|r| {
            let excerpt: String = r.body.chars().take(90).collect();
            format!(
                r#"<a class="rv-mini" href="{BASE}{id}/">{stars}<b>{who}</b><span class="muted">{excerpt}{more}</span>{chip}</a>"#,
                id = esc(&r.id),
                stars = stars_small(r.rating),
                who = esc(if r.author.is_empty() { "Someone" } else { &r.author }),
                excerpt = esc(&excerpt),
                more = if r.body.chars().count() > 90 { "…" } else { "" },
                chip = if r.status == "published" { String::new() } else { status_chip(&r.status) },
            )
        })
        .collect();
    format!(
        r#"<section class="card padded ec-card rv-about-card">{title}<p class="rv-about-sum">{sum}</p>{rows}
<div class="rv-about-actions"><a class="btn tonal small" href="{BASE}?attach={subject}:{id}&amp;back={back}">Add one that exists</a><a class="btn tonal small" href="{BASE}new/?about={subject}:{id}&amp;back={back}">{add} Write a new one</a>{all}</div></section>"#,
        sum = if sum.count > 0 {
            format!("{} · {} / 5", esc(&rules::count_label(sum.count)), esc(&sum.average_label()))
        } else {
            "No reviews yet.".to_string()
        },
        subject = esc(subject),
        id = esc(id),
        add = svg("add"),
        all = if sum.count > 4 {
            format!(r#"<a class="btn text small" href="{BASE}?about={}:{}">See all</a>"#, esc(subject), esc(id))
        } else {
            String::new()
        },
    )
}
