//! Staff: teachers / lecturers / faculty members, administration and
//! support. Listed ones appear in the public faculty directory.

use super::*;

const STAFF: &str = "/vuuut/ims/staff/";

pub(crate) async fn ims_staff_page(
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
    let all = repo::staff(&state.db).await;
    let departments = repo::departments(&state.db).await;
    let kind = q.get("kind").cloned().unwrap_or_default();
    let dept = q.get("department").cloned().unwrap_or_default();
    let term = q.get("q").map(|v| v.trim().to_lowercase()).unwrap_or_default();
    let rows: String = all
        .iter()
        .filter(|p| kind.is_empty() || p.kind == kind)
        .filter(|p| dept.is_empty() || p.department_id.as_deref() == Some(dept.as_str()))
        .filter(|p| crate::search::finds(&term, &[&p.name, &p.designation, &p.email]))
        .map(|p| {
            let d = p.department_id.as_deref().and_then(|id| departments.iter().find(|d| d.id == id)).map(|d| d.name.as_str()).unwrap_or("");
            format!(
                r#"<tr><td><a href="{STAFF}{id}/"><span class="ims-person">{av}<span><b>{name}</b><small class="muted">{desig}</small></span></span></a></td><td>{dept}</td><td>{kind}</td><td>{contact}</td><td>{status}{public}</td></tr>"#,
                id = esc(&p.id),
                av = avatar(&p.name, &p.photo),
                name = esc(&p.name),
                desig = esc(&p.designation),
                dept = esc(d),
                kind = rules::label(rules::STAFF_KINDS, &p.kind),
                contact = esc(if p.email.is_empty() { &p.phone } else { &p.email }),
                status = if p.status == "active" { String::new() } else { chip("draft", "Left") },
                public = if p.listed() { chip("published", "Listed") } else { String::new() },
            )
        })
        .collect();
    let body = format!(
        r#"{head}{banner}
<form class="ims-filters rise list-form" style="--i:2" method="get" action="{STAFF}">{kinds}{depts}<label class="field"><input name="q" value="{qv}" placeholder=" "><span>Name, role or email</span></label><button class="btn tonal" type="submit">{ic} Filter</button></form>
<div class="card ec-table-card rise" style="--i:3"><table class="ec-table"><thead><tr><th>Name</th><th>{dept_l}</th><th>Kind</th><th>Contact</th><th></th></tr></thead><tbody>{rows}</tbody></table>{empty}</div>"#,
        head = head(
            None,
            &format!(
                r#"<a class="btn text" href="{STAFF}export.csv">{} Export CSV</a><a class="btn" href="{STAFF}new/">{} Add {}</a>"#,
                svg("import"),
                svg("add"),
                esc(&t.staff.to_lowercase())
            )
        ),
        banner = flash_banner(&q),
        kinds = select("kind", "Kind", &list_options(rules::STAFF_KINDS), &kind, Some("Every role"), false),
        depts = select(
            "department",
            t.department,
            &departments.iter().map(|d| (d.id.clone(), d.name.clone())).collect::<Vec<_>>(),
            &dept,
            Some("Every department"),
            false
        ),
        qv = esc(&term),
        ic = svg("search"),
        dept_l = esc(t.department),
        empty = if rows.is_empty() {
            format!(
                r#"<p class="muted" style="padding:18px">Nobody here yet. <a href="{STAFF}new/">Add someone</a>.</p>"#
            )
        } else {
            String::new()
        },
    );
    screen(&actor, t.staff_plural, body)
}

/// The Institute's names for the profile fields ([`crate::people::prepare`]).
const PROFILE: [&str; 9] = ["name", "designation", "email", "phone", "bio", "photo", "", "", ""];

