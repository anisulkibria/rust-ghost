//! Students: the directory, the admission form, one student's record
//! (attendance, report cards, fees, guardian, portal access), bulk moves
//! between sections (promotion at the end of a year), and the printable
//! report card and ID cards.

use super::*;

const STUDENTS: &str = "/vuuut/ims/students/";
const PER_PAGE: i64 = 50;

pub(crate) async fn students_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = ims_settings(&state);
    let t = s.terms();
    let programs = repo::programs(&state.db).await;
    let sections = repo::sections(&state.db).await;
    let sessions = repo::sessions(&state.db).await;
    let program = id_of(q.get("program"));
    let section = id_of(q.get("section"));
    let status = q
        .get("status")
        .map(String::as_str)
        .filter(|v| rules::STUDENT_STATUSES.iter().any(|(k, _)| k == v))
        .or(if q.contains_key("status") { None } else { Some("active") });
    let term = q.get("q").cloned().unwrap_or_default();
    let page: i64 = q.get("page").and_then(|p| p.parse().ok()).unwrap_or(1).max(1);
    let (list, total) = repo::browse_students(
        &state.db,
        &repo::StudentQuery {
            q: &term,
            program_id: program.as_deref(),
            section_id: section.as_deref(),
            status,
            limit: PER_PAGE,
            offset: (page - 1) * PER_PAGE,
        },
    )
    .await;
    let counts = repo::student_counts(&state.db).await;
    let rows: String = list
        .iter()
        .map(|st| {
            format!(
                r#"<tr><td class="ec-check"><label class="row-check"><input type="checkbox" name="ids" value="{id}" form="batch-list" aria-label="Select {name}"><span class="box">{tick}</span></label></td>
<td><a href="{STUDENTS}{id}/"><span class="ims-person">{av}<span><b>{name}</b><small class="muted">{no}{roll}</small></span></span></a></td>
<td>{class}</td><td>{guardian}</td><td>{contact}</td><td>{status}</td></tr>"#,
                id = esc(&st.id),
                tick = svg("check"),
                name = esc(&st.name),
                av = avatar(&st.name, &st.photo),
                no = esc(&st.admission_no),
                roll = if st.roll_no.is_empty() { String::new() } else { format!(" · roll {}", esc(&st.roll_no)) },
                class = esc(&section_label(&programs, &sections, st.section_id.as_deref(), st.program_id.as_deref())),
                guardian = esc(&st.guardian_name),
                contact = esc(if st.phone.is_empty() { &st.guardian_phone } else { &st.phone }),
                status = status_chip(&st.status),
            )
        })
        .collect();
    let status_opts: Vec<(String, String)> = rules::STUDENT_STATUSES
        .iter()
        .map(|(k, l)| (k.to_string(), format!("{l} ({})", counts.get(*k).copied().unwrap_or(0))))
        .collect();
    let pages = (total + PER_PAGE - 1) / PER_PAGE;
    let link = |p: i64| {
        let mut qs: Vec<(String, String)> =
            q.iter().filter(|(k, _)| k.as_str() != "page").map(|(k, v)| (k.clone(), v.clone())).collect();
        qs.push(("page".into(), p.to_string()));
        format!("{STUDENTS}?{}", form_urlencoded::Serializer::new(String::new()).extend_pairs(qs).finish())
    };
    let pager = if pages > 1 {
        format!(
            r#"<div class="ims-pager">{}<span class="muted">Page {page} of {pages}</span>{}</div>"#,
            if page > 1 {
                format!(r#"<a class="btn text" href="{}">Previous</a>"#, esc(&link(page - 1)))
            } else {
                String::new()
            },
            if page < pages {
                format!(r#"<a class="btn text" href="{}">Next</a>"#, esc(&link(page + 1)))
            } else {
                String::new()
            },
        )
    } else {
        String::new()
    };
    let secs = section_options(&programs, &sections);
    let body = format!(
        r#"{head}{banner}
<form class="ims-filters rise list-form" style="--i:2" method="get" action="{STUDENTS}">{prog}{sec}{stat}<label class="field"><input name="q" value="{qv}" placeholder=" "><span>Name, admission no., email or guardian</span></label><button class="btn tonal" type="submit">{ic} Filter</button></form>
<p class="muted dr-lead">{total} {students}</p>
<div data-batch><div class="card ec-table-card rise" style="--i:3">
<table class="ec-table"><thead><tr><th class="ec-check"><label class="row-check" title="Select all"><input type="checkbox" data-select-all form="batch-list" aria-label="Select all"><span class="box">{tick}</span></label></th><th>{student}</th><th>{program} · {section}</th><th>Guardian</th><th>Phone</th><th>Status</th></tr></thead><tbody>{rows}</tbody></table>{empty}</div>{bulk}</div>{pager}"#,
        head = head(
            None,
            &format!(
                r#"<a class="btn text" href="{STUDENTS}export.csv">{dl} Export CSV</a><a class="btn" href="{STUDENTS}new/">{add} New {st}</a>"#,
                dl = svg("import"),
                add = svg("add"),
                st = esc(&t.student.to_lowercase()),
            )
        ),
        banner = flash_banner(&q),
        prog = select(
            "program",
            t.program,
            &program_options(&programs),
            program.as_deref().unwrap_or(""),
            Some(&format!("Every {}", t.program.to_lowercase())),
            false
        ),
        sec = select(
            "section",
            t.section,
            &secs,
            section.as_deref().unwrap_or(""),
            Some(&format!("Every {}", t.section.to_lowercase())),
            false
        ),
        stat = select("status", "Status", &status_opts, status.unwrap_or(""), Some("Any status"), false),
        qv = esc(&term),
        ic = svg("search"),
        students = esc(&t.students.to_lowercase()),
        tick = svg("check"),
        bulk = crate::posts::batch_bar(
            STUDENTS,
            &t.student.to_lowercase(),
            &t.students.to_lowercase(),
            &format!(
                r#"<details class="batch-pop" data-menu><summary class="bb-btn">{move_ic} Move</summary><div class="pop"><p class="pop-title">Move to another {sec}</p>{to_sec}<button class="btn" type="submit">{tick} Move them</button></div></details>
<details class="batch-pop" data-menu><summary class="bb-btn">{flag} Status</summary><div class="pop"><p class="pop-title">Set their status</p>{to_status}<button class="btn" type="submit">{tick} Set status</button></div></details>
<button class="bb-btn" type="submit" formaction="{STUDENTS}id-cards/" formtarget="_blank" data-no-boost>{card} ID cards</button>"#,
                move_ic = svg("subitem"),
                sec = esc(&t.section.to_lowercase()),
                to_sec = select("to_section", t.section, &secs, "", Some("Choose one"), false),
                to_status = select(
                    "to_status",
                    "Status",
                    &list_options(rules::STUDENT_STATUSES),
                    "",
                    Some("Choose one"),
                    false
                ),
                flag = svg("flag"),
                tick = svg("check"),
                card = svg("badge"),
            ),
            None,
        ),
        student = esc(t.student),
        program = esc(t.program),
        section = esc(t.section),
        empty = if list.is_empty() {
            format!(
                r#"<p class="muted" style="padding:18px">No {} match. <a href="{STUDENTS}new/">Admit one</a>.</p>"#,
                esc(&t.students.to_lowercase())
            )
        } else {
            String::new()
        },
    );
    let _ = sessions;
    screen(&actor, t.students, body)
}

/// Move the selected students to a section (its program and session come
/// with it) and/or set their status — promotion, graduation, leaving.
pub(crate) async fn students_bulk(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let ids: Vec<String> = f.iter().filter(|(k, v)| k == "ids" && is_id(v)).map(|(_, v)| v.clone()).collect();
    if ids.is_empty() {
        return flash_to(STUDENTS, "error", "Select at least one student.");
    }
    let get = |k: &str| f.iter().find(|(x, _)| x == k).map(|(_, v)| v.clone()).unwrap_or_default();
    let section =
        if is_id(&get("to_section")) { repo::find_section(&state.db, &get("to_section")).await } else { None };
    let status = rules::STUDENT_STATUSES.iter().find(|(k, _)| *k == get("to_status")).map(|(k, _)| *k);
    if section.is_none() && status.is_none() {
        return flash_to(STUDENTS, "error", "Choose a section to move them to, or a status.");
    }
    match repo::move_students(
        &state.db,
        &ids,
        section.as_ref().map(|x| x.program_id.as_str()),
        section.as_ref().map(|x| x.id.as_str()),
        section.as_ref().and_then(|x| x.session_id.as_deref()),
        status,
    )
    .await
    {
        Ok(n) => flash_to(STUDENTS, "ok", &format!("Updated {n} {}.", if n == 1 { "student" } else { "students" })),
        Err(e) => {
            tracing::error!("ims: bulk update failed: {}", e.message());
            flash_to(STUDENTS, "error", "That could not be saved.")
        }
    }
}

fn student_form(
    s: &Settings,
    st: &repo::Student,
    programs: &[repo::Program],
    sections: &[repo::Section],
    sessions: &[repo::Session],
    action: &str,
) -> String {
    let t = s.terms();
    format!(
        r#"<form id="ims-student" method="post" action="{action}" class="dr-split">
<div><div class="section">{student}</div><div class="card padded">
<div class="wf-two">{name}{gender}</div><div class="wf-two">{dob}{blood}</div><div class="wf-two">{email}{phone}</div>{address}{photo}</div>
<div class="section">Parent or guardian</div><div class="card padded"><div class="wf-two">{gname}{grel}</div><div class="wf-two">{gphone}{gemail}</div>
<p class="muted" style="margin:0">The student's and the guardian's emails both open this record in the student portal.</p></div>
<div class="section">Notes</div><div class="card padded">{notes}</div></div>
<div><div class="section">Enrolment</div><div class="card padded">{adm}{roll}{prog}{sec}{sess}{admitted}{status}</div></div></form>"#,
        student = esc(t.student),
        name = input("name", "Full name", &st.name, r#" required maxlength="120""#),
        gender = select("gender", "Gender", &list_options(rules::GENDERS), &st.gender, Some("—"), false),
        dob = input("dob", "Date of birth", &st.dob, r#" type="date""#),
        blood = input("blood_group", "Blood group", &st.blood_group, r#" maxlength="8""#),
        email = input("email", "Email", &st.email, r#" type="email" maxlength="191""#),
        phone = input("phone", "Phone", &st.phone, r#" maxlength="40""#),
        address = input("address", "Address", &st.address, r#" maxlength="300""#),
        photo = input("photo", "Photo address (upload in Media, paste the link)", &st.photo, r#" maxlength="500""#),
        gname = input("guardian_name", "Name", &st.guardian_name, r#" maxlength="120""#),
        grel = input("guardian_relation", "Relation (mother, father…)", &st.guardian_relation, r#" maxlength="40""#),
        gphone = input("guardian_phone", "Phone", &st.guardian_phone, r#" maxlength="40""#),
        gemail = input("guardian_email", "Email", &st.guardian_email, r#" type="email" maxlength="191""#),
        notes = textarea("notes", "Private notes (medical, allergies, support…)", &st.notes, 4, 4000),
        adm = input("admission_no", "Admission number (blank: next free)", &st.admission_no, r#" maxlength="40""#),
        roll = input("roll_no", "Roll number", &st.roll_no, r#" maxlength="40""#),
        prog = select(
            "program",
            t.program,
            &program_options(programs),
            st.program_id.as_deref().unwrap_or(""),
            Some("—"),
            false
        ),
        sec = select(
            "section",
            t.section,
            &section_options(programs, sections),
            st.section_id.as_deref().unwrap_or(""),
            Some("—"),
            false
        ),
        sess = select(
            "session",
            t.session,
            &session_options(sessions),
            st.session_id.as_deref().unwrap_or(""),
            Some("—"),
            false
        ),
        admitted = input("admitted_on", "Admitted on", &st.admitted_on, r#" type="date""#),
        status = select(
            "status",
            "Status",
            &list_options(rules::STUDENT_STATUSES),
            if st.status.is_empty() { "active" } else { &st.status },
            None,
            true
        ),
    )
}

pub(crate) async fn student_new(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = ims_settings(&state);
    let st = repo::Student {
        admitted_on: today(),
        status: "active".into(),
        session_id: repo::current_session(&state.db).await.map(|x| x.id),
        ..Default::default()
    };
    let body = format!(
        "{}{}{}",
        crate::tools::tool_head_back("ims", STUDENTS, Some("ims-student"), ""),
        flash_banner(&q),
        student_form(
            &s,
            &st,
            &repo::programs(&state.db).await,
            &repo::sections(&state.db).await,
            &repo::sessions(&state.db).await,
            &format!("{STUDENTS}new/")
        ),
    );
    screen(&actor, &format!("New {}", s.terms().student.to_lowercase()), body)
}

pub(crate) async fn student_edit(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(st) = (if is_id(&id) { repo::find_student(&state.db, &id).await } else { None }) else {
        return not_found_page_for(actor.role, &actor.user, "That student could not be found.");
    };
    let s = ims_settings(&state);
    let body = format!(
        "{}{}{}",
        crate::tools::tool_head_back("ims", &format!("{STUDENTS}{id}/"), Some("ims-student"), ""),
        flash_banner(&q),
        student_form(
            &s,
            &st,
            &repo::programs(&state.db).await,
            &repo::sections(&state.db).await,
            &repo::sessions(&state.db).await,
            &format!("{STUDENTS}{id}/edit/")
        ),
    );
    screen(&actor, &format!("Edit {}", st.name), body)
}

async fn read_student(
    state: &AppState,
    f: &HashMap<String, String>,
    existing: Option<&repo::Student>,
) -> Result<repo::Student, &'static str> {
    let get = |k: &str| f.get(k).cloned().unwrap_or_default();
    let name = vuuut_core::directory::clean(&get("name"), 120);
    if name.chars().count() < 2 {
        return Err("A student needs a name.");
    }
    let email = get("email");
    let email_ok = rules::clean_email(&email);
    if !email.trim().is_empty() && email_ok.is_empty() {
        return Err("That email does not look right.");
    }
    let gemail = get("guardian_email");
    let gemail_ok = rules::clean_email(&gemail);
    if !gemail.trim().is_empty() && gemail_ok.is_empty() {
        return Err("The guardian's email does not look right.");
    }
    let mut program = id_of(f.get("program"));
    let section = match id_of(f.get("section")) {
        Some(sid) => match repo::find_section(&state.db, &sid).await {
            Some(sec) => {
                if program.as_deref().is_some_and(|p| p != sec.program_id) {
                    return Err("That section belongs to another program.");
                }
                program = Some(sec.program_id.clone());
                Some(sec.id)
            }
            None => None,
        },
        None => None,
    };
    let photo = get("photo");
    Ok(repo::Student {
        admission_no: rules::clean_code(&get("admission_no"), 40),
        roll_no: rules::clean_code(&get("roll_no"), 40),
        name,
        email: email_ok,
        phone: rules::clean_phone(&get("phone")),
        dob: rules::date_or_empty(&get("dob")),
        gender: rules::GENDERS
            .iter()
            .find(|(k, _)| *k == get("gender"))
            .map(|(k, _)| k.to_string())
            .unwrap_or_default(),
        blood_group: vuuut_core::directory::clean(&get("blood_group"), 8),
        photo: rules::safe_url(&photo),
        address: vuuut_core::directory::clean(&get("address"), 300),
        guardian_name: vuuut_core::directory::clean(&get("guardian_name"), 120),
        guardian_relation: vuuut_core::directory::clean(&get("guardian_relation"), 40),
        guardian_phone: rules::clean_phone(&get("guardian_phone")),
        guardian_email: gemail_ok,
        program_id: program,
        section_id: section,
        session_id: id_of(f.get("session")),
        status: rules::pick(rules::STUDENT_STATUSES, &get("status")).to_string(),
        admitted_on: rules::date_or_empty(&get("admitted_on")),
        member_id: existing.and_then(|e| e.member_id.clone()),
        notes: vuuut_core::directory::clean_text(&get("notes"), 4000),
        ..Default::default()
    })
}

pub(crate) async fn student_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let back = format!("{STUDENTS}new/");
    let mut st = match read_student(&state, &f, None).await {
        Ok(st) => st,
        Err(m) => return flash_to(&back, "error", m),
    };
    if st.admission_no.is_empty() {
        st.admission_no = repo::next_admission_number(&state.db, today()[..4].parse().unwrap_or(2026)).await;
    } else if repo::admission_taken(&state.db, &st.admission_no, None).await {
        return flash_to(&back, "error", "Another student already has that admission number.");
    }
    match repo::save_student(&state.db, None, &st).await {
        Ok(id) => flash_to(
            &format!("{STUDENTS}{id}/"),
            "ok",
            &format!("{} is admitted with number {}.", st.name, st.admission_no),
        ),
        Err(e) => {
            tracing::error!("ims: adding a student failed: {}", e.message());
            flash_to(&back, "error", "That could not be saved.")
        }
    }
}

pub(crate) async fn student_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let back = format!("{STUDENTS}{id}/edit/");
    let Some(existing) = (if is_id(&id) { repo::find_student(&state.db, &id).await } else { None }) else {
        return flash_to(STUDENTS, "error", "That student could not be found.");
    };
    let mut st = match read_student(&state, &f, Some(&existing)).await {
        Ok(st) => st,
        Err(m) => return flash_to(&back, "error", m),
    };
    if st.admission_no.is_empty() {
        st.admission_no = existing.admission_no.clone();
    } else if repo::admission_taken(&state.db, &st.admission_no, Some(&id)).await {
        return flash_to(&back, "error", "Another student already has that admission number.");
    }
    match repo::save_student(&state.db, Some(&id), &st).await {
        Ok(_) => flash_to(&format!("{STUDENTS}{id}/"), "ok", "Saved."),
        Err(e) => {
            tracing::error!("ims: saving a student failed: {}", e.message());
            flash_to(&back, "error", "That could not be saved.")
        }
    }
}

pub(crate) async fn student_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    if !is_id(&id) {
        return flash_to(STUDENTS, "error", "That student could not be found.");
    }
    match repo::delete_student(&state.db, &id).await {
        Ok(()) => flash_to(STUDENTS, "ok", "The student and their records were deleted."),
        Err(_) => flash_to(STUDENTS, "error", "That could not be deleted."),
    }
}

pub(crate) async fn student_portal(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let back = format!("{STUDENTS}{id}/");
    let Some(st) = (if is_id(&id) { repo::find_student(&state.db, &id).await } else { None }) else {
        return flash_to(STUDENTS, "error", "That student could not be found.");
    };
    let s = ims_settings(&state);
    match vuuut_api::ims::give_portal_access(&state, &s, &st).await {
        Some(email) => flash_to(&back, "ok", &format!("A sign-in link to the student portal was sent to {email}.")),
        None => flash_to(&back, "error", "Add the student's or a guardian's email first."),
    }
}

pub(crate) async fn student_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(st) = (if is_id(&id) { repo::find_student(&state.db, &id).await } else { None }) else {
        return not_found_page_for(actor.role, &actor.user, "That student could not be found.");
    };
    let s = ims_settings(&state);
    let t = s.terms();
    let programs = repo::programs(&state.db).await;
    let sections = repo::sections(&state.db).await;
    let fact = |k: &str, v: &str| {
        if v.is_empty() {
            String::new()
        } else {
            format!(r#"<div><dt>{}</dt><dd>{}</dd></div>"#, esc(k), esc(v))
        }
    };
    let since = repo::current_session(&state.db)
        .await
        .map(|x| x.starts_on)
        .filter(|d| !d.is_empty())
        .unwrap_or_else(|| days_ago(365));
    let att = rules::attendance(&repo::attendance_counts(&state.db, &st.id, &since).await);
    let recent = repo::attendance_recent(&state.db, &st.id, 30).await;
    let strip: String = recent
        .iter()
        .rev()
        .map(|m| {
            format!(
                r#"<span class="ims-day ims-{s}" title="{d}: {l}{n}"></span>"#,
                s = esc(&m.status),
                d = esc(&m.day),
                l = rules::label(rules::ATTENDANCE, &m.status),
                n = if m.note.is_empty() { String::new() } else { format!(" — {}", esc(&m.note)) }
            )
        })
        .collect();
    let reports = vuuut_api::ims::report(&state, &s, &st, true).await;
    let report_cards: String = reports
        .iter()
        .map(|r| {
            let lines: String = r
                .lines
                .iter()
                .map(|l| format!(r#"<tr><td>{sub}{code}</td><td class="ec-num">{sc} / {mx}</td><td class="ec-num">{pc}%</td><td><b>{g}</b></td><td>{ok}</td></tr>"#,
                    sub = esc(&l.subject), code = if l.code.is_empty() { String::new() } else { format!(r#" <small class="muted">{}</small>"#, esc(&l.code)) },
                    sc = esc(&l.score), mx = l.max, pc = l.percent, g = esc(&l.grade), ok = if l.passed { chip("published", "Pass") } else { chip("error", "Below pass") }))
                .collect();
            format!(
                r#"<details class="card ims-report"{open}><summary><b>{exam}</b> <span class="muted">{term} {when}</span><span class="ims-report-sum">{pct}% · {grade} · GPA {gpa}{pub_}</span></summary>
<table class="ec-table"><thead><tr><th>{subject}</th><th class="ec-num">Score</th><th class="ec-num">%</th><th>Grade</th><th></th></tr></thead><tbody>{lines}</tbody></table>
<p style="padding:0 14px 12px;margin:0"><a class="btn text small" target="_blank" href="{STUDENTS}{id}/report/{exam_id}/">{print} Print report card</a></p></details>"#,
                open = if r.exam_id == reports[0].exam_id { " open" } else { "" },
                exam = esc(&r.exam),
                term = esc(&r.term),
                when = esc(&r.when),
                pct = r.summary.percent,
                grade = esc(&r.summary.grade),
                gpa = r.summary.gpa,
                pub_ = if r.published { "" } else { " · not published" },
                subject = esc(t.subject),
                id = esc(&st.id),
                exam_id = esc(&r.exam_id),
                print = svg("open"),
            )
        })
        .collect();
    let invoices = repo::invoices_for_student(&state.db, &st.id).await;
    let owed: i64 = invoices.iter().map(|i| i.balance()).sum();
    let inv_rows: String = invoices
        .iter()
        .map(|i| format!(r#"<tr><td><a href="/vuuut/ims/fees/invoices/{id}/"><b>{no}</b></a><br><small class="muted">{title}</small></td><td>{due}</td><td class="ec-num">{amt}</td><td class="ec-num">{bal}</td><td>{st}</td></tr>"#,
            id = esc(&i.id), no = esc(&i.number), title = esc(&i.title), due = date(&i.due_on), amt = esc(&money(&s, i.amount_cents)), bal = esc(&money(&s, i.balance())), st = status_chip(&i.status)))
        .collect();
    let portal = match st.member_id.as_deref() {
        Some(_) => format!(r#"<p class="muted" style="margin:0 0 10px">{} has portal access. Send a fresh sign-in link if it was lost.</p>"#, esc(&st.name)),
        None => r#"<p class="muted" style="margin:0 0 10px">Send a sign-in link so the student or guardian can see attendance, results, the timetable and fees.</p>"#.to_string(),
    };
    let body = format!(
        r#"{head}{banner}
<div class="dr-split"><div>
<div class="card padded ims-hero-card"><div class="ims-hero">{av}<div><h2>{name}</h2><p class="muted">{no} · {class} {status}</p></div></div>
<dl class="ims-facts">{facts}</dl></div>
<div class="section">Attendance this {session}</div><div class="card padded"><div class="ims-att"><div><b>{rate}%</b><span class="muted">attended</span></div><div><b>{present}</b><span class="muted">present</span></div><div><b>{late}</b><span class="muted">late</span></div><div><b>{absent}</b><span class="muted">absent</span></div><div><b>{excused}</b><span class="muted">excused</span></div></div>
<div class="ims-strip" aria-label="Last 30 marked days">{strip}</div></div>
<div class="section">Report cards</div>{reports}
<div class="section">Fees · {owed} owed</div><div class="card ec-table-card">{inv}</div>
</div><div>
<div class="section">Parent or guardian</div><div class="card padded"><dl class="ims-facts">{guardian}</dl></div>
<div class="section">Student portal</div><div class="card padded">{portal}<form method="post" action="{STUDENTS}{id}/portal/"><button class="btn tonal" type="submit">{mail} Send portal access</button></form></div>
{notes}
<div class="section">Records</div><div class="card rows">
<a class="row" target="_blank" href="{STUDENTS}id-cards/?ids={id}"><span class="ic tint-blue">{badge}</span><div class="body"><span class="title">Print ID card</span></div></a>
<a class="row" href="/vuuut/ims/fees/invoices/new/?student={id}"><span class="ic tint-amber">{receipt}</span><div class="body"><span class="title">Raise an invoice</span></div></a>
</div>
<form method="post" action="{STUDENTS}{id}/delete/" style="margin-top:14px" data-confirm="Delete {name}|Their attendance, marks, invoices and payments are deleted too. To keep the history, set their status to Left instead."><button class="btn tonal danger small" type="submit">{del} Delete student</button></form>
</div></div>"#,
        head = crate::tools::tool_head_back(
            "ims",
            STUDENTS,
            None,
            &format!(r#"<a class="btn" href="{STUDENTS}{id}/edit/">{} Edit</a>"#, svg("edit"), id = esc(&st.id))
        ),
        banner = flash_banner(&q),
        av = avatar(&st.name, &st.photo),
        name = esc(&st.name),
        no = esc(&st.admission_no),
        class = esc(&section_label(&programs, &sections, st.section_id.as_deref(), st.program_id.as_deref())),
        status = status_chip(&st.status),
        facts = [
            fact("Roll number", &st.roll_no),
            fact(
                "Date of birth",
                &format!(
                    "{}{}",
                    rules::human_date(&st.dob),
                    rules::age(&st.dob, &today()).map(|y| format!(" (age {y})")).unwrap_or_default()
                )
            ),
            fact("Gender", rules::label(rules::GENDERS, &st.gender)),
            fact("Blood group", &st.blood_group),
            fact("Email", &st.email),
            fact("Phone", &st.phone),
            fact("Address", &st.address),
            fact("Admitted", &rules::human_date(&st.admitted_on)),
        ]
        .concat(),
        session = esc(&t.session.to_lowercase()),
        rate = att.rate,
        present = att.present,
        late = att.late,
        absent = att.absent,
        excused = att.excused,
        strip =
            if strip.is_empty() { r#"<span class="muted">No register marks yet.</span>"#.to_string() } else { strip },
        reports = if report_cards.is_empty() {
            r#"<div class="card padded"><p class="muted" style="margin:0">No marks recorded yet.</p></div>"#.to_string()
        } else {
            report_cards
        },
        owed = esc(&money(&s, owed)),
        inv = if inv_rows.is_empty() {
            r#"<p class="muted" style="padding:16px;margin:0">No invoices.</p>"#.to_string()
        } else {
            format!(
                r#"<table class="ec-table"><thead><tr><th>Invoice</th><th>Due</th><th class="ec-num">Amount</th><th class="ec-num">Balance</th><th>Status</th></tr></thead><tbody>{inv_rows}</tbody></table>"#
            )
        },
        guardian = [
            fact("Name", &st.guardian_name),
            fact("Relation", &st.guardian_relation),
            fact("Phone", &st.guardian_phone),
            fact("Email", &st.guardian_email)
        ]
        .concat(),
        portal = portal,
        id = esc(&st.id),
        mail = svg("mail"),
        notes = if st.notes.is_empty() {
            String::new()
        } else {
            format!(
                r#"<div class="section">Notes</div><div class="card padded"><p class="ims-quote" style="margin:0">{}</p></div>"#,
                esc(&st.notes)
            )
        },
        badge = svg("badge"),
        receipt = svg("receipt"),
        del = svg("delete"),
    );
    screen(&actor, &st.name, body)
}

pub(crate) async fn report_card(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, exam)): Path<(String, String)>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(st) = (if is_id(&id) { repo::find_student(&state.db, &id).await } else { None }) else {
        return not_found_page_for(actor.role, &actor.user, "That student could not be found.");
    };
    let s = ims_settings(&state);
    let Some(r) = vuuut_api::ims::report(&state, &s, &st, true).await.into_iter().find(|r| r.exam_id == exam) else {
        return not_found_page_for(actor.role, &actor.user, "No marks for that exam.");
    };
    let programs = repo::programs(&state.db).await;
    let sections = repo::sections(&state.db).await;
    printable(
        &s,
        &format!("{} — {}", st.name, r.exam),
        &report_card_html(
            &s,
            &st,
            &section_label(&programs, &sections, st.section_id.as_deref(), st.program_id.as_deref()),
            &r,
        ),
    )
}

/// The report card body: the student, every subject, the summary and
/// signature lines. Also printed from the student portal.
pub(crate) fn report_card_html(s: &Settings, st: &repo::Student, class: &str, r: &vuuut_api::ims::Report) -> String {
    let t = s.terms();
    let rows: String = r
        .lines
        .iter()
        .map(|l| format!(r#"<tr><td>{}</td><td>{}</td><td class="n">{}</td><td class="n">{}</td><td class="n">{}%</td><td><b>{}</b></td><td>{}</td></tr>"#,
            esc(&l.code), esc(&l.subject), esc(&l.score), l.max, l.percent, esc(&l.grade), esc(&l.remark)))
        .collect();
    format!(
        r#"<h1>Report card — {exam}</h1><p class="muted">{term} {when}</p>
<div class="kv"><div><span>{student}</span><b>{name}</b></div><div><span>Admission no.</span><b>{no}</b></div><div><span>{class_l}</span><b>{class}</b></div><div><span>Roll no.</span><b>{roll}</b></div></div>
<table><thead><tr><th>Code</th><th>{subject}</th><th class="n">Score</th><th class="n">Out of</th><th class="n">%</th><th>Grade</th><th>Remark</th></tr></thead><tbody>{rows}</tbody></table>
<div class="sum"><div><span class="muted">Total</span><b>{total} / {max}</b></div><div><span class="muted">Percentage</span><b>{pct}%</b></div><div><span class="muted">Grade</span><b>{grade}</b></div><div><span class="muted">GPA</span><b>{gpa}</b></div><div><span class="muted">Result</span><b class="{cls}">{result}</b></div></div>
<div class="sig"><span>{teacher}</span><span>{head}</span><span>Parent / guardian</span></div>"#,
        exam = esc(&r.exam),
        term = esc(&r.term),
        when = esc(&r.when),
        student = esc(t.student),
        name = esc(&st.name),
        no = esc(&st.admission_no),
        class_l = esc(&format!("{} · {}", t.program, t.section)),
        class = esc(class),
        roll = esc(&st.roll_no),
        subject = esc(t.subject),
        total = rules::score_label(r.summary.total),
        max = r.summary.max,
        pct = r.summary.percent,
        grade = esc(&r.summary.grade),
        gpa = r.summary.gpa,
        cls = if r.summary.passed { "pass" } else { "fail" },
        result = if r.summary.passed { "Passed" } else { "Not passed" },
        teacher = if s.kind == rules::Kind::School { "Class teacher" } else { "Adviser" },
        head = esc(if s.head_title.is_empty() { t.head } else { &s.head_title }),
    )
}

/// Printable ID cards for the selected students (`?ids=a&ids=b` or a POST
/// from the list's bulk bar).
pub(crate) async fn id_cards(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::extract::RawQuery(raw): axum::extract::RawQuery,
) -> Response {
    let ids: Vec<String> = form_urlencoded::parse(raw.unwrap_or_default().as_bytes())
        .filter(|(k, _)| k == "ids")
        .map(|(_, v)| v.to_string())
        .collect();
    print_id_cards(state, headers, ids).await
}

pub(crate) async fn id_cards_post(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<Vec<(String, String)>>,
) -> Response {
    let ids: Vec<String> = f.into_iter().filter(|(k, _)| k == "ids").map(|(_, v)| v).collect();
    print_id_cards(state, headers, ids).await
}

async fn print_id_cards(state: AppState, headers: HeaderMap, mut ids: Vec<String>) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    ids.retain(|i| is_id(i));
    ids.truncate(200);
    let s = ims_settings(&state);
    let t = s.terms();
    let programs = repo::programs(&state.db).await;
    let sections = repo::sections(&state.db).await;
    let mut cards = String::new();
    for id in &ids {
        let Some(st) = repo::find_student(&state.db, id).await else { continue };
        let photo = if st.photo.is_empty() {
            format!(r#"<span class="ph">{}</span>"#, esc(&rules::initials(&st.name)))
        } else {
            format!(r#"<img src="{}" alt="">"#, esc(&st.photo))
        };
        cards.push_str(&format!(
            r#"<div class="idc"><header>{inst} · {student} ID</header><div class="b">{photo}<dl><dt>Name</dt><dd>{name}</dd><dt>Adm. no.</dt><dd>{no}</dd><dt>{class_l}</dt><dd>{class}</dd><dt>Born</dt><dd>{dob}</dd><dt>Blood</dt><dd>{blood}</dd><dt>Guardian</dt><dd>{gphone}</dd></dl></div></div>"#,
            inst = esc(&s.name),
            student = esc(t.student),
            name = esc(&st.name),
            no = esc(&st.admission_no),
            class_l = esc(t.program),
            class = esc(&section_label(&programs, &sections, st.section_id.as_deref(), st.program_id.as_deref())),
            dob = esc(&rules::human_date(&st.dob)),
            blood = esc(&st.blood_group),
            gphone = esc(&st.guardian_phone),
        ));
    }
    if cards.is_empty() {
        return not_found_page_for(actor.role, &actor.user, "Select at least one student.");
    }
    printable(&s, "ID cards", &format!(r#"<div class="idcards">{cards}</div>"#))
}

pub(crate) async fn students_csv(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, false).await {
        return r;
    }
    let (list, _) = repo::browse_students(&state.db, &repo::StudentQuery { limit: 5000, ..Default::default() }).await;
    let programs = repo::programs(&state.db).await;
    let sections = repo::sections(&state.db).await;
    let mut out = String::from("Admission no,Roll no,Name,Status,Class,Date of birth,Gender,Blood group,Email,Phone,Address,Guardian,Relation,Guardian phone,Guardian email,Admitted\n");
    for st in &list {
        let class = section_label(&programs, &sections, st.section_id.as_deref(), st.program_id.as_deref());
        let cells = [
            &st.admission_no,
            &st.roll_no,
            &st.name,
            &st.status,
            &class,
            &st.dob,
            &st.gender,
            &st.blood_group,
            &st.email,
            &st.phone,
            &st.address,
            &st.guardian_name,
            &st.guardian_relation,
            &st.guardian_phone,
            &st.guardian_email,
            &st.admitted_on,
        ];
        out.push_str(&cells.iter().map(|c| csv(c)).collect::<Vec<_>>().join(","));
        out.push('\n');
    }
    csv_response("students", out)
}
