//! Tools → Polls: the admin screens.
//!
//! The rules, the results arithmetic and the markup are
//! [`vuuut_core::polls`]; the queries [`vuuut_db::repos::polls`]; the public
//! half — the runtime, the vote API and the swap of placeholders for polls —
//! is `vuuut_front::polls`. Here:
//!
//! * **Polls** (`/vuuut/polls/`) — every poll as a card with its phase, its
//!   leading answers and its votes; tiles for what is live and how many
//!   voted this week; filters by phase.
//! * **New** (`/vuuut/polls/new/`) — the nine kinds, each a ready-made poll.
//! * **The editor** (`/vuuut/polls/{id}/`) — content, schedule, voting
//!   rules, results, design and embedding, beside a live preview the server
//!   draws with the site's own function (`assets/polls-editor.js`).
//! * **Results** (`/vuuut/polls/{id}/results/`) — every answer with counts
//!   and percentages, the average or NPS, votes per day, where they came
//!   from, written answers, a CSV of every ballot, and reset.
//!
//! A poll reaches a page three ways, all through one placeholder: the post
//! editor's Poll card (`assets/koenig-polls.js`), `{{poll "slug"}}` in a
//! theme, and the page builder's Poll widget.
//!
//! ## The security contract
//!
//! Administrators only: a poll shows on public pages, and its results and
//! written answers are visitors' data. Every write is origin-checked. What
//! the editor posts is read field by field into a document that passes
//! through `polls::normalise`; everything drawn is escaped.

use super::*;
use vuuut_core::polls::{self as rules, Opt, Phase, Poll};
use vuuut_db::repos::polls::{self as repo, PollRow};

pub(crate) const BASE: &str = "/vuuut/polls/";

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

fn editor_hash() -> &'static str {
    static HASH: std::sync::LazyLock<String> =
        std::sync::LazyLock::new(|| crate::asset_hash(include_str!("../assets/polls-editor.js")));
    &HASH
}

fn tz(state: &AppState) -> chrono_tz::Tz {
    vuuut_front::polls::site_tz(state)
}

/// A stored UTC time as a `datetime-local` value in the site's zone.
fn to_local(stored: &str, tz: chrono_tz::Tz) -> String {
    use chrono::TimeZone;
    chrono::NaiveDateTime::parse_from_str(stored, "%Y-%m-%d %H:%M:%S")
        .map(|n| chrono::Utc.from_utc_datetime(&n).with_timezone(&tz).format("%Y-%m-%dT%H:%M").to_string())
        .unwrap_or_default()
}

/// A `datetime-local` value, read in the site's zone, as stored UTC.
fn from_local(raw: &str, tz: chrono_tz::Tz) -> String {
    use chrono::TimeZone;
    let Ok(n) = chrono::NaiveDateTime::parse_from_str(raw.trim(), "%Y-%m-%dT%H:%M") else { return String::new() };
    tz.from_local_datetime(&n)
        .earliest()
        .map(|d| vuuut_core::dates::to_db_string(&d.with_timezone(&chrono::Utc)))
        .unwrap_or_default()
}

/// "12 Dec 2026, 09:00" in the site's zone.
fn when(stored: &str, tz: chrono_tz::Tz) -> String {
    use chrono::TimeZone;
    chrono::NaiveDateTime::parse_from_str(stored, "%Y-%m-%d %H:%M:%S")
        .map(|n| chrono::Utc.from_utc_datetime(&n).with_timezone(&tz).format("%-d %b %Y, %H:%M").to_string())
        .unwrap_or_default()
}

fn ago(stored: &str) -> String {
    let Ok(n) = chrono::NaiveDateTime::parse_from_str(stored, "%Y-%m-%d %H:%M:%S") else { return "—".into() };
    let secs = (chrono::Utc::now().naive_utc() - n).num_seconds().max(0);
    match secs {
        0..=59 => "just now".into(),
        60..=3599 => format!("{} min ago", secs / 60),
        3600..=86_399 => format!("{} h ago", secs / 3600),
        _ => format!("{} days ago", secs / 86_400),
    }
}

fn phase_chip(ph: Phase) -> String {
    let tone = match ph {
        Phase::Open => "green",
        Phase::Upcoming => "blue",
        Phase::Draft => "grey",
        _ => "amber",
    };
    format!(r#"<span class="pl-phase pl-phase-{tone}"><i></i>{}</span>"#, ph.label())
}

/// What the schedule says, in a line.
fn schedule_line(p: &Poll, ph: Phase, tz: chrono_tz::Tz) -> String {
    let s = &p.schedule;
    match ph {
        Phase::Upcoming => format!("Opens {}", when(&s.starts_at, tz)),
        Phase::Open if !s.ends_at.is_empty() => format!("Closes {}", when(&s.ends_at, tz)),
        Phase::Open if s.max_votes > 0 => format!("Closes at {}", rules::plural(s.max_votes, "vote", "votes")),
        Phase::Open => "Open until closed".into(),
        Phase::Ended => format!("Ended {}", when(&s.ends_at, tz)),
        Phase::Full => "Vote limit reached".into(),
        Phase::Closed => "Closed by hand".into(),
        Phase::Draft if !s.starts_at.is_empty() => format!("Draft · set to open {}", when(&s.starts_at, tz)),
        Phase::Draft => "Draft — shows nowhere yet".into(),
    }
}

fn kind_badge(kind: &str) -> String {
    format!(r#"<span class="pl-kind">{}{}</span>"#, svg(kind_icon(kind)), esc(rules::kind_label(kind)))
}

/// The admin's icon for each kind (the admin's own icon set).
fn kind_icon(kind: &str) -> &'static str {
    match kind {
        "multiple" => "list",
        "image" => "image",
        "yesno" => "check",
        "rating" => "star",
        "nps" => "trending",
        "ranking" => "indent",
        "reaction" => "heart",
        "open" => "comment",
        _ => "chart",
    }
}

fn kind_tint(kind: &str) -> &'static str {
    match kind {
        "multiple" => "blue",
        "image" => "pink",
        "yesno" => "green",
        "rating" => "amber",
        "nps" => "teal",
        "ranking" => "purple",
        "reaction" => "red",
        "open" => "blue",
        _ => "purple",
    }
}

fn usage_code(slug: &str) -> String {
    format!(
        r#"<code class="pl-code" data-copy="{{{{poll &quot;{s}&quot;}}}}" title="Copy — use in a theme template">{{{{poll "{s}"}}}}</code>"#,
        s = esc(slug)
    )
}

