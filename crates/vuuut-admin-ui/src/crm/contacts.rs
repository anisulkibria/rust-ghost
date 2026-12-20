//! CRM → Contacts: the list, one contact, and everything done to contacts.

use super::*;

const PER_PAGE: i64 = 50;

fn contact_query(q: &HashMap<String, String>, segment: Option<rules::Segment>) -> repo::ContactQuery {
    let stage = q.get("stage").and_then(|s| rules::stage_key(s)).unwrap_or("").to_string();
    let owner = q
        .get("owner")
        .map(|o| if o == "none" { o.clone() } else { valid_id(o).unwrap_or_default() })
        .unwrap_or_default();
    let sort = q
        .get("sort")
        .filter(|s| matches!(s.as_str(), "newest" | "oldest" | "score" | "name" | "active"))
        .cloned()
        .unwrap_or_else(|| "newest".into());
    repo::ContactQuery {
        search: q.get("q").map(|s| s.chars().take(100).collect()).unwrap_or_default(),
        stage,
        tag: q.get("tag").map(|t| vuuut_core::directory::clean(&t.to_lowercase(), 40)).unwrap_or_default(),
        owner,
        company_id: q.get("company").and_then(|c| valid_id(c)).unwrap_or_default(),
        segment,
        sort,
        page: q.get("page").and_then(|p| p.parse().ok()).unwrap_or(1),
        limit: PER_PAGE,
    }
}

/// The filters as a query string, for links that must keep them.
fn filter_qs(cq: &repo::ContactQuery, segment_id: &str) -> String {
    let mut s = form_urlencoded::Serializer::new(String::new());
    for (k, v) in [
        ("q", cq.search.as_str()),
        ("stage", &cq.stage),
        ("tag", &cq.tag),
        ("owner", &cq.owner),
        ("company", &cq.company_id),
        ("segment", segment_id),
        ("sort", &cq.sort),
    ] {
        if !v.is_empty() && !(k == "sort" && v == "newest") {
            s.append_pair(k, v);
        }
    }
    s.finish()
}

