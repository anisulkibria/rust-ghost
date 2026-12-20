//! Tools → Notice board: the admin screens.
//!
//! The rules are [`vuuut_core::notices`], the queries
//! [`vuuut_db::repos::notices`], the public board `vuuut_front::notices`.
//! Here:
//!
//! * **Notices** (`/vuuut/notices/`) — every notice with its phase, category,
//!   downloads and counts; tiles, phase tabs, search and a category filter.
//! * **The editor** (`/vuuut/notices/new/`, `/vuuut/notices/{id}/`) — the
//!   notice, its publishing (schedule, expiry, pin, priority) and its
//!   downloads: several files at once, each renamed, reordered or removed.
//!   One multipart form, so a notice and its files are saved together.
//! * **Categories** (`/vuuut/notices/categories/?board=`) — each board has
//!   its own.
//! * **Boards** (`/vuuut/notices/boards/`) — a site runs as many boards as it
//!   needs (Notices, Tenders, Recruitment), each with its own address, title,
//!   archive and counts — and the sample boards.
//!
//! Editors manage notices and categories; boards are for administrators. Every write is
//! origin-checked. Uploads are checked against the allowlist in
//! `notices::file_kind` and stored through the media library's file store
//! (`vuuut_api::images::store`), so a host's upload limit and S3 apply.

use super::*;
use vuuut_core::notices::{self as rules, Board, Phase};
use vuuut_db::repos::notices::{self as repo, Notice};

mod sample;
pub use sample::{seed_sample_notices, NoticeSample};

pub(crate) const BASE: &str = "/vuuut/notices/";

async fn guard(state: &AppState, headers: &HeaderMap, role: Role, writes: bool) -> Result<Actor, Response> {
    let actor = require_role(state, headers, role).await?;
    if writes && !vuuut_api::forms::same_origin(headers, &state.site_url()) {
        return Err((StatusCode::FORBIDDEN, "This request did not come from the admin.").into_response());
    }
    Ok(actor)
}

fn flash_to(path: &str, kind: &str, message: &str) -> Response {
    let (p, anchor) = path.split_once('#').map(|(p, a)| (p, format!("#{a}"))).unwrap_or((path, String::new()));
    let encoded: String = form_urlencoded::Serializer::new(String::new()).append_pair(kind, message).finish();
    let sep = if p.contains('?') { '&' } else { '?' };
    Redirect::to(&format!("{p}{sep}{encoded}{anchor}")).into_response()
}

/// Every board. A site with none gets its first — "Notice board" at
/// `/notices/`, hidden until an administrator shows it — so a notice always
/// has somewhere to go.
pub(crate) async fn all_boards(state: &AppState) -> Vec<Board> {
    let list = repo::boards(&state.db).await;
    if !list.is_empty() {
        return list;
    }
    let first = Board { visible: false, ..Default::default() };
    if let Err(e) = repo::save_board(&state.db, &first).await {
        tracing::error!("notices: creating the first board failed: {}", e.message());
    }
    repo::boards(&state.db).await
}

/// The board `?board=` names, else the first.
fn chosen<'a>(boards: &'a [Board], q: &HashMap<String, String>) -> Option<&'a Board> {
    q.get("board").and_then(|id| boards.iter().find(|b| &b.id == id)).or(boards.first())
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

/// "12 Dec 2026" (or with the time) in the site's zone.
fn when(stored: &str, tz: chrono_tz::Tz, time: bool) -> String {
    use chrono::TimeZone;
    chrono::NaiveDateTime::parse_from_str(stored, "%Y-%m-%d %H:%M:%S")
        .map(|n| {
            chrono::Utc
                .from_utc_datetime(&n)
                .with_timezone(&tz)
                .format(if time { "%-d %b %Y, %H:%M" } else { "%-d %b %Y" })
                .to_string()
        })
        .unwrap_or_default()
}

fn screen(actor: &Actor, title: &str, body: String) -> Response {
    page_for_role(actor.role, title, "notices", Some(&actor.user), &body, true).into_response()
}

