//! Tools → Enquiries: one inbox for what visitors send through the apps.
//!
//! The queries are [`vuuut_db::repos::enquiries`]. Before it, Real Estate's
//! enquiries, Portfolio's project briefs and Podcast's listener requests
//! were three inboxes in three apps. Now they are one list, newest first,
//! filtered by stage (new, in progress, closed, spam) and by app; each opens
//! in place with the message, the answers, a reply-by-email link, and the
//! app's own statuses and a private note.
//!
//! The public forms, the tables and the apps' detail pages stay where they
//! were; the apps' Enquiries / Inbox tabs now open this, filtered to them.

use super::*;
use crate::reviews::{flash_to, guard, tile, usage_card_titled};
use vuuut_db::repos::enquiries::{self as repo, Item, SOURCES, STAGES};

pub(crate) const BASE: &str = "/vuuut/enquiries/";

fn ago(t: &str) -> String {
    vuuut_db::repos::community::parse_time(t)
        .map(|d| vuuut_core::community::ago(d, chrono::Utc::now()))
        .unwrap_or_default()
}

fn initials(name: &str) -> String {
    name.split_whitespace().filter_map(|w| w.chars().next()).take(2).collect::<String>().to_uppercase()
}

fn href(stage: &str, source: &str, q: &str, about: &str) -> String {
    let mut s = form_urlencoded::Serializer::new(String::new());
    if stage != "new" {
        s.append_pair("stage", stage);
    }
    if !source.is_empty() {
        s.append_pair("source", source);
    }
    if !q.is_empty() {
        s.append_pair("q", q);
    }
    if !about.is_empty() {
        s.append_pair("property", about);
    }
    let qs = s.finish();
    if qs.is_empty() {
        BASE.to_string()
    } else {
        format!("{BASE}?{qs}")
    }
}