pub(crate) async fn contacts_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    vuuut_api::crm::refresh(&state).await;
    let db = &state.db;
    let segments = repo::segments(db).await;
    let seg_id = q.get("segment").and_then(|s| valid_id(s)).unwrap_or_default();
    let segment = segments.iter().find(|s| s.id == seg_id);
    let cq = contact_query(&q, segment.map(|s| s.segment.clone()));
    let (rows, total) = repo::browse_contacts(db, &cq).await;
    let staff = repo::staff(db).await;
    let tags = repo::all_tags(db).await;
    let journeys = repo::journeys(db).await;
    let qs = filter_qs(&cq, &seg_id);

    let owner_sel = if cq.owner.is_empty() { "" } else { cq.owner.as_str() };
    let owner_opts = opt("", "Anyone", owner_sel)
        + &*opt(&actor.user.id, "Me", owner_sel)
        + &*opt("none", "Unassigned", owner_sel)
        + &*staff
            .iter()
            .filter(|(id, _)| *id != actor.user.id)
            .map(|(id, n)| opt(id, n, owner_sel))
            .collect::<String>();
    let tag_opts = opt("", "Any tag", &cq.tag)
        + &*tags.iter().map(|(t, n)| opt(t, &format!("{t} · {n}"), &cq.tag)).collect::<String>();
    let seg_opts =
        opt("", "All contacts", &seg_id) + &*segments.iter().map(|s| opt(&s.id, &s.name, &seg_id)).collect::<String>();
    let sort_opts: String = [
        ("newest", "Newest"),
        ("active", "Recently active"),
        ("score", "Highest score"),
        ("name", "Name A–Z"),
        ("oldest", "Oldest"),
    ]
    .iter()
    .map(|(v, l)| opt(v, l, &cq.sort))
    .collect();

    // The lifecycle strip: every stage with its count, and a filter.
    let counts = repo::stage_counts(db).await;
    let all_count: i64 = counts.values().sum();
    let without_stage = filter_qs(&repo::ContactQuery { stage: String::new(), ..contact_query(&q, None) }, &seg_id);
    let stage_href = |stage: &str| {
        let mut qs = without_stage.clone();
        if !stage.is_empty() {
            qs = if qs.is_empty() { format!("stage={stage}") } else { format!("{qs}&stage={stage}") };
        }
        if qs.is_empty() {
            CONTACTS.to_string()
        } else {
            format!("{CONTACTS}?{qs}")
        }
    };
    let strip: String = std::iter::once(format!(
        r#"<a class="crm-stg{on}" href="{h}"><span class="crm-stg-l">All</span><b>{n}</b></a>"#,
        on = if cq.stage.is_empty() { " on" } else { "" }, h = esc(&stage_href("")), n = all_count,
    ))
    .chain(rules::STAGES.iter().filter(|(k, _, _)| *k != "other" || counts.get(*k).copied().unwrap_or(0) > 0).map(|(k, l, t)| format!(
        r#"<a class="crm-stg crm-hue-{t}{on}" href="{h}" style="--w:{w}"><span class="crm-stg-l"><i class="crm-dot"></i>{l}</span><b>{n}</b><span class="crm-stg-bar"></span></a>"#,
        on = if cq.stage == *k { " on" } else { "" },
        h = esc(&stage_href(k)),
        n = counts.get(*k).copied().unwrap_or(0),
        w = counts.get(*k).copied().unwrap_or(0) * 100 / all_count.max(1),
    )))
    .collect();

    // Columns nobody on this page fills are left out rather than shown as
    // a stripe of dashes.
    let has_company = rows.iter().any(|c| !c.company_name.is_empty());
    let has_owner = rows.iter().any(|c| c.owner_id.is_some());
    let list = if rows.is_empty() {
        if total == 0 && qs.is_empty() {
            format!(
                r#"<div class="card padded crm-empty"><span class="ic tint-blue">{}</span><b>No contacts yet</b><p class="muted">They arrive on their own from members, forms, orders and bookings — or add one by hand.</p><a class="btn" href="{CONTACTS}new/">{} New contact</a></div>"#,
                svg("group"),
                svg("add")
            )
        } else {
            format!(
                r#"<div class="card padded crm-empty"><span class="ic tint-slate">{}</span><b>Nobody matches</b><p class="muted">Try fewer filters.</p><a class="btn tonal" href="{CONTACTS}">Clear filters</a></div>"#,
                svg("search")
            )
        }
    } else {
        format!(
            r#"<div class="card crm-table{nc}{no}" id="crm-table"><div class="crm-thead"><label class="crm-check"><input type="checkbox" id="crm-all" aria-label="Select all on this page"></label><span>Contact</span><span>Stage</span><span class="crm-c-company">Company</span><span class="crm-c-owner">Owner</span><span>Score</span><span class="num">Last active</span></div>{}</div>"#,
            rows.iter().map(|c| {
                let owner = staff_name(&staff, c.owner_id.as_deref());
                format!(
                    r#"<div class="crm-tr"><label class="crm-check"><input type="checkbox" name="ids" value="{id}" form="crm-bulk" aria-label="Select {name}"></label>
<a class="crm-who" href="{CONTACTS}{id}/">{av}<span><b>{name}</b><small>{sub}</small></span></a>
<span>{stage}</span><span class="crm-c-company crm-ellipsis">{company}</span><span class="crm-c-owner">{owner}</span>
<span class="crm-heat" style="--p:{p}" title="Lead score {score}"><b>{score}</b><i></i></span><span class="num muted" title="{abs}">{active}</span></div>"#,
                    id = esc(&c.id),
                    av = avatar(&c.name, &c.email, ""),
                    name = esc(c.display_name()),
                    sub = if c.name.is_empty() { if c.job_title.is_empty() { String::new() } else { esc(&c.job_title) } } else { esc(&c.email) },
                    stage = stage_chip(&c.stage),
                    company = if c.company_name.is_empty() { String::new() } else { format!(r#"<a href="{COMPANIES}{}/">{}</a>"#, esc(c.company_id.as_deref().unwrap_or("")), esc(&c.company_name)) },
                    owner = match owner {
                        Some(n) => format!(r#"<span class="crm-owner-pill"><i class="tint-{t}">{i}</i>{n}</span>"#, t = rules::tint_for(n), i = esc(&rules::initials(n, n)), n = esc(n)),
                        None => r#"<span class="crm-unassigned">Unassigned</span>"#.to_string(),
                    },
                    score = c.score,
                    // A fixed 0–100 scale: 25 reads as a quarter on every page.
                    p = c.score.clamp(0, 100),
                    abs = esc(c.last_activity_at.as_deref().unwrap_or("")),
                    active = esc(&c.last_activity_at.as_deref().map(last_active).unwrap_or_else(|| "—".into())),
                )
            }).collect::<String>(),
            nc = if has_company { "" } else { " no-company" },
            no = if has_owner { "" } else { " no-owner" },
        )
    };

    let pages = ((total + PER_PAGE - 1) / PER_PAGE).max(1);
    let page = cq.page.clamp(1, pages);
    let link = |p: i64, label: &str| {
        let joiner = if qs.is_empty() { "" } else { "&amp;" };
        format!(r#"<a class="btn tonal small" href="{CONTACTS}?{}{joiner}page={p}">{label}</a>"#, esc(&qs))
    };
    let from = if total == 0 { 0 } else { (page - 1) * PER_PAGE + 1 };
    let to = ((page - 1) * PER_PAGE + rows.len() as i64).max(from);
    let pager = if total > 0 {
        format!(
            r#"<div class="crm-pager"><span class="muted">{from}–{to} of {total}</span><span class="crm-pager-btns">{}{}</span></div>"#,
            if page > 1 { link(page - 1, "← Previous") } else { String::new() },
            if page < pages { link(page + 1, "Next →") } else { String::new() }
        )
    } else {
        String::new()
    };

    let journey_opts: String =
        journeys.iter().filter(|j| j.status != "draft").map(|j| opt(&j.id, &j.name, "")).collect();
    let bulk = format!(
        r#"<form class="crm-bulk" id="crm-bulk" method="post" action="{CONTACTS}bulk/" data-confirm-delete="Delete the selected contacts? Their timeline, notes and tasks go too.">
<input type="hidden" name="back" value="{back}"><span class="crm-bulk-count" id="crm-bulk-count">With selected</span>
<select class="crm-pill-select" name="action" id="crm-bulk-action" aria-label="Action"><option value="stage">Set stage</option><option value="tag">Add tag</option><option value="untag">Remove tag</option><option value="owner">Assign owner</option>{enroll}<option value="delete">Delete</option></select>
<select class="crm-pill-select crm-bulk-v" data-for="stage" name="stage" aria-label="Stage">{stages}</select>
<input class="crm-pill-input crm-bulk-v" data-for="tag untag" name="tag" placeholder="Tag" maxlength="40" aria-label="Tag">
<select class="crm-pill-select crm-bulk-v" data-for="owner" name="owner" aria-label="Owner">{owners}</select>
<select class="crm-pill-select crm-bulk-v" data-for="enroll" name="journey" aria-label="Journey">{journey_opts}</select>
<button class="btn small" type="submit">Apply</button><button class="icon-btn small crm-bulk-x" type="button" id="crm-bulk-clear" title="Clear selection" aria-label="Clear selection">{x}</button></form>"#,
        back = esc(&format!("{CONTACTS}?{qs}")),
        enroll = if journey_opts.is_empty() {
            String::new()
        } else {
            r#"<option value="enroll">Add to journey</option>"#.to_string()
        },
        stages = stage_options("lead", None),
        owners = staff_options(&staff, "", "Unassigned"),
        x = svg("close"),
    );

    let active_filters = !cq.search.is_empty() || !cq.tag.is_empty() || !cq.owner.is_empty() || !seg_id.is_empty();
    let seg_note = segment
        .map(|s| {
            format!(
                r#"<p class="crm-seg-note">{} <span>{}</span> <a href="{SEGMENTS}{}/">Edit segment</a></p>"#,
                svg("tune"),
                esc(&s.segment.describe()),
                esc(&s.id)
            )
        })
        .unwrap_or_default();
    let sel = |name: &str, label: &str, opts: &str, on: bool| {
        format!(
            r#"<label class="crm-chipsel{on}"><span>{label}</span><select name="{name}" data-autosubmit>{opts}</select>{SELECT_CARET}</label>"#,
            on = if on { " on" } else { "" },
        )
    };
    let body = format!(
        r#"<nav class="crm-stages rise" style="--i:2" aria-label="Lifecycle stage">{strip}</nav>
<form class="crm-toolbar rise" style="--i:3" method="get" action="{CONTACTS}" id="crm-filter">
<input type="hidden" name="stage" value="{stage}">
<label class="crm-search">{search}<input type="search" name="q" value="{qv}" placeholder="Search name, email, phone or company" maxlength="100" aria-label="Search contacts"></label>
<div class="crm-chipsels">{s1}{s2}{s3}{s4}{clear}</div>
<noscript><button class="btn tonal small" type="submit">Apply filters</button></noscript></form>
{seg_note}
<div class="rise" style="--i:4">{list}{pager}</div>{bulk}
<script src="{assets}/crm.js?v={hash}" defer></script>"#,
        stage = esc(&cq.stage),
        search = svg("search"),
        qv = esc(&cq.search),
        s1 = sel("segment", "Segment", &seg_opts, !seg_id.is_empty()),
        s2 = sel("tag", "Tag", &tag_opts, !cq.tag.is_empty()),
        s3 = sel("owner", "Owner", &owner_opts, !cq.owner.is_empty()),
        s4 = sel("sort", "Sort", &sort_opts, false),
        clear = if active_filters {
            format!(r#"<a class="crm-clear" href="{}">Clear</a>"#, esc(&stage_href(&cq.stage)))
        } else {
            String::new()
        },
        bulk = if rows.is_empty() { String::new() } else { bulk },
        assets = crate::ASSETS,
        hash = script_hash(),
    );
    let head = crate::tools::tool_head_back(
        "crm",
        BASE,
        None,
        &format!(
            r#"<a class="btn text" href="{CONTACTS}import/">{up} Import</a><a class="btn text" href="{CONTACTS}export.csv?{qs}">{dl} Export</a><a class="btn" href="{CONTACTS}new/">{add} New contact</a>"#,
            qs = esc(&qs),
            up = svg("upload"),
            dl = svg("import"),
            add = svg("add"),
        ),
    );
    crm_page(&actor, "Contacts", head, tabs_for(&state, "contacts", &actor).await, flash_banner(&q), body)
}

/// "5 min ago" for the past; a time in the future (a booking made for
/// later) reads as its date, not as "in 3 days" of activity.
fn last_active(db: &str) -> String {
    match vuuut_core::dates::from_db_string(db) {
        Some(t) if t > chrono::Utc::now() => t.format("%-d %b").to_string(),
        _ => ago(db),
    }
}

pub(crate) fn script_hash() -> &'static str {
    static HASH: std::sync::LazyLock<String> =
        std::sync::LazyLock::new(|| crate::asset_hash(include_str!("../../assets/crm.js")));
    &HASH
}

pub(crate) async fn contacts_bulk(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, true).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let f = F(form);
    let back = f.get("back");
    let back = if back.starts_with(CONTACTS) && !back.contains("//") { back } else { CONTACTS.to_string() };
    let ids: Vec<String> = f.all("ids").iter().filter_map(|i| valid_id(i)).take(500).collect();
    if ids.is_empty() {
        return flash_to(&back, "error", "Select at least one contact.");
    }
    let db = &state.db;
    let n = ids.len();
    let mut done = 0;
    match f.get("action").as_str() {
        "stage" => {
            let Some(stage) = rules::stage_key(&f.get("stage")) else {
                return flash_to(&back, "error", "Choose a stage.");
            };
            for id in &ids {
                if repo::set_stage(db, id, stage, actor.user.name.as_deref().unwrap_or("")).await.is_ok() {
                    done += 1;
                }
            }
        }
        "tag" | "untag" => {
            let tag = f.get("tag");
            if tag.trim().is_empty() {
                return flash_to(&back, "error", "Type the tag.");
            }
            for id in &ids {
                let r = if f.get("action") == "tag" {
                    repo::add_tag(db, id, &tag).await
                } else {
                    repo::remove_tag(db, id, &tag).await
                };
                if r.is_ok() {
                    done += 1;
                }
            }
        }
        "owner" => {
            let owner = f.id("owner");
            for id in &ids {
                if repo::set_owner(db, id, owner.as_deref()).await.is_ok() {
                    done += 1;
                }
            }
        }
        "enroll" => {
            let Some(j) = f.id("journey") else { return flash_to(&back, "error", "Choose a journey.") };
            if repo::find_journey(db, &j).await.is_none() {
                return flash_to(&back, "error", "That journey no longer exists.");
            }
            for id in &ids {
                if repo::enroll(db, &j, id).await {
                    done += 1;
                }
            }
            vuuut_api::crm::tick(&state).await;
            return flash_to(
                &back,
                "ok",
                &format!("Added {done} of {n} to the journey (anyone already in it was skipped)."),
            );
        }
        "delete" => {
            for id in &ids {
                if repo::delete_contact(db, id).await.is_ok() {
                    done += 1;
                }
            }
            return flash_to(&back, "ok", &format!("Deleted {done} contact{}.", if done == 1 { "" } else { "s" }));
        }
        _ => return flash_to(&back, "error", "Choose an action."),
    }
    flash_to(&back, "ok", &format!("Updated {done} contact{}.", if done == 1 { "" } else { "s" }))
}

pub(crate) async fn contacts_export(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, false).await {
        return r;
    }
    let db = &state.db;
    let seg = match q.get("segment").and_then(|s| valid_id(s)) {
        Some(id) => repo::find_segment(db, &id).await.map(|s| s.segment),
        None => None,
    };
    let mut cq = contact_query(&q, seg);
    cq.limit = 500;
    let staff = repo::staff(db).await;
    let mut out = String::from("email,name,phone,job_title,company,stage,score,tags,owner,source,city,country,unsubscribed,created_at,last_activity_at\n");
    let csv = |v: &str| {
        let v = vuuut_core::forms::csv_safe(v);
        format!("\"{}\"", v.replace('"', "\"\""))
    };
    for page in 1..=200 {
        cq.page = page;
        let (rows, _) = repo::browse_contacts(db, &cq).await;
        for c in &rows {
            out.push_str(
                &[
                    csv(&c.email),
                    csv(&c.name),
                    csv(&c.phone),
                    csv(&c.job_title),
                    csv(&c.company_name),
                    csv(rules::stage_label(&c.stage)),
                    c.score.to_string(),
                    csv(&c.tags),
                    csv(staff_name(&staff, c.owner_id.as_deref()).unwrap_or("")),
                    csv(&c.source),
                    csv(&c.city),
                    csv(&c.country),
                    (if c.unsubscribed != 0 { "yes" } else { "no" }).to_string(),
                    csv(&c.created_at),
                    csv(c.last_activity_at.as_deref().unwrap_or("")),
                ]
                .join(","),
            );
            out.push('\n');
        }
        if rows.len() < cq.limit as usize {
            break;
        }
    }
    (
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8".to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"contacts-{}.csv\"", chrono::Utc::now().format("%Y-%m-%d")),
            ),
            (header::CACHE_CONTROL, "no-store".to_string()),
        ],
        out,
    )
        .into_response()
}