fn tabs(active: &str, admin: bool) -> String {
    let tab = |k: &str, label: &str, href: &str| {
        let on = k == active;
        format!(
            r#"<a class="seg{}" href="{href}"{}>{label}<span style="width:8px"></span></a>"#,
            if on { " on" } else { "" },
            if on { r#" aria-current="page""# } else { "" }
        )
    };
    format!(
        r#"<nav class="seg-bar rise" style="--i:1" aria-label="Notice board">{}{}{}</nav>"#,
        tab("notices", "Notices", BASE),
        tab("categories", "Categories", &format!("{BASE}categories/")),
        if admin { tab("boards", "Boards", &format!("{BASE}boards/")) } else { String::new() },
    )
}

fn head(actor: &Actor, active: &str, form_id: Option<&str>, actions: &str) -> String {
    format!("{}{}", crate::tools::tool_head("notices", form_id, actions), tabs(active, actor.role.is_admin()))
}

fn select(name: &str, label: &str, options: &[(String, String)], current: &str) -> String {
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

fn list_options(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter().map(|(k, l)| ((*k).to_string(), (*l).to_string())).collect()
}

fn input(name: &str, label: &str, value: &str, extra: &str) -> String {
    format!(
        r#"<label class="field"><input name="{name}" value="{v}" placeholder=" "{extra}><span>{l}</span></label>"#,
        v = esc(value),
        l = esc(label)
    )
}

fn switch(name: &str, on: bool) -> String {
    format!(
        r#"<label class="switch"><input type="checkbox" name="{name}" value="1"{c}><span class="track"><span class="thumb"></span></span></label>"#,
        c = if on { " checked" } else { "" }
    )
}

fn row(icon: &str, tint: &str, title: &str, detail: &str, control: &str) -> String {
    format!(
        r#"<div class="row" style="align-items:center"><span class="ic tint-{tint}">{ic}</span><div class="body"><span class="title">{title}</span><span class="detail">{detail}</span></div><div class="trailing dr-control">{control}</div></div>"#,
        ic = svg(icon),
        title = esc(title),
        detail = esc(detail),
    )
}

fn tile(label: &str, value: &str, detail: &str, icon: &str, tint: &str) -> String {
    format!(
        r#"<div class="card padded dr-tile"><span class="ic tint-{tint}">{ic}</span><span class="dr-tile-value">{value}</span><span class="dr-tile-label">{label}</span><span class="dr-tile-detail">{detail}</span></div>"#,
        ic = svg(icon),
        value = esc(value),
        label = esc(label),
        detail = esc(detail),
    )
}

fn phase_chip(p: Phase) -> String {
    let kind = match p {
        Phase::Live => "published",
        Phase::Scheduled => "scheduled",
        Phase::Archived => "error",
        Phase::Draft => "draft",
    };
    format!(r#"<span class="chip {kind}">{}</span>"#, p.label())
}

/// A file family's badge, as on the public board.
fn file_badge(ext: &str) -> String {
    let family = rules::file_kind(ext).map(|(f, _)| f).unwrap_or("file");
    format!(r#"<span class="nb-ext nb-f-{family}">{}</span>"#, esc(&ext.to_ascii_uppercase()))
}

fn is_id(v: &str) -> bool {
    vuuut_core::ids::is_objectid(v)
}

// ---------------------------------------------------------------------------
// the list
// ---------------------------------------------------------------------------

pub(crate) async fn notices_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let boards = all_boards(&state).await;
    let tz = tz(&state);
    let board = q.get("board").and_then(|id| boards.iter().find(|b| &b.id == id));
    let all: Vec<Notice> =
        repo::all(&state.db).await.into_iter().filter(|n| board.is_none_or(|b| n.board_id == b.id)).collect();
    let counts = repo::phase_counts(&all);
    let cats = repo::categories(&state.db, board.map(|b| b.id.as_str())).await;
    let ids: Vec<&str> = all.iter().map(|n| n.id.as_str()).collect();
    let files = repo::files_for(&state.db, &ids).await;
    let downloads: i64 = files.values().flatten().map(|f| f.downloads).sum();
    let phase = q.get("phase").and_then(|p| Phase::parse(p));
    let cat = q.get("category").filter(|c| cats.iter().any(|x| &x.id == *c)).cloned();
    let needle = q.get("q").map(|v| v.trim().to_lowercase()).unwrap_or_default();
    let shown: Vec<&Notice> = all
        .iter()
        .filter(|n| phase.is_none_or(|p| n.phase() == p))
        .filter(|n| cat.as_ref().is_none_or(|c| &n.category_id == c))
        .filter(|n| {
            needle.is_empty()
                || [&n.title, &n.reference, &n.summary, &n.issued_by].iter().any(|v| v.to_lowercase().contains(&needle))
        })
        .collect();

    let board_q = board.map(|b| format!("board={}", b.id)).unwrap_or_default();
    let seg = |key: &str, label: &str, n: i64| {
        let on = phase.map(|p| p.key()).unwrap_or("") == key;
        let parts: Vec<String> = [board_q.clone(), if key.is_empty() { String::new() } else { format!("phase={key}") }]
            .into_iter()
            .filter(|v| !v.is_empty())
            .collect();
        let href = if parts.is_empty() { BASE.to_string() } else { format!("{BASE}?{}", parts.join("&")) };
        format!(
            r#"<a class="seg{}" href="{href}">{label} <span class="muted">{n}</span><span style="width:8px"></span></a>"#,
            if on { " on" } else { "" }
        )
    };
    let total = all.len() as i64;
    let c = |k: &str| counts.get(k).copied().unwrap_or(0);
    let filters = format!(
        r#"<nav class="seg-bar rise" style="--i:3" aria-label="Show">{}{}{}{}{}</nav>
<form class="nb-filters rise" style="--i:3" method="get" action="{BASE}">{phase_in}<label class="field nb-search"><input type="search" name="q" value="{qv}" placeholder=" "><span>Search title, reference, issuer</span></label>{boardsel}{catsel}<button class="btn tonal" type="submit">Filter</button></form>"#,
        seg("", "All", total),
        seg("live", "Live", c("live")),
        seg("scheduled", "Scheduled", c("scheduled")),
        seg("draft", "Drafts", c("draft")),
        seg("archived", "Archived", c("archived")),
        phase_in =
            phase.map(|p| format!(r#"<input type="hidden" name="phase" value="{}">"#, p.key())).unwrap_or_default(),
        qv = esc(q.get("q").map(String::as_str).unwrap_or("")),
        boardsel = if boards.len() > 1 {
            select(
                "board",
                "Board",
                &std::iter::once((String::new(), "Every board".to_string()))
                    .chain(boards.iter().map(|b| (b.id.clone(), b.name.clone())))
                    .collect::<Vec<_>>(),
                board.map(|b| b.id.as_str()).unwrap_or(""),
            )
        } else {
            String::new()
        },
        catsel = select(
            "category",
            "Category",
            &std::iter::once((String::new(), "All categories".to_string()))
                .chain(cats.iter().map(|c| (c.id.clone(), c.name.clone())))
                .collect::<Vec<_>>(),
            cat.as_deref().unwrap_or("")
        ),
    );
    let rows: String = shown
        .iter()
        .map(|n| {
            let fs = files.get(&n.id).map(Vec::as_slice).unwrap_or(&[]);
            let dl: i64 = fs.iter().map(|f| f.downloads).sum();
            let category = cats.iter().find(|c| c.id == n.category_id);
            let on_board = if boards.len() > 1 && board.is_none() { boards.iter().find(|b| b.id == n.board_id).map(|b| format!(r#"<br><small class="nb-board">{}</small>"#, esc(&b.name))).unwrap_or_default() } else { String::new() };
            let badges = format!(
                "{}{}",
                if n.pinned != 0 { r#" <span class="nb-flag">Pinned</span>"# } else { "" },
                match n.priority.as_str() {
                    "urgent" => r#" <span class="nb-flag nb-urgent">Urgent</span>"#,
                    "important" => r#" <span class="nb-flag nb-important">Important</span>"#,
                    _ => "",
                }
            );
            format!(
                r#"<tr><td><a href="{BASE}{id}/"><b>{title}</b></a>{badges}<br><small class="muted">{meta}</small></td><td>{cat}{on_board}</td><td class="nb-exts">{exts}</td><td>{date}{exp}</td><td class="num">{views}</td><td class="num">{dl}</td><td>{chip}</td></tr>"#,
                id = esc(&n.id),
                title = esc(&n.title),
                meta = esc(&[n.reference.as_str(), n.issued_by.as_str()].iter().filter(|v| !v.is_empty()).copied().collect::<Vec<_>>().join(" · ")),
                cat = category.map(|c| format!(r#"<span class="nb-cat nb-t-{}">{}</span>"#, esc(&c.tint), esc(&c.name))).unwrap_or_else(|| r#"<span class="muted">—</span>"#.into()),
                exts = if fs.is_empty() { r#"<span class="muted">—</span>"#.to_string() } else { fs.iter().map(|f| file_badge(&f.ext)).collect::<String>() },
                date = esc(&when(&n.published_at, tz, n.phase() == Phase::Scheduled)),
                exp = if n.expires_on.is_empty() { String::new() } else { format!(r#"<br><small class="muted">until {}</small>"#, esc(&rules::human_date(&n.expires_on))) },
                views = n.views,
                chip = phase_chip(n.phase()),
            )
        })
        .collect();
    let hidden: Vec<&Board> = boards.iter().filter(|b| !b.visible && board.is_none_or(|x| x.id == b.id)).collect();
    let off = if hidden.is_empty() {
        String::new()
    } else {
        format!(
            r#"<div class="banner info rise" style="--i:2">{}<span class="msg">{} hidden, so {} show nowhere yet. {}</span></div>"#,
            svg("lock"),
            esc(&hidden.iter().map(|b| format!("“{}”", b.name)).collect::<Vec<_>>().join(", "))
                + if hidden.len() == 1 { " is" } else { " are" },
            if hidden.len() == 1 { "its notices" } else { "their notices" },
            if actor.role.is_admin() {
                format!(r#"Show it in <a href="{BASE}boards/">Boards</a>."#)
            } else {
                "An administrator can show it.".into()
            }
        )
    };
    let view = match board.or(if boards.len() == 1 { boards.first() } else { None }) {
        Some(b) if b.visible => {
            format!(r#"<a class="btn text" target="_blank" href="{}">{} View board</a>"#, esc(&b.link("")), svg("open"))
        }
        _ => String::new(),
    };
    let new_href = board.map(|b| format!("{BASE}new/?board={}", b.id)).unwrap_or_else(|| format!("{BASE}new/"));
    let body = format!(
        r#"{head}{banner}{off}<div class="dr-tiles rise" style="--i:2">{a}{b}{c}{d}</div>{filters}
<div class="card ec-table-card rise" style="--i:4">{table}</div>"#,
        head = head(
            &actor,
            "notices",
            None,
            &format!(r#"{view}<a class="btn" href="{}">{} New notice</a>"#, esc(&new_href), svg("add"))
        ),
        banner = flash_banner(&q),
        a = tile("Live", &c("live").to_string(), "on the board now", "campaign", "green"),
        b = tile("Scheduled", &c("scheduled").to_string(), "waiting for their time", "calendar", "blue"),
        c = tile("Drafts", &c("draft").to_string(), "visible to staff only", "edit", "slate"),
        d = tile("Downloads", &downloads.to_string(), "across every file", "import", "amber"),
        table = if rows.is_empty() {
            format!(
                r#"<div class="nb-empty"><p class="muted">{}</p><a class="btn tonal" href="{}">{} Write a notice</a></div>"#,
                esc(&new_href),
                if total == 0 {
                    "No notices yet. A notice can carry PDFs, Word files and spreadsheets — visitors download them straight from the board."
                } else {
                    "Nothing matches."
                },
                svg("add")
            )
        } else {
            format!(
                r#"<table class="ec-table nb-table"><thead><tr><th>Notice</th><th>Category</th><th>Files</th><th>Date</th><th class="num">Views</th><th class="num">Downloads</th><th></th></tr></thead><tbody>{rows}</tbody></table>"#
            )
        },
    );
    screen(&actor, board.map(|b| b.name.as_str()).unwrap_or("Notice board"), body)
}

// ---------------------------------------------------------------------------
// the editor
// ---------------------------------------------------------------------------

fn editor(
    state: &AppState,
    n: &Notice,
    files: &[repo::File],
    cats: &[repo::Category],
    boards: &[Board],
    action: &str,
) -> String {
    let tz = tz(state);
    let file_rows: String = files
        .iter()
        .map(|f| {
            format!(
                r#"<li class="nb-file" data-file><input type="hidden" name="file_id" value="{id}">{badge}<label class="field"><input name="file_name_{id}" value="{name}" maxlength="160" placeholder=" "><span>Name visitors see</span></label>
<span class="nb-file-meta">{size}<br>{dl} {dlw}</span><span class="nb-file-move"><button type="button" class="icon-btn" data-up title="Move up">↑</button><button type="button" class="icon-btn" data-down title="Move down">↓</button></span>
<a class="icon-btn" href="{url}" target="_blank" title="Open">{open}</a><label class="nb-remove" title="Remove this file"><input type="checkbox" name="file_remove_{id}" value="1">{del}</label></li>"#,
                id = esc(&f.id),
                badge = file_badge(&f.ext),
                name = esc(&f.name),
                size = esc(&rules::human_size(f.size)),
                dl = f.downloads,
                dlw = if f.downloads == 1 { "download" } else { "downloads" },
                url = esc(&f.url),
                open = svg("open"),
                del = svg("delete"),
            )
        })
        .collect();
    // Every board's categories, each tagged with its board; the script shows
    // only the chosen board's.
    let cat_opts: String = std::iter::once(r#"<option value="">No category</option>"#.to_string())
        .chain(cats.iter().map(|c| {
            format!(
                r#"<option value="{v}" data-board="{b}"{s}>{l}</option>"#,
                v = esc(&c.id),
                b = esc(&c.board_id),
                s = if c.id == n.category_id { " selected" } else { "" },
                l = esc(&c.name)
            )
        }))
        .collect();
    let board_field = if boards.len() > 1 {
        select(
            "board_id",
            "Board",
            &boards.iter().map(|b| (b.id.clone(), b.name.clone())).collect::<Vec<_>>(),
            &n.board_id,
        )
    } else {
        boards
            .first()
            .map(|b| format!(r#"<input type="hidden" name="board_id" value="{}">"#, esc(&b.id)))
            .unwrap_or_default()
    };
    let published = if n.published_at.is_empty() { String::new() } else { to_local(&n.published_at, tz) };
    format!(
        r#"<form id="nb-notice" method="post" action="{action}" enctype="multipart/form-data" class="dr-split" data-no-boost>
<div><div class="card padded">{title}{summary}<label class="field"><textarea name="body" rows="12" maxlength="{max_body}" placeholder=" ">{body}</textarea><span>The notice</span></label>
<p class="muted nb-hint">Blank lines start new paragraphs; web addresses become links.</p></div>
<div class="section">Downloads</div><div class="card padded"><ul class="nb-files" data-files>{file_rows}</ul>
<label class="nb-drop" data-drop><input type="file" name="files" multiple accept="{accept}" data-picker>{up}<b>Add files</b><span>PDF, Word, Excel, CSV, PowerPoint, images or ZIP — up to {max_files} files, {max_mb} MB each. Drop them here or choose.</span><em data-chosen></em></label>
<p class="muted nb-hint">Visitors download these straight from the board's list, without opening the notice.</p></div>
<div class="section">Details</div><div class="card padded"><div class="wf-two">{reference}<label class="field fixed"><input type="date" name="issued_on" value="{issued_on}"><span>Dated (the date on the memo, optional)</span></label></div>{issued}{audience}{slug}</div></div>
<div><div class="section">Publish</div><div class="card padded">{status}<label class="field fixed"><input type="datetime-local" name="published_at" value="{published}"><span>Publish at (blank: now)</span></label>
<label class="field fixed"><input type="date" name="expires_on" value="{expires}"><span>Expires on / last date (optional)</span></label>
<p class="muted nb-hint">{expiry_hint}</p></div>
<div class="section">Show it</div><div class="card padded">{board_field}<label class="field fixed"><select name="category_id" data-cats>{cat_opts}</select><span>Category</span>{SELECT_CARET}</label>{priority}<div class="nb-switch-row"><span><b>Pin to the top</b><br><small class="muted">Pinned notices lead the board until unpinned.</small></span>{pin}</div></div>
{counts}</div></form>"#,
        title = input("title", "Title", &n.title, &format!(r#" required maxlength="{}""#, rules::MAX_TITLE)),
        summary = input("summary", "Summary (one or two lines, shown on the list)", &n.summary, &format!(r#" maxlength="{}""#, rules::MAX_SUMMARY)),
        max_body = rules::MAX_BODY,
        body = esc(&n.body.0),
        accept = rules::accept_attr(),
        up = svg("upload"),
        max_files = rules::MAX_FILES,
        max_mb = rules::MAX_FILE_BYTES / 1024 / 1024,
        reference = input("reference", "Reference / memo no.", &n.reference, r#" maxlength="120""#),
        issued = input("issued_by", "Issued by", &n.issued_by, r#" maxlength="160""#),
        audience = input("audience", "For (parents, students, applicants, the public…)", &n.audience, r#" maxlength="160""#),
        slug = input("slug", "Address (blank: from the title)", &n.slug, r#" maxlength="150" pattern="[a-z0-9\-]*""#),
        status = select("status", "Status", &[("published".into(), "Published".into()), ("draft".into(), "Draft".into())], if n.status.is_empty() { "published" } else { &n.status }),
        published = esc(&published),
        expires = esc(&n.expires_on),
        issued_on = esc(&n.issued_on),
        expiry_hint = "Use it for a tender's or a vacancy's last date too. After it the notice moves to its board's archive — or off the board, if the board keeps no archive. The board decides the wording: “Valid until”, “Last date” or “Closes”.",
        priority = select("priority", "Priority", &list_options(rules::PRIORITIES), if n.priority.is_empty() { "normal" } else { &n.priority }),
        pin = switch("pinned", n.pinned != 0),
        counts = if n.id.is_empty() { String::new() } else { format!(r#"<div class="card padded nb-counts"><span><b>{}</b> views</span><span><b>{}</b> downloads</span></div>"#, n.views, files.iter().map(|f| f.downloads).sum::<i64>()) },
    )
}

fn editor_script() -> &'static str {
    // Reorder rows, show the chosen files, and accept drops — small enough to
    // live with the screen.
    r#"<script>(()=>{const f=document.getElementById('nb-notice');if(!f)return;
f.addEventListener('click',e=>{const b=e.target.closest('[data-up],[data-down]');if(!b)return;const li=b.closest('[data-file]');if(b.hasAttribute('data-up')&&li.previousElementSibling)li.parentNode.insertBefore(li,li.previousElementSibling);if(b.hasAttribute('data-down')&&li.nextElementSibling)li.parentNode.insertBefore(li.nextElementSibling,li);});
const p=f.querySelector('[data-picker]'),out=f.querySelector('[data-chosen]'),drop=f.querySelector('[data-drop]');
const show=()=>{const n=[...p.files].map(x=>x.name);out.textContent=n.length?n.length+' chosen: '+n.join(', '):'';};p.addEventListener('change',show);
['dragenter','dragover'].forEach(t=>drop.addEventListener(t,e=>{e.preventDefault();drop.classList.add('over');}));['dragleave','drop'].forEach(t=>drop.addEventListener(t,()=>drop.classList.remove('over')));
drop.addEventListener('drop',e=>{e.preventDefault();if(e.dataTransfer.files.length){p.files=e.dataTransfer.files;show();}});
const bs=f.querySelector('[name=board_id]'),cs=f.querySelector('[data-cats]');const only=()=>{const b=bs.value;[...cs.options].forEach(o=>{if(!o.dataset.board)return;const ok=o.dataset.board===b;o.hidden=!ok;o.disabled=!ok;if(!ok&&o.selected)cs.value='';});};if(bs&&cs){bs.addEventListener('change',only);only();}})();</script>"#
}

pub(crate) async fn notice_new(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let boards = all_boards(&state).await;
    let cats = repo::categories(&state.db, None).await;
    let board_id = chosen(&boards, &q).map(|b| b.id.clone()).unwrap_or_default();
    let n = Notice { status: "published".into(), priority: "normal".into(), board_id, ..Default::default() };
    let body = format!(
        "{}{}{}{}",
        crate::tools::tool_head_back("notices", BASE, Some("nb-notice"), ""),
        flash_banner(&q),
        editor(&state, &n, &[], &cats, &boards, &format!("{BASE}new/")),
        editor_script()
    );
    screen(&actor, "New notice", body)
}

pub(crate) async fn notice_edit(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(n) = (if is_id(&id) { repo::find(&state.db, &id).await } else { None }) else {
        return not_found_page_for(actor.role, &actor.user, "That notice could not be found.");
    };
    let boards = all_boards(&state).await;
    let cats = repo::categories(&state.db, None).await;
    let files = repo::files(&state.db, &n.id).await;
    let home = boards.iter().find(|b| b.id == n.board_id);
    let view = if let Some(b) = home.filter(|b| n.is_public(b)) {
        format!(
            r#"<a class="btn text" target="_blank" href="{}">{} View</a>"#,
            esc(&b.link(&format!("{}/", n.slug))),
            svg("open")
        )
    } else {
        format!(r#"<span class="chip">{}</span>"#, n.phase().label())
    };
    let body = format!(
        r#"{}{}{}{}<div class="nb-danger"><form method="post" action="{BASE}{id}/duplicate/"><button class="btn tonal small" type="submit">{dup} Duplicate</button></form><form method="post" action="{BASE}{id}/delete/" data-confirm="Delete this notice|The notice and its downloads are deleted. This cannot be undone."><button class="btn tonal danger small" type="submit">{del} Delete</button></form></div>"#,
        crate::tools::tool_head_back("notices", BASE, Some("nb-notice"), &view),
        flash_banner(&q),
        editor(&state, &n, &files, &cats, &boards, &format!("{BASE}{}/", esc(&n.id))),
        editor_script(),
        id = esc(&n.id),
        dup = svg("copy"),
        del = svg("delete"),
    );
    screen(&actor, &n.title, body)
}

/// What the editor posted: its fields (repeatable ones joined in order) and
/// the new files.
struct Posted {
    fields: Vec<(String, String)>,
    files: Vec<(String, String, Vec<u8>)>,
}

impl Posted {
    fn get(&self, k: &str) -> String {
        self.fields.iter().find(|(x, _)| x == k).map(|(_, v)| v.clone()).unwrap_or_default()
    }
    fn all(&self, k: &str) -> Vec<String> {
        self.fields.iter().filter(|(x, _)| x == k).map(|(_, v)| v.clone()).collect()
    }
}

async fn read_post(mut mp: Multipart) -> Result<Posted, &'static str> {
    let mut p = Posted { fields: Vec::new(), files: Vec::new() };
    while let Some(field) = mp.next_field().await.map_err(|_| "The form did not arrive whole. Try again.")? {
        let name = field.name().unwrap_or("").to_string();
        if name == "files" {
            let filename = field.file_name().unwrap_or("").to_string();
            let ct = field.content_type().unwrap_or("application/octet-stream").to_string();
            let bytes = field.bytes().await.map_err(|_| "A file did not arrive whole. Try again.")?;
            if filename.is_empty() && bytes.is_empty() {
                continue;
            }
            if bytes.len() > rules::MAX_FILE_BYTES {
                return Err("One of the files is over the size limit.");
            }
            p.files.push((filename, ct, bytes.to_vec()));
        } else {
            let v = field.text().await.unwrap_or_default();
            p.fields.push((name, v));
        }
    }
    Ok(p)
}

async fn notice_from(state: &AppState, p: &Posted, id: Option<&str>) -> Result<Notice, &'static str> {
    let title = vuuut_core::directory::clean(&p.get("title"), rules::MAX_TITLE);
    if title.is_empty() {
        return Err("Give the notice a title.");
    }
    let existing = match id {
        Some(i) => repo::find(&state.db, i).await,
        None => None,
    };
    let status = if p.get("status") == "draft" { "draft" } else { "published" };
    let mut published_at = from_local(&p.get("published_at"), tz(state));
    if published_at.is_empty() && status == "published" {
        published_at = existing
            .as_ref()
            .map(|n| n.published_at.clone())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(vuuut_core::dates::now_db);
    }
    let expires_on = rules::date_or_empty(&p.get("expires_on"));
    if !expires_on.is_empty() && !published_at.is_empty() && expires_on.as_str() < &published_at[..10] {
        return Err("The notice expires before it is published.");
    }
    let boards = all_boards(state).await;
    let Some(board) =
        boards.iter().find(|b| b.id == p.get("board_id")).or(if boards.len() == 1 { boards.first() } else { None })
    else {
        return Err("Choose a board for the notice.");
    };
    let cats = repo::categories(&state.db, Some(&board.id)).await;
    let category_id = Some(p.get("category_id")).filter(|c| cats.iter().any(|x| &x.id == c)).unwrap_or_default();
    let slug = repo::unique_slug(&state.db, &p.get("slug"), &title, id).await;
    Ok(Notice {
        title,
        slug,
        board_id: board.id.clone(),
        summary: vuuut_core::directory::clean(&p.get("summary"), rules::MAX_SUMMARY),
        body: vuuut_db::types::Text(vuuut_core::directory::clean_text(&p.get("body"), rules::MAX_BODY)),
        category_id,
        reference: vuuut_core::directory::clean(&p.get("reference"), 120),
        issued_by: vuuut_core::directory::clean(&p.get("issued_by"), 160),
        audience: vuuut_core::directory::clean(&p.get("audience"), 160),
        priority: rules::pick(rules::PRIORITIES, &p.get("priority")).to_string(),
        pinned: (p.get("pinned") == "1") as i64,
        status: status.into(),
        published_at,
        expires_on,
        issued_on: rules::date_or_empty(&p.get("issued_on")),
        ..Default::default()
    })
}

/// Remove a stored file from disk unless another notice still uses it.
async fn forget_file(state: &AppState, path: &str) {
    if path.is_empty() || repo::path_in_use(&state.db, path).await || path.contains("..") {
        return;
    }
    let full = state.config.content_path().join(path);
    let _ = tokio::fs::remove_file(full).await;
}

/// Apply the editor's file changes: renames, order, removals, then the new
/// uploads. Returns a sentence about anything that was refused.
async fn apply_files(state: &AppState, notice_id: &str, p: &Posted) -> Option<String> {
    let current = repo::files(&state.db, notice_id).await;
    let order = p.all("file_id");
    let mut kept = 0usize;
    for (i, fid) in order.iter().enumerate() {
        let Some(f) = current.iter().find(|x| &x.id == fid) else { continue };
        if p.get(&format!("file_remove_{fid}")) == "1" {
            if let Ok(Some(path)) = repo::delete_file(&state.db, fid).await {
                forget_file(state, &path).await;
            }
            continue;
        }
        let name = rules::display_name(&p.get(&format!("file_name_{fid}")), &f.name);
        let _ = repo::update_file(&state.db, fid, &name, i as i64).await;
        kept += 1;
    }
    let mut refused = Vec::new();
    for (filename, ct, bytes) in &p.files {
        if kept >= rules::MAX_FILES {
            refused.push(format!("{filename} (a notice can carry {} files)", rules::MAX_FILES));
            continue;
        }
        let ext = rules::extension(filename);
        let Some((family, _)) = rules::file_kind(&ext) else {
            refused.push(format!("{filename} (that type of file is not offered to visitors)"));
            continue;
        };
        match vuuut_api::images::store(state, vuuut_core::media::Kind::File, Some(filename), ct, bytes).await {
            Ok(stored) => {
                let f = repo::File {
                    notice_id: notice_id.to_string(),
                    name: rules::display_name("", filename),
                    ext: ext.clone(),
                    family: family.to_string(),
                    size: bytes.len() as i64,
                    path: stored.path.unwrap_or_default(),
                    url: stored.url,
                    ..Default::default()
                };
                if repo::add_file(&state.db, &f).await.is_ok() {
                    kept += 1;
                }
            }
            Err(e) => refused.push(format!("{filename} ({})", e.message)),
        }
    }
    if refused.is_empty() {
        None
    } else {
        Some(format!("Not added: {}.", refused.join("; ")))
    }
}

pub(crate) async fn notice_create(State(state): State<AppState>, headers: HeaderMap, mp: Multipart) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let back = format!("{BASE}new/");
    let p = match read_post(mp).await {
        Ok(p) => p,
        Err(m) => return flash_to(&back, "error", m),
    };
    let n = match notice_from(&state, &p, None).await {
        Ok(n) => n,
        Err(m) => return flash_to(&back, "error", m),
    };
    let id = match repo::save(&state.db, None, &n).await {
        Ok(id) => id,
        Err(_) => return flash_to(&back, "error", "That could not be saved."),
    };
    let to = format!("{BASE}{id}/");
    match apply_files(&state, &id, &p).await {
        Some(problem) => flash_to(&to, "error", &format!("Saved. {problem}")),
        None => flash_to(&to, "ok", if n.status == "draft" { "Saved as a draft." } else { "Published." }),
    }
}

pub(crate) async fn notice_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    mp: Multipart,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !is_id(&id) || repo::find(&state.db, &id).await.is_none() {
        return flash_to(BASE, "error", "That notice could not be found.");
    }
    let back = format!("{BASE}{id}/");
    let p = match read_post(mp).await {
        Ok(p) => p,
        Err(m) => return flash_to(&back, "error", m),
    };
    let n = match notice_from(&state, &p, Some(&id)).await {
        Ok(n) => n,
        Err(m) => return flash_to(&back, "error", m),
    };
    if repo::save(&state.db, Some(&id), &n).await.is_err() {
        return flash_to(&back, "error", "That could not be saved.");
    }
    match apply_files(&state, &id, &p).await {
        Some(problem) => flash_to(&back, "error", &format!("Saved. {problem}")),
        None => flash_to(&back, "ok", "Saved."),
    }
}

pub(crate) async fn notice_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !is_id(&id) {
        return flash_to(BASE, "error", "That notice could not be found.");
    }
    match repo::delete(&state.db, &id).await {
        Ok(paths) => {
            for path in paths {
                forget_file(&state, &path).await;
            }
            flash_to(BASE, "ok", "Deleted.")
        }
        Err(_) => flash_to(BASE, "error", "That could not be deleted."),
    }
}

/// A copy as a draft, sharing the original's files (a file is removed from
/// disk only when no notice uses it).
pub(crate) async fn notice_duplicate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let Some(n) = (if is_id(&id) { repo::find(&state.db, &id).await } else { None }) else {
        return flash_to(BASE, "error", "That notice could not be found.");
    };
    let title = format!("{} (copy)", n.title).chars().take(rules::MAX_TITLE).collect::<String>();
    let copy = Notice {
        slug: repo::unique_slug(&state.db, "", &title, None).await,
        title,
        status: "draft".into(),
        published_at: String::new(),
        pinned: 0,
        ..n.clone()
    };
    let Ok(new_id) = repo::save(&state.db, None, &copy).await else {
        return flash_to(&format!("{BASE}{id}/"), "error", "That could not be duplicated.");
    };
    for f in repo::files(&state.db, &n.id).await {
        let _ = repo::add_file(&state.db, &repo::File { notice_id: new_id.clone(), ..f }).await;
    }
    flash_to(&format!("{BASE}{new_id}/"), "ok", "Duplicated as a draft.")
}

// ---------------------------------------------------------------------------
// categories
// ---------------------------------------------------------------------------

pub(crate) async fn categories_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let boards = all_boards(&state).await;
    let Some(b) = chosen(&boards, &q) else {
        return not_found_page_for(actor.role, &actor.user, "There is no board yet.");
    };
    let cats = repo::categories(&state.db, Some(&b.id)).await;
    let counts = repo::category_counts(&state.db).await;
    let edit = q.get("edit").and_then(|id| cats.iter().find(|c| &c.id == id)).cloned().unwrap_or(repo::Category {
        tint: "blue".into(),
        sort_order: cats.len() as i64,
        ..Default::default()
    });
    let here = format!("{BASE}categories/?board={}", b.id);
    let rows: String = cats
        .iter()
        .map(|c| {
            format!(
                r#"<tr><td><span class="nb-cat nb-t-{tint}">{name}</span><br><small class="muted">{desc}</small></td><td class="muted">{href}</td><td class="num">{n}</td><td class="ec-actions"><a class="btn text small" href="{here}&amp;edit={id}">Edit</a><form method="post" action="{BASE}categories/{id}/delete/" data-confirm="Delete this category|Its notices stay, without a category."><button class="btn text small danger" type="submit">Delete</button></form></td></tr>"#,
                tint = esc(&c.tint),
                name = esc(&c.name),
                desc = esc(&c.description),
                href = esc(&b.link(&format!("?category={}", c.slug))),
                n = counts.get(&c.id).copied().unwrap_or(0),
                id = esc(&c.id),
                here = esc(&here),
            )
        })
        .collect();
    let picker = if boards.len() > 1 {
        format!(
            r#"<nav class="seg-bar rise" style="--i:2" aria-label="Board">{}</nav>"#,
            boards
                .iter()
                .map(|x| format!(
                    r#"<a class="seg{}" href="{BASE}categories/?board={}">{}<span style="width:8px"></span></a>"#,
                    if x.id == b.id { " on" } else { "" },
                    esc(&x.id),
                    esc(&x.name)
                ))
                .collect::<String>()
        )
    } else {
        String::new()
    };
    let form = format!(
        r#"<form method="post" action="{BASE}categories/" class="nb-cat-form"><input type="hidden" name="board_id" value="{board}">{id}{name}{desc}{tint}{order}<button class="btn" type="submit">{label}</button>{cancel}</form>"#,
        board = esc(&b.id),
        id = if edit.id.is_empty() {
            String::new()
        } else {
            format!(r#"<input type="hidden" name="id" value="{}">"#, esc(&edit.id))
        },
        name = input("name", "Name", &edit.name, r#" required maxlength="120""#),
        desc = input(
            "description",
            "Description (shown at the top of its list)",
            &edit.description,
            r#" maxlength="500""#
        ),
        tint = select("tint", "Colour", &list_options(rules::TINTS), &edit.tint),
        order = input("sort_order", "Order", &edit.sort_order.to_string(), r#" type="number" min="0" max="999""#),
        label = if edit.id.is_empty() { "Add category" } else { "Save category" },
        cancel = if edit.id.is_empty() {
            String::new()
        } else {
            format!(r#"<a class="btn text" href="{}">Cancel</a>"#, esc(&here))
        },
    );
    let body = format!(
        r#"{head}{banner}{picker}<div class="section">{title} · {board}</div><div class="card padded rise" style="--i:2">{form}</div>
<div class="section">Categories on {board}</div><div class="card ec-table-card rise" style="--i:3">{table}</div>"#,
        head = head(&actor, "categories", None, ""),
        banner = flash_banner(&q),
        title = if edit.id.is_empty() { "New category" } else { "Edit category" },
        board = esc(&b.name),
        table = if rows.is_empty() {
            r#"<p class="muted" style="padding:16px;margin:0">No categories yet — admissions, exams, tenders, circulars, recruitment…</p>"#.to_string()
        } else {
            format!(
                r#"<table class="ec-table"><thead><tr><th>Category</th><th>Address</th><th class="num">Notices</th><th></th></tr></thead><tbody>{rows}</tbody></table>"#
            )
        },
    );
    screen(&actor, "Notice categories", body)
}

pub(crate) async fn category_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let get = |k: &str| f.get(k).cloned().unwrap_or_default();
    let boards = all_boards(&state).await;
    let id = Some(get("id")).filter(|i| is_id(i));
    let existing = match &id {
        Some(i) => repo::categories(&state.db, None).await.into_iter().find(|c| &c.id == i),
        None => None,
    };
    // A category stays on the board it was made on, so its notices and it
    // never end up on different boards.
    let board_id = existing.as_ref().map(|c| c.board_id.clone()).unwrap_or_else(|| get("board_id"));
    let Some(b) = boards.iter().find(|b| b.id == board_id) else {
        return flash_to(&format!("{BASE}categories/"), "error", "Choose a board.");
    };
    let back = format!("{BASE}categories/?board={}", b.id);
    let name = vuuut_core::directory::clean(&get("name"), 120);
    if name.is_empty() {
        return flash_to(&back, "error", "Give the category a name.");
    }
    let c = repo::Category {
        board_id: b.id.clone(),
        name,
        slug: existing.map(|c| c.slug).unwrap_or_default(),
        description: vuuut_core::directory::clean(&get("description"), 500),
        tint: rules::pick(rules::TINTS, &get("tint")).to_string(),
        sort_order: get("sort_order").trim().parse::<i64>().unwrap_or(0).clamp(0, 999),
        ..Default::default()
    };
    match repo::save_category(&state.db, id.as_deref(), &c).await {
        Ok(_) => flash_to(&back, "ok", "Saved."),
        Err(_) => flash_to(&back, "error", "That could not be saved."),
    }
}

pub(crate) async fn category_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let board = repo::categories(&state.db, None)
        .await
        .into_iter()
        .find(|c| c.id == id)
        .map(|c| c.board_id)
        .unwrap_or_default();
    let back = format!("{BASE}categories/?board={board}");
    if is_id(&id) && repo::delete_category(&state.db, &id).await.is_ok() {
        return flash_to(&back, "ok", "Deleted. Its notices are now uncategorised.");
    }
    flash_to(&back, "error", "That could not be deleted.")
}

// ---------------------------------------------------------------------------
// boards
// ---------------------------------------------------------------------------

pub(crate) async fn boards_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Administrator, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let boards = all_boards(&state).await;
    let counts = repo::board_counts(&state.db).await;
    let adding = q.get("edit").map(String::as_str) == Some("new");
    let edit: Option<Board> = if adding {
        Some(Board { name: String::new(), path: String::new(), sort_order: boards.len() as i64, ..Default::default() })
    } else {
        q.get("edit").and_then(|id| boards.iter().find(|b| &b.id == id)).cloned()
    };
    let site = state.site_url();
    let rows: String = boards
        .iter()
        .map(|b| {
            let n = counts.get(&b.id).copied().unwrap_or(0);
            let delete = if n == 0 {
                format!(r#"<form method="post" action="{BASE}boards/{id}/delete/" data-confirm="Delete this board|The board and its categories are deleted."><button class="btn text small danger" type="submit">Delete</button></form>"#, id = esc(&b.id))
            } else {
                String::new()
            };
            format!(
                r#"<tr><td><b>{name}</b><br><small class="muted">{intro}</small></td><td>{addr}</td><td class="num"><a href="{BASE}?board={id}">{n}</a></td><td>{chip}</td><td class="ec-actions"><a class="btn text small" href="{BASE}boards/?edit={id}">Edit</a><a class="btn text small" href="{BASE}categories/?board={id}">Categories</a>{delete}</td></tr>"#,
                name = esc(&b.name),
                intro = esc(&b.intro.chars().take(90).collect::<String>()),
                addr = if b.visible { format!(r#"<a href="{0}" target="_blank">{1}</a>"#, esc(&b.link("")), esc(&format!("/{}/", b.path))) } else { format!(r#"<span class="muted">/{}/</span>"#, esc(&b.path)) },
                id = esc(&b.id),
                chip = if b.visible { r#"<span class="chip published">Shown</span>"# } else { r#"<span class="chip draft">Hidden</span>"# },
            )
        })
        .collect();
    let form = edit.map(|e| {
        format!(
            r#"<div class="section">{heading}</div><form method="post" action="{BASE}boards/" id="nb-board">{id}
<div class="card rows rise" style="--i:2">{visible}{archive}{counts}</div>
<div class="card padded" style="margin-top:12px">{name}<label class="field"><textarea name="intro" rows="2" maxlength="400" placeholder=" ">{intro}</textarea><span>Introduction (under the title)</span></label>
<div class="wf-two">{per}{new_days}</div><div class="wf-two">{deadline}{order}</div>
<label class="ec-urlfield" style="margin-top:12px"><span class="ec-urlfield-label">Address</span><span class="ec-urlfield-box"><span class="ec-urlfield-site">{site}/</span><input name="path" value="{path}" placeholder="notices" maxlength="80" spellcheck="false" autocomplete="off" required><span class="ec-urlfield-site">/</span></span></label>
<p class="muted" style="margin:8px 0 0">“notices”, “tenders”, “recruitment”, “circulars” or “about/notices” — up to three parts. A board answers before pages, so pick an address no page uses.</p>
<div style="display:flex;gap:8px;margin-top:16px"><button class="btn" type="submit">{label}</button><a class="btn text" href="{BASE}boards/">Cancel</a></div></div></form>"#,
            heading = if e.id.is_empty() { "New board".to_string() } else { format!("Edit “{}”", esc(&e.name)) },
            id = if e.id.is_empty() { String::new() } else { format!(r#"<input type="hidden" name="id" value="{}">"#, esc(&e.id)) },
            visible = row("globe", if e.visible { "green" } else { "slate" }, "Show this board on the site", "Hidden boards and their notices show nowhere.", &switch("visible", e.visible)),
            archive = row("archive", "amber", "Keep an archive", "Expired notices stay readable under Archive instead of disappearing.", &switch("archive", e.archive)),
            counts = row("import", "blue", "Show download counts", "Visitors see how many times each file was downloaded.", &switch("show_counts", e.show_counts)),
            name = input("name", "Title", &e.name, r#" required maxlength="120""#),
            intro = esc(&e.intro),
            per = input("per_page", "Notices per page", &e.per_page.to_string(), r#" type="number" min="5" max="100""#),
            new_days = input("new_days", "Marked “New” for (days)", &e.new_days.to_string(), r#" type="number" min="0" max="90""#),
            order = input("sort_order", "Order among boards", &e.sort_order.to_string(), r#" type="number" min="0" max="999""#),
            deadline = select("deadline", "Expiry dates read as", &rules::DEADLINES.iter().map(|d| (d.0.to_string(), d.1.to_string())).collect::<Vec<_>>(), &e.deadline),
            site = esc(site.trim_end_matches('/')),
            path = esc(&e.path),
            label = if e.id.is_empty() { "Add board" } else { "Save board" },
        )
    }).unwrap_or_default();
    let samples: String = NoticeSample::ALL
        .iter()
        .map(|k| {
            format!(
                r#"<form method="post" action="{BASE}sample/" class="nb-sample"><input type="hidden" name="kind" value="{key}"><div><b>{label}</b><br><small class="muted">{hint}</small></div><button class="btn tonal small" type="submit">Load</button></form>"#,
                key = k.key(),
                label = esc(k.label()),
                hint = esc(k.hint()),
            )
        })
        .collect();
    let body = format!(
        r#"{head}{banner}{form}<div class="section">Boards</div><div class="card ec-table-card rise" style="--i:3"><table class="ec-table"><thead><tr><th>Board</th><th>Address</th><th class="num">Notices</th><th></th><th></th></tr></thead><tbody>{rows}</tbody></table></div>
<p class="muted" style="margin-top:8px">A site can run as many boards as it needs — general notices, tenders, recruitment, exam results — each at its own address, with its own categories. A board with notices cannot be deleted; move or delete its notices first.</p>
<div class="section">Sample boards</div><div class="card padded nb-samples">{samples}</div>
<p class="muted" style="margin-top:12px">Themes list notices with <code>{{{{#get "notices" limit="5"}}}}</code> — each with its <code>files</code>, so the downloads can sit right on a homepage; narrow to one board with <code>filter="board.slug:tenders"</code>. <code>notice_boards</code> and <code>notice_categories</code> list the rest. A theme takes over a board with <code>notices/index.hbs</code> and <code>notices/notice.hbs</code>, or one board with <code>notices/tenders.hbs</code> and <code>notices/tenders-notice.hbs</code>.</p>"#,
        head = head(
            &actor,
            "boards",
            if form.is_empty() { None } else { Some("nb-board") },
            &format!(r#"<a class="btn" href="{BASE}boards/?edit=new">{} New board</a>"#, svg("add"))
        ),
        banner = flash_banner(&q),
    );
    screen(&actor, "Notice boards", body)
}

pub(crate) async fn board_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    let get = |k: &str| f.get(k).cloned().unwrap_or_default();
    let boards = all_boards(&state).await;
    let id = Some(get("id")).filter(|i| is_id(i));
    if id.as_ref().is_some_and(|i| !boards.iter().any(|b| &b.id == i)) {
        return flash_to(&format!("{BASE}boards/"), "error", "That board could not be found.");
    }
    let back = format!("{BASE}boards/?edit={}", id.clone().unwrap_or_else(|| "new".into()));
    let name = vuuut_core::directory::clean(&get("name"), 120);
    if name.is_empty() {
        return flash_to(&back, "error", "Give the board a title.");
    }
    let Some(path) = rules::clean_path(&get("path")) else {
        return flash_to(
            &back,
            "error",
            "Enter an available address of up to three parts, using letters, numbers and dashes.",
        );
    };
    if vuuut_core::admin_address::suffix(&path, &state.admin_slug()).is_some() {
        return flash_to(&back, "error", "Choose an address outside the admin.");
    }
    if boards.iter().any(|b| b.path == path && Some(&b.id) != id.as_ref()) {
        return flash_to(&back, "error", "Another board already has that address.");
    }
    let b = Board {
        id: id.unwrap_or_default(),
        name,
        path,
        intro: vuuut_core::directory::clean(&get("intro"), 400),
        visible: get("visible") == "1",
        archive: get("archive") == "1",
        show_counts: get("show_counts") == "1",
        per_page: get("per_page").trim().parse::<i64>().unwrap_or(20).clamp(5, 100),
        new_days: get("new_days").trim().parse::<i64>().unwrap_or(7).clamp(0, 90),
        deadline: rules::deadline_key(&get("deadline")).to_string(),
        sort_order: get("sort_order").trim().parse::<i64>().unwrap_or(0).clamp(0, 999),
    };
    match repo::save_board(&state.db, &b).await {
        Ok(_) => flash_to(&format!("{BASE}boards/"), "ok", "Saved."),
        Err(e) => {
            tracing::error!("notices: saving a board failed: {}", e.message());
            flash_to(&back, "error", "That could not be saved.")
        }
    }
}

pub(crate) async fn board_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    let back = format!("{BASE}boards/");
    match if is_id(&id) { repo::delete_board(&state.db, &id).await } else { Ok(false) } {
        Ok(true) => flash_to(&back, "ok", "Deleted."),
        Ok(false) => flash_to(&back, "error", "That board still has notices. Move or delete them first."),
        Err(_) => flash_to(&back, "error", "That could not be deleted."),
    }
}

pub(crate) async fn sample_load(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    let back = format!("{BASE}boards/");
    let Some(kind) = f.get("kind").and_then(|k| NoticeSample::from_key(k)) else {
        return flash_to(&back, "error", "Choose a sample.");
    };
    match seed_sample_notices(&state.db, &state.config.files_dir(), kind).await {
        Ok(0) => flash_to(&back, "error", "Those boards already have notices, so the sample was not added."),
        Ok(n) => flash_to(BASE, "ok", &format!("Loaded {n} sample notices with their downloads.")),
        Err(e) => {
            tracing::error!("notices: sample failed: {e}");
            flash_to(&back, "error", "The sample could not be loaded.")
        }
    }
}

/// The Tools hub card's state.
pub(crate) async fn hub_state(state: &AppState) -> (bool, String) {
    let boards = repo::boards(&state.db).await;
    let shown: Vec<&Board> = boards.iter().filter(|b| b.visible).collect();
    let live = repo::all(&state.db)
        .await
        .iter()
        .filter(|n| n.phase() == Phase::Live && shown.iter().any(|b| b.id == n.board_id))
        .count();
    match (shown.len(), live) {
        (0, _) => (false, "Off".into()),
        (_, 0) => (true, "No notices yet".into()),
        (1, n) => (true, format!("{n} live")),
        (b, n) => (true, format!("{n} live on {b} boards")),
    }
}
