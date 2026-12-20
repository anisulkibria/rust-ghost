//! Tools → Backup & Migration: one place for everything that moves a site
//! in or out, or puts it back.
//!
//! * **Backups** (`/vuuut/backups/`) — whole-site backups, automatic and by
//!   hand, with notes; how many are kept; restore, download, upload.
//! * **Migrate** (`/vuuut/backups/migrate/`) — one-click migration from a
//!   live Ghost, WordPress or Substack site, or any RSS/Atom feed
//!   (`vuuut_api::site_migration`), running in the background with progress.
//! * **Import** (`/vuuut/backups/import/`) — the universal file importer:
//!   Ghost, WordPress, Substack and Medium exports, and this site's own
//!   export archive (including the tools' data).
//! * **Export** (`/vuuut/backups/exports/`) — a custom archive, piece by
//!   piece and tool by tool, and single files: content JSON, Export for Ghost,
//!   Export for WordPress, members, analytics, themes.
//!
//! Until 2026-12 Backups and Migrations were two tools; `/vuuut/migrations/`
//! redirects here. The backup machinery is `vuuut_api::backups`.

use super::*;
use vuuut_api::backups::{self, Backup, Kind, Schedule, KEEP_CHOICES};
use vuuut_api::site_migration::{self as migration, Source};

const BASE: &str = "/vuuut/backups/";
const MIGRATE: &str = "/vuuut/backups/migrate/";
const IMPORT: &str = "/vuuut/backups/import/";
const EXPORTS: &str = "/vuuut/backups/exports/";

fn human_size(bytes: u64) -> String {
    let b = bytes as f64;
    if b >= 1_073_741_824.0 {
        format!("{:.1} GB", b / 1_073_741_824.0)
    } else if b >= 1_048_576.0 {
        format!("{:.1} MB", b / 1_048_576.0)
    } else {
        format!("{:.0} KB", (b / 1024.0).max(1.0))
    }
}