// ---------------------------------------------------------------------------
// import
// ---------------------------------------------------------------------------

pub(crate) async fn contacts_import_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let body = format!(
        r#"<form class="card padded crm-narrow rise" style="--i:2" method="post" action="{CONTACTS}import/">
<h3 style="margin-top:0">Import contacts from CSV</h3>
<p class="muted">The first row names the columns. <code>email</code> is required; <code>name</code> (or <code>first_name</code> and <code>last_name</code>), <code>phone</code>, <code>company</code>, <code>job_title</code>, <code>tags</code>, <code>stage</code>, <code>city</code> and <code>country</code> are read if present. An email that is already a contact fills in what is blank and adds the tags; nothing is overwritten.</p>
<label class="crm-file btn tonal">{up} Choose a CSV file<input type="file" accept=".csv,text/csv" id="crm-csv-file" hidden></label>
<label class="field" style="margin-top:14px"><textarea name="csv" id="crm-csv" rows="12" class="code" placeholder=" " required maxlength="2000000"></textarea><span>…or paste CSV here</span></label>
<div class="grid2"><label class="field"><input name="tag" placeholder=" " maxlength="40"><span>Tag everyone imported (optional)</span></label>
<label class="field fixed"><select name="stage">{stages}</select><span>Stage for new contacts</span>{SELECT_CARET}</label></div>
<button class="btn" type="submit">{up} Import</button></form>
<script src="{assets}/crm.js?v={hash}" defer></script>"#,
        up = svg("upload"),
        stages = stage_options("lead", None),
        assets = crate::ASSETS,
        hash = script_hash(),
    );
    crm_page(
        &actor,
        "Import contacts",
        crate::tools::tool_head_back("crm", CONTACTS, None, ""),
        tabs_for(&state, "contacts", &actor).await,
        flash_banner(&q),
        body,
    )
}