/// The leading answers as small bars, for the list.
fn glimpse(p: &Poll, s: &rules::Summary) -> String {
    match p.kind.as_str() {
        "rating" if s.total > 0 => format!(
            r#"<div class="pl-big"><b>{:.1}</b><span>★ average of {}</span></div>"#,
            s.average.unwrap_or(0.0),
            esc(&rules::plural(s.total, "rating", "ratings"))
        ),
        "nps" if s.total > 0 => {
            let (score, ..) = s.nps.unwrap_or_default();
            format!(
                r#"<div class="pl-big"><b>{}{score}</b><span>NPS from {}</span></div>"#,
                if score > 0 { "+" } else { "" },
                esc(&rules::plural(s.total, "answer", "answers"))
            )
        }
        "open" => format!(r#"<div class="pl-big"><b>{}</b><span>written answers</span></div>"#, s.total),
        _ if s.total == 0 => {
            let names: Vec<String> =
                p.choices().into_iter().take(4).map(|(_, l)| format!("<li>{}</li>", esc(&l))).collect();
            format!(r#"<ul class="pl-opts-mini">{}</ul>"#, names.join(""))
        }
        _ => {
            let mut lines = s.lines.clone();
            if p.kind != "ranking" {
                lines.sort_by(|a, b| b.count.cmp(&a.count));
            }
            let rows: String = lines
                .iter()
                .take(3)
                .map(|l| {
                    format!(
                        r#"<li class="{win}"><span class="pl-gl-top"><span>{emoji}{label}</span><b>{pct}</b></span><span class="pl-gl-bar"><i style="width:{w:.1}%"></i></span></li>"#,
                        win = if l.winner { "pl-win" } else { "" },
                        emoji = if l.emoji.is_empty() { String::new() } else { format!("{} ", esc(&l.emoji)) },
                        label = esc(&l.label),
                        pct = rules::pct_label(l.pct),
                        w = l.pct,
                    )
                })
                .collect();
            format!(r#"<ul class="pl-glimpse">{rows}</ul>"#)
        }
    }
}

// ---------------------------------------------------------------------------
// the list
// ---------------------------------------------------------------------------

pub(crate) async fn polls_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let rows = repo::list(&state.db).await.unwrap_or_else(|e| {
        tracing::error!("polls: list failed: {e}");
        Vec::new()
    });
    let tz = tz(&state);
    let phases: Vec<Phase> = rows.iter().map(|r| r.phase()).collect();
    let count = |f: &dyn Fn(Phase) -> bool| phases.iter().filter(|p| f(**p)).count();
    let live = count(&|p| p == Phase::Open);
    let scheduled = count(&|p| p == Phase::Upcoming);
    let ended = count(&|p| p.is_over());
    let drafts = count(&|p| p == Phase::Draft);
    let week = (chrono::Utc::now() - chrono::Duration::days(7)).format("%Y-%m-%d").to_string();
    let (all_votes, recent) = repo::totals(&state.db, &week).await.unwrap_or_default();

    let filter = q.get("show").map(String::as_str).unwrap_or("all");
    let keep = |ph: Phase| match filter {
        "live" => ph == Phase::Open,
        "scheduled" => ph == Phase::Upcoming,
        "ended" => ph.is_over(),
        "drafts" => ph == Phase::Draft,
        _ => true,
    };

    let body = if rows.is_empty() {
        let kinds: String = rules::KINDS
            .iter()
            .map(|(k, label, desc, _)| {
                format!(
                    r#"<form method="post" action="{BASE}new/"><input type="hidden" name="kind" value="{k}"><button class="pl-kind-card" type="submit"><span class="ic tint-{tint}">{ic}</span><b>{label}</b><small>{desc}</small></button></form>"#,
                    tint = kind_tint(k),
                    ic = svg(kind_icon(k)),
                )
            })
            .collect();
        format!(
            r#"<div class="card pl-empty rise" style="--i:2"><div class="pl-empty-art" aria-hidden="true"><i style="--h:72%"></i><i style="--h:44%"></i><i style="--h:90%"></i><i style="--h:30%"></i></div><h2>Ask your readers anything</h2>
<p class="muted">Polls, ratings, rankings and open questions — with a schedule, rules for who may vote and how often, and live results. Place them in any post or page, in a theme, or in the page builder.</p></div>
<div class="section rise" style="--i:3">Start with a kind</div><div class="pl-kinds rise" style="--i:3">{kinds}</div>"#
        )
    } else {
        let mut cards = String::new();
        for (row, ph) in rows.iter().zip(&phases) {
            if !keep(*ph) {
                continue;
            }
            let t = repo::tally(&state.db, &row.id).await.unwrap_or_default();
            let s = rules::summarise(&row.data, &t);
            cards.push_str(&format!(
                r#"<article class="card pl-card">
<div class="pl-card-top">{kind}{chip}</div>
<a class="pl-card-q" href="{BASE}{id}/">{q}</a>
<div class="pl-card-body">{glimpse}</div>
<div class="pl-card-foot"><span class="pl-votes">{votes_ic}<b>{votes}</b></span><span class="muted">{sched}</span></div>
<div class="pl-card-actions">{code}<span class="pl-card-btns"><a class="icon-btn" href="{BASE}{id}/results/" title="Results" aria-label="Results">{chart}</a><a class="btn tonal small" href="{BASE}{id}/">{edit} Edit</a></span></div>
</article>"#,
                kind = kind_badge(&row.kind),
                chip = phase_chip(*ph),
                id = esc(&row.id),
                q = esc(if row.data.question.is_empty() { &row.name } else { &row.data.question }),
                glimpse = glimpse(&row.data, &s),
                votes_ic = svg("group"),
                votes = esc(&rules::plural(row.votes, if row.kind == "open" { "answer" } else { "vote" }, if row.kind == "open" { "answers" } else { "votes" })),
                sched = esc(&schedule_line(&row.data, *ph, tz)),
                code = usage_code(&row.slug),
                chart = svg("chart"),
                edit = svg("edit"),
            ));
        }
        if cards.is_empty() {
            cards = r#"<div class="card padded muted">No polls here.</div>"#.into();
        }
        let tab = |key: &str, label: &str, n: usize| {
            format!(
                r#"<a class="seg{on}" href="{BASE}{q}">{label}{b}<span style="width:8px"></span></a>"#,
                on = if key == filter { " on" } else { "" },
                q = if key == "all" { String::new() } else { format!("?show={key}") },
                b = if n > 0 { format!(r#" <span class="lm-badge">{n}</span>"#) } else { String::new() },
            )
        };
        format!(
            r#"<div class="dr-tiles rise" style="--i:2">{t1}{t2}{t3}{t4}</div>
<nav class="seg-bar rise" style="--i:3" aria-label="Show">{a}{b}{c}{d}{e}</nav>
<div class="pl-grid rise" style="--i:3">{cards}</div>"#,
            t1 = crate::ecom::tile(
                "Live now",
                &live.to_string(),
                "taking votes",
                Some(&format!("{BASE}?show=live")),
                "bolt",
                "green"
            ),
            t2 = crate::ecom::tile(
                "Scheduled",
                &scheduled.to_string(),
                "open later",
                Some(&format!("{BASE}?show=scheduled")),
                "calendar",
                "blue"
            ),
            t3 = crate::ecom::tile(
                "Votes",
                &rules::plural(all_votes, "", "").trim().to_string(),
                "on every poll",
                None,
                "group",
                "purple"
            ),
            t4 = crate::ecom::tile(
                "This week",
                &rules::plural(recent, "", "").trim().to_string(),
                "votes in 7 days",
                None,
                "trending",
                "amber"
            ),
            a = tab("all", "All", 0),
            b = tab("live", "Live", live),
            c = tab("scheduled", "Scheduled", scheduled),
            d = tab("ended", "Ended", ended),
            e = tab("drafts", "Drafts", drafts),
        )
    };
    page_for_role(
        actor.role,
        "Polls",
        "tools",
        Some(&actor.user),
        &format!(
            "{head}{banner}{body}",
            head = crate::tools::tool_head(
                "polls",
                None,
                &format!(r#"<a class="btn" href="{BASE}new/">{} New poll</a>"#, svg("add"))
            ),
            banner = flash_banner(&q),
        ),
        true,
    )
    .into_response()
}

// ---------------------------------------------------------------------------
// new
// ---------------------------------------------------------------------------

/// A drawing of each kind, so the cards say what they make at a glance.
fn kind_sketch(kind: &str) -> &'static str {
    match kind {
        "multiple" => r#"<i class="pk-row on sq"></i><i class="pk-row on sq"></i><i class="pk-row sq"></i>"#,
        "image" => r#"<span class="pk-pics"><i class="on"></i><i></i><i></i></span>"#,
        "yesno" => r#"<span class="pk-yn"><i class="on">👍 Yes</i><i>👎 No</i></span>"#,
        "rating" => r#"<span class="pk-stars">★★★★<em>★</em></span>"#,
        "nps" => {
            r#"<span class="pk-nps"><i></i><i></i><i></i><i></i><i></i><i></i><i></i><i class="on"></i><i></i><i></i><i></i></span>"#
        }
        "ranking" => r#"<span class="pk-rank"><i>1</i><i>2</i><i>3</i></span>"#,
        "reaction" => r#"<span class="pk-emo">😍 😂 😮 😢</span>"#,
        "open" => r#"<span class="pk-open"><i></i><i></i></span>"#,
        _ => r#"<i class="pk-row on"></i><i class="pk-row"></i><i class="pk-row"></i>"#,
    }
}

pub(crate) async fn poll_new_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let cards: String = rules::KINDS
        .iter()
        .map(|(k, label, desc, _)| {
            format!(
                r#"<form method="post" action="{BASE}new/"><input type="hidden" name="kind" value="{k}"><button class="pl-new-card" type="submit"><span class="pl-sketch pks-{k}" aria-hidden="true">{sketch}</span><span class="pl-new-text"><span class="ic tint-{tint}">{ic}</span><b>{label}</b><small>{desc}</small></span></button></form>"#,
                sketch = kind_sketch(k),
                tint = kind_tint(k),
                ic = svg(kind_icon(k)),
            )
        })
        .collect();
    page_for_role(
        actor.role,
        "New poll",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{banner}<div class="section rise" style="--i:2">What kind of poll?</div><p class="muted rise" style="--i:2;margin:-4px 0 16px">Each starts as a ready-made draft you can change completely — the question, answers, schedule, voting rules and design.</p><div class="pl-new-grid rise" style="--i:3">{cards}</div>"#,
            head = crate::tools::tool_head_back("polls", BASE, None, ""),
            banner = flash_banner(&q),
        ),
        true,
    )
    .into_response()
}

pub(crate) async fn poll_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    let kind = f.get("kind").map(String::as_str).unwrap_or("single");
    let p = rules::template(kind);
    let name: String = p.question.chars().take(120).collect();
    match repo::insert(&state.db, &name, "draft", &p).await {
        Ok(id) => Redirect::to(&format!("{BASE}{id}/")).into_response(),
        Err(e) => {
            tracing::error!("polls: create failed: {e}");
            flash_to(&format!("{BASE}new/"), "error", "The poll could not be created.")
        }
    }
}

// ---------------------------------------------------------------------------
// the editor
// ---------------------------------------------------------------------------

fn sel(name: &str, label: &str, value: &str, choices: &[(&str, &str)]) -> String {
    let opts: String = choices
        .iter()
        .map(|(v, l)| {
            format!(
                r#"<option value="{v}"{s}>{l}</option>"#,
                v = esc(v),
                l = esc(l),
                s = if *v == value { " selected" } else { "" }
            )
        })
        .collect();
    format!(
        r#"<label class="field fixed"><select name="{name}">{opts}</select><span>{label}</span>{caret}</label>"#,
        name = esc(name),
        label = esc(label),
        caret = crate::settings::SELECT_CARET,
    )
}

fn text_field(name: &str, label: &str, value: &str, extra: &str) -> String {
    format!(
        r#"<label class="field"><input name="{name}" value="{v}" placeholder=" "{extra}><span>{label}</span></label>"#,
        name = esc(name),
        v = esc(value),
        label = esc(label),
    )
}

/// A set of choice cards (radio buttons drawn as cards).
fn choice_cards(name: &str, value: &str, choices: &[(&str, &str, &str)]) -> String {
    let items: String = choices
        .iter()
        .map(|(v, title, detail)| {
            format!(
                r#"<label class="pl-choice"><input type="radio" name="{name}" value="{v}"{c}><span><b>{title}</b><small>{detail}</small></span></label>"#,
                name = esc(name),
                v = esc(v),
                c = if *v == value { " checked" } else { "" },
                title = esc(title),
                detail = esc(detail),
            )
        })
        .collect();
    format!(r#"<div class="pl-choices">{items}</div>"#)
}

fn opt_row(o: &Opt) -> String {
    format!(
        r#"<li class="pl-opt" draggable="true"><span class="pl-grip" title="Drag to reorder" aria-hidden="true"></span><input type="hidden" name="opt_id" value="{id}">
<input class="pl-opt-emoji" name="opt_emoji" value="{emoji}" maxlength="8" placeholder="🙂" aria-label="Emoji" data-only="reaction yesno single multiple ranking">
<input class="pl-opt-label" name="opt_label" value="{label}" maxlength="200" placeholder="Answer" aria-label="Answer">
<span class="pl-opt-img" data-only="image"><span class="pl-thumb"{thumb}></span><input name="opt_image" value="{image}" placeholder="Image address" aria-label="Image address"><button type="button" class="btn text small" data-pick-image>{lib} Library</button></span>
<button type="button" class="icon-btn" data-remove-opt title="Remove answer" aria-label="Remove answer">{del}</button></li>"#,
        id = esc(&o.id),
        emoji = esc(&o.emoji),
        label = esc(&o.label),
        image = esc(&o.image),
        thumb = if o.image.is_empty() {
            String::new()
        } else {
            format!(r#" style="background-image:url('{}')""#, esc(&o.image))
        },
        lib = svg("library"),
        del = svg("delete"),
    )
}

pub(crate) async fn poll_edit_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    if !vuuut_core::ids::is_objectid(&id) {
        return (StatusCode::NOT_FOUND, "not found").into_response();
    }
    let Some(row) = repo::find(&state.db, &id).await.ok().flatten() else {
        return flash_to(BASE, "error", "That poll no longer exists.");
    };
    let tz = tz(&state);
    let p = &row.data;
    let ph = row.phase();
    let k = p.kind.as_str();

    let kinds: Vec<(&str, &str)> = rules::KINDS.iter().map(|k| (k.0, k.1)).collect();
    let opts: String = p.options.iter().map(opt_row).collect();
    let blank = opt_row(&Opt::default());
    let scale_choices: Vec<(String, String)> = (3..=10).map(|n| (n.to_string(), format!("{n} stars"))).collect();
    let scale_refs: Vec<(&str, &str)> = scale_choices.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();

    let content = format!(
        r#"<section class="pl-panel" data-panel="content">
<div class="card padded"><div class="pl-row2">{kind}{name}</div>
<label class="field"><input name="question" value="{question}" maxlength="300" placeholder=" " required><span>Question</span></label>
<label class="field" style="margin-bottom:0"><textarea name="description" rows="2" maxlength="1000" placeholder=" ">{desc}</textarea><span>Description (optional)</span></label></div>

<div class="card padded pl-answers" data-only="single multiple image yesno ranking reaction"><div class="pl-card-head"><b>Answers</b><span class="muted" data-only="yesno">A yes/no poll always has two answers; rename them or change their emoji.</span><span class="muted" data-only="reaction">Each answer is an emoji with a word under it.</span><span class="muted" data-only="image">Each answer is a picture — from the library or any address.</span></div>
<ol class="pl-opts" data-max="{max_opts}">{opts}</ol>
<template id="pl-opt-tpl">{blank}</template>
<button type="button" class="btn tonal small" data-add-opt data-hide-for="yesno">{add} Add answer</button></div>

<div class="card padded"><div class="pl-card-head"><b>How readers answer</b></div>
<div data-only="image">{pick_many}</div>
<div class="pl-row2" data-only="multiple image-many">{min}{max}</div>
<div data-only="single multiple">{other}<div class="pl-indent">{other_label}</div></div>
<div data-hide-for="yesno reaction rating nps open">{shuffle}</div>
<div data-only="rating">{scale}</div>
<div class="pl-row2" data-only="rating nps">{low}{high}</div>
<p class="muted pl-only-note" data-only="open">Readers write up to 1,000 characters. Their answers are listed under Results — never shown on the site.</p>
<p class="muted pl-only-note" data-only="nps">Scored the standard way: 9–10 promoters, 7–8 passives, 0–6 detractors; NPS = % promoters − % detractors.</p>
<p class="muted pl-only-note" data-only="ranking">Readers drag the answers into order (or use the arrows). First of n answers earns n points.</p>
</div>
</section>"#,
        kind = sel("kind", "Type", k, &kinds),
        name = text_field("name", "Name in the admin", &row.name, r#" maxlength="120""#),
        question = esc(&p.question),
        desc = esc(&p.description),
        max_opts = rules::MAX_OPTIONS,
        add = svg("add"),
        pick_many =
            crate::editor::toggle_row("pick_many", "Readers may pick several pictures", "Otherwise one.", p.pick_many),
        min = text_field("min_choices", "At least", &p.min_choices.to_string(), r#" type="number" min="1" max="20""#),
        max = text_field(
            "max_choices",
            "At most (0 = no limit)",
            &p.max_choices.to_string(),
            r#" type="number" min="0" max="20""#
        ),
        other = crate::editor::toggle_row(
            "allow_other",
            "An “Other” answer",
            "With a box to say what. Written answers are listed under Results.",
            p.allow_other
        ),
        other_label = text_field("other_label", "Its label", &p.other_label, r#" maxlength="60""#),
        shuffle = crate::editor::toggle_row(
            "shuffle",
            "Shuffle the answers",
            "A fresh order for every reader, so the first answer is not favoured.",
            p.shuffle
        ),
        scale = sel("scale", "Stars", &p.scale.to_string(), &scale_refs),
        low = text_field("low_label", "Low end label", &p.low_label, r#" maxlength="60""#),
        high = text_field("high_label", "High end label", &p.high_label, r#" maxlength="60""#),
    );

    let status_now = if row.status == "closed" {
        "closed"
    } else if row.status == "active" {
        "active"
    } else {
        "draft"
    };
    let schedule = format!(
        r#"<section class="pl-panel" data-panel="schedule" hidden>
<div class="card padded"><div class="pl-card-head"><b>Status</b>{chip}</div>
{status}</div>
<div class="card padded"><div class="pl-card-head"><b>When it is open</b><span class="muted">Times are in the site's timezone, {tzname}.</span></div>
<div class="pl-row2"><label class="field"><input type="datetime-local" name="starts_at" value="{starts}"><span>Opens (blank: when set live)</span></label><label class="field"><input type="datetime-local" name="ends_at" value="{ends}"><span>Closes (blank: when closed by hand)</span></label></div>
<div class="pl-row2">{before}{after}</div>
{max_votes}
<p class="muted pl-only-note">Pages are cached, so a scheduled poll is drawn hidden and appears the moment it opens; a poll set to disappear is taken off every page when it ends.</p></div>
</section>"#,
        chip = phase_chip(ph),
        status = choice_cards(
            "status",
            status_now,
            &[
                ("draft", "Draft", "Shows nowhere."),
                ("active", "Live", "Shows wherever it is placed, on its schedule."),
                ("closed", "Closed", "Stops voting now; shows what “after it ends” says.")
            ]
        ),
        tzname = esc(tz.name()),
        starts = to_local(&p.schedule.starts_at, tz),
        ends = to_local(&p.schedule.ends_at, tz),
        before = sel(
            "before",
            "Before it opens",
            &p.schedule.before,
            &[("hide", "Hide it"), ("notice", "Show “Voting opens on…”")]
        ),
        after = sel(
            "after",
            "After it ends",
            &p.schedule.after,
            &[
                ("results", "Show the final results"),
                ("notice", "Show “This poll has closed”"),
                ("hide", "Remove it from the page")
            ]
        ),
        max_votes = text_field(
            "max_votes",
            "Close after this many votes (0 = no limit)",
            &p.schedule.max_votes.to_string(),
            r#" type="number" min="0""#
        ),
    );

    let voting = format!(
        r#"<section class="pl-panel" data-panel="voting" hidden>
<div class="card padded"><div class="pl-card-head"><b>Who can vote</b></div>{who}</div>
<div class="card padded"><div class="pl-card-head"><b>How often</b></div>
{repeat}
{change}
{network}
<p class="muted pl-only-note">A reader is recognised by their member account when signed in, otherwise by a cookie set when they vote. Neither is stored as it is — only a keyed hash.</p></div>
<div class="card padded"><div class="pl-card-head"><b>Words</b></div>
<div class="pl-row2">{button}{thanks}</div>
<div class="pl-row2">{closed}{members}</div></div>
</section>"#,
        who = choice_cards(
            "who",
            &p.voting.who,
            &[("anyone", "Anyone", "Every visitor."), ("members", "Members", "Signed-in members, free or paid."), ("paid", "Paid members", "Paid and complimentary members.")]
        ),
        repeat = sel("repeat", "Each reader may vote", &p.voting.repeat, &[("once", "Once"), ("daily", "Once a day")]),
        change = crate::editor::toggle_row("allow_change", "Let readers change their vote", "Their earlier vote is replaced, never counted twice. Only with “Once”.", p.voting.allow_change),
        network = crate::editor::toggle_row("per_network", "One vote per network", "Stricter: a second browser on the same connection cannot vote again. An office or school shares one connection.", p.voting.per_network),
        button = text_field("t_button", "Button (blank: Vote)", &p.text.button, r#" maxlength="40""#),
        thanks = text_field("t_thanks", "Thank-you message", &p.text.thanks, r#" maxlength="200""#),
        closed = text_field("t_closed", "Closed message", &p.text.closed, r#" maxlength="200""#),
        members = text_field("t_members", "Members-only message", &p.text.members, r#" maxlength="200""#),
    );

    let results = format!(
        r#"<section class="pl-panel" data-panel="results" hidden>
<div class="card padded"><div class="pl-card-head"><b>When readers see results</b></div>{show}</div>
<div class="card padded"><div class="pl-card-head"><b>What they show</b></div>
{percent}{counts}{total}{winner}
{sort}</div>
</section>"#,
        show = choice_cards(
            "r_show",
            &p.results.show,
            &[
                ("after_vote", "After voting", "Results replace the form once a reader has voted."),
                ("always", "Always", "Anyone can look before voting."),
                ("after_end", "When it ends", "Nobody sees results while it is open."),
                ("never", "Never", "Only you, under Results."),
            ]
        ),
        percent = crate::editor::toggle_row(
            "r_percent",
            "Percentages",
            "Each answer's share of the votes.",
            p.results.percent
        ),
        counts =
            crate::editor::toggle_row("r_counts", "Vote counts", "How many votes each answer has.", p.results.counts),
        total = crate::editor::toggle_row("r_total", "Total votes", "Under the results.", p.results.total),
        winner = crate::editor::toggle_row(
            "r_winner",
            "Mark the leading answer",
            "“Leading” while open, “Winner” once it ends.",
            p.results.winner
        ),
        sort =
            sel("r_sort", "Order of results", &p.results.sort, &[("order", "As asked"), ("votes", "Most votes first")]),
    );

    let design = format!(
        r#"<section class="pl-panel" data-panel="design" hidden>
<div class="card padded"><div class="pl-card-head"><b>Look</b></div>
{layout}
<div class="pl-row3">{theme}{width}{align}</div></div>
<div class="card padded"><div class="pl-card-head"><b>Colour and shape</b></div>
<div class="pl-color"><label class="pl-swatch"><input type="color" name="s_accent_pick" value="{accent_pick}"><span>Accent</span></label><label class="switch-line" style="margin:0"><input type="checkbox" name="s_accent_site" value="1"{site_accent}><span><b>Use the theme's accent colour</b><span class="muted">Follows the site as it changes.</span></span></label></div>
<label class="pl-range"><span>Corner radius <output>{radius}px</output></span><input type="range" name="s_radius" min="0" max="32" value="{radius}"></label>
{bars}</div>
</section>"#,
        layout = choice_cards(
            "s_layout",
            &p.style.layout,
            &[
                ("card", "Card", "A bordered box that lifts off the page."),
                ("bold", "Bold", "A tinted panel in the accent colour."),
                ("plain", "Plain", "No box — part of the text.")
            ]
        ),
        theme = sel(
            "s_theme",
            "Colours",
            &p.style.theme,
            &[("auto", "Follow the theme"), ("light", "Always light"), ("dark", "Always dark")]
        ),
        width = sel(
            "s_width",
            "Width",
            &p.style.width,
            &[("content", "Text width"), ("wide", "Wide"), ("full", "Full width")]
        ),
        align = sel("s_align", "Alignment", &p.style.align, &[("left", "Left"), ("center", "Centred")]),
        accent_pick = if p.style.accent.is_empty() { "#3a5ccc".to_string() } else { p.style.accent.clone() },
        site_accent = if p.style.accent.is_empty() { " checked" } else { "" },
        radius = p.style.radius,
        bars = sel(
            "s_bars",
            "Result bars",
            &p.style.bars,
            &[("solid", "Slim bars"), ("soft", "Tall soft bars"), ("striped", "Striped")]
        ),
    );

    let embed = format!(
        r#"<section class="pl-panel" data-panel="embed" hidden>
<div class="card padded"><div class="pl-card-head"><b>Address</b></div>{slug}<p class="muted pl-only-note">The handle themes and links use. Changing it breaks theme code that uses the old one; posts and the page builder use the poll's id and are not affected.</p></div>
<div class="card pl-embed"><div class="section">Put it on the site</div>
<div class="pl-embed-row"><span>{post} In a post or page</span><p>Type <code>/poll</code> in the editor, or choose <b>Poll</b> from the + menu, then pick this poll.</p></div>
<div class="pl-embed-row"><span>{code} In a theme</span><p>{usage} — anywhere in a template: a sidebar, the end of every post, the home page.</p></div>
<div class="pl-embed-row"><span>{layout} In the page builder</span><p>Add the <b>Poll</b> widget and choose this poll.</p></div>
<div class="pl-embed-row"><span>{eye} Where it shows</span><p>Only while it is live and inside its schedule; edits show everywhere at once.</p></div>
</div>
</section>"#,
        slug = text_field("slug", "Handle", &row.slug, r#" maxlength="80" pattern="[a-z0-9\-]+""#),
        post = svg("posts"),
        code = svg("code"),
        layout = svg("layout"),
        eye = svg("eye"),
        usage = usage_code(&row.slug),
    );

    let tabs = [
        ("content", "Content"),
        ("schedule", "Schedule"),
        ("voting", "Voting"),
        ("results", "Results"),
        ("design", "Design"),
        ("embed", "Embed"),
    ]
    .iter()
    .enumerate()
    .map(|(i, (k, l))| {
        format!(
            r#"<button type="button" class="seg{on}" data-tab="{k}">{l}</button>"#,
            on = if i == 0 { " on" } else { "" }
        )
    })
    .collect::<String>();

    let publish = match row.status.as_str() {
        "draft" => format!(
            r#"<button class="btn" type="submit" name="action" value="publish" form="pl-form">{} Publish</button>"#,
            svg("eye")
        ),
        "active" => format!(
            r#"<button class="btn text" type="submit" name="action" value="close" form="pl-form" data-confirm="Close this poll?|Voting stops now. You can reopen it later.">{} Close poll</button>"#,
            svg("lock")
        ),
        _ => format!(
            r#"<button class="btn text" type="submit" name="action" value="reopen" form="pl-form">{} Reopen</button>"#,
            svg("repeat")
        ),
    };
    let head = crate::tools::tool_head_back(
        "polls",
        BASE,
        Some("pl-form"),
        &format!(
            r#"<a class="btn text" href="{BASE}{id}/results/">{chart} Results <span class="lm-badge">{votes}</span></a>{publish}"#,
            id = esc(&row.id),
            chart = svg("chart"),
            votes = row.votes,
        ),
    );
    let body = format!(
        r#"{head}{banner}
<form id="pl-form" data-no-boost class="pl-editor rise" style="--i:2" method="post" action="{BASE}{id}/" data-preview="{BASE}{id}/preview/" data-kind="{k}" data-unsplash="{unsplash}">
<div class="pl-cols"><div class="pl-main">
<div class="pl-title"><div>{kind_badge}{chip}</div><span class="muted">{sched}</span></div>
<nav class="seg-bar pl-tabs" role="tablist">{tabs}</nav>
{content}{schedule}{voting}{results}{design}{embed}
<div class="card pl-danger"><div><b>Duplicate or delete</b><span class="muted">A copy starts as a draft with no votes. Deleting removes the poll and every vote, from every page.</span></div>
<div><button class="btn text" type="submit" form="pl-dup">{copy} Duplicate</button><button class="btn text danger" type="submit" form="pl-del" data-confirm="Delete this poll?|It disappears from every page, and its {votes} votes are deleted.">{del} Delete</button></div></div>
</div>
<aside class="pl-side"><div class="card pl-preview"><div class="pl-preview-head"><b>Preview</b><span class="pl-seg"><button type="button" class="on" data-view="vote">Voting</button><button type="button" data-view="results">Results</button></span><span class="pl-seg"><button type="button" class="on" data-scheme="light" title="Light page">{sun}</button><button type="button" data-scheme="dark" title="Dark page">{moon}</button></span></div>
<iframe class="pl-frame" title="Poll preview" sandbox="allow-scripts"></iframe>
<p class="muted pl-preview-note">Results here use sample numbers. The preview runs the real poll script, but votes go nowhere.</p></div></aside>
</div></form>
<form id="pl-dup" method="post" action="{BASE}{id}/duplicate/" hidden></form>
<form id="pl-del" method="post" action="{BASE}{id}/delete/" hidden></form>
<script src="{assets}/media-picker.js?v={mp}" defer></script>
<script src="{assets}/unsplash-picker.js" defer></script>
<script src="{assets}/polls-editor.js?v={hash}" defer></script>"#,
        banner = flash_banner(&q),
        id = esc(&row.id),
        unsplash = esc(&crate::editor::unsplash_headers(&state).to_string()),
        kind_badge = kind_badge(k),
        chip = phase_chip(ph),
        sched = esc(&schedule_line(p, ph, tz)),
        copy = svg("copy"),
        del = svg("delete"),
        votes = row.votes,
        sun = crate::shell::svg_stroke("sun"),
        moon = crate::shell::svg_stroke("moon"),
        assets = crate::assets::ASSETS,
        mp = crate::asset_hash(include_str!("../assets/media-picker.js")),
        hash = editor_hash(),
    );
    page_for_role(actor.role, &format!("{} · Polls", row.name), "tools", Some(&actor.user), &body, true).into_response()
}

/// The editor's fields, read into a poll. `(name, slug, status, poll)`.
fn posted(pairs: &[(String, String)], tz: chrono_tz::Tz) -> (String, String, String, Poll) {
    let get = |k: &str| pairs.iter().find(|(key, _)| key == k).map(|(_, v)| v.trim().to_string()).unwrap_or_default();
    let all =
        |k: &str| -> Vec<String> { pairs.iter().filter(|(key, _)| key == k).map(|(_, v)| v.to_string()).collect() };
    let on = |k: &str| get(k) == "1";
    let num = |k: &str| get(k).parse::<u64>().unwrap_or(0);

    let ids = all("opt_id");
    let labels = all("opt_label");
    let images = all("opt_image");
    let emojis = all("opt_emoji");
    let options: Vec<Opt> = labels
        .iter()
        .enumerate()
        .map(|(i, label)| Opt {
            id: ids.get(i).cloned().unwrap_or_default(),
            label: label.clone(),
            image: images.get(i).cloned().unwrap_or_default(),
            emoji: emojis.get(i).cloned().unwrap_or_default(),
        })
        .collect();

    let p = Poll {
        kind: get("kind"),
        question: get("question"),
        description: pairs
            .iter()
            .find(|(k, _)| k == "description")
            .map(|(_, v)| v.replace("\r\n", "\n"))
            .unwrap_or_default(),
        options,
        min_choices: num("min_choices") as u32,
        max_choices: num("max_choices") as u32,
        pick_many: on("pick_many"),
        allow_other: on("allow_other"),
        other_label: get("other_label"),
        shuffle: on("shuffle"),
        scale: num("scale") as u32,
        low_label: get("low_label"),
        high_label: get("high_label"),
        schedule: rules::Schedule {
            starts_at: from_local(&get("starts_at"), tz),
            ends_at: from_local(&get("ends_at"), tz),
            before: get("before"),
            after: get("after"),
            max_votes: num("max_votes"),
        },
        voting: rules::Voting {
            who: get("who"),
            repeat: get("repeat"),
            allow_change: on("allow_change"),
            per_network: on("per_network"),
        },
        results: rules::ResultsRules {
            show: get("r_show"),
            counts: on("r_counts"),
            percent: on("r_percent"),
            total: on("r_total"),
            winner: on("r_winner"),
            sort: get("r_sort"),
        },
        text: rules::Texts {
            button: get("t_button"),
            thanks: get("t_thanks"),
            closed: get("t_closed"),
            members: get("t_members"),
        },
        style: rules::Style {
            theme: get("s_theme"),
            accent: if on("s_accent_site") { String::new() } else { get("s_accent_pick") },
            layout: get("s_layout"),
            width: get("s_width"),
            align: get("s_align"),
            radius: num("s_radius") as u32,
            bars: get("s_bars"),
        },
    };
    let status = match get("status").as_str() {
        "active" => "active",
        "closed" => "closed",
        _ => "draft",
    };
    (get("name"), get("slug"), status.to_string(), rules::normalise(p))
}

pub(crate) async fn poll_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    body: axum::body::Bytes,
) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return (StatusCode::NOT_FOUND, "not found").into_response();
    }
    let Some(row) = repo::find(&state.db, &id).await.ok().flatten() else {
        return flash_to(BASE, "error", "That poll no longer exists.");
    };
    let pairs: Vec<(String, String)> =
        form_urlencoded::parse(&body).map(|(k, v)| (k.into_owned(), v.into_owned())).collect();
    let (name, slug, mut status, p) = posted(&pairs, tz(&state));
    let action = pairs.iter().find(|(k, _)| k == "action").map(|(_, v)| v.as_str()).unwrap_or("save");
    match action {
        "publish" | "reopen" => status = "active".into(),
        "close" => status = "closed".into(),
        _ => {}
    }
    let back = format!("{BASE}{id}/");
    if p.question.is_empty() {
        return flash_to(&back, "error", "A poll needs a question.");
    }
    if p.has_options() && p.options.len() < 2 {
        return flash_to(&back, "error", "A poll needs at least two answers.");
    }
    if p.kind == "image" && p.options.iter().any(|o| o.image.is_empty()) {
        return flash_to(&back, "error", "Every answer of an image poll needs a picture.");
    }
    if p.kind == "reaction" && p.options.iter().any(|o| o.emoji.is_empty()) {
        return flash_to(&back, "error", "Every reaction needs an emoji.");
    }
    let name = if name.is_empty() {
        p.question.chars().take(120).collect()
    } else {
        name.chars().take(120).collect::<String>()
    };
    let slug = rules::slugify(&slug);
    if let Err(e) = repo::update(&state.db, &row.id, &name, &slug, &status, &p).await {
        tracing::error!("polls: save failed: {e}");
        return flash_to(&back, "error", "The poll could not be saved.");
    }
    let msg = match action {
        "publish" => "Published — the poll is live wherever it is placed.",
        "reopen" => "Reopened.",
        "close" => "Closed — voting has stopped.",
        _ => "Saved.",
    };
    crate::tools::tool_saved(&state, &back, msg)
}

/// The preview frame's document: the site's poll markup, styles and script,
/// with sample results for the results view.
fn preview_doc(p: &Poll, view: &str, dark: bool, accent: &str) -> String {
    let opts =
        rules::RenderOpts { dom_id: "vpl-preview", id: "preview", api: "", phase: Phase::Open, tz: chrono_tz::UTC };
    let mut html = rules::render(p, &opts);
    if view == "results" {
        let s = rules::summarise(p, &rules::sample_tally(p));
        let results = rules::render_results(p, &s, "Sample results.");
        html = html.replacen(r#"<form class="vpl-form""#, r#"<form hidden class="vpl-form""#, 1).replacen(
            r#"<div class="vpl-results" aria-live="polite" hidden></div>"#,
            &format!(r#"<div class="vpl-results" aria-live="polite">{results}</div>"#),
            1,
        );
    }
    format!(
        r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Preview</title>
<style>:root{{--ghost-accent-color:{accent}}}html{{background:{bg};color:{fg};color-scheme:{scheme}}}body{{margin:0;padding:28px 22px 40px;font:17px/1.6 ui-sans-serif,system-ui,-apple-system,"Segoe UI",Roboto,sans-serif}}main{{max-width:640px;margin:0 auto}}.vpl{{margin:0!important}}.pv-line{{height:10px;border-radius:6px;background:currentColor;opacity:.08;margin:0 0 10px}}</style>
{assets}</head><body><main><div class="pv-line" style="width:92%"></div><div class="pv-line" style="width:76%;margin-bottom:26px"></div>{html}<div class="pv-line" style="width:88%;margin-top:26px"></div><div class="pv-line" style="width:64%"></div></main></body></html>"#,
        bg = if dark { "#15171a" } else { "#ffffff" },
        fg = if dark { "#e9eaec" } else { "#15171a" },
        scheme = if dark { "dark" } else { "light" },
        assets = vuuut_front::polls::asset_tags(),
        accent = rules::colour(accent, "#3a5ccc"),
    )
}

pub(crate) async fn poll_preview(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    body: axum::body::Bytes,
) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return (StatusCode::NOT_FOUND, "not found").into_response();
    }
    let pairs: Vec<(String, String)> =
        form_urlencoded::parse(&body).map(|(k, v)| (k.into_owned(), v.into_owned())).collect();
    let (_, _, _, p) = posted(&pairs, tz(&state));
    let view = pairs.iter().find(|(k, _)| k == "_view").map(|(_, v)| v.as_str()).unwrap_or("vote");
    let dark = pairs.iter().any(|(k, v)| k == "_scheme" && v == "dark");
    (
        [(header::CACHE_CONTROL, "no-store")],
        Html(preview_doc(&p, view, dark, &state.settings.get_str("accent_color").unwrap_or_default())),
    )
        .into_response()
}

// ---------------------------------------------------------------------------
// results
// ---------------------------------------------------------------------------

pub(crate) async fn poll_results(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    if !vuuut_core::ids::is_objectid(&id) {
        return (StatusCode::NOT_FOUND, "not found").into_response();
    }
    let Some(row) = repo::find(&state.db, &id).await.ok().flatten() else {
        return flash_to(BASE, "error", "That poll no longer exists.");
    };
    let tz = tz(&state);
    let ph = row.phase();
    let p = &row.data;
    let t = repo::tally(&state.db, &row.id).await.unwrap_or_default();
    // Staff see everything, whatever readers are shown.
    let mut full = p.clone();
    full.results.counts = true;
    full.results.percent = true;
    full.results.total = true;
    full.results.winner = true;
    let s = rules::summarise(&full, &t);
    let aud = repo::audience(&state.db, &row.id).await.unwrap_or_default();

    let headline = match p.kind.as_str() {
        "rating" => crate::ecom::tile(
            "Average",
            &s.average.map(|a| format!("{a:.2} ★")).unwrap_or_else(|| "—".into()),
            &format!("out of {}", p.scale),
            None,
            "star",
            "amber",
        ),
        "nps" => {
            let v = s.nps.map(|(n, ..)| format!("{}{n}", if n > 0 { "+" } else { "" })).unwrap_or_else(|| "—".into());
            crate::ecom::tile("NPS", &v, "−100 to +100", None, "trending", "teal")
        }
        "open" => {
            crate::ecom::tile("Written answers", &aud.ballots.to_string(), "below", Some("#written"), "comment", "blue")
        }
        _ => {
            let lead =
                s.lines.iter().filter(|l| l.winner).map(|l| l.label.clone()).next().unwrap_or_else(|| "—".into());
            crate::ecom::tile(
                if ph.is_over() { "Winner" } else { "Leading" },
                &lead,
                &s.lines.iter().find(|l| l.winner).map(|l| rules::pct_label(l.pct)).unwrap_or_default(),
                None,
                "flag",
                "pink",
            )
        }
    };
    let tiles = format!(
        r#"<div class="dr-tiles rise" style="--i:2">{a}{b}{c}{d}</div>"#,
        a = crate::ecom::tile(
            if p.kind == "open" { "Answers" } else { "Votes" },
            &rules::plural(aud.ballots, "", "").trim().to_string(),
            &format!("{} voters", aud.voters),
            None,
            "group",
            "purple"
        ),
        b = headline,
        c = crate::ecom::tile(
            "Members",
            &aud.members.to_string(),
            &format!("{} without an account", aud.ballots.saturating_sub(aud.members)),
            None,
            "person",
            "green"
        ),
        d = crate::ecom::tile(
            "Last vote",
            &if aud.last.is_empty() { "—".into() } else { ago(&aud.last) },
            &if aud.first.is_empty() { "none yet".into() } else { format!("first {}", when(&aud.first, tz)) },
            None,
            "history",
            "blue"
        ),
    );

    // Votes per day, the last 30.
    let since = (chrono::Utc::now() - chrono::Duration::days(29)).format("%Y-%m-%d").to_string();
    let daily: HashMap<String, u64> =
        repo::daily(&state.db, &row.id, &since).await.unwrap_or_default().into_iter().collect();
    let days: Vec<(String, u64)> = (0..30)
        .rev()
        .map(|i| {
            let d = (chrono::Utc::now() - chrono::Duration::days(i)).format("%Y-%m-%d").to_string();
            let n = daily.get(&d).copied().unwrap_or(0);
            (d, n)
        })
        .collect();
    let peak = days.iter().map(|d| d.1).max().unwrap_or(0).max(1);
    let bars: String = days
        .iter()
        .map(|(d, n)| {
            format!(
                r#"<span title="{d}: {n}" style="--h:{h}%"{cls}></span>"#,
                h = if *n == 0 { 2 } else { (*n * 100 / peak).max(6) },
                cls = if *n == 0 { r#" class="pl-zero""# } else { "" }
            )
        })
        .collect();
    let in_month: u64 = days.iter().map(|d| d.1).sum();

    let pages = repo::pages(&state.db, &row.id, 8).await.unwrap_or_default();
    let pages_html = if pages.is_empty() {
        r#"<p class="muted" style="margin:0">Votes will show the page they came from.</p>"#.to_string()
    } else {
        let site = state.site_url();
        pages
            .iter()
            .map(|(path, n)| format!(r#"<div class="pl-page-row"><a href="{href}" target="_blank" rel="noopener">{path}</a><b>{n}</b></div>"#, href = esc(&format!("{}{}", site.trim_end_matches('/'), path)), path = esc(path)))
            .collect()
    };

    // Written answers: open polls and "Other".
    let page_no: i64 = q.get("page").and_then(|v| v.parse().ok()).filter(|n: &i64| *n >= 1).unwrap_or(1);
    let (written, written_total) = repo::written(&state.db, &row.id, 50, (page_no - 1) * 50).await.unwrap_or_default();
    let emails = repo::member_emails(
        &state.db,
        &written.iter().filter(|w| !w.member_id.is_empty()).map(|w| w.member_id.clone()).collect::<Vec<_>>(),
    )
    .await
    .unwrap_or_default();
    let written_html = if written_total == 0 {
        String::new()
    } else {
        let rows: String = written
            .iter()
            .map(|w| {
                format!(
                    r#"<tr><td class="muted pl-nowrap">{when}</td><td class="pl-answer">{a}</td><td class="muted">{who}</td><td class="ec-num"><form method="post" action="{BASE}{pid}/votes/{vid}/delete/" data-confirm="Delete this answer?|The vote is removed from the results too."><button class="icon-btn" type="submit" title="Delete" aria-label="Delete">{del}</button></form></td></tr>"#,
                    when = esc(&when(&w.created_at, tz)),
                    a = esc(&w.answer),
                    who = esc(emails.get(&w.member_id).map(String::as_str).unwrap_or(if w.member_id.is_empty() { "Visitor" } else { "Member" })),
                    pid = esc(&row.id),
                    vid = esc(&w.id),
                    del = svg("delete"),
                )
            })
            .collect();
        let pages_n = written_total.div_ceil(50) as i64;
        let pager = if pages_n > 1 {
            format!(
                r#"<div class="ims-pager">{prev}<span class="muted">Page {page_no} of {pages_n}</span>{next}</div>"#,
                prev = if page_no > 1 {
                    format!(r#"<a class="btn text small" href="?page={}#written">Newer</a>"#, page_no - 1)
                } else {
                    String::new()
                },
                next = if page_no < pages_n {
                    format!(r#"<a class="btn text small" href="?page={}#written">Older</a>"#, page_no + 1)
                } else {
                    String::new()
                },
            )
        } else {
            String::new()
        };
        format!(
            r#"<div class="section" id="written">{label} <span class="muted">· {n}</span></div><div class="card ec-table-card"><table class="ec-table"><thead><tr><th>When</th><th>Answer</th><th>Who</th><th></th></tr></thead><tbody>{rows}</tbody></table>{pager}</div>"#,
            label = if p.kind == "open" { "Answers" } else { "“Other” answers" },
            n = written_total,
        )
    };

    let results_html = rules::render_results(&full, &s, "");
    let results_card = format!(
        r#"<div class="vpl vpl-l-plain vpl-t-auto vpl-b-{bars} vpl-{kind}" data-phase="{phase}" style="{vars}"><div class="vpl-inner"><div class="vpl-results">{results_html}</div></div></div>"#,
        bars = esc(&p.style.bars),
        kind = esc(&p.kind),
        phase = ph.key(),
        vars = esc(&if p.style.accent.is_empty() {
            "--vpl-accent:var(--primary)".to_string()
        } else {
            format!("--vpl-accent:{}", p.style.accent)
        }),
    );

    let head = crate::tools::tool_head_back(
        "polls",
        BASE,
        None,
        &format!(
            r#"<a class="btn text" href="{BASE}{id}/export.csv" data-no-boost>{dl} Export CSV</a><a class="btn tonal" href="{BASE}{id}/">{edit} Edit poll</a>"#,
            id = esc(&row.id),
            dl = svg("import"),
            edit = svg("edit"),
        ),
    );
    let body = format!(
        r#"{head}{banner}
<div class="pl-title rise" style="--i:1"><div>{kind_badge}{chip}</div><h2>{q}</h2><span class="muted">{sched} · shown to readers {shown}</span></div>
{tiles}
<div class="dr-split rise" style="--i:3"><div>
<div class="section">Results</div><div class="card padded pl-results-card">{results_card}</div>
{written_html}
</div><div>
<div class="section">Votes · last 30 days</div><div class="card padded lm-chart-card"><div class="lm-chart-head"><b>{in_month}</b><span class="muted">in 30 days</span></div><div class="lm-chart pl-chart" role="img" aria-label="Votes per day">{bars}</div></div>
<div class="section">Where votes came from</div><div class="card padded">{pages_html}</div>
<div class="section">Start again</div><div class="card padded"><p class="muted" style="margin:0 0 12px">Deletes every vote and answer on this poll. The poll itself stays as it is.</p><form method="post" action="{BASE}{id}/reset/" data-confirm="Reset the results?|All {votes} votes are deleted for good."><button class="btn text danger" type="submit">{repeat} Reset results</button></form></div>
</div></div>
<link rel="stylesheet" href="{css}">"#,
        banner = flash_banner(&q),
        kind_badge = kind_badge(&p.kind),
        chip = phase_chip(ph),
        q = esc(&p.question),
        sched = esc(&schedule_line(p, ph, tz)),
        shown = match p.results.show.as_str() {
            "always" => "always",
            "after_end" => "when it ends",
            "never" => "never",
            _ => "after they vote",
        },
        id = esc(&row.id),
        votes = row.votes,
        repeat = svg("repeat"),
        css = esc(&vuuut_core::url::base(&format!("/polls/assets/{}/polls.css", css_version()))),
    );
    page_for_role(actor.role, &format!("Results · {}", row.name), "tools", Some(&actor.user), &body, true)
        .into_response()
}

/// The public stylesheet's address carries a hash; the admin reads the same
/// one from the tags the site uses.
fn css_version() -> String {
    let tags = vuuut_front::polls::asset_tags();
    tags.split("/polls/assets/").nth(1).and_then(|r| r.split('/').next()).unwrap_or("0").to_string()
}

pub(crate) async fn poll_export(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    if let Err(r) = guard(&state, &headers, false).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let Some(row) = repo::find(&state.db, &id).await.ok().flatten() else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let rows = repo::export(&state.db, &row.id).await.unwrap_or_default();
    let members: Vec<String> = rows.iter().filter(|r| !r.member_id.is_empty()).map(|r| r.member_id.clone()).collect();
    let emails = repo::member_emails(&state.db, &members).await.unwrap_or_default();
    let labels: HashMap<String, String> = row.data.choices().into_iter().collect();
    let cell = |v: &str| format!("\"{}\"", vuuut_core::forms::csv_safe(v).replace('"', "\"\""));
    let mut out = String::from("\u{feff}Date (UTC),Voter,Member email,Page,Answer,Written answer\r\n");
    for r in rows {
        let answer = r
            .picks
            .iter()
            .map(|(c, pos)| {
                let l = labels.get(c).cloned().unwrap_or_else(|| c.clone());
                if row.data.kind == "ranking" {
                    format!("{pos}. {l}")
                } else {
                    l
                }
            })
            .collect::<Vec<_>>()
            .join(" | ");
        out.push_str(
            &[
                cell(&r.created_at),
                cell(&r.voter.chars().take(10).collect::<String>()),
                cell(emails.get(&r.member_id).map(String::as_str).unwrap_or("")),
                cell(&r.page),
                cell(&answer),
                cell(&r.answer),
            ]
            .join(","),
        );
        out.push_str("\r\n");
    }
    crate::ads::csv_response(out, &format!("poll-{}-{}.csv", row.slug, crate::members::export_date_stamp()))
}

pub(crate) async fn poll_reset(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return StatusCode::NOT_FOUND.into_response();
    }
    match repo::reset(&state.db, &id).await {
        Ok(()) => flash_to(&format!("{BASE}{id}/results/"), "ok", "Results reset — every vote was deleted."),
        Err(_) => flash_to(&format!("{BASE}{id}/results/"), "error", "The results could not be reset."),
    }
}

pub(crate) async fn vote_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, vote)): Path<(String, String)>,
) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) || !vuuut_core::ids::is_objectid(&vote) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let back = format!("{BASE}{id}/results/#written");
    match repo::delete_vote(&state.db, &id, &vote).await {
        Ok(true) => flash_to(&back, "ok", "Answer deleted."),
        _ => flash_to(&back, "error", "That answer was already gone."),
    }
}

pub(crate) async fn poll_duplicate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return StatusCode::NOT_FOUND.into_response();
    }
    match repo::duplicate(&state.db, &id).await {
        Ok(Some(new)) => flash_to(&format!("{BASE}{new}/"), "ok", "Duplicated — this copy is a draft."),
        _ => flash_to(BASE, "error", "The poll could not be duplicated."),
    }
}

pub(crate) async fn poll_delete(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return StatusCode::NOT_FOUND.into_response();
    }
    match repo::delete(&state.db, &id).await {
        Ok(()) => crate::tools::tool_saved(&state, BASE, "Poll deleted, with its votes."),
        Err(_) => flash_to(BASE, "error", "The poll could not be deleted."),
    }
}

/// What the editor's Poll card and the page builder list.
pub async fn editor_choices(state: &AppState) -> serde_json::Value {
    let tz = tz(state);
    let rows = repo::list(&state.db).await.unwrap_or_default();
    serde_json::Value::Array(
        rows.iter()
            .map(|r: &PollRow| {
                let ph = r.phase();
                serde_json::json!({
                    "id": r.id,
                    "slug": r.slug,
                    "name": r.name,
                    "question": r.data.question,
                    "kind_label": rules::kind_label(&r.kind),
                    "options": r.data.choices().into_iter().map(|(_, l)| l).collect::<Vec<_>>(),
                    "phase": ph.key(),
                    "phase_label": ph.label(),
                    "votes": r.votes,
                    "schedule": schedule_line(&r.data, ph, tz),
                    "accent": r.data.style.accent,
                })
            })
            .collect(),
    )
}

/// The hub's line for the tool.
pub(crate) async fn hub_state(state: &AppState) -> (bool, String) {
    let rows = repo::list(&state.db).await.unwrap_or_default();
    let live = rows.iter().filter(|r| r.phase() == Phase::Open).count();
    (live > 0, if live == 0 { "None live".into() } else { format!("{live} live") })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_times_round_trip_through_the_site_zone() {
        let tz: chrono_tz::Tz = "Asia/Dhaka".parse().unwrap();
        let stored = from_local("2026-12-20T09:30", tz);
        assert_eq!(stored, "2026-12-20 03:30:00");
        assert_eq!(to_local(&stored, tz), "2026-12-20T09:30");
        assert_eq!(from_local("nonsense", tz), "");
    }

    #[test]
    fn the_posted_form_becomes_a_clean_poll() {
        let pairs: Vec<(String, String)> = [
            ("kind", "multiple"),
            ("question", " Pick some "),
            ("opt_id", "o1"),
            ("opt_label", "A"),
            ("opt_image", ""),
            ("opt_emoji", ""),
            ("opt_id", ""),
            ("opt_label", "B"),
            ("opt_image", ""),
            ("opt_emoji", ""),
            ("opt_id", ""),
            ("opt_label", ""),
            ("opt_image", ""),
            ("opt_emoji", ""),
            ("max_choices", "9"),
            ("status", "active"),
            ("s_accent_site", "1"),
            ("s_accent_pick", "#ff0000"),
            ("r_percent", "1"),
        ]
        .iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect();
        let (_, _, status, p) = posted(&pairs, chrono_tz::UTC);
        assert_eq!(status, "active");
        assert_eq!(p.question, "Pick some");
        assert_eq!(p.options.len(), 2, "the empty row is dropped");
        assert_eq!(p.options[0].id, "o1");
        assert_eq!(p.max_choices, 2, "no more than there are answers");
        assert_eq!(p.style.accent, "", "the theme's accent");
    }
}
