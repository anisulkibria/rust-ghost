//! Admissions: the applications sent from the site's admissions page.
//! Review one, accept or decline it (the applicant can be told by email),
//! and enrol an accepted applicant as a student in one step — their details
//! carry over and the application is linked to the new record.

use super::*;

const ADMISSIONS: &str = "/vuuut/ims/admissions/";

pub(super) fn application_row(a: &repo::Application, programs: &[repo::Program]) -> String {
    let program = a
        .program_id
        .as_deref()
        .and_then(|id| programs.iter().find(|p| p.id == id))
        .map(|p| p.name.as_str())
        .unwrap_or("—");
    format!(
        r#"<a class="row" href="{ADMISSIONS}{id}/">{av}<div class="body"><span class="title">{name} {chip}</span><span class="detail">{reference} · {program} · {when}</span></div></a>"#,
        id = esc(&a.id),
        av = avatar(&a.name, ""),
        name = esc(&a.name),
        chip = status_chip(&a.status),
        reference = esc(&a.reference),
        program = esc(program),
        when = date(&a.created_at),
    )
}

pub(crate) async fn admissions_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = ims_settings(&state);
    let status =
        q.get("status").map(String::as_str).filter(|v| rules::APPLICATION_STATUSES.iter().any(|(k, _)| k == v));
    let program = id_of(q.get("program"));
    let term = q.get("q").cloned().unwrap_or_default();
    let page: i64 = q.get("page").and_then(|p| p.parse().ok()).unwrap_or(1).max(1);
    let (list, total) =
        repo::browse_applications(&state.db, status, program.as_deref(), &term, 40, (page - 1) * 40).await;
    let counts = repo::application_counts(&state.db).await;
    let programs = repo::programs(&state.db).await;
    let seg = |k: Option<&str>, l: &str| {
        let n = match k {
            Some(k) => counts.get(k).copied().unwrap_or(0),
            None => counts.values().sum(),
        };
        format!(
            r#"<a class="seg{on}" href="{ADMISSIONS}{qs}">{l} <span class="muted">{n}</span></a>"#,
            on = if k == status { " on" } else { "" },
            qs = k.map(|k| format!("?status={k}")).unwrap_or_default(),
            l = esc(l),
        )
    };
    let segs: String = std::iter::once(seg(None, "All"))
        .chain(rules::APPLICATION_STATUSES.iter().map(|(k, l)| seg(Some(k), l)))
        .collect();
    let rows: String = list
        .iter()
        .map(|a| {
            let prog = a.program_id.as_deref().and_then(|id| programs.iter().find(|p| p.id == id)).map(|p| p.name.as_str()).unwrap_or("—");
            format!(
                r#"<tr><td><a href="{ADMISSIONS}{id}/"><span class="ims-person">{av}<span><b>{name}</b><small class="muted">{email}</small></span></span></a></td><td>{r}</td><td>{prog}</td><td>{dob}</td><td>{status}</td><td>{when}</td></tr>"#,
                id = esc(&a.id),
                av = avatar(&a.name, ""),
                name = esc(&a.name),
                email = esc(&a.email),
                r = esc(&a.reference),
                prog = esc(prog),
                dob = date(&a.dob),
                status = status_chip(&a.status),
                when = date(&a.created_at),
            )
        })
        .collect();
    let pages = (total + 39) / 40;
    let pager = if pages > 1 {
        let link = |p: i64| {
            let mut qs: Vec<(String, String)> =
                q.iter().filter(|(k, _)| k.as_str() != "page").map(|(k, v)| (k.clone(), v.clone())).collect();
            qs.push(("page".into(), p.to_string()));
            format!("{ADMISSIONS}?{}", form_urlencoded::Serializer::new(String::new()).extend_pairs(qs).finish())
        };
        format!(
            r#"<div class="ims-pager">{prev}<span class="muted">Page {page} of {pages}</span>{next}</div>"#,
            prev = if page > 1 {
                format!(r#"<a class="btn text" href="{}">Previous</a>"#, esc(&link(page - 1)))
            } else {
                String::new()
            },
            next = if page < pages {
                format!(r#"<a class="btn text" href="{}">Next</a>"#, esc(&link(page + 1)))
            } else {
                String::new()
            },
        )
    } else {
        String::new()
    };
    let public = if s.enabled && s.admissions {
        format!(
            r#"<p class="muted ims-note">The admissions form is open at <a href="{h}" target="_blank" rel="noopener">{p}</a>. Applicants can follow their application at {st}.</p>"#,
            h = vuuut_core::url::base(&s.paths.public_path("/institute/admissions/")),
            p = esc(&s.paths.public_path("/institute/admissions/")),
            st = esc(&s.paths.public_path("/institute/admissions/status/"))
        )
    } else {
        r#"<p class="muted ims-note">The admissions form is not public: switch on the institute's pages and online admissions in Settings.</p>"#.to_string()
    };
    let body = format!(
        r#"{head}{banner}<div class="seg-bar rise" style="--i:2">{segs}</div>
<form class="ims-filters rise" style="--i:2" method="get" action="{ADMISSIONS}">{status_keep}{prog}<label class="field"><input name="q" value="{qv}" placeholder=" "><span>Name, email or application number</span></label><button class="btn tonal" type="submit">{ic} Filter</button></form>
<div class="card ec-table-card rise" style="--i:3"><table class="ec-table"><thead><tr><th>Applicant</th><th>Number</th><th>{t_program}</th><th>Born</th><th>Status</th><th>Sent</th></tr></thead><tbody>{rows}</tbody></table>{empty}</div>{pager}{public}"#,
        head = head(
            &state,
            &actor,
            "admissions",
            None,
            &format!(r#"<a class="btn text" href="{ADMISSIONS}export.csv">{} Export CSV</a>"#, svg("import"))
        )
        .await,
        banner = flash_banner(&q),
        status_keep = status.map(|v| format!(r#"<input type="hidden" name="status" value="{v}">"#)).unwrap_or_default(),
        prog = select(
            "program",
            s.terms().program,
            &program_options(&programs),
            program.as_deref().unwrap_or(""),
            Some("Any"),
            false
        ),
        qv = esc(&term),
        ic = svg("search"),
        t_program = esc(s.terms().program),
        empty = if list.is_empty() {
            r#"<p class="muted" style="padding:18px">No applications here.</p>"#.to_string()
        } else {
            String::new()
        },
    );
    screen(&actor, "Admissions", body)
}

pub(crate) async fn application_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(a) = (if is_id(&id) { repo::find_application(&state.db, &id).await } else { None }) else {
        return not_found_page_for(actor.role, &actor.user, "That application could not be found.");
    };
    let s = ims_settings(&state);
    let t = s.terms();
    let programs = repo::programs(&state.db).await;
    let sections = repo::sections(&state.db).await;
    let program = a.program_id.as_deref().and_then(|id| programs.iter().find(|p| p.id == id));
    let fact = |k: &str, v: &str| {
        if v.is_empty() {
            String::new()
        } else {
            format!(r#"<div><dt>{}</dt><dd>{}</dd></div>"#, esc(k), esc(v))
        }
    };
    let facts = [
        fact("Application number", &a.reference),
        fact(t.program, program.map(|p| p.name.as_str()).unwrap_or("—")),
        fact(
            "Date of birth",
            &format!(
                "{}{}",
                rules::human_date(&a.dob),
                rules::age(&a.dob, &today()).map(|y| format!(" (age {y})")).unwrap_or_default()
            ),
        ),
        fact("Gender", rules::label(rules::GENDERS, &a.gender)),
        fact("Email", &a.email),
        fact("Phone", &a.phone),
        fact("Address", &a.address),
        fact("Guardian", &a.guardian_name),
        fact("Guardian's phone", &a.guardian_phone),
        fact("Guardian's email", &a.guardian_email),
        fact("Previous school", &a.previous_school),
        fact("Previous result", &a.previous_result),
        fact("Sent", &rules::human_date(&a.created_at)),
    ]
    .concat();
    let enrolled = match a.student_id.as_deref() {
        Some(sid) => match repo::find_student(&state.db, sid).await {
            Some(st) => format!(
                r#"<div class="card padded ims-done"><span class="ic tint-green">{ic}</span><div><b>Enrolled as {name}</b><p class="muted">Admission number {no}</p></div><a class="btn tonal" href="/vuuut/ims/students/{id}/">Open the record</a></div>"#,
                ic = svg("check"),
                name = esc(&st.name),
                no = esc(&st.admission_no),
                id = esc(&st.id),
            ),
            None => String::new(),
        },
        None => {
            let secs: Vec<(String, String)> = section_options(&programs, &sections)
                .into_iter()
                .filter(|(sid, _)| {
                    program.is_none_or(|p| sections.iter().any(|x| &x.id == sid && x.program_id == p.id))
                })
                .collect();
            format!(
                r#"<div class="section">Enrol as a {student}</div><form class="card padded" method="post" action="{ADMISSIONS}{id}/enrol/">
<p class="muted" style="margin-top:0">Creates the {student_l}'s record from this application and marks it enrolled.</p>
<div class="wf-two">{prog}{sec}</div><div class="wf-two">{adm}{roll}</div>{notify}
<div style="display:flex;justify-content:flex-end"><button class="btn" type="submit">{ic} Enrol</button></div></form>"#,
                student = esc(t.student),
                student_l = esc(&t.student.to_lowercase()),
                id = esc(&a.id),
                prog = select(
                    "program",
                    t.program,
                    &program_options(&programs),
                    a.program_id.as_deref().unwrap_or(""),
                    Some("Choose…"),
                    true
                ),
                sec = select("section", t.section, &secs, "", Some("Later"), false),
                adm = input("admission_no", "Admission number (blank: next free)", "", r#" maxlength="40""#),
                roll = input("roll_no", "Roll number", "", r#" maxlength="40""#),
                notify = checkbox("notify", "Email the applicant that they are enrolled", true),
                ic = svg("add"),
            )
        }
    };
    let opts = list_options(&rules::APPLICATION_STATUSES[..4]);
    let body = format!(
        r#"{head}{banner}
<div class="dr-split"><div><div class="section">The applicant</div><div class="card padded"><div class="ims-hero">{av}<div><h2>{name}</h2><p class="muted">{chip}</p></div></div><dl class="ims-facts">{facts}</dl>
{message}</div>{enrolled}</div>
<div><div class="section">Decision</div><form class="card padded" method="post" action="{ADMISSIONS}{id}/">{status}{note}{notify}
<div style="display:flex;justify-content:space-between;gap:8px"><button class="btn tonal danger" type="submit" form="del">{del} Delete</button><button class="btn" type="submit">{check} Save</button></div></form>
<form id="del" method="post" action="{ADMISSIONS}{id}/delete/" data-confirm="Delete this application|The applicant's details are removed. A student enrolled from it stays."></form></div></div>"#,
        head = crate::tools::tool_head_back("ims", ADMISSIONS, None, ""),
        banner = flash_banner(&q),
        av = avatar(&a.name, ""),
        name = esc(&a.name),
        chip = status_chip(&a.status),
        message = if a.message.is_empty() {
            String::new()
        } else {
            format!(r#"<div class="section">Their message</div><p class="ims-quote">{}</p>"#, esc(&a.message))
        },
        id = esc(&a.id),
        status = select("status", "Status", &opts, &a.status, None, true),
        note = textarea("note", "Private note (staff only)", &a.note, 3, 2000),
        notify = checkbox("notify", "Email the applicant when accepted or declined", false),
        del = svg("delete"),
        check = svg("check"),
    );
    screen(&actor, &format!("Application {}", a.reference), body)
}

pub(crate) async fn application_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let back = format!("{ADMISSIONS}{id}/");
    let Some(mut a) = (if is_id(&id) { repo::find_application(&state.db, &id).await } else { None }) else {
        return flash_to(ADMISSIONS, "error", "That application could not be found.");
    };
    let status = rules::pick(&rules::APPLICATION_STATUSES[..4], f.get("status").map(String::as_str).unwrap_or(""));
    // An enrolled application stays enrolled.
    let status = if a.status == "enrolled" { "enrolled" } else { status };
    let note = vuuut_core::directory::clean_text(f.get("note").map(String::as_str).unwrap_or(""), 2000);
    if let Err(e) = repo::save_application(&state.db, &id, status, &note).await {
        tracing::error!("ims: saving an application failed: {}", e.message());
        return flash_to(&back, "error", "That could not be saved.");
    }
    let changed = a.status != status;
    a.status = status.to_string();
    if changed && f.get("notify").is_some_and(|v| v == "1") {
        let s = ims_settings(&state);
        let program = match a.program_id.as_deref() {
            Some(p) => repo::find_program(&state.db, p).await.map(|p| p.name).unwrap_or_default(),
            None => String::new(),
        };
        vuuut_api::ims::notify_decision(&state, &s, &a, &program);
    }
    flash_to(&back, "ok", "Application saved.")
}

pub(crate) async fn application_enrol(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let back = format!("{ADMISSIONS}{id}/");
    let Some(mut a) = (if is_id(&id) { repo::find_application(&state.db, &id).await } else { None }) else {
        return flash_to(ADMISSIONS, "error", "That application could not be found.");
    };
    if a.student_id.is_some() {
        return flash_to(&back, "error", "This applicant is already enrolled.");
    }
    let Some(program) = id_of(f.get("program")) else {
        return flash_to(&back, "error", "Choose what they are enrolled in.");
    };
    let section = match id_of(f.get("section")) {
        Some(sid) => match repo::find_section(&state.db, &sid).await {
            Some(sec) if sec.program_id == program => Some(sec),
            _ => return flash_to(&back, "error", "That section belongs to another program."),
        },
        None => None,
    };
    let year: i32 = today()[..4].parse().unwrap_or(2026);
    let wanted = rules::clean_code(f.get("admission_no").map(String::as_str).unwrap_or(""), 40);
    let admission_no = if wanted.is_empty() { repo::next_admission_number(&state.db, year).await } else { wanted };
    if repo::admission_taken(&state.db, &admission_no, None).await {
        return flash_to(&back, "error", "Another student already has that admission number.");
    }
    let session = section
        .as_ref()
        .and_then(|x| x.session_id.clone())
        .or(a.session_id.clone())
        .or(repo::current_session(&state.db).await.map(|x| x.id));
    let student = repo::Student {
        admission_no,
        roll_no: rules::clean_code(f.get("roll_no").map(String::as_str).unwrap_or(""), 40),
        name: a.name.clone(),
        email: a.email.clone(),
        phone: a.phone.clone(),
        dob: a.dob.clone(),
        gender: a.gender.clone(),
        address: a.address.clone(),
        guardian_name: a.guardian_name.clone(),
        guardian_phone: a.guardian_phone.clone(),
        guardian_email: a.guardian_email.clone(),
        program_id: Some(program.clone()),
        section_id: section.map(|x| x.id),
        session_id: session,
        status: "active".into(),
        admitted_on: today(),
        notes: if a.previous_school.is_empty() {
            String::new()
        } else {
            format!("Previously at {} {}", a.previous_school, a.previous_result).trim().to_string()
        },
        ..Default::default()
    };
    let sid = match repo::save_student(&state.db, None, &student).await {
        Ok(sid) => sid,
        Err(e) => {
            tracing::error!("ims: enrolling an applicant failed: {}", e.message());
            return flash_to(&back, "error", "The student could not be created.");
        }
    };
    if let Err(e) = repo::link_application(&state.db, &id, &sid).await {
        tracing::error!("ims: linking an application failed: {}", e.message());
    }
    if f.get("notify").is_some_and(|v| v == "1") {
        a.status = "enrolled".into();
        let s = ims_settings(&state);
        let pname = repo::find_program(&state.db, &program).await.map(|p| p.name).unwrap_or_default();
        vuuut_api::ims::notify_decision(&state, &s, &a, &pname);
    }
    flash_to(&format!("/vuuut/ims/students/{sid}/"), "ok", &format!("{} is enrolled.", a.name))
}

pub(crate) async fn application_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !is_id(&id) {
        return flash_to(ADMISSIONS, "error", "That application could not be found.");
    }
    match repo::delete_application(&state.db, &id).await {
        Ok(()) => flash_to(ADMISSIONS, "ok", "Application deleted."),
        Err(_) => flash_to(ADMISSIONS, "error", "That could not be deleted."),
    }
}

pub(crate) async fn applications_csv(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, false).await {
        return r;
    }
    let (list, _) = repo::browse_applications(&state.db, None, None, "", 5000, 0).await;
    let programs = repo::programs(&state.db).await;
    let mut out = String::from("Number,Status,Name,Email,Phone,Date of birth,Gender,Program,Guardian,Guardian phone,Guardian email,Previous school,Previous result,Sent\n");
    for a in &list {
        let prog = a
            .program_id
            .as_deref()
            .and_then(|id| programs.iter().find(|p| p.id == id))
            .map(|p| p.name.as_str())
            .unwrap_or("");
        let cells = [
            &a.reference,
            &a.status,
            &a.name,
            &a.email,
            &a.phone,
            &a.dob,
            &a.gender,
            prog,
            &a.guardian_name,
            &a.guardian_phone,
            &a.guardian_email,
            &a.previous_school,
            &a.previous_result,
            a.created_at.get(..10).unwrap_or(""),
        ];
        out.push_str(&cells.iter().map(|c| csv(c)).collect::<Vec<_>>().join(","));
        out.push('\n');
    }
    csv_response("applications", out)
}