pub(crate) async fn contacts_import(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, true).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let f = F(form);
    let rows = rules::parse_csv(&f.get("csv"));
    let Some((head, data)) = rows.split_first() else {
        return flash_to(&format!("{CONTACTS}import/"), "error", "The CSV is empty.");
    };
    let col =
        |names: &[&str]| head.iter().position(|h| names.contains(&h.trim().to_lowercase().replace(' ', "_").as_str()));
    let Some(email_c) = col(&["email", "email_address", "e-mail"]) else {
        return flash_to(&format!("{CONTACTS}import/"), "error", "No email column found in the first row.");
    };
    let (name_c, first_c, last_c, phone_c, company_c, title_c, tags_c, stage_c, city_c, country_c) = (
        col(&["name", "full_name"]),
        col(&["first_name", "firstname"]),
        col(&["last_name", "lastname", "surname"]),
        col(&["phone", "phone_number", "mobile"]),
        col(&["company", "company_name", "organization", "organisation"]),
        col(&["job_title", "title", "position"]),
        col(&["tags", "labels", "tag"]),
        col(&["stage", "lifecycle_stage", "lifecycle"]),
        col(&["city"]),
        col(&["country"]),
    );
    let default_stage = rules::stage_key(&f.get("stage")).unwrap_or("lead");
    let extra_tag = f.get("tag");
    let db = &state.db;
    let (mut created, mut updated, mut skipped) = (0, 0, 0);
    for r in data.iter().take(20_000) {
        let get = |c: Option<usize>| c.and_then(|c| r.get(c)).map(|s| s.trim().to_string()).unwrap_or_default();
        let email = get(Some(email_c));
        let name = {
            let n = get(name_c);
            if n.is_empty() {
                format!("{} {}", get(first_c), get(last_c)).trim().to_string()
            } else {
                n
            }
        };
        let stage = rules::stage_key(&get(stage_c).to_lowercase()).unwrap_or(default_stage);
        match repo::ensure_contact(db, &email, &name, &get(phone_c), "import", stage, "").await {
            Ok((id, is_new)) => {
                if is_new {
                    created += 1
                } else {
                    updated += 1
                }
                let Some(c) = repo::find_contact(db, &id).await else { continue };
                let company_id = match (&c.company_id, get(company_c)) {
                    (None, n) if !n.is_empty() => repo::company_by_name(db, &n).await.ok().flatten(),
                    (cid, _) => cid.clone(),
                };
                let mut tags = c.tags.clone();
                for t in get(tags_c).split([',', ';', '|']).chain(std::iter::once(extra_tag.as_str())) {
                    tags = rules::add_tag(&tags, t);
                }
                let input = repo::ContactInput {
                    email: c.email.clone(),
                    name: c.name.clone(),
                    phone: c.phone.clone(),
                    job_title: if c.job_title.is_empty() { get(title_c) } else { c.job_title.clone() },
                    company_id,
                    owner_id: c.owner_id.clone(),
                    stage: c.stage.clone(),
                    manual_score: c.manual_score,
                    tags,
                    city: if c.city.is_empty() { get(city_c) } else { c.city.clone() },
                    country: if c.country.is_empty() { get(country_c) } else { c.country.clone() },
                    website: c.website.clone(),
                    notes: c.notes.clone(),
                };
                let _ = repo::update_contact(db, &id, &input, actor.user.name.as_deref().unwrap_or("")).await;
            }
            Err(_) => skipped += 1,
        }
    }
    flash_to(
        CONTACTS,
        "ok",
        &format!(
            "Imported: {created} new, {updated} updated{}.",
            if skipped > 0 { format!(", {skipped} skipped (no valid email)") } else { String::new() }
        ),
    )
}

// ---------------------------------------------------------------------------
// one contact
// ---------------------------------------------------------------------------

