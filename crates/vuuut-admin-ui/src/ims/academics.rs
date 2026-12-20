//! Academics: how the institute is built. Sessions (academic years),
//! departments / faculties, programs (classes, programmes), sections
//! (sections, groups, batches) and subjects (subjects, courses, with an
//! optional link to an LMS course). Administrators only.

use super::*;

const ACADEMICS: &str = "/vuuut/ims/academics/";

async fn lms_courses(state: &AppState) -> Vec<(String, String)> {
    vuuut_db::repos::lms::browse(
        &state.db,
        &vuuut_db::repos::lms::Browse { order: "title", limit: 500, ..Default::default() },
    )
    .await
    .map(|(list, _)| list.into_iter().map(|c| (c.id, c.title)).collect())
    .unwrap_or_default()
}

pub(crate) async fn academics_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Administrator, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = ims_settings(&state);
    let t = s.terms();
    let sessions = repo::sessions(&state.db).await;
    let departments = repo::departments(&state.db).await;
    let programs = repo::programs(&state.db).await;
    let sections = repo::sections(&state.db).await;
    let subjects = repo::subjects(&state.db).await;
    let staff = repo::staff(&state.db).await;
    let sizes = repo::program_sizes(&state.db).await;
    let sec_sizes = repo::section_sizes(&state.db).await;
    let courses = lms_courses(&state).await;
    let edit = q.get("edit").cloned().unwrap_or_default();
    let staff_name = |id: Option<&str>| {
        id.and_then(|i| staff.iter().find(|p| p.id == i)).map(|p| p.name.clone()).unwrap_or_default()
    };

    // sessions
    let es = sessions.iter().find(|x| x.id == edit).cloned().unwrap_or_default();
    let session_rows: String = sessions
        .iter()
        .map(|x| format!(
            r#"<tr><td><b>{n}</b> {cur}</td><td>{a} – {b}</td><td class="ec-actions"><a class="btn text small" href="{ACADEMICS}?edit={id}#sessions">Edit</a><form method="post" action="{ACADEMICS}sessions/{id}/delete/" data-confirm="Delete {n}|Sections, students and exams in it stay, without a session."><button class="btn text small danger" type="submit">Delete</button></form></td></tr>"#,
            n = esc(&x.name), cur = if x.current() { chip("published", "Current") } else { String::new() }, a = date(&x.starts_on), b = date(&x.ends_on), id = esc(&x.id)))
        .collect();
    let session_form = format!(
        r#"<form method="post" action="{ACADEMICS}sessions/" class="ims-inline">{id}{name}{a}{b}{cur}<button class="btn tonal" type="submit">{label}</button></form>"#,
        id = if es.id.is_empty() {
            String::new()
        } else {
            format!(r#"<input type="hidden" name="id" value="{}">"#, esc(&es.id))
        },
        name = input("name", &format!("{} (2026–27)", t.session), &es.name, r#" required maxlength="60""#),
        a = input("starts_on", "Starts", &es.starts_on, r#" type="date""#),
        b = input("ends_on", "Ends", &es.ends_on, r#" type="date""#),
        cur = checkbox("current", "Current", es.current() || sessions.is_empty()),
        label = if es.id.is_empty() { "Add" } else { "Save" },
    );

    // departments
    let dept_rows: String = departments
        .iter()
        .map(|d| format!(
            r#"<tr><td><a href="{ACADEMICS}departments/{id}/"><b>{n}</b></a><br><small class="muted">{k}</small></td><td>{head}</td><td class="ec-num">{p}</td></tr>"#,
            id = esc(&d.id), n = esc(&d.name), k = rules::label(rules::DEPARTMENT_KINDS, &d.kind), head = esc(&staff_name(d.head_id.as_deref())),
            p = programs.iter().filter(|p| p.department_id.as_deref() == Some(d.id.as_str())).count()))
        .collect();

    // programs
    let program_rows: String = programs
        .iter()
        .map(|p| format!(
            r#"<tr><td><a href="{ACADEMICS}programs/{id}/"><b>{n}</b></a>{code}<br><small class="muted">{lvl}{dur}</small></td><td>{dept}</td><td class="ec-num">{st}{seats}</td><td>{pubc}{adm}</td></tr>"#,
            id = esc(&p.id), n = esc(&p.name), code = if p.code.is_empty() { String::new() } else { format!(r#" <small class="muted">{}</small>"#, esc(&p.code)) },
            lvl = esc(&p.level), dur = if p.duration.is_empty() { String::new() } else { format!(" · {}", esc(&p.duration)) },
            dept = esc(&p.department_id.as_deref().and_then(|i| departments.iter().find(|d| d.id == i)).map(|d| d.name.clone()).unwrap_or_default()),
            st = sizes.get(&p.id).copied().unwrap_or(0), seats = if p.seats > 0 { format!(" / {}", p.seats) } else { String::new() },
            pubc = if p.is_public() { chip("published", "On website") } else { chip("draft", "Hidden") },
            adm = if p.takes_applications() { format!(" {}", chip("scheduled", "Admissions open")) } else { String::new() }))
        .collect();

    // sections
    let ex = sections.iter().find(|x| x.id == edit).cloned().unwrap_or_default();
    let section_rows: String = sections
        .iter()
        .map(|x| format!(
            r#"<tr><td><b>{label}</b><br><small class="muted">{room}</small></td><td>{teacher}</td><td class="ec-num">{n}{cap}</td><td class="ec-actions"><a class="btn text small" href="/vuuut/ims/timetable/?section={id}">Timetable</a><a class="btn text small" href="{ACADEMICS}?edit={id}#sections">Edit</a><form method="post" action="{ACADEMICS}sections/{id}/delete/" data-confirm="Delete {label}|Its timetable goes; its students stay in their {prog} without a {sec}."><button class="btn text small danger" type="submit">Delete</button></form></td></tr>"#,
            label = esc(&section_label(&programs, &sections, Some(&x.id), None)), room = esc(&x.room), teacher = esc(&staff_name(x.teacher_id.as_deref())),
            n = sec_sizes.get(&x.id).copied().unwrap_or(0), cap = if x.capacity > 0 { format!(" / {}", x.capacity) } else { String::new() }, id = esc(&x.id),
            prog = esc(&t.program.to_lowercase()), sec = esc(&t.section.to_lowercase())))
        .collect();
    let current_session = sessions.iter().find(|x| x.current()).map(|x| x.id.clone()).unwrap_or_default();
    let section_form = format!(
        r#"<form method="post" action="{ACADEMICS}sections/" class="ims-inline">{id}{prog}{name}{room}{teacher}{cap}{sess}<button class="btn tonal" type="submit">{label}</button></form>"#,
        id = if ex.id.is_empty() {
            String::new()
        } else {
            format!(r#"<input type="hidden" name="id" value="{}">"#, esc(&ex.id))
        },
        prog = select("program", t.program, &program_options(&programs), &ex.program_id, Some("—"), true),
        name = input("name", &format!("{} name (A, Blue, 2026)", t.section), &ex.name, r#" required maxlength="60""#),
        room = input("room", "Room", &ex.room, r#" maxlength="40""#),
        teacher = select(
            "teacher",
            if s.kind == rules::Kind::School { "Class teacher" } else { "Adviser" },
            &staff_options(&staff),
            ex.teacher_id.as_deref().unwrap_or(""),
            Some("—"),
            false
        ),
        cap = input(
            "capacity",
            "Capacity",
            &if ex.capacity > 0 { ex.capacity.to_string() } else { String::new() },
            r#" type="number" min="0" max="5000""#
        ),
        sess = select(
            "session",
            t.session,
            &session_options(&sessions),
            ex.session_id.as_deref().unwrap_or(&current_session),
            Some("—"),
            false
        ),
        label = if ex.id.is_empty() { "Add" } else { "Save" },
    );

    // subjects
    let eb = subjects.iter().find(|x| x.id == edit).cloned().unwrap_or_default();
    let subject_rows: String = subjects
        .iter()
        .map(|x| format!(
            r#"<tr><td><b>{n}</b> <small class="muted">{code}</small><br><small class="muted">{kind}{cr}</small></td><td>{prog}</td><td>{teacher}</td><td>{lms}</td><td class="ec-actions"><a class="btn text small" href="{ACADEMICS}?edit={id}#subjects">Edit</a><form method="post" action="{ACADEMICS}subjects/{id}/delete/" data-confirm="Delete {n}|Its marks and timetable periods are deleted too."><button class="btn text small danger" type="submit">Delete</button></form></td></tr>"#,
            n = esc(&x.name), code = esc(&x.code), kind = rules::label(rules::SUBJECT_KINDS, &x.kind), cr = if x.credits > 0 { format!(" · {} credits", x.credits) } else { String::new() },
            prog = esc(&x.program_id.as_deref().and_then(|i| programs.iter().find(|p| p.id == i)).map(|p| p.name.clone()).unwrap_or_else(|| "All".into())),
            teacher = esc(&staff_name(x.teacher_id.as_deref())),
            lms = x.lms_course_id.as_deref().and_then(|c| courses.iter().find(|(id, _)| id == c)).map(|(id, title)| format!(r#"<a href="/vuuut/lms/courses/{}/">{}</a>"#, esc(id), esc(title))).unwrap_or_default(),
            id = esc(&x.id)))
        .collect();
    let subject_form = format!(
        r#"<form method="post" action="{ACADEMICS}subjects/" class="ims-inline">{id}{name}{code}{prog}{kind}{cr}{teacher}{lms}<button class="btn tonal" type="submit">{label}</button></form>"#,
        id = if eb.id.is_empty() {
            String::new()
        } else {
            format!(r#"<input type="hidden" name="id" value="{}">"#, esc(&eb.id))
        },
        name = input("name", "Name", &eb.name, r#" required maxlength="120""#),
        code = input("code", "Code", &eb.code, r#" maxlength="20""#),
        prog = select(
            "program",
            t.program,
            &program_options(&programs),
            eb.program_id.as_deref().unwrap_or(""),
            Some("All"),
            false
        ),
        kind = select(
            "kind",
            "Kind",
            &list_options(rules::SUBJECT_KINDS),
            if eb.kind.is_empty() { "core" } else { &eb.kind },
            None,
            true
        ),
        cr = input(
            "credits",
            "Credits",
            &if eb.credits > 0 { eb.credits.to_string() } else { String::new() },
            r#" type="number" min="0" max="60""#
        ),
        teacher = select(
            "teacher",
            t.staff,
            &staff_options(&staff),
            eb.teacher_id.as_deref().unwrap_or(""),
            Some("—"),
            false
        ),
        lms = select(
            "lms_course",
            "Online course (LMS)",
            &courses,
            eb.lms_course_id.as_deref().unwrap_or(""),
            Some("None"),
            false
        ),
        label = if eb.id.is_empty() { "Add" } else { "Save" },
    );

    let table = |head: &str, rows: &str, empty: &str| {
        if rows.is_empty() {
            format!(r#"<p class="muted" style="padding:14px 16px;margin:0">{empty}</p>"#)
        } else {
            format!(r#"<table class="ec-table"><thead><tr>{head}</tr></thead><tbody>{rows}</tbody></table>"#)
        }
    };
    let body = format!(
        r#"{head}{banner}
<div class="section" id="sessions">{session_l}s</div><div class="card ec-table-card">{session_table}<div class="ims-inline-wrap">{session_form}</div></div>
<div class="section" id="departments">{depts} <a class="btn text small" href="{ACADEMICS}departments/new/">{add} Add</a></div><div class="card ec-table-card">{dept_table}</div>
<div class="section" id="programs">{progs} <a class="btn text small" href="{ACADEMICS}programs/new/">{add} Add</a></div><div class="card ec-table-card">{prog_table}</div>
<div class="section" id="sections">{secs}</div><div class="card ec-table-card">{sec_table}<div class="ims-inline-wrap">{section_form}</div></div>
<div class="section" id="subjects">{subs}</div><div class="card ec-table-card">{sub_table}<div class="ims-inline-wrap">{subject_form}</div></div>"#,
        head = head(&state, &actor, "academics", None, "").await,
        banner = flash_banner(&q),
        session_l = esc(t.session),
        session_table = table("<th>Name</th><th>Dates</th><th></th>", &session_rows, "No sessions yet."),
        depts = esc(t.departments),
        add = svg("add"),
        dept_table = table(
            &format!("<th>Name</th><th>Head</th><th class=\"ec-num\">{}</th>", esc(t.programs)),
            &dept_rows,
            "None yet."
        ),
        progs = esc(t.programs),
        prog_table = table(
            &format!(
                "<th>{}</th><th>{}</th><th class=\"ec-num\">{}</th><th></th>",
                esc(t.program),
                esc(t.department),
                esc(t.students)
            ),
            &program_rows,
            "None yet — add the first to start."
        ),
        secs = esc(t.sections),
        sec_table = table(
            &format!(
                "<th>{}</th><th>Teacher</th><th class=\"ec-num\">{}</th><th></th>",
                esc(t.section),
                esc(t.students)
            ),
            &section_rows,
            "None yet."
        ),
        subs = esc(t.subjects),
        sub_table = table(
            &format!(
                "<th>{}</th><th>{}</th><th>{}</th><th>Online course</th><th></th>",
                esc(t.subject),
                esc(t.program),
                esc(t.staff)
            ),
            &subject_rows,
            "None yet."
        ),
    );
    screen(&actor, "Academics", body)
}

pub(crate) async fn session_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    let back = format!("{ACADEMICS}#sessions");
    let name = vuuut_core::directory::clean(f.get("name").map(String::as_str).unwrap_or(""), 60);
    if name.is_empty() {
        return flash_to(&back, "error", "Name the session.");
    }
    let a = rules::date_or_empty(f.get("starts_on").map(String::as_str).unwrap_or(""));
    let b = rules::date_or_empty(f.get("ends_on").map(String::as_str).unwrap_or(""));
    if !a.is_empty() && !b.is_empty() && b < a {
        return flash_to(&back, "error", "It ends before it starts.");
    }
    let id = id_of(f.get("id"));
    match repo::save_session(&state.db, id.as_deref(), &name, &a, &b, f.get("current").is_some_and(|v| v == "1")).await
    {
        Ok(_) => flash_to(&back, "ok", "Saved."),
        Err(_) => flash_to(&back, "error", "That could not be saved."),
    }
}

pub(crate) async fn session_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    if is_id(&id) && repo::delete_session(&state.db, &id).await.is_ok() {
        return flash_to(&format!("{ACADEMICS}#sessions"), "ok", "Deleted.");
    }
    flash_to(ACADEMICS, "error", "That could not be deleted.")
}

pub(crate) async fn section_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    let back = format!("{ACADEMICS}#sections");
    let Some(program) = id_of(f.get("program")) else {
        return flash_to(&back, "error", "Choose what it belongs to.");
    };
    let name = vuuut_core::directory::clean(f.get("name").map(String::as_str).unwrap_or(""), 60);
    if name.is_empty() {
        return flash_to(&back, "error", "Name it.");
    }
    let sec = repo::Section {
        program_id: program,
        session_id: id_of(f.get("session")),
        name,
        room: vuuut_core::directory::clean(f.get("room").map(String::as_str).unwrap_or(""), 40),
        teacher_id: id_of(f.get("teacher")),
        capacity: f.get("capacity").and_then(|v| v.trim().parse::<i64>().ok()).unwrap_or(0).clamp(0, 5000),
        ..Default::default()
    };
    match repo::save_section(&state.db, id_of(f.get("id")).as_deref(), &sec).await {
        Ok(_) => flash_to(&back, "ok", "Saved."),
        Err(_) => flash_to(&back, "error", "That could not be saved."),
    }
}

pub(crate) async fn section_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    if is_id(&id) && repo::delete_section(&state.db, &id).await.is_ok() {
        return flash_to(&format!("{ACADEMICS}#sections"), "ok", "Deleted.");
    }
    flash_to(ACADEMICS, "error", "That could not be deleted.")
}

pub(crate) async fn subject_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    let back = format!("{ACADEMICS}#subjects");
    let get = |k: &str| f.get(k).cloned().unwrap_or_default();
    let name = vuuut_core::directory::clean(&get("name"), 120);
    if name.is_empty() {
        return flash_to(&back, "error", "Name the subject.");
    }
    let sub = repo::Subject {
        code: rules::clean_code(&get("code"), 20),
        name,
        program_id: id_of(f.get("program")),
        credits: get("credits").trim().parse::<i64>().unwrap_or(0).clamp(0, 60),
        kind: rules::pick(rules::SUBJECT_KINDS, &get("kind")).to_string(),
        teacher_id: id_of(f.get("teacher")),
        lms_course_id: id_of(f.get("lms_course")),
        ..Default::default()
    };
    match repo::save_subject(&state.db, id_of(f.get("id")).as_deref(), &sub).await {
        Ok(_) => flash_to(&back, "ok", "Saved."),
        Err(_) => flash_to(&back, "error", "That could not be saved."),
    }
}

pub(crate) async fn subject_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    if is_id(&id) && repo::delete_subject(&state.db, &id).await.is_ok() {
        return flash_to(&format!("{ACADEMICS}#subjects"), "ok", "Deleted.");
    }
    flash_to(ACADEMICS, "error", "That could not be deleted.")
}

// ---------------------------------------------------------------------------
// departments
// ---------------------------------------------------------------------------

fn department_form(
    s: &Settings,
    d: &repo::Department,
    departments: &[repo::Department],
    staff: &[repo::Staff],
    action: &str,
) -> String {
    let t = s.terms();
    let parents: Vec<(String, String)> =
        departments.iter().filter(|x| x.id != d.id).map(|x| (x.id.clone(), x.name.clone())).collect();
    format!(
        r#"<form id="ims-dept" method="post" action="{action}" class="dr-split"><div><div class="section">{dept}</div><div class="card padded">{name}{summary}{desc}{image}</div></div>
<div><div class="section">Details</div><div class="card padded">{kind}{parent}{head}{email}{phone}{sort}</div></div></form>"#,
        dept = esc(t.department),
        name = input("name", "Name", &d.name, r#" required maxlength="120""#),
        summary = input("summary", "One line about it", &d.summary, r#" maxlength="300""#),
        desc = textarea("description", "Description (shown on its page)", &d.description, 8, 20000),
        image = input("image", "Image address", &d.image, r#" maxlength="500""#),
        kind = select(
            "kind",
            "Kind",
            &list_options(rules::DEPARTMENT_KINDS),
            if d.kind.is_empty() { "department" } else { &d.kind },
            None,
            true
        ),
        parent = select("parent", "Part of", &parents, d.parent_id.as_deref().unwrap_or(""), Some("—"), false),
        head = select(
            "head",
            "Head (dean of a faculty)",
            &staff_options(staff),
            d.head_id.as_deref().unwrap_or(""),
            Some("—"),
            false
        ),
        email = input("email", "Email (public)", &d.email, r#" type="email" maxlength="191""#),
        phone = input("phone", "Phone (public)", &d.phone, r#" maxlength="40""#),
        sort = input("sort_order", "Order", &d.sort_order.to_string(), r#" type="number" min="0" max="9999""#),
    )
}

pub(crate) async fn department_new(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Administrator, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = ims_settings(&state);
    let d = repo::Department { kind: "department".into(), ..Default::default() };
    let body = format!(
        "{}{}{}",
        crate::tools::tool_head_back("ims", &format!("{ACADEMICS}#departments"), Some("ims-dept"), ""),
        flash_banner(&q),
        department_form(
            &s,
            &d,
            &repo::departments(&state.db).await,
            &repo::staff(&state.db).await,
            &format!("{ACADEMICS}departments/new/")
        )
    );
    screen(&actor, &format!("New {}", s.terms().department.to_lowercase()), body)
}

pub(crate) async fn department_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Administrator, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(d) = (if is_id(&id) { repo::find_department(&state.db, &id).await } else { None }) else {
        return not_found_page_for(actor.role, &actor.user, "That department could not be found.");
    };
    let s = ims_settings(&state);
    let body = format!(
        r#"{}{}{}<form method="post" action="{ACADEMICS}departments/{id}/delete/" style="margin-top:14px" data-confirm="Delete {name}|Its programs and people stay, without a department."><button class="btn tonal danger small" type="submit">{del} Delete</button></form>"#,
        crate::tools::tool_head_back("ims", &format!("{ACADEMICS}#departments"), Some("ims-dept"), ""),
        flash_banner(&q),
        department_form(
            &s,
            &d,
            &repo::departments(&state.db).await,
            &repo::staff(&state.db).await,
            &format!("{ACADEMICS}departments/{}/", esc(&d.id))
        ),
        id = esc(&d.id),
        name = esc(&d.name),
        del = svg("delete"),
    );
    screen(&actor, &d.name, body)
}

async fn department_from(
    state: &AppState,
    f: &HashMap<String, String>,
    id: Option<&str>,
) -> Result<repo::DepartmentInput, &'static str> {
    let get = |k: &str| f.get(k).cloned().unwrap_or_default();
    let name = vuuut_core::directory::clean(&get("name"), 120);
    if name.is_empty() {
        return Err("Name it.");
    }
    let email = rules::clean_email(&get("email"));
    if !get("email").trim().is_empty() && email.is_empty() {
        return Err("That email does not look right.");
    }
    let existing = match id {
        Some(i) => repo::find_department(&state.db, i).await.map(|d| d.slug).filter(|s| !s.is_empty()),
        None => None,
    };
    let slug = match existing {
        Some(s) => s,
        None => repo::unique_slug(&state.db, "ims_departments", &name, id).await,
    };
    Ok(repo::DepartmentInput {
        name,
        slug,
        kind: rules::pick(rules::DEPARTMENT_KINDS, &get("kind")).to_string(),
        parent_id: id_of(f.get("parent")).filter(|p| Some(p.as_str()) != id),
        head_id: id_of(f.get("head")),
        summary: vuuut_core::directory::clean(&get("summary"), 300),
        description: vuuut_core::directory::clean_text(&get("description"), 20000),
        image: rules::safe_url(&get("image")),
        email,
        phone: rules::clean_phone(&get("phone")),
        sort_order: get("sort_order").trim().parse::<i64>().unwrap_or(0).clamp(0, 9999),
    })
}

pub(crate) async fn department_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    let back = format!("{ACADEMICS}departments/new/");
    let d = match department_from(&state, &f, None).await {
        Ok(d) => d,
        Err(m) => return flash_to(&back, "error", m),
    };
    match repo::save_department(&state.db, None, &d).await {
        Ok(_) => flash_to(&format!("{ACADEMICS}#departments"), "ok", &format!("{} was added.", d.name)),
        Err(_) => flash_to(&back, "error", "That could not be saved."),
    }
}

pub(crate) async fn department_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    let back = format!("{ACADEMICS}departments/{id}/");
    if !is_id(&id) {
        return flash_to(ACADEMICS, "error", "That department could not be found.");
    }
    let d = match department_from(&state, &f, Some(&id)).await {
        Ok(d) => d,
        Err(m) => return flash_to(&back, "error", m),
    };
    match repo::save_department(&state.db, Some(&id), &d).await {
        Ok(_) => flash_to(&back, "ok", "Saved."),
        Err(_) => flash_to(&back, "error", "That could not be saved."),
    }
}

pub(crate) async fn department_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    if is_id(&id) && repo::delete_department(&state.db, &id).await.is_ok() {
        return flash_to(&format!("{ACADEMICS}#departments"), "ok", "Deleted.");
    }
    flash_to(ACADEMICS, "error", "That could not be deleted.")
}

// ---------------------------------------------------------------------------
// programs
// ---------------------------------------------------------------------------

fn program_form(s: &Settings, p: &repo::Program, departments: &[repo::Department], action: &str) -> String {
    let t = s.terms();
    format!(
        r#"<form id="ims-program" method="post" action="{action}" class="dr-split"><div><div class="section">{prog}</div><div class="card padded"><div class="wf-two">{name}{code}</div>{summary}{desc}{elig}{image}</div></div>
<div><div class="section">On the website</div><div class="card padded">
<div class="ims-switch-row"><span><b>Show on the website</b><small class="muted">In the {progs_l} list, with its own page.</small></span>{public}</div>
<div class="ims-switch-row"><span><b>Admissions open</b><small class="muted">Can be chosen on the online application form.</small></span>{open}</div></div>
<div class="section">Details</div><div class="card padded">{dept}{level}{dur}<div class="wf-two">{credits}{seats}</div>{fee}{sort}</div></div></form>"#,
        prog = esc(t.program),
        progs_l = esc(&t.programs.to_lowercase()),
        name = input("name", "Name", &p.name, r#" required maxlength="120""#),
        code = input("code", "Code", &p.code, r#" maxlength="20""#),
        summary = input("summary", "One line about it", &p.summary, r#" maxlength="300""#),
        desc = textarea("description", "Description", &p.description, 8, 20000),
        elig = textarea("eligibility", "Who can apply (eligibility, documents)", &p.eligibility, 4, 8000),
        image = input("image", "Image address", &p.image, r#" maxlength="500""#),
        public = switch("public", p.public != 0),
        open = switch("admissions_open", p.admissions_open != 0),
        dept = select(
            "department",
            t.department,
            &departments.iter().map(|d| (d.id.clone(), d.name.clone())).collect::<Vec<_>>(),
            p.department_id.as_deref().unwrap_or(""),
            Some("—"),
            false
        ),
        level = input("level", "Level (Primary, Higher Secondary, Undergraduate…)", &p.level, r#" maxlength="60""#),
        dur = input("duration", "Duration (1 year, 4 years…)", &p.duration, r#" maxlength="40""#),
        credits = input(
            "credits",
            "Credits",
            &if p.credits > 0 { p.credits.to_string() } else { String::new() },
            r#" type="number" min="0" max="1000""#
        ),
        seats = input(
            "seats",
            "Seats",
            &if p.seats > 0 { p.seats.to_string() } else { String::new() },
            r#" type="number" min="0" max="100000""#
        ),
        fee = input("fee_label", "Fees, as shown (৳4,500 a month)", &p.fee_label, r#" maxlength="80""#),
        sort = input("sort_order", "Order", &p.sort_order.to_string(), r#" type="number" min="0" max="9999""#),
    )
}

pub(crate) async fn program_new(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Administrator, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = ims_settings(&state);
    let p = repo::Program { public: 1, admissions_open: 1, ..Default::default() };
    let body = format!(
        "{}{}{}",
        crate::tools::tool_head_back("ims", &format!("{ACADEMICS}#programs"), Some("ims-program"), ""),
        flash_banner(&q),
        program_form(&s, &p, &repo::departments(&state.db).await, &format!("{ACADEMICS}programs/new/"))
    );
    screen(&actor, &format!("New {}", s.terms().program.to_lowercase()), body)
}

pub(crate) async fn program_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Administrator, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(p) = (if is_id(&id) { repo::find_program(&state.db, &id).await } else { None }) else {
        return not_found_page_for(actor.role, &actor.user, "That could not be found.");
    };
    let s = ims_settings(&state);
    let t = s.terms();
    let linked =
        repo::subjects_for_program(&state.db, &p.id).await.iter().filter(|x| x.lms_course_id.is_some()).count();
    let public = vuuut_api::ims::public_url(&state, &s, &format!("/institute/programs/{}/", p.slug));
    let body = format!(
        r#"{head}{banner}{form}
<div class="section">Online courses</div><div class="card padded"><p class="muted" style="margin:0 0 10px">{linked} of its {subs} are linked to an online course. Enrol every active {student} with portal access in those courses — anyone already enrolled is skipped.</p>
<form method="post" action="{ACADEMICS}programs/{id}/enrol/"><button class="btn tonal" type="submit"{dis}>{ic} Enrol in online courses</button></form></div>
<form method="post" action="{ACADEMICS}programs/{id}/delete/" style="margin-top:14px" data-confirm="Delete {name}|Its {secs} and their timetables go too. Students, {subs}, fee plans and exams stay, unattached."><button class="btn tonal danger small" type="submit">{del} Delete</button></form>"#,
        head = crate::tools::tool_head_back(
            "ims",
            &format!("{ACADEMICS}#programs"),
            Some("ims-program"),
            &if p.is_public() && s.enabled {
                format!(r#"<a class="btn text" target="_blank" href="{}">{} View</a>"#, esc(&public), svg("open"))
            } else {
                String::new()
            }
        ),
        banner = flash_banner(&q),
        form =
            program_form(&s, &p, &repo::departments(&state.db).await, &format!("{ACADEMICS}programs/{}/", esc(&p.id))),
        subs = esc(&t.subjects.to_lowercase()),
        student = esc(&t.student.to_lowercase()),
        secs = esc(&t.sections.to_lowercase()),
        dis = if linked == 0 { " disabled" } else { "" },
        ic = svg("school"),
        id = esc(&p.id),
        name = esc(&p.name),
        del = svg("delete"),
    );
    screen(&actor, &p.name, body)
}

async fn program_from(
    state: &AppState,
    f: &HashMap<String, String>,
    id: Option<&str>,
) -> Result<repo::Program, &'static str> {
    let get = |k: &str| f.get(k).cloned().unwrap_or_default();
    let name = vuuut_core::directory::clean(&get("name"), 120);
    if name.is_empty() {
        return Err("Name it.");
    }
    let existing = match id {
        Some(i) => repo::find_program(&state.db, i).await.map(|p| p.slug).filter(|s| !s.is_empty()),
        None => None,
    };
    let slug = match existing {
        Some(s) => s,
        None => repo::unique_slug(&state.db, "ims_programs", &name, id).await,
    };
    let num = |k: &str, max: i64| get(k).trim().parse::<i64>().unwrap_or(0).clamp(0, max);
    Ok(repo::Program {
        name,
        slug,
        code: rules::clean_code(&get("code"), 20),
        department_id: id_of(f.get("department")),
        level: vuuut_core::directory::clean(&get("level"), 60),
        duration: vuuut_core::directory::clean(&get("duration"), 40),
        credits: num("credits", 1000),
        seats: num("seats", 100000),
        fee_label: vuuut_core::directory::clean(&get("fee_label"), 80),
        summary: vuuut_core::directory::clean(&get("summary"), 300),
        description: vuuut_core::directory::clean_text(&get("description"), 20000),
        eligibility: vuuut_core::directory::clean_text(&get("eligibility"), 8000),
        image: rules::safe_url(&get("image")),
        admissions_open: (get("admissions_open") == "1") as i64,
        public: (get("public") == "1") as i64,
        sort_order: num("sort_order", 9999),
        ..Default::default()
    })
}

pub(crate) async fn program_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    let back = format!("{ACADEMICS}programs/new/");
    let p = match program_from(&state, &f, None).await {
        Ok(p) => p,
        Err(m) => return flash_to(&back, "error", m),
    };
    match repo::save_program(&state.db, None, &p).await {
        Ok(id) => flash_to(
            &format!("{ACADEMICS}programs/{id}/"),
            "ok",
            &format!("{} was added. Now add its sections and subjects.", p.name),
        ),
        Err(_) => flash_to(&back, "error", "That could not be saved."),
    }
}

pub(crate) async fn program_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    let back = format!("{ACADEMICS}programs/{id}/");
    if !is_id(&id) {
        return flash_to(ACADEMICS, "error", "That could not be found.");
    }
    let p = match program_from(&state, &f, Some(&id)).await {
        Ok(p) => p,
        Err(m) => return flash_to(&back, "error", m),
    };
    match repo::save_program(&state.db, Some(&id), &p).await {
        Ok(_) => flash_to(&back, "ok", "Saved."),
        Err(_) => flash_to(&back, "error", "That could not be saved."),
    }
}

pub(crate) async fn program_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    if is_id(&id) && repo::delete_program(&state.db, &id).await.is_ok() {
        return flash_to(&format!("{ACADEMICS}#programs"), "ok", "Deleted.");
    }
    flash_to(ACADEMICS, "error", "That could not be deleted.")
}

pub(crate) async fn program_enrol(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    let back = format!("{ACADEMICS}programs/{id}/");
    if !is_id(&id) {
        return flash_to(ACADEMICS, "error", "That could not be found.");
    }
    let n = vuuut_api::ims::enrol_in_courses(&state, &id).await;
    flash_to(&back, "ok", &format!("{n} new {}.", if n == 1 { "enrolment" } else { "enrolments" }))
}