fn thousands(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

fn tabs(active: &str) -> String {
    let running = migration::progress().is_some_and(|p| p.running);
    let tab = |key: &str, label: &str, href: &str, icon: &str| {
        format!(
            r#"<a class="seg{on}" href="{href}">{ic}{label}{dot}<span style="width:8px"></span></a>"#,
            on = if key == active { " on" } else { "" },
            ic = svg(icon),
            label = esc(label),
            dot = if key == "migrate" && running {
                r#" <span class="bm-live" title="A migration is running"></span>"#
            } else {
                ""
            },
        )
    };
    format!(
        r#"<div class="seg-bar bm-tabs rise" style="--i:1">{a}{b}{c}{d}</div>"#,
        a = tab("backups", "Backups", BASE, "history"),
        b = tab("migrate", "Migrate a site", MIGRATE, "bolt"),
        c = tab("import", "Import a file", IMPORT, "upload"),
        d = tab("export", "Export", EXPORTS, "import"),
    )
}

async fn guard(
    state: &AppState,
    headers: &HeaderMap,
    writes: bool,
) -> Result<(vuuut_core::models::User, Role), Response> {
    let a = require_role(state, headers, Role::Administrator).await?;
    if writes && !vuuut_api::forms::same_origin(headers, &state.site_url()) {
        return Err((StatusCode::FORBIDDEN, "This request did not come from the admin.").into_response());
    }
    Ok((a.user, a.role))
}

fn page(
    role: Role,
    user: &vuuut_core::models::User,
    active: &str,
    q: &HashMap<String, String>,
    body: &str,
) -> Response {
    page_for_role(
        role,
        "Backup & Migration",
        "tools",
        Some(user),
        &format!(
            "{head}{tabs}{banner}{body}",
            head = crate::tools::tool_head("backups", None, ""),
            tabs = tabs(active),
            banner = flash_banner(q)
        ),
        true,
    )
    .into_response()
}

// ---------------------------------------------------------------------------
// Backups
// ---------------------------------------------------------------------------

fn kind_chip(kind: Kind) -> String {
    let cls = match kind {
        Kind::Manual => "tonal",
        Kind::Daily | Kind::Weekly | Kind::Monthly => "published",
        Kind::PreRestore => "scheduled",
        Kind::Uploaded => "draft",
    };
    format!(r#"<span class="chip {cls}">{}</span>"#, esc(kind.label()))
}

fn backup_row(state: &AppState, b: &Backup, newest: bool) -> String {
    let when = backups::local_time(state, b.taken_at);
    let uploaded = if b.kind == Kind::Uploaded {
        format!(" · uploaded {}", esc(&backups::local_time(state, b.stored_at)))
    } else {
        String::new()
    };
    let from = if b.site.is_empty() { String::new() } else { format!(" · {}", esc(&b.site)) };
    let note =
        if b.note.is_empty() { String::new() } else { format!(r#"<span class="bk-note">{}</span>"#, esc(&b.note)) };
    format!(
        r#"<div class="row bk-row"><span class="ic tint-{tint}">{ic}</span>
<div class="body"><span class="title">{when} {chip}{latest}</span>{note}
<span class="detail">{size} · {rows} rows in {tables} tables · {files} files · Vuuut {version}{from}{uploaded}</span></div>
<div class="trailing">
<a class="icon-btn" href="/vuuut/backups/download/{name}" title="Download" aria-label="Download this backup">{download}</a>
<form method="post" action="/vuuut/backups/restore/" data-confirm="Restore this backup?|Posts, pages, members, every tool's data, settings, staff, themes and uploaded files all go back to how they were at {when_attr}. A backup of the site as it is right now is taken first, so you can undo this.">
<input type="hidden" name="name" value="{name}"><button class="btn tonal small" type="submit">{restore} Restore</button></form>
<form method="post" action="/vuuut/backups/delete/" data-confirm="Delete this backup?|The backup from {when_attr} is deleted for good.">
<input type="hidden" name="name" value="{name}"><button class="icon-btn danger" type="submit" title="Delete" aria-label="Delete this backup">{del}</button></form>
</div></div>"#,
        tint = if b.kind.is_automatic() {
            "green"
        } else if b.kind == Kind::PreRestore {
            "blue"
        } else {
            "slate"
        },
        ic = svg("history"),
        when = esc(&when),
        when_attr = esc(&when),
        chip = kind_chip(b.kind),
        latest = if newest { r#" <span class="chip free">Latest</span>"# } else { "" },
        size = human_size(b.size),
        rows = thousands(b.rows),
        tables = b.tables,
        files = thousands(b.files),
        version = esc(&b.version),
        name = esc(&b.name),
        download = svg("import"),
        restore = svg("repeat"),
        del = svg("delete"),
    )
}

fn tile(label: &str, value: &str, delta: &str) -> String {
    format!(
        r#"<div class="tile"><div class="label">{}</div><div class="value">{}</div><div class="delta">{}</div></div>"#,
        esc(label),
        esc(value),
        esc(delta)
    )
}

pub(crate) async fn backups_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let (user, role) = match guard(&state, &headers, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let list = backups::list(&state).await;
    let schedule = Schedule::from_settings(&state);
    let keep = backups::keep(&state);

    let next = match backups::next_due(schedule, &list) {
        None => "Automatic backups are off.".to_string(),
        Some(at) if at <= chrono::Utc::now() => "The next one runs within ten minutes.".to_string(),
        Some(at) => format!("Next: {}.", backups::local_time(&state, at)),
    };
    let total: u64 = list.iter().map(|b| b.size).sum();
    let tiles = format!(
        r#"<div class="tiles rise" style="--i:1">{}{}{}{}</div>"#,
        match list.first() {
            Some(b) => tile(
                "Latest backup",
                &backups::local_time(&state, b.taken_at),
                &format!("{} · {}", b.kind.label(), human_size(b.size))
            ),
            None => tile("Latest backup", "None yet", "Take one below"),
        },
        tile(
            "Automatic",
            match schedule {
                Schedule::Off => "Off",
                Schedule::Daily => "Daily",
                Schedule::Weekly => "Weekly",
                Schedule::Monthly => "Monthly",
            },
            &next,
        ),
        tile("Kept", &format!("{} of {keep}", list.len().min(keep)), "Oldest go first"),
        tile("Space used", &human_size(total), "In content/backups"),
    );
    let busy = if backups::busy() {
        r#"<div class="banner info rise">A backup or restore is running. Anything you start now waits for it to finish.</div>"#
    } else {
        ""
    };
    let rows: String = if list.is_empty() {
        format!(
            r#"<div class="row"><span class="ic tint-slate">{ic}</span><div class="body"><span class="title">No backups yet</span>
<span class="detail">Take one now, or switch on automatic backups.</span></div></div>"#,
            ic = svg("history"),
        )
    } else {
        list.iter().enumerate().map(|(i, b)| backup_row(&state, b, i == 0)).collect()
    };
    let keep_options: String = KEEP_CHOICES
        .iter()
        .map(|n| {
            format!(r#"<option value="{n}"{sel}>Keep {n}</option>"#, sel = if *n == keep { " selected" } else { "" })
        })
        .collect();
    let keep_options = if KEEP_CHOICES.contains(&keep) {
        keep_options
    } else {
        format!(r#"<option value="{keep}" selected>Keep {keep}</option>{keep_options}"#)
    };

    let body = format!(
        r#"{tiles}{busy}
<div class="bm-two">
<form method="post" action="/vuuut/backups/create/" class="card padded rise bm-now" style="--i:2">
<div class="bm-card-head"><span class="ic tint-green">{history}</span><div><h3>Back up now</h3><p class="muted">The whole site, as it is this moment.</p></div></div>
<label class="field"><span>Note <em class="muted">— optional</em></span><input type="text" name="note" maxlength="{max_note}" placeholder="Before the redesign"></label>
<button class="btn" type="submit">{history} Back up now</button>
</form>
<form method="post" action="/vuuut/backups/schedule/" class="card padded rise bm-auto" style="--i:2">
<div class="bm-card-head"><span class="ic tint-blue">{calendar}</span><div><h3>Automatic backups</h3><p class="muted">{next}</p></div></div>
{seg}
<div class="bm-keep"><select name="keep" class="selbox" aria-label="How many backups to keep">{keep_options}</select>
<button class="btn tonal small" type="submit">{check} Save</button></div>
<p class="muted bm-small">Automatic, manual and uploaded backups count alike; past the number kept, the oldest is deleted.</p>
</form>
</div>

<div class="section bk-head"><span>Backups</span><span class="bk-count">{used} of {keep}</span></div>
<div class="card rows rise" style="--i:3">
{rows}
<div class="row bk-actions">
<form method="post" action="/vuuut/backups/upload/" enctype="multipart/form-data" class="bk-upload" data-confirm="Add this backup?|It joins the list, where you can restore it. If {keep} backups are already kept, the oldest is deleted.">
<input type="file" name="file" accept=".zip,application/zip" required class="filefield">
<button class="btn tonal small" type="submit">{upload} Upload a backup</button></form>
</div>
</div>
<div class="card padded rise bm-holds" style="--i:4">
<h3>What a backup holds</h3>
<div class="bm-chips">{holds}</div>
<p class="muted bm-small">Restoring puts all of it back and keeps you signed in; the schedule and the number kept stay as they are now.
Backups hold passwords and keys — keep downloaded copies somewhere safe.</p>
</div>"#,
        history = svg("history"),
        calendar = svg("calendar"),
        check = svg("check"),
        upload = svg("upload"),
        max_note = backups::MAX_NOTE,
        next = esc(&next),
        seg = segmented(
            "schedule",
            &[("off", "Off"), ("daily", "Daily"), ("weekly", "Weekly"), ("monthly", "Monthly")],
            schedule.as_str()
        ),
        used = list.len().min(keep),
        holds = [
            "Posts & pages",
            "Members & subscriptions",
            "Newsletters & emails",
            "Settings & staff",
            "API keys & integrations",
            "Shop, courses, forums, bookings, events, jobs…",
            "Every other tool's data",
            "Images, media & files",
            "Shop downloads",
            "Themes",
            "Routes & redirects",
        ]
        .iter()
        .map(|h| format!(r#"<span class="chip">{}</span>"#, esc(h)))
        .collect::<String>(),
    );
    page(role, &user, "backups", &q, &body)
}

#[derive(Deserialize)]
pub(crate) struct ScheduleForm {
    #[serde(default)]
    schedule: String,
    #[serde(default)]
    keep: String,
}

pub(crate) async fn backups_schedule_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<ScheduleForm>,
) -> Response {
    if let Err(r) = require_role(&state, &headers, Role::Administrator).await {
        return r;
    }
    let schedule = Schedule::parse(&form.schedule);
    if let Err(e) = state.settings.set(&state.db, "backup_schedule", &serde_json::json!(schedule.as_str())).await {
        return crate::tools::tool_flash(BASE, "error", &e.message());
    }
    let mut msg = match schedule {
        Schedule::Off => "Automatic backups switched off.".to_string(),
        Schedule::Daily => "The site will back itself up every day.".to_string(),
        Schedule::Weekly => "The site will back itself up every week.".to_string(),
        Schedule::Monthly => "The site will back itself up every month.".to_string(),
    };
    if let Ok(n) = form.keep.trim().parse::<usize>() {
        let n = n.clamp(1, 50);
        if n != backups::keep(&state) {
            if let Err(e) = state.settings.set(&state.db, "backup_keep", &serde_json::json!(n)).await {
                return crate::tools::tool_flash(BASE, "error", &e.message());
            }
            msg.push_str(&format!(" The {n} most recent backups are kept."));
        }
    }
    crate::tools::tool_flash(BASE, "ok", &msg)
}

/// The body is read by hand: "Back up now" may arrive with no form at all.
pub(crate) async fn backups_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    if let Err(r) = require_role(&state, &headers, Role::Administrator).await {
        return r;
    }
    let note =
        form_urlencoded::parse(&body).find(|(k, _)| k == "note").map(|(_, v)| v.into_owned()).unwrap_or_default();
    match backups::create_with_note(&state, Kind::Manual, &note).await {
        Ok(b) => crate::tools::tool_flash(BASE, "ok", &format!("Backup taken — {}.", human_size(b.size))),
        Err(e) => crate::tools::tool_flash(BASE, "error", &format!("The backup failed: {}", e.message())),
    }
}

#[derive(Deserialize)]
pub(crate) struct NameForm {
    #[serde(default)]
    name: String,
}

pub(crate) async fn backups_restore(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<NameForm>,
) -> Response {
    if let Err(r) = require_role(&state, &headers, Role::Administrator).await {
        return r;
    }
    match backups::restore(&state, &form.name).await {
        Ok(r) => {
            let mut msg = format!(
                "Restored — {} rows and {} files are back. The site as it was a moment ago is saved as the “Before a restore” backup.",
                thousands(r.rows),
                thousands(r.files)
            );
            for w in &r.warnings {
                msg.push(' ');
                msg.push_str(w);
            }
            fire_site_changed(&state);
            crate::tools::tool_flash(BASE, if r.warnings.is_empty() { "ok" } else { "error" }, &msg)
        }
        Err(e) => crate::tools::tool_flash(BASE, "error", &format!("Nothing was restored: {}", e.message())),
    }
}

pub(crate) async fn backups_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<NameForm>,
) -> Response {
    if let Err(r) = require_role(&state, &headers, Role::Administrator).await {
        return r;
    }
    match backups::delete(&state, &form.name).await {
        Ok(()) => crate::tools::tool_flash(BASE, "ok", "Backup deleted."),
        Err(e) => crate::tools::tool_flash(BASE, "error", &e.message()),
    }
}

pub(crate) async fn backups_download(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(name): Path<String>,
) -> Response {
    if let Err(r) = require_role(&state, &headers, Role::Administrator).await {
        return r;
    }
    let Some(path) = backups::path_of(&state, &name) else {
        return (StatusCode::NOT_FOUND, "No such backup").into_response();
    };
    match tokio::fs::read(&path).await {
        Ok(body) => (
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, "application/zip".to_string()),
                (header::CONTENT_DISPOSITION, format!("attachment; filename=\"{name}\"")),
            ],
            body,
        )
            .into_response(),
        Err(_) => (StatusCode::NOT_FOUND, "No such backup").into_response(),
    }
}

pub(crate) async fn backups_upload(
    State(state): State<AppState>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Response {
    if let Err(r) = require_role(&state, &headers, Role::Administrator).await {
        return r;
    }
    while let Ok(Some(field)) = multipart.next_field().await {
        if field.name() != Some("file") {
            continue;
        }
        let bytes = match field.bytes().await {
            Ok(b) => b.to_vec(),
            Err(e) => return crate::tools::tool_flash(BASE, "error", &format!("Upload failed: {e}")),
        };
        return match backups::store_upload(&state, bytes).await {
            Ok(b) => crate::tools::tool_flash(
                BASE,
                "ok",
                &format!("Backup added — {}. Restore it from the list when you are ready.", human_size(b.size)),
            ),
            Err(e) => crate::tools::tool_flash(BASE, "error", &e.message()),
        };
    }
    crate::tools::tool_flash(BASE, "error", "No file was uploaded.")
}

// ---------------------------------------------------------------------------
// Migrate
// ---------------------------------------------------------------------------

const SOURCES: &[(&str, &str, &str, &str, &str)] = &[
    (
        "ghost",
        "Ghost",
        "ghost",
        "purple",
        "Posts and pages with their full editor content, tags and members — drafts too.",
    ),
    (
        "wordpress",
        "WordPress",
        "globe",
        "blue",
        "Posts, pages, categories, tags and feature images through the REST API.",
    ),
    ("substack", "Substack", "mail", "amber", "Every published post, with subtitles, covers and paid-only flags."),
    (
        "feed",
        "Medium, Blogger & others",
        "share",
        "teal",
        "Anything with an RSS or Atom feed: Medium, Blogger, Tumblr, Micro.blog…",
    ),
];

fn progress_card(p: &migration::Progress) -> String {
    let log: String = p.log.iter().rev().take(12).map(|l| format!("<li>{}</li>", esc(l))).collect();
    if p.running {
        format!(
            r#"<div class="card padded rise bm-progress" data-migration-running style="--i:2">
<div class="bm-card-head"><span class="ic tint-blue bm-spin">{ic}</span><div><h3>Migrating from {host}</h3><p class="muted" data-migration-step>{step}</p></div></div>
<div class="bm-bar"><i></i></div>
<ul class="bm-log" data-migration-log>{log}</ul>
<p class="muted bm-small">You can leave this page: the migration keeps going, and this tab shows how it ended.</p>
</div>
<script>(function(){{var t=setInterval(function(){{fetch('/vuuut/backups/migrate/status/',{{credentials:'same-origin'}}).then(function(r){{return r.json()}}).then(function(p){{
if(!p||!p.running){{clearInterval(t);location.reload();return}}
var s=document.querySelector('[data-migration-step]');if(s)s.textContent=p.step;
var l=document.querySelector('[data-migration-log]');if(l){{l.innerHTML='';p.log.slice(-12).reverse().forEach(function(x){{var li=document.createElement('li');li.textContent=x;l.appendChild(li)}})}}
}}).catch(function(){{}})}},2000)}})();</script>"#,
            ic = svg("repeat"),
            host = esc(&p.host),
            step = esc(&p.step),
        )
    } else {
        format!(
            r#"<div class="card padded rise bm-result {cls}" style="--i:2">
<div class="bm-card-head"><span class="ic tint-{tint}">{ic}</span><div><h3>{title}</h3><p>{summary}</p></div>
<form method="post" action="/vuuut/backups/migrate/dismiss/" class="bm-dismiss"><button class="icon-btn" type="submit" title="Dismiss" aria-label="Dismiss">{close}</button></form></div>
<details class="bm-details"><summary>What happened</summary><ul class="bm-log">{log}</ul></details>
{after}
</div>"#,
            cls = if p.ok { "ok" } else { "failed" },
            tint = if p.ok { "green" } else { "red" },
            ic = svg(if p.ok { "check" } else { "warning" }),
            title = if p.ok {
                format!("Migrated from {}", esc(&p.host))
            } else {
                format!("The migration from {} stopped", esc(&p.host))
            },
            summary = esc(&p.summary),
            close = svg("close"),
            log = p.log.iter().map(|l| format!("<li>{}</li>", esc(l))).collect::<String>(),
            after = if p.ok {
                r#"<div class="bm-next"><a class="btn tonal small" href="/vuuut/posts/">Review posts</a><a class="btn tonal small" href="/vuuut/routes/redirects/">Add redirects for old URLs</a><a class="btn text small" href="/vuuut/backups/">Undo with the backup taken first</a></div>"#
            } else {
                ""
            },
        )
    }
}

pub(crate) async fn backups_migrate_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let (user, role) = match guard(&state, &headers, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let current = migration::progress();
    let running = current.as_ref().is_some_and(|p| p.running);
    let status = current.as_ref().map(progress_card).unwrap_or_default();
    let picked = q.get("source").map(String::as_str).filter(|s| Source::parse(s).is_some()).unwrap_or("ghost");
    let cards: String = SOURCES
        .iter()
        .map(|(key, label, icon, tint, detail)| {
            format!(
                r#"<label class="bm-source"><input type="radio" name="source" value="{key}"{ck} required><span class="ic tint-{tint}">{ic}</span>
<span class="bm-source-body"><b>{label}</b><span>{detail}</span></span><span class="bm-tick">{check}</span></label>"#,
                ck = if *key == picked { " checked" } else { "" },
                ic = svg(icon),
                label = esc(label),
                detail = esc(detail),
                check = svg("check"),
            )
        })
        .collect();

    let form = if running {
        String::new()
    } else {
        format!(
            r#"<form method="post" action="/vuuut/backups/migrate/" class="bm-migrate rise" style="--i:3" autocomplete="off">
<div class="section">1 · Where is the site now?</div>
<div class="bm-sources">{cards}</div>

<div class="section">2 · Connect to it</div>
<div class="card padded bm-connect">
<label class="field"><span>Site address</span><input type="text" name="url" required placeholder="https://myblog.com" inputmode="url"></label>
<p class="muted bm-small bm-only feed">For Medium enter <code>medium.com/@you</code> or <code>you.medium.com</code>; for anything else the site address or its feed's address.
A feed holds what the platform puts in it — Medium only its latest ten posts, most others everything. For a whole Medium archive, upload its export under <a href="{IMPORT}">Import a file</a>.</p>

<div class="bm-only ghost">
<label class="field"><span>Admin API key</span><input type="password" name="key" autocomplete="new-password" placeholder="6489b2bd0b1b…:a1b2c3d4e5…" spellcheck="false"></label>
<ol class="bm-steps muted"><li>In the old site's admin, open <b>Settings → Integrations</b>.</li><li><b>Add custom integration</b>, name it “Move to Vuuut”.</li>
<li>Copy its <b>Admin API key</b> here. (A Content API key works too, for published posts only.) Delete the integration once you are done.</li></ol>
</div>

<div class="bm-only wordpress">
<p class="muted bm-small">Published posts and pages need nothing else. For drafts and private posts too, add an application password:
in WordPress, <b>Users → Profile → Application Passwords</b>.</p>
<div class="bm-pair"><label class="field"><span>WordPress user name <em class="muted">— optional</em></span><input type="text" name="username" placeholder=" " spellcheck="false"></label>
<label class="field"><span>Application password <em class="muted">— optional</em></span><input type="password" name="password" placeholder=" " autocomplete="new-password" spellcheck="false"></label></div>
</div>
<p class="muted bm-small bm-only substack">Use the publication's address — <code>you.substack.com</code> or its own domain. Paid posts come across as far as Substack shows them publicly;
for their full text and your subscriber list, upload Substack's export file under <a href="{IMPORT}">Import a file</a> and the CSV under Members.</p>
</div>

<div class="section">3 · What to bring</div>
<div class="card rows bm-opts">
<label class="row"><span class="ic tint-pink">{image}</span><div class="body"><span class="title">Copy images to this site</span>
<span class="detail">Download every image the posts use into content/images/imported/, so the old site can be switched off</span></div>
<span class="trailing"><span class="switch"><input type="checkbox" name="images" value="1" checked><span class="track"><span class="thumb"></span></span></span></span></label>
<label class="row bm-only ghost"><span class="ic tint-purple">{person}</span><div class="body"><span class="title">Members</span>
<span class="detail">Emails, names, notes, labels and newsletter subscriptions (needs the Admin API key). Paid subscriptions stay with Stripe.</span></div>
<span class="trailing"><span class="switch"><input type="checkbox" name="members" value="1" checked><span class="track"><span class="thumb"></span></span></span></span></label>
<label class="row"><span class="ic tint-green">{history}</span><div class="body"><span class="title">Back up this site first</span>
<span class="detail">So the whole migration can be undone from the Backups tab</span></div>
<span class="trailing"><span class="switch"><input type="checkbox" name="backup" value="1" checked><span class="track"><span class="thumb"></span></span></span></span></label>
</div>
<p class="muted bm-small">A post whose address (slug) is already here is updated rather than copied, so running a migration again is safe.
Everything is credited to you; keys are used for this one run and never stored.</p>
<div class="bm-go"><button class="btn" type="submit">{bolt} Start migration</button></div>
</form>"#,
            image = svg("image"),
            person = svg("person"),
            history = svg("history"),
            bolt = svg("bolt"),
        )
    };
    page(role, &user, "migrate", &q, &format!("{status}{form}"))
}

#[derive(Deserialize)]
pub(crate) struct MigrateForm {
    #[serde(default)]
    source: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    key: String,
    #[serde(default)]
    username: String,
    #[serde(default)]
    password: String,
    #[serde(default)]
    images: Option<String>,
    #[serde(default)]
    members: Option<String>,
    #[serde(default)]
    backup: Option<String>,
}

pub(crate) async fn backups_migrate_start(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<MigrateForm>,
) -> Response {
    let (user, _) = match guard(&state, &headers, true).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(source) = Source::parse(&form.source) else {
        return crate::tools::tool_flash(MIGRATE, "error", "Pick where the site is now.");
    };
    let req = migration::Request {
        source,
        url: form.url,
        key: form.key,
        username: form.username,
        password: form.password,
        members: form.members.is_some() && source == Source::Ghost,
        images: form.images.is_some(),
        backup_first: form.backup.is_some(),
    };
    match migration::start(&state, req, user.id.clone()) {
        Ok(()) => Redirect::to(MIGRATE).into_response(),
        Err(e) => crate::tools::tool_flash(&format!("{MIGRATE}?source={}", form.source), "error", &e),
    }
}

pub(crate) async fn backups_migrate_status(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = guard(&state, &headers, false).await {
        return r;
    }
    ([(header::CACHE_CONTROL, "no-store")], axum::Json(migration::progress())).into_response()
}

pub(crate) async fn backups_migrate_dismiss(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    migration::dismiss();
    Redirect::to(MIGRATE).into_response()
}

// ---------------------------------------------------------------------------
// Import a file
// ---------------------------------------------------------------------------

pub(crate) async fn backups_import_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let (user, role) = match guard(&state, &headers, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let formats: &[(&str, &str, &str, &str)] = &[
        ("ghost", "Ghost", ".json or .zip", "Settings → Import/Export → Export your content. A zip's images and files are restored too."),
        ("globe", "WordPress", ".xml", "Tools → Export → All content. Posts, pages, categories, tags and feature images; images keep loading from the old site."),
        ("mail", "Substack", ".zip", "Settings → Exports → New export. The full text of every post, paid ones included."),
        ("share", "Medium", ".zip", "Settings → Security and apps → Download your information. Published posts and drafts."),
        ("history", "This site's export", ".zip", "An archive from the Export tab here or on another Vuuut site — content, media and the tools' data."),
    ];
    let rows: String = formats
        .iter()
        .map(|(icon, name, ext, how)| {
            format!(
                r#"<div class="row"><span class="ic tint-blue">{ic}</span><div class="body"><span class="title">{name} <span class="chip">{ext}</span></span>
<span class="detail">{how}</span></div></div>"#,
                ic = svg(icon),
                name = esc(name),
                ext = esc(ext),
                how = esc(how),
            )
        })
        .collect();
    let body = format!(
        r#"<form method="post" action="/vuuut/backups/import/" enctype="multipart/form-data" class="card padded rise bm-drop" style="--i:2">
<div class="bm-card-head"><span class="ic tint-blue">{upload}</span><div><h3>Import a file</h3>
<p class="muted">Whichever of the formats below it is — the importer works it out.</p></div></div>
<div class="bm-drop-row"><input type="file" name="file" accept=".json,.zip,.xml,application/json,application/zip,text/xml,application/xml" required class="filefield">
<button class="btn" type="submit">{upload} Import</button></div>
<p class="muted bm-small">Posts, pages and tags are added. One whose address (slug) is already here is updated rather than duplicated, so importing the same file again is safe.
Nothing else is removed. To put the whole site back as it was instead, restore a backup on the <a href="{BASE}">Backups</a> tab — or migrate straight from a live site on <a href="{MIGRATE}">Migrate a site</a>.</p>
</form>
<div class="section">Files it reads</div>
<div class="card rows rise" style="--i:3">{rows}</div>
<div class="section">Members</div>
<div class="card rows rise" style="--i:4">
<div class="row"><span class="ic tint-purple">{people}</span>
<div class="body"><span class="title">Import members from CSV</span><span class="detail">From Ghost, Substack, Mailchimp or anything else: map the columns onto member fields, labels and tiers</span></div>
<div class="trailing"><a class="btn tonal small" href="/vuuut/members/">Go to Members</a></div></div>
</div>"#,
        upload = svg("upload"),
        people = svg("person"),
    );
    page(role, &user, "import", &q, &body)
}

// ---------------------------------------------------------------------------
// Export
// ---------------------------------------------------------------------------

pub(crate) async fn backups_exports_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let (user, role) = match guard(&state, &headers, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let count = |sql: &'static str| {
        let db = state.db.clone();
        async move { sqlx::query_scalar::<_, i64>(sql).fetch_one(&db).await.unwrap_or(0) }
    };
    let members = count("SELECT COUNT(*) FROM members").await;
    let posts = count("SELECT COUNT(*) FROM posts WHERE type = 'post'").await;
    let pages = count("SELECT COUNT(*) FROM posts WHERE type = 'page'").await;
    let themes = vuuut_api::themes::list(&state).len();
    let components: String = EXPORT_COMPONENTS
        .iter()
        .map(|(key, label, detail, default_on)| {
            format!(
                r#"<label class="fchip exp"><input type="checkbox" name="{key}" value="1"{on}><span class="ck">{check}</span>
<span class="expl"><b>{label}</b><span>{detail}</span></span></label>"#,
                key = esc(key),
                on = if *default_on { " checked" } else { "" },
                check = svg("check"),
                label = esc(label),
                detail = esc(detail),
            )
        })
        .collect();
    let tool_rows = vuuut_db::snapshot::tool_counts(&state.db).await;
    let tools: String = vuuut_db::snapshot::TOOL_GROUPS
        .iter()
        .map(|(key, label, detail, _)| {
            let rows = tool_rows.iter().find(|(k, _)| k == key).map(|(_, n)| *n).unwrap_or(0);
            format!(
                r#"<label class="fchip exp{empty}"><input type="checkbox" name="tool_{key}" value="1"{on}><span class="ck">{check}</span>
<span class="expl"><b>{label} <em>{rows}</em></b><span>{detail}</span></span></label>"#,
                empty = if rows == 0 { " bm-empty" } else { "" },
                on = if rows > 0 { " checked" } else { "" },
                check = svg("check"),
                label = esc(label),
                rows = if rows == 0 { "empty".to_string() } else { format!("{} rows", thousands(rows as usize)) },
                detail = esc(detail),
            )
        })
        .collect();

    let file = |icon: &str, title: &str, detail: &str, href: &str| {
        format!(
            r#"<div class="row"><span class="ic tint-blue">{ic}</span>
<div class="body"><span class="title">{title}</span><span class="detail">{detail}</span></div>
<div class="trailing"><a class="btn tonal small" href="{href}">{dl} Download</a></div></div>"#,
            ic = svg(icon),
            title = title,
            detail = detail,
            dl = svg("import"),
        )
    };
    let body = format!(
        r#"<form class="card padded rise" style="--i:2" method="get" action="/vuuut/backups/export/">
<div class="bm-card-head"><span class="ic tint-green">{box_ic}</span><div><h3>Custom export</h3>
<p class="muted">One archive of whatever you tick, to move to another site or keep. Unlike a backup it carries no passwords or keys, and importing it adds to a site rather than replacing it.</p></div></div>
<div class="expgrid">{components}</div>
<div class="section bm-sub">Tools' data <span class="bm-toggle"><button type="button" class="btn text small" data-check-all="tool_">All</button><button type="button" class="btn text small" data-check-none="tool_">None</button></span></div>
<div class="expgrid">{tools}</div>
<p class="muted bm-small">Each tool's data goes in <code>tools.json</code>, with any token, secret or password left empty. Importing the archive here or on another Vuuut site adds the rows back, updating any already there.</p>
<div class="bm-go"><button class="btn" type="submit">{dl} Download archive</button></div>
</form>
<script>document.addEventListener('click',function(e){{var b=e.target.closest('[data-check-all],[data-check-none]');if(!b)return;var on=b.hasAttribute('data-check-all');var p=b.getAttribute(on?'data-check-all':'data-check-none');
b.closest('form').querySelectorAll('input[type=checkbox][name^="'+p+'"]').forEach(function(c){{c.checked=on}})}});</script>
<div class="section">Single files</div>
<div class="card rows rise" style="--i:3">
{f_content}{f_ghost}{f_wp}{f_members}{f_analytics}{f_themes}
<div class="row"><span class="ic tint-blue">{link}</span>
<div class="body"><span class="title">Redirects &amp; routes</span><span class="detail">The two YAML files, each downloadable from its tool</span></div>
<div class="trailing"><a class="btn tonal small" href="/vuuut/routes/redirects/">Redirects</a><a class="btn tonal small" href="/vuuut/routes/">Routes</a></div></div>
</div>"#,
        box_ic = svg("box"),
        dl = svg("import"),
        link = svg("link"),
        f_content = file("notes", "Content &amp; settings", &format!("{posts} posts and {pages} pages, with their tags · JSON"), "/vuuut/backups/export/content/"),
        f_ghost = file(
            "ghost",
            "Export for Ghost",
            &format!("The same content trimmed to what Ghost {} accepts — import it in Ghost under Settings → Import/Export · JSON", esc(vuuut_db::ghost_compat::schema_version())),
            "/vuuut/backups/export/ghost/"
        ),
        f_wp = file(
            "globe",
            "Export for WordPress",
            "Posts and pages with tags, authors, excerpts and feature images, for WordPress's Tools → Import → WordPress. Members-only posts arrive private · XML",
            "/vuuut/backups/export/wordpress/"
        ),
        f_members = file("person", "Members", &format!("{members} members with labels, tiers and Stripe ids · CSV"), "/vuuut/members/export/"),
        f_analytics = file("chart", "Post analytics", "Sends, opens, views and feedback, one row per post · CSV", "/vuuut/backups/export/analytics/"),
        f_themes = file("themes", "Themes", &format!("{themes} installed, including anything edited in the browser · ZIP"), "/vuuut/backups/export/themes/"),
    );
    page(role, &user, "export", &q, &body)
}

/// `GET /vuuut/backups/export/wordpress/` — a WXR file for WordPress.
pub(crate) async fn migration_export_wordpress(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = require_role(&state, &headers, Role::Administrator).await {
        return r;
    }
    let export = match vuuut_db::transfer::export(&state.db).await {
        Ok(v) => v,
        Err(e) => {
            tracing::error!("WordPress export failed: {}", e.message());
            return crate::tools::tool_flash(EXPORTS, "error", "The WordPress export failed.");
        }
    };
    let data = &export["db"][0]["data"];
    let title = state.settings.site_name();
    let description = state.settings.get_str("description").unwrap_or_default();
    let url = state.site_url();
    let xml = vuuut_core::content_import::wordpress_export(
        &vuuut_core::content_import::WxrSite { title: &title, description: &description, url: &url },
        data,
    );
    let slug = vuuut_core::slug::safe_string(&title);
    let prefix = if slug.is_empty() { "site".to_string() } else { slug };
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "application/xml; charset=utf-8".to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{prefix}.wordpress.{}.xml\"", export_date_stamp()),
            ),
        ],
        xml,
    )
        .into_response()
}