fn contact_form_fields(c: &repo::Contact, companies: &[(String, String)], staff: &[(String, String)]) -> String {
    let company_opts = opt("", "None", c.company_id.as_deref().unwrap_or(""))
        + &*companies.iter().map(|(id, n)| opt(id, n, c.company_id.as_deref().unwrap_or(""))).collect::<String>();
    format!(
        r#"<div class="grid2"><label class="field"><input name="name" value="{name}" placeholder=" " maxlength="191"><span>Name</span></label>
<label class="field"><input name="email" type="email" value="{email}" placeholder=" " required maxlength="191"><span>Email</span></label></div>
<div class="grid2"><label class="field"><input name="phone" value="{phone}" placeholder=" " maxlength="50"><span>Phone</span></label>
<label class="field"><input name="job_title" value="{job}" placeholder=" " maxlength="120"><span>Job title</span></label></div>
<div class="grid2"><label class="field fixed"><select name="company_id">{company_opts}</select><span>Company</span>{SELECT_CARET}</label>
<label class="field"><input name="new_company" placeholder=" " maxlength="191"><span>…or a new company</span></label></div>
<div class="grid2"><label class="field fixed"><select name="stage">{stages}</select><span>Lifecycle stage</span>{SELECT_CARET}</label>
<label class="field fixed"><select name="owner_id">{owners}</select><span>Owner</span>{SELECT_CARET}</label></div>
<label class="field"><input name="tags" value="{tags}" placeholder=" " maxlength="500"><span>Tags, comma separated</span></label>
<div class="grid2"><label class="field"><input name="city" value="{city}" placeholder=" " maxlength="100"><span>City</span></label>
<label class="field"><input name="country" value="{country}" placeholder=" " maxlength="100"><span>Country</span></label></div>
<div class="grid2"><label class="field"><input name="website" value="{website}" placeholder=" " maxlength="300"><span>Website</span></label>
<label class="field"><input name="manual_score" type="number" value="{ms}" placeholder=" " min="-100000" max="100000"><span>Score adjustment</span></label></div>
<label class="field"><textarea name="notes" rows="3" placeholder=" " maxlength="20000">{notes}</textarea><span>Background</span></label>"#,
        name = esc(&c.name),
        email = esc(&c.email),
        phone = esc(&c.phone),
        job = esc(&c.job_title),
        stages = stage_options(&c.stage, None),
        owners = staff_options(staff, c.owner_id.as_deref().unwrap_or(""), "Nobody"),
        tags = esc(&c.tags.replace(',', ", ")),
        city = esc(&c.city),
        country = esc(&c.country),
        website = esc(&c.website),
        ms = c.manual_score,
        notes = esc(&c.notes),
    )
}

async fn read_contact_input(state: &AppState, f: &F) -> Result<repo::ContactInput, String> {
    let company_id = match f.get("new_company").trim() {
        "" => f.id("company_id"),
        n => repo::company_by_name(&state.db, n).await.map_err(|e| e.message())?,
    };
    Ok(repo::ContactInput {
        email: f.get("email"),
        name: f.get("name"),
        phone: f.get("phone"),
        job_title: f.get("job_title"),
        company_id,
        owner_id: f.id("owner_id"),
        stage: f.get("stage"),
        manual_score: f.num("manual_score"),
        tags: f.get("tags"),
        city: f.get("city"),
        country: f.get("country"),
        website: f.get("website"),
        notes: f.get("notes"),
    })
}

pub(crate) async fn contact_new(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let companies = repo::company_options(&state.db).await;
    let staff = repo::staff(&state.db).await;
    let blank = repo::Contact {
        stage: "lead".into(),
        owner_id: Some(actor.user.id.clone()),
        company_id: q.get("company").and_then(|c| valid_id(c)),
        ..Default::default()
    };
    let body = format!(
        r#"<form class="card padded crm-narrow rise" style="--i:2" id="crm-contact" method="post" action="{CONTACTS}new/">{fields}<button class="btn" type="submit">{add} Create contact</button></form>"#,
        fields = contact_form_fields(&blank, &companies, &staff),
        add = svg("add"),
    );
    crm_page(
        &actor,
        "New contact",
        crate::tools::tool_head_back("crm", CONTACTS, None, ""),
        tabs_for(&state, "contacts", &actor).await,
        flash_banner(&q),
        body,
    )
}

pub(crate) async fn contact_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, true).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let f = F(form);
    let input = match read_contact_input(&state, &f).await {
        Ok(i) => i,
        Err(e) => return flash_to(&format!("{CONTACTS}new/"), "error", &e),
    };
    match repo::create_contact(&state.db, &input, actor.user.name.as_deref().unwrap_or("")).await {
        Ok(id) => {
            vuuut_api::crm::tick(&state).await;
            flash_to(&format!("{CONTACTS}{id}/"), "ok", "Contact created.")
        }
        Err(e) => {
            if let Some(existing) = repo::find_contact_by_email(&state.db, &input.email).await {
                return flash_to(
                    &format!("{CONTACTS}{}/", existing.id),
                    "error",
                    "That email is already a contact — here it is.",
                );
            }
            flash_to(&format!("{CONTACTS}new/"), "error", &e.message())
        }
    }
}

/// One line of the merged timeline.
struct Item {
    at: String,
    html: String,
}