fn staff_form(s: &Settings, p: &repo::Staff, departments: &[repo::Department], action: &str, profile: &str) -> String {
    let t = s.terms();
    format!(
        r#"<form id="ims-staff" method="post" action="{action}" class="dr-split">
<div><div class="section">Profile</div>{profile}<div class="card padded" style="margin-top:12px">{quals}{spec}</div></div>
<div><div class="section">Role</div><div class="card padded">{dept}{kind}{joined}{status}{sort}
<div class="ims-switch-row"><span><b>Show on the website</b><small class="muted">In the {staff_l} directory, with photo, role, qualifications and bio. Email and phone stay private.</small></span>{public}</div></div></div></form>"#,
        quals = input("qualifications", "Qualifications (MSc Physics, PhD…)", &p.qualifications, r#" maxlength="300""#),
        spec = input("specialisation", "Specialisation / research interests", &p.specialisation, r#" maxlength="300""#),
        dept = select(
            "department",
            t.department,
            &departments.iter().map(|d| (d.id.clone(), d.name.clone())).collect::<Vec<_>>(),
            p.department_id.as_deref().unwrap_or(""),
            Some("—"),
            false
        ),
        kind = select(
            "kind",
            "Kind",
            &list_options(rules::STAFF_KINDS),
            if p.kind.is_empty() { "teaching" } else { &p.kind },
            None,
            true
        ),
        joined = input("joined_on", "Joined on", &p.joined_on, r#" type="date""#),
        status = select(
            "status",
            "Status",
            &[("active".into(), "Active".into()), ("left".into(), "Left".into())],
            if p.status.is_empty() { "active" } else { &p.status },
            None,
            true
        ),
        sort = input(
            "sort_order",
            "Order in the directory",
            &p.sort_order.to_string(),
            r#" type="number" min="0" max="9999""#
        ),
        staff_l = esc(&t.staff_plural.to_lowercase()),
        public = switch("public", p.public != 0),
    )
}

pub(crate) async fn staff_new(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = ims_settings(&state);
    let p = repo::Staff {
        kind: "teaching".into(),
        status: "active".into(),
        public: 1,
        joined_on: today(),
        ..Default::default()
    };
    let here = format!("{STAFF}new/");
    let profile = crate::people::profile_card(&state, "ims", None, &here, q.get("person").map(String::as_str)).await;
    let body = format!(
        "{}{}{}",
        crate::tools::tool_head_back("ims", STAFF, Some("ims-staff"), ""),
        flash_banner(&q),
        staff_form(&s, &p, &repo::departments(&state.db).await, &here, &profile)
    );
    screen(&actor, &format!("Add {}", s.terms().staff.to_lowercase()), body)
}

pub(crate) async fn staff_page_one(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(p) = (if is_id(&id) { repo::find_staff(&state.db, &id).await } else { None }) else {
        return not_found_page_for(actor.role, &actor.user, "That person could not be found.");
    };
    let s = ims_settings(&state);
    let t = s.terms();
    let periods = repo::timetable_for_teacher(&state.db, &p.id).await;
    let subjects = repo::subjects(&state.db).await;
    let programs = repo::programs(&state.db).await;
    let sections = repo::sections(&state.db).await;
    let load: String = periods
        .iter()
        .map(|x| {
            format!(
                "<tr><td>{}</td><td>{}–{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                rules::day_name(x.day),
                esc(&x.starts),
                esc(&x.ends),
                esc(&x
                    .subject_id
                    .as_deref()
                    .and_then(|i| subjects.iter().find(|s| s.id == i))
                    .map(|s| s.name.clone())
                    .unwrap_or_default()),
                esc(&section_label(&programs, &sections, Some(&x.section_id), None)),
                esc(&x.room),
            )
        })
        .collect();
    let teaches: Vec<String> =
        subjects.iter().filter(|x| x.teacher_id.as_deref() == Some(p.id.as_str())).map(|x| x.name.clone()).collect();
    let advises: Vec<String> = sections
        .iter()
        .filter(|x| x.teacher_id.as_deref() == Some(p.id.as_str()))
        .map(|x| section_label(&programs, &sections, Some(&x.id), None))
        .collect();
    let side = format!(
        r#"<div class="section">Teaching</div><div class="card padded"><p style="margin:0 0 6px"><b>{subj_l}:</b> {subj}</p><p style="margin:0"><b>{adv_l}:</b> {adv}</p></div>
<div class="section">Weekly timetable · {n} periods</div><div class="card ec-table-card">{load}</div>
<form method="post" action="{STAFF}{id}/delete/" style="margin-top:14px" data-confirm="Delete {name}|Their timetable periods are removed and the subjects and sections they lead lose their teacher. To keep the history, set their status to Left instead."><button class="btn tonal danger small" type="submit">{del} Delete</button></form>"#,
        subj_l = esc(t.subjects),
        subj = esc(&if teaches.is_empty() { "—".to_string() } else { teaches.join(", ") }),
        adv_l = if s.kind == rules::Kind::School { "Class teacher of" } else { "Adviser of" },
        adv = esc(&if advises.is_empty() { "—".to_string() } else { advises.join(", ") }),
        n = periods.len(),
        load = if load.is_empty() {
            r#"<p class="muted" style="padding:14px;margin:0">No periods.</p>"#.to_string()
        } else {
            format!(r#"<table class="ec-table"><tbody>{load}</tbody></table>"#)
        },
        id = esc(&p.id),
        name = esc(&p.name),
        del = svg("delete"),
    );
    let here = format!("{STAFF}{}/", p.id);
    let profile = crate::people::profile_card(&state, "ims", Some(&p.id), &here, None).await;
    let body = format!(
        r#"{}{}{}<div style="margin-top:18px">{side}</div>"#,
        crate::tools::tool_head_back("ims", STAFF, Some("ims-staff"), ""),
        flash_banner(&q),
        staff_form(&s, &p, &repo::departments(&state.db).await, &format!("{STAFF}{}/", esc(&p.id)), &profile),
    );
    screen(&actor, &p.name, body)
}

fn read_staff(f: &HashMap<String, String>) -> Result<repo::Staff, &'static str> {
    let get = |k: &str| f.get(k).cloned().unwrap_or_default();
    let name = vuuut_core::directory::clean(&get("name"), 120);
    if name.chars().count() < 2 {
        return Err("Add their name.");
    }
    let email = get("email");
    let email_ok = rules::clean_email(&email);
    if !email.trim().is_empty() && email_ok.is_empty() {
        return Err("That email does not look right.");
    }
    Ok(repo::Staff {
        name,
        designation: vuuut_core::directory::clean(&get("designation"), 120),
        department_id: id_of(f.get("department")),
        kind: rules::pick(rules::STAFF_KINDS, &get("kind")).to_string(),
        email: email_ok,
        phone: rules::clean_phone(&get("phone")),
        photo: rules::safe_url(&get("photo")),
        bio: vuuut_core::directory::clean_text(&get("bio"), 8000),
        qualifications: vuuut_core::directory::clean(&get("qualifications"), 300),
        specialisation: vuuut_core::directory::clean(&get("specialisation"), 300),
        joined_on: rules::date_or_empty(&get("joined_on")),
        status: if get("status") == "left" { "left".into() } else { "active".into() },
        public: (get("public") == "1") as i64,
        sort_order: get("sort_order").trim().parse::<i64>().unwrap_or(0).clamp(0, 9999),
        ..Default::default()
    })
}

pub(crate) async fn staff_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let pairs: Vec<(String, String)> = f.into_iter().collect();
    let prep = match crate::people::prepare(&state, "ims", None, &pairs, PROFILE).await {
        Ok(p) => p,
        Err(m) => return flash_to(&format!("{STAFF}new/"), "error", &m),
    };
    let f: HashMap<String, String> = prep.form.iter().cloned().collect();
    let mut p = match read_staff(&f) {
        Ok(p) => p,
        Err(m) => {
            crate::people::finish(&state, "ims", &prep, None).await;
            return flash_to(&format!("{STAFF}new/"), "error", m);
        }
    };
    p.slug = repo::unique_slug(&state.db, "ims_staff", &p.name, None).await;
    match repo::save_staff(&state.db, None, &p).await {
        Ok(id) => {
            crate::people::finish(&state, "ims", &prep, Some(&id)).await;
            flash_to(&format!("{STAFF}{id}/"), "ok", &format!("{} was added.", p.name))
        }
        Err(_) => {
            crate::people::finish(&state, "ims", &prep, None).await;
            flash_to(&format!("{STAFF}new/"), "error", "That could not be saved.")
        }
    }
}

pub(crate) async fn staff_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let back = format!("{STAFF}{id}/");
    let Some(existing) = (if is_id(&id) { repo::find_staff(&state.db, &id).await } else { None }) else {
        return flash_to(STAFF, "error", "That person could not be found.");
    };
    let pairs: Vec<(String, String)> = f.into_iter().collect();
    let prep = match crate::people::prepare(&state, "ims", Some(&id), &pairs, PROFILE).await {
        Ok(p) => p,
        Err(m) => return flash_to(&back, "error", &m),
    };
    let f: HashMap<String, String> = prep.form.iter().cloned().collect();
    let mut p = match read_staff(&f) {
        Ok(p) => p,
        Err(m) => return flash_to(&back, "error", m),
    };
    p.slug = if existing.slug.is_empty() {
        repo::unique_slug(&state.db, "ims_staff", &p.name, Some(&id)).await
    } else {
        existing.slug
    };
    match repo::save_staff(&state.db, Some(&id), &p).await {
        Ok(_) => flash_to(&back, "ok", "Saved."),
        Err(_) => flash_to(&back, "error", "That could not be saved."),
    }
}

pub(crate) async fn ims_staff_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    if !is_id(&id) {
        return flash_to(STAFF, "error", "That person could not be found.");
    }
    match repo::delete_staff(&state.db, &id).await {
        Ok(()) => flash_to(STAFF, "ok", "Deleted."),
        Err(_) => flash_to(STAFF, "error", "That could not be deleted."),
    }
}

pub(crate) async fn staff_csv(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, false).await {
        return r;
    }
    let departments = repo::departments(&state.db).await;
    let mut out =
        String::from("Name,Designation,Department,Kind,Email,Phone,Qualifications,Joined,Status,On website\n");
    for p in repo::staff(&state.db).await {
        let d = p
            .department_id
            .as_deref()
            .and_then(|id| departments.iter().find(|d| d.id == id))
            .map(|d| d.name.clone())
            .unwrap_or_default();
        let cells = [
            p.name.as_str(),
            &p.designation,
            &d,
            &p.kind,
            &p.email,
            &p.phone,
            &p.qualifications,
            &p.joined_on,
            &p.status,
            if p.public != 0 { "yes" } else { "no" },
        ];
        out.push_str(&cells.iter().map(|c| csv(c)).collect::<Vec<_>>().join(","));
        out.push('\n');
    }
    csv_response("staff", out)
}