fn item_card(i: &Item, back: &str) -> String {
    let subject: String = format!("Re: {}", i.subject);
    let mailto = format!(
        "mailto:{}?subject={}",
        i.email,
        form_urlencoded::byte_serialize(subject.as_bytes()).collect::<String>().replace('+', "%20")
    );
    let opts: String = repo::statuses(i.source)
        .iter()
        .map(|(k, l)| {
            format!(
                r#"<option value="{k}"{s}>{l}</option>"#,
                k = esc(k),
                l = esc(l),
                s = if *k == i.status { " selected" } else { "" }
            )
        })
        .collect();
    let details: String = i.details.iter().map(|(k, v)| format!("<dt>{}</dt><dd>{}</dd>", esc(k), esc(v))).collect();
    let tint = match i.source {
        "properties" => "green",
        "portfolio" => "blue",
        _ => "pink",
    };
    format!(
        r#"<details class="card eq-item eq-{stage}" id="e-{id}"><summary><span class="lm-avatar tint-{tint}">{ini}</span><span class="eq-who"><b>{name}</b><small>{kind} · {subject}</small></span><span class="eq-meta"><span class="chip">{src}</span><span class="chip {chip}">{status}</span><time>{ago}</time></span></summary>
<div class="eq-body"><div>{msg}{details}<div class="eq-contact"><a class="btn tonal small" href="{mailto}">{mail} Reply by email</a>{phone}{open}</div></div>
<form class="eq-side" method="post" action="{BASE}{source}/{id}/"><input type="hidden" name="back" value="{back}">
<label class="field fixed"><select name="status">{opts}</select><span>Status</span>{SELECT_CARET}</label>
<label class="field"><textarea name="note" rows="3" maxlength="4000" placeholder=" ">{note}</textarea><span>Private note</span></label>
<div class="eq-acts"><button class="btn text danger small" type="submit" form="eq-del-{id}">{del} Delete</button><button class="btn small" type="submit">{check} Save</button></div></form>
<form method="post" action="{BASE}{source}/{id}/delete/" id="eq-del-{id}" data-confirm="Delete this enquiry?|It cannot be undone."><input type="hidden" name="back" value="{back}"></form></div></details>"#,
        stage = i.stage(),
        id = esc(&i.id),
        ini = esc(&initials(&i.name)),
        name = esc(&i.name),
        kind = esc(&i.kind),
        subject = esc(&i.subject),
        src = esc(repo::source_label(i.source)),
        chip = match i.stage() {
            "new" => "scheduled",
            "open" => "published",
            "spam" => "error",
            _ => "draft",
        },
        status = esc(&i.status_label()),
        ago = esc(&ago(&i.created_at)),
        msg = if i.message.trim().is_empty() {
            r#"<p class="muted eq-msg">No message.</p>"#.to_string()
        } else {
            format!(r#"<p class="eq-msg">{}</p>"#, esc(i.message.trim()))
        },
        details = {
            let mut all = format!("<dt>Email</dt><dd>{}</dd>", esc(&i.email));
            if !i.phone.is_empty() {
                all.push_str(&format!("<dt>Phone</dt><dd>{}</dd>", esc(&i.phone)));
            }
            all.push_str(&details);
            format!(r#"<dl class="eq-details">{all}</dl>"#)
        },
        mailto = esc(&mailto),
        mail = svg("mail"),
        phone = if i.phone.is_empty() {
            String::new()
        } else {
            format!(r#"<a class="btn text small" href="tel:{}">Call</a>"#, esc(&i.phone.replace(' ', "")))
        },
        open = i
            .admin_href
            .as_ref()
            .map(|h| format!(
                r#"<a class="btn text small" href="{}">Open in {}</a>"#,
                esc(h),
                esc(repo::source_label(i.source))
            ))
            .unwrap_or_default(),
        source = i.source,
        back = esc(back),
        note = esc(&i.note),
        del = svg("delete"),
        check = svg("check"),
    )
}

pub(crate) async fn enquiries_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let stage = q
        .get("stage")
        .map(String::as_str)
        .filter(|s| *s == "all" || STAGES.iter().any(|(k, _)| k == s))
        .unwrap_or("new");
    let source = q.get("source").map(String::as_str).filter(|s| SOURCES.iter().any(|(k, _)| k == s)).unwrap_or("");
    let about = q.get("property").map(String::as_str).filter(|s| vuuut_core::ids::is_objectid(s)).unwrap_or("");
    let needle = q.get("q").map(|s| s.trim().to_string()).unwrap_or_default();
    let all = repo::all(&state.db, if source.is_empty() { None } else { Some(source) }).await;
    let in_scope: Vec<&Item> =
        all.iter().filter(|i| about.is_empty() || i.about_id.as_deref() == Some(about)).collect();
    let shown: Vec<&Item> = in_scope
        .iter()
        .copied()
        .filter(|i| match stage {
            "all" => i.stage() != "spam",
            s => i.stage() == s,
        })
        .filter(|i| crate::search::finds(&needle, &[&i.name, &i.email, &i.subject, &i.message, &i.kind]))
        .collect();
    let here = href(stage, source, &needle, about);
    let counts = repo::new_counts(&state.db).await;
    let new_total: i64 =
        if source.is_empty() { counts.values().sum() } else { counts.get(source).copied().unwrap_or(0) };
    let month_ago = (chrono::Utc::now() - chrono::Duration::days(30)).format("%Y-%m-%d").to_string();
    let this_month = all.iter().filter(|i| i.stage() != "spam" && i.created_at.as_str() >= month_ago.as_str()).count();
    let open = all.iter().filter(|i| i.stage() == "open").count();

    let seg = |label: &str, n: usize, h: String, on: bool| {
        format!(
            r#"<a class="seg{}" href="{}">{label}{}<span style="width:8px"></span></a>"#,
            if on { " on" } else { "" },
            esc(&h),
            if n > 0 { format!(r#" <span class="lm-badge">{n}</span>"#) } else { String::new() }
        )
    };
    let mut stages = String::new();
    for (k, l) in STAGES {
        let n = if *k == "new" || *k == "open" { in_scope.iter().filter(|i| i.stage() == *k).count() } else { 0 };
        stages.push_str(&seg(l, n, href(k, source, &needle, about), stage == *k));
    }
    stages.push_str(&seg("Everything", 0, href("all", source, &needle, about), stage == "all"));
    let mut sources = seg("Every app", 0, href(stage, "", &needle, ""), source.is_empty());
    for (k, l) in SOURCES {
        sources.push_str(&seg(
            l,
            counts.get(k).copied().unwrap_or(0) as usize,
            href(stage, k, &needle, ""),
            source == *k,
        ));
    }
    let list: String = shown.iter().take(300).map(|i| item_card(i, &here)).collect();
    let property_line = if about.is_empty() {
        String::new()
    } else {
        let title =
            all.iter().find(|i| i.about_id.as_deref() == Some(about)).map(|i| i.subject.clone()).unwrap_or_default();
        format!(
            r#"<p class="dr-lead">About <b>{}</b> · <a href="{}">every enquiry</a></p>"#,
            esc(&title),
            esc(&href(stage, source, &needle, ""))
        )
    };
    let body = format!(
        r#"{head}{banner}<div class="dr-tiles rise" style="--i:2">{a}{b}{c}</div>
<nav class="seg-bar rise" style="--i:3" aria-label="Stage">{stages}</nav>
{sources}
<form class="eq-search rise list-form" style="--i:3" method="get" action="{BASE}">{keep}<label class="field"><input type="search" name="q" value="{qv}" placeholder=" "><span>Search name, email, message</span></label><button class="btn tonal" type="submit">Search</button></form>
{property_line}<div class="eq-list rise" style="--i:4">{list}</div>{usage}"#,
        head = crate::tools::tool_head("enquiries", None, ""),
        banner = flash_banner(&q),
        // Inside an app these are that app's enquiries, and nobody else's.
        sources = if crate::app_nav::mounted().is_some() {
            String::new()
        } else {
            format!(r#"<nav class="seg-bar md-status rise" style="--i:3" aria-label="App">{sources}</nav>"#)
        },
        a = tile("New", &new_total.to_string(), if new_total == 0 { "all caught up" } else { "waiting for a reply" }, "mail", if new_total > 0 { "amber" } else { "slate" }),
        b = tile("In progress", &open.to_string(), "replied, viewing booked, proposal sent…", "history", "blue"),
        c = tile("Last 30 days", &this_month.to_string(), "received, spam aside", "chart", "green"),
        keep = [("stage", if stage == "new" { "" } else { stage }), ("source", source), ("property", about)]
            .iter()
            .filter(|(_, v)| !v.is_empty())
            .map(|(k, v)| format!(r#"<input type="hidden" name="{k}" value="{}">"#, esc(v)))
            .collect::<String>(),
        qv = esc(&needle),
        list = if list.is_empty() {
            format!(r#"<div class="card padded"><p class="muted" style="margin:0">{}</p></div>"#, if stage == "new" && needle.is_empty() { "Nothing new. Enquiries about properties, project briefs and listener requests land here." } else { "Nothing here." })
        } else {
            list
        },
        usage = usage_card_titled("How it works", &[
            ("Where they come from", "A property's enquiry and viewing forms, the portfolio's project-brief form, and the podcast's guest, question, feedback and sponsorship form.", String::new()),
            ("Statuses", "Each app keeps its own (Viewing booked, Proposal sent, Accepted…); the tabs above group them into new, in progress and closed.", String::new()),
            ("Contacts and exports", "Everyone who writes also becomes a contact in the CRM. Real Estate and Portfolio enquiries download as CSV:", "/vuuut/properties/enquiries/export.csv  ·  /vuuut/portfolio/enquiries/export.csv".into()),
        ]),
    );
    page_for_role(actor.role, "Enquiries", "enquiries", Some(&actor.user), &body, true).into_response()
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(crate) struct SaveForm {
    status: String,
    note: String,
    back: String,
}

fn back_to(b: &str, id: &str) -> String {
    let base = if b.starts_with(BASE) && !b.contains("//") && !b.contains(['"', '<', '>', '\\', '#']) {
        b.to_string()
    } else {
        BASE.to_string()
    };
    if id.is_empty() {
        base
    } else {
        format!("{base}#e-{id}")
    }
}

pub(crate) async fn enquiry_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((source, id)): Path<(String, String)>,
    Form(f): Form<SaveForm>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(&back_to(&f.back, ""), "error", "That enquiry could not be found.");
    }
    match repo::save(&state.db, &source, &id, &f.status, &f.note).await {
        Ok(()) => flash_to(&back_to(&f.back, &id), "ok", "Saved."),
        Err(e) => flash_to(&back_to(&f.back, ""), "error", &e.message()),
    }
}

pub(crate) async fn enquiry_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((source, id)): Path<(String, String)>,
    Form(f): Form<SaveForm>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(&back_to(&f.back, ""), "error", "That enquiry could not be found.");
    }
    match repo::delete(&state.db, &source, &id).await {
        Ok(()) => flash_to(&back_to(&f.back, ""), "ok", "Deleted."),
        Err(e) => flash_to(&back_to(&f.back, ""), "error", &e.message()),
    }
}

/// The apps' old inbox addresses, now the Enquiries screen inside each.
pub(crate) async fn from_properties(Query(q): Query<HashMap<String, String>>) -> Response {
    let about = q.get("property").filter(|s| vuuut_core::ids::is_objectid(s));
    let tail = about.map(|id| format!("?stage=all&property={id}")).unwrap_or_default();
    Redirect::to(&format!("/vuuut/properties/inbox/{tail}")).into_response()
}

pub(crate) async fn from_portfolio() -> Response {
    Redirect::to("/vuuut/portfolio/inbox/").into_response()
}

pub(crate) async fn from_podcast() -> Response {
    Redirect::to("/vuuut/podcast/inbox/").into_response()
}

pub(crate) async fn hub_state(state: &AppState) -> (bool, String) {
    let n: i64 = repo::new_counts(&state.db).await.values().sum();
    (n > 0, if n == 0 { "Nothing new".into() } else { format!("{n} new") })
}