pub(crate) async fn contact_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(id) = valid_id(&id) else {
        return not_found_page_for(actor.role, &actor.user, "That contact could not be found.");
    };
    let db = &state.db;
    let Some(c) = repo::find_contact(db, &id).await else {
        return not_found_page_for(actor.role, &actor.user, "That contact could not be found.");
    };
    let cfg = repo::config(db).await;
    let staff = repo::staff(db).await;
    let companies = repo::company_options(db).await;
    let events = repo::timeline(db, &id, 300).await;
    let activities = repo::activities_for(db, "contact", &id).await;
    let deals = repo::deals_for_contact(db, &id).await;
    let runs = repo::runs_for_contact(db, &id).await;
    let journeys = repo::journeys(db).await;
    let base = format!("{CONTACTS}{id}/");

    // Open tasks pinned above the timeline.
    let open_tasks: Vec<&repo::Activity> =
        activities.iter().filter(|a| a.kind == "task" && a.done_at.is_none()).collect();
    let tasks_html = if open_tasks.is_empty() {
        String::new()
    } else {
        format!(
            r#"<div class="section">Open tasks</div><div class="card rows">{}</div>"#,
            open_tasks.iter().map(|t| tasks::task_row(t, &staff, &base)).collect::<String>()
        )
    };

    let mut items: Vec<Item> = Vec::new();
    for a in activities.iter().filter(|a| !(a.kind == "task" && a.done_at.is_none())) {
        let who = staff_name(&staff, a.created_by.as_deref()).map(|n| format!(" · {}", esc(n))).unwrap_or_default();
        items.push(Item {
            at: a.done_at.clone().unwrap_or_else(|| a.created_at.clone()),
            html: format!(
                r#"<div class="crm-tl-item crm-tl-staff"><span class="crm-tl-ic tint-blue">{ic}</span><div class="crm-tl-body"><div class="crm-tl-head"><b>{label}{subject}</b><small class="muted">{when}{who}</small>
<form method="post" action="{base}activities/{aid}/delete/" data-confirm="Delete this {label_l}?"><button class="icon-btn small" title="Delete" aria-label="Delete">{del}</button></form></div>{body}{deal}</div></div>"#,
                ic = svg(rules::activity_icon(&a.kind)),
                label = esc(rules::activity_label(&a.kind)),
                label_l = esc(&rules::activity_label(&a.kind).to_lowercase()),
                subject = if a.subject.is_empty() { String::new() } else { format!(" · {}", esc(&a.subject)) },
                when = esc(&ago(&a.created_at)),
                aid = esc(&a.id),
                del = svg("delete"),
                body = if a.body.is_empty() { String::new() } else { format!(r#"<div class="crm-tl-text">{}</div>"#, esc(&a.body).replace('\n', "<br>")) },
                deal = if a.deal_title.is_empty() { String::new() } else { format!(r#"<a class="crm-tl-link" href="{DEALS}{}/">{} {}</a>"#, esc(a.deal_id.as_deref().unwrap_or("")), svg("work"), esc(&a.deal_title)) },
            ),
        });
    }
    for e in &events {
        let link = if e.link.starts_with("/vuuut/") {
            format!(r#" <a class="crm-tl-link" href="{}">Open</a>"#, esc(&e.link))
        } else {
            String::new()
        };
        items.push(Item {
            at: e.occurred_at.clone(),
            html: format!(
                r#"<div class="crm-tl-item"><span class="crm-tl-ic">{ic}</span><div class="crm-tl-body"><div class="crm-tl-head"><span>{title}{link}</span><small class="muted">{when}{pts}</small></div>{detail}</div></div>"#,
                ic = svg(rules::event_icon(&e.kind)),
                title = esc(&e.title),
                when = esc(&ago(&e.occurred_at)),
                pts = if e.points != 0 { format!(" · {}{} pts", if e.points > 0 { "+" } else { "" }, e.points) } else { String::new() },
                detail = if e.detail.is_empty() || e.kind == "stage_changed" || e.kind == "tag_added" { String::new() } else { format!(r#"<div class="crm-tl-text muted">{}</div>"#, esc(&e.detail)) },
            ),
        });
    }
    items.sort_by(|a, b| b.at.cmp(&a.at));
    let timeline = if items.is_empty() {
        empty("Nothing yet.")
    } else {
        format!(
            r#"<div class="card padded crm-timeline">{}</div>"#,
            items.iter().map(|i| i.html.as_str()).collect::<String>()
        )
    };

    let kind_tabs: String = rules::ACTIVITY_KINDS.iter().enumerate().map(|(i, (k, l, ic))| format!(
        r#"<label class="crm-kind"><input type="radio" name="kind" value="{k}"{c}><span>{ic} {l}</span></label>"#, c = if i == 0 { " checked" } else { "" }, ic = svg(ic)
    )).collect();
    let deal_opts = opt("", "No deal", "")
        + &*deals.iter().filter(|d| d.status == "open").map(|d| opt(&d.id, &d.title, "")).collect::<String>();
    let composer = format!(
        r#"<form class="card padded crm-composer" method="post" action="{base}activities/">
<div class="crm-kinds">{kind_tabs}</div>
<label class="field"><input name="subject" placeholder=" " maxlength="300"><span>Subject (optional)</span></label>
<label class="field"><textarea name="body" rows="3" placeholder=" " maxlength="20000"></textarea><span>What happened, or what needs doing</span></label>
<div class="crm-composer-foot"><label class="field fixed crm-due" style="margin:0"><input type="date" name="due"><span>Due (tasks)</span></label>
<label class="field fixed" style="margin:0"><select name="owner_id">{owners}</select><span>Assign to</span>{SELECT_CARET}</label>
{deal_sel}<button class="btn" type="submit">{add} Add</button></div></form>"#,
        owners = staff_options(&staff, &actor.user.id, "Nobody"),
        deal_sel = if deals.iter().any(|d| d.status == "open") {
            format!(
                r#"<label class="field fixed" style="margin:0"><select name="deal_id">{deal_opts}</select><span>Deal</span>{SELECT_CARET}</label>"#
            )
        } else {
            String::new()
        },
        add = svg("add"),
    );

    let unsub_note = if c.unsubscribed != 0 {
        r#"<p class="crm-warn">Unsubscribed from marketing email. Journeys skip their emails.</p>"#
    } else {
        ""
    };
    let email_card = format!(
        r#"<details class="card padded crm-email"><summary>{ic} Email {first}</summary>
<form method="post" action="{base}email/"><label class="field"><input name="subject" placeholder=" " required maxlength="200"><span>Subject</span></label>
<label class="field"><textarea name="body" rows="6" placeholder=" " required maxlength="20000">Hi {first_raw},

</textarea><span>Message (Markdown)</span></label><p class="muted crm-hint">Merge tags: {{{{first_name}}}}, {{{{name}}}}, {{{{company}}}}. A one-to-one message: it goes even if they unsubscribed from marketing, but never to a suppressed address.</p>
<button class="btn" type="submit">{send} Send</button></form></details>"#,
        ic = svg("mail"),
        first = esc(&rules::first_name(&c.name, &c.email)),
        first_raw = esc(&rules::first_name(&c.name, &c.email)),
        send = svg("send"),
    );

    let deals_html = format!(
        r#"<div class="crm-side-head"><span class="section" style="margin:0">Deals</span><a class="btn text small" href="{DEALS}new/?contact={id}">{add} Add</a></div>{list}"#,
        add = svg("add"),
        list = if deals.is_empty() {
            r#"<p class="muted crm-side-empty">No deals.</p>"#.to_string()
        } else {
            format!(r#"<div class="card rows">{}</div>"#, deals.iter().map(|d| format!(
                r#"<a class="row crm-row" href="{DEALS}{did}/"><div class="body"><span class="title">{t}</span><span class="detail">{v} · {s}</span></div><div class="trailing">{chip}</div></a>"#,
                did = esc(&d.id), t = esc(&d.title), v = esc(&rules::money(d.value_cents, &d.currency)),
                s = esc(&cfg.stage(&d.stage).map(|s| s.label.clone()).unwrap_or_else(|| d.stage.clone())),
                chip = deals::status_chip(&d.status),
            )).collect::<String>())
        },
    );
    let in_journeys: HashSet<&str> = runs.iter().map(|(r, _)| r.journey_id.as_str()).collect();
    let enroll_opts: String = journeys
        .iter()
        .filter(|j| j.status != "draft" && !in_journeys.contains(j.id.as_str()))
        .map(|j| opt(&j.id, &j.name, ""))
        .collect();
    let runs_html = format!(
        r#"<div class="crm-side-head"><span class="section" style="margin:0">Journeys</span></div>{list}{enroll}"#,
        list = if runs.is_empty() {
            r#"<p class="muted crm-side-empty">Not in any journey.</p>"#.to_string()
        } else {
            format!(r#"<div class="card rows">{}</div>"#, runs.iter().map(|(r, name)| format!(
                r#"<a class="row crm-row" href="{JOURNEYS}{jid}/"><div class="body"><span class="title">{n}</span><span class="detail">{detail}</span></div><div class="trailing">{chip}</div></a>"#,
                jid = esc(&r.journey_id), n = esc(name),
                detail = esc(&match r.status.as_str() { "waiting" => format!("Step {} · next {}", r.step + 1, ago(&r.wake_at)), _ if !r.last_error.is_empty() => r.last_error.clone(), _ => format!("Since {}", ago(&r.created_at)) }),
                chip = journeys::run_chip(&r.status),
            )).collect::<String>())
        },
        enroll = if enroll_opts.is_empty() {
            String::new()
        } else {
            format!(
                r#"<form class="crm-inline" method="post" action="{base}enroll/"><label class="field fixed" style="margin:0;flex:1"><select name="journey">{enroll_opts}</select><span>Add to journey</span>{SELECT_CARET}</label><button class="btn tonal small" type="submit">Add</button></form>"#
            )
        },
    );

    let owner = staff_name(&staff, c.owner_id.as_deref());
    let header_card = format!(
        r#"<section class="card padded crm-hero">{av}<div class="crm-hero-main"><h2>{name}</h2>
<p class="crm-hero-sub">{job}{company}</p>
<p class="crm-hero-meta"><a href="mailto:{email}">{mail} {email}</a>{phone}{member}</p>
<div class="crm-hero-tags">{stage}{tags}</div></div>
<div class="crm-hero-side"><div class="crm-score-big" title="Lead score: {ms} by hand + points from activity"><b>{score}</b><span>score</span></div>
<form method="post" action="{base}stage/" class="crm-stage-form"><label class="field fixed" style="margin:0"><select name="stage" onchange="this.form.requestSubmit()">{stages}</select><span>Stage</span>{SELECT_CARET}</label><noscript><button class="btn tonal small" type="submit">Set</button></noscript></form>
<p class="muted crm-owner">{owner_ic} {owner}</p></div></section>"#,
        av = avatar(&c.name, &c.email, "big"),
        name = esc(c.display_name()),
        job = esc(&c.job_title),
        company = match (&c.company_id, c.company_name.is_empty()) {
            (Some(cid), false) => format!(
                r#"{}<a href="{COMPANIES}{}/">{}</a>"#,
                if c.job_title.is_empty() { "" } else { " at " },
                esc(cid),
                esc(&c.company_name)
            ),
            _ => String::new(),
        },
        email = esc(&c.email),
        mail = svg("mail"),
        phone =
            if c.phone.is_empty() { String::new() } else { format!(r#"<a href="tel:{p}">{p}</a>"#, p = esc(&c.phone)) },
        member = c
            .member_id
            .as_ref()
            .map(|m| format!(r#"<a href="/vuuut/members/{}/">{} Member</a>"#, esc(m), svg("person")))
            .unwrap_or_default(),
        stage = stage_chip(&c.stage),
        tags = tag_chips(&c.tags),
        ms = c.manual_score,
        score = c.score,
        stages = stage_options(&c.stage, None),
        owner_ic = svg("person"),
        owner = esc(owner.map(|o| format!("Owned by {o}")).as_deref().unwrap_or("No owner")),
    );

    let details = format!(
        r#"<details class="card padded crm-details"><summary>{edit} Edit details</summary><form method="post" action="{base}" id="crm-contact">{fields}<button class="btn" type="submit">{check} Save</button></form></details>"#,
        edit = svg("edit"),
        fields = contact_form_fields(&c, &companies, &staff),
        check = svg("check"),
    );
    let danger = format!(
        r#"<div class="crm-danger"><form method="post" action="{base}unsubscribe/"><input type="hidden" name="on" value="{on}"><button class="btn text small" type="submit">{label}</button></form>
<form method="post" action="{base}delete/" data-confirm="Delete {name}?|Their timeline, notes and tasks are deleted. The member, orders and bookings they came from are not."><button class="btn text small danger" type="submit">{del} Delete contact</button></form></div>"#,
        on = if c.unsubscribed != 0 { "0" } else { "1" },
        label = if c.unsubscribed != 0 { "Resubscribe to marketing email" } else { "Unsubscribe from marketing email" },
        name = esc(c.display_name()),
        del = svg("delete"),
    );

    let body = format!(
        r#"<div class="crm-contact rise" style="--i:2">{header_card}
<div class="crm-contact-grid"><div>{unsub_note}{composer}{tasks_html}<div class="section">Timeline</div>{timeline}</div>
<aside>{email_card}{details}{deals_html}{runs_html}
<p class="muted crm-side-meta">Added {added} from {source}{active}</p>{danger}</aside></div></div>"#,
        added = esc(&ago(&c.created_at)),
        source = esc(repo::source_label(&c.source)),
        active = c.last_activity_at.as_deref().map(|a| format!(" · active {}", esc(&ago(a)))).unwrap_or_default(),
    );
    crm_page(
        &actor,
        c.display_name(),
        crate::tools::tool_head_back("crm", CONTACTS, None, ""),
        tabs_for(&state, "contacts", &actor).await,
        flash_banner(&q),
        body,
    )
}

pub(crate) async fn contact_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, true).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(id) = valid_id(&id) else { return flash_to(CONTACTS, "error", "That contact could not be found.") };
    let back = format!("{CONTACTS}{id}/");
    let f = F(form);
    let input = match read_contact_input(&state, &f).await {
        Ok(i) => i,
        Err(e) => return flash_to(&back, "error", &e),
    };
    match repo::update_contact(&state.db, &id, &input, actor.user.name.as_deref().unwrap_or("")).await {
        Ok(()) => {
            vuuut_api::crm::tick(&state).await;
            flash_to(&back, "ok", "Saved.")
        }
        Err(e) => flash_to(&back, "error", &e.message()),
    }
}

pub(crate) async fn contact_stage(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, true).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(id) = valid_id(&id) else { return flash_to(CONTACTS, "error", "That contact could not be found.") };
    let f = F(form);
    let _ = repo::set_stage(&state.db, &id, &f.get("stage"), actor.user.name.as_deref().unwrap_or("")).await;
    vuuut_api::crm::tick(&state).await;
    flash_to(
        &format!("{CONTACTS}{id}/"),
        "ok",
        &format!("Stage set to {}.", rules::stage_label(rules::stage_key(&f.get("stage")).unwrap_or("other"))),
    )
}

pub(crate) async fn contact_activity(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, true).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(id) = valid_id(&id) else { return flash_to(CONTACTS, "error", "That contact could not be found.") };
    let back = format!("{CONTACTS}{id}/");
    let f = F(form);
    let company_id = repo::find_contact(&state.db, &id).await.and_then(|c| c.company_id);
    let input = repo::ActivityInput {
        kind: f.get("kind"),
        subject: f.get("subject"),
        body: f.get("body"),
        contact_id: Some(id.clone()),
        company_id,
        deal_id: f.id("deal_id"),
        owner_id: f.id("owner_id"),
        due_at: tasks::due_from(&f.get("due"), &f.get("kind")),
    };
    match repo::add_activity(&state.db, &input, &actor.user.id).await {
        Ok(_) => flash_to(
            &back,
            "ok",
            &format!("{} added.", rules::activity_label(rules::activity_kind(&f.get("kind")).unwrap_or("note"))),
        ),
        Err(e) => flash_to(&back, "error", &e.message()),
    }
}

pub(crate) async fn contact_activity_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, aid)): Path<(String, String)>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let (Some(id), Some(aid)) = (valid_id(&id), valid_id(&aid)) else {
        return flash_to(CONTACTS, "error", "Not found.");
    };
    let back = format!("{CONTACTS}{id}/");
    match repo::find_activity(&state.db, &aid).await {
        Some(a) if a.contact_id.as_deref() == Some(id.as_str()) => {
            let _ = repo::delete_activity(&state.db, &aid).await;
            flash_to(&back, "ok", "Deleted.")
        }
        _ => flash_to(&back, "error", "Not found."),
    }
}

pub(crate) async fn contact_enroll(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let Some(id) = valid_id(&id) else { return flash_to(CONTACTS, "error", "That contact could not be found.") };
    let back = format!("{CONTACTS}{id}/");
    let Some(j) = F(form).id("journey") else { return flash_to(&back, "error", "Choose a journey.") };
    let Some(journey) = repo::find_journey(&state.db, &j).await else {
        return flash_to(&back, "error", "That journey no longer exists.");
    };
    if !repo::enroll(&state.db, &j, &id).await {
        return flash_to(&back, "error", "They have already been through that journey.");
    }
    vuuut_api::crm::tick(&state).await;
    flash_to(
        &back,
        "ok",
        &format!(
            "Added to “{}”{}.",
            journey.name,
            if journey.status == "paused" { " — it is paused, so nothing runs until it is resumed" } else { "" }
        ),
    )
}

pub(crate) async fn contact_email(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, true).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(id) = valid_id(&id) else { return flash_to(CONTACTS, "error", "That contact could not be found.") };
    let back = format!("{CONTACTS}{id}/");
    let Some(mut c) = repo::find_contact(&state.db, &id).await else {
        return flash_to(CONTACTS, "error", "That contact could not be found.");
    };
    let f = F(form);
    let subject = vuuut_core::directory::clean(&f.get("subject"), 200);
    let body = vuuut_core::directory::clean_text(&f.get("body"), rules::MAX_BODY);
    if subject.is_empty() || body.trim().is_empty() {
        return flash_to(&back, "error", "Write a subject and a message.");
    }
    let site = state.settings.get_str("title").unwrap_or_default();
    let d = rules::MergeData {
        name: &c.name,
        email: &c.email,
        company: &c.company_name,
        site_title: &site,
        owner_name: actor.user.name.as_deref().unwrap_or(""),
    };
    let (subject, body) = (rules::merge(&subject, &d), rules::merge(&body, &d));
    // One-to-one: the marketing opt-out does not apply, suppression does.
    c.unsubscribed = 0;
    match vuuut_api::crm::send_marketing(&state, &c, &subject, &body, None).await {
        Ok(()) => {
            let _ = repo::add_activity(
                &state.db,
                &repo::ActivityInput {
                    kind: "email".into(),
                    subject: subject.clone(),
                    body,
                    contact_id: Some(id.clone()),
                    company_id: c.company_id.clone(),
                    ..Default::default()
                },
                &actor.user.id,
            )
            .await;
            flash_to(&back, "ok", &format!("Sent “{subject}”."))
        }
        Err(e) => flash_to(&back, "error", &format!("Not sent: {e}")),
    }
}

pub(crate) async fn contact_unsubscribe(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let Some(id) = valid_id(&id) else { return flash_to(CONTACTS, "error", "That contact could not be found.") };
    let on = F(form).get("on") == "1";
    let _ = repo::set_unsubscribed(&state.db, &id, on).await;
    flash_to(
        &format!("{CONTACTS}{id}/"),
        "ok",
        if on { "Unsubscribed from marketing email." } else { "Resubscribed to marketing email." },
    )
}

pub(crate) async fn contact_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let Some(id) = valid_id(&id) else { return flash_to(CONTACTS, "error", "That contact could not be found.") };
    match repo::delete_contact(&state.db, &id).await {
        Ok(()) => flash_to(CONTACTS, "ok", "Contact deleted."),
        Err(e) => flash_to(&format!("{CONTACTS}{id}/"), "error", &e.message()),
    }
}
