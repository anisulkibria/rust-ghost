//! Attendance: the daily register of a section. Everyone starts present;
//! the teacher marks the exceptions. A saved register can be re-opened and
//! changed. A monthly sheet per section prints or exports.

use super::*;

const ATTENDANCE: &str = "/vuuut/ims/attendance/";

pub(crate) async fn attendance_page(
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
    let day = q
        .get("day")
        .map(|d| rules::date_or_empty(d))
        .filter(|d| !d.is_empty())
        .unwrap_or_else(|| s.school_day_on_or_before(&today()));
    let section = id_of(q.get("section")).filter(|id| sections.iter().any(|x| &x.id == id));
    let taken = repo::registers_taken(&state.db, &day).await;
    let sizes = repo::section_sizes(&state.db).await;

    let picker = format!(
        r#"<form class="ims-filters rise" style="--i:2" method="get" action="{ATTENDANCE}">{sec}{day}<button class="btn tonal" type="submit">Open register</button></form>"#,
        sec = select(
            "section",
            t.section,
            &section_options(&programs, &sections),
            section.as_deref().unwrap_or(""),
            Some("Choose…"),
            true
        ),
        day = input("day", "Day", &day, r#" type="date" required"#),
    );
    let picker = match rules::weekday_of(&day).filter(|w| !s.is_school_day(*w)) {
        Some(w) => format!(
            r#"{picker}<div class="banner info" style="margin-top:10px">{ic}<span class="msg">{} is a weekly day off ({}). A register can still be taken — for a make-up day or a trip.</span></div>"#,
            rules::day_name(w),
            esc(&s.weekend_label()),
            ic = svg("calendar"),
        ),
        None => picker,
    };

    let main = match &section {
        None => {
            // the day at a glance: which registers are in
            let rows: String = section_options(&programs, &sections)
                .iter()
                .map(|(id, label)| {
                    let done = taken.contains(id);
                    format!(
                        r#"<a class="row" href="{ATTENDANCE}?section={id}&day={day}"><span class="ic tint-{tint}">{ic}</span><div class="body"><span class="title">{label}</span><span class="sub">{n} {students}</span></div>{chip}</a>"#,
                        id = esc(id),
                        tint = if done { "green" } else { "amber" },
                        ic = svg(if done { "check" } else { "checkin" }),
                        label = esc(label),
                        n = sizes.get(id).copied().unwrap_or(0),
                        students = esc(&t.students.to_lowercase()),
                        chip = if done { chip("published", "Taken") } else { chip("scheduled", "Not taken") },
                    )
                })
                .collect();
            let totals = repo::day_totals(&state.db, &day).await;
            let att = rules::attendance(&totals);
            format!(
                r#"<div class="dr-tiles">{a}{b}{c}</div><div class="section">Registers for {d}</div><div class="card rows">{rows}</div>"#,
                a = tile(
                    "Attended",
                    &format!("{}%", att.rate),
                    &format!("{} present, {} late", att.present, att.late),
                    None,
                    "check",
                    "green"
                ),
                b = tile("Absent", &att.absent.to_string(), &format!("{} excused", att.excused), None, "hide", "red"),
                c = tile(
                    "Registers",
                    &format!("{} / {}", taken.len(), sections.len()),
                    "taken today",
                    None,
                    "checkin",
                    "blue"
                ),
                d = date(&day),
                rows = if rows.is_empty() {
                    r#"<p class="muted" style="padding:16px;margin:0">No sections yet.</p>"#.to_string()
                } else {
                    rows
                },
            )
        }
        Some(sid) => {
            let students = repo::students_in_section(&state.db, sid).await;
            let ids: Vec<String> = students.iter().map(|x| x.id.clone()).collect();
            let marks = repo::register(&state.db, &ids, &day).await;
            let done = taken.contains(sid);
            let rows: String = students
                .iter()
                .map(|st| {
                    let (status, note) = marks.get(&st.id).cloned().unwrap_or_else(|| ("present".into(), String::new()));
                    let radios: String = rules::ATTENDANCE
                        .iter()
                        .map(|(k, l)| format!(r#"<label class="ims-mark ims-{k}"><input type="radio" name="m_{id}" value="{k}"{c}><span>{l}</span></label>"#, id = esc(&st.id), c = if *k == status { " checked" } else { "" }))
                        .collect();
                    format!(
                        r#"<tr><td class="ec-num muted">{roll}</td><td><span class="ims-person">{av}<span><b>{name}</b><small class="muted">{no}</small></span></span></td><td><div class="ims-marks">{radios}</div></td><td><input class="ims-note" name="n_{id}" value="{note}" maxlength="200" placeholder="Note" aria-label="Note for {name}"></td></tr>"#,
                        roll = esc(&st.roll_no),
                        av = avatar(&st.name, &st.photo),
                        name = esc(&st.name),
                        no = esc(&st.admission_no),
                        id = esc(&st.id),
                        note = esc(&note),
                    )
                })
                .collect();
            if students.is_empty() {
                format!(
                    r#"<div class="card padded"><p class="muted" style="margin:0">No active {} in this {}.</p></div>"#,
                    esc(&t.students.to_lowercase()),
                    esc(&t.section.to_lowercase())
                )
            } else {
                format!(
                    r#"<form id="ims-register" method="post" action="{ATTENDANCE}"><input type="hidden" name="section" value="{sid}"><input type="hidden" name="day" value="{day}">
<div class="card ec-table-card rise" style="--i:3"><div class="ec-bulk-bar"><b>{label}</b><span class="muted">{d} · {state}</span><button class="btn text small" type="button" data-ims-allpresent>All present</button></div>
<table class="ec-table ims-register"><thead><tr><th class="ec-num">Roll</th><th>{student}</th><th>Mark</th><th>Note</th></tr></thead><tbody>{rows}</tbody></table></div>
<p style="margin-top:14px"><button class="btn" type="submit">{ic} Save register</button> <a class="btn text" href="{ATTENDANCE}sheet/?section={sid}&month={month}" target="_blank">{print} Monthly sheet</a></p></form>
<script>document.querySelector('[data-ims-allpresent]')?.addEventListener('click',()=>document.querySelectorAll('.ims-register input[value=present]').forEach(r=>r.checked=true));</script>"#,
                    sid = esc(sid),
                    day = esc(&day),
                    label = esc(&section_label(&programs, &sections, Some(sid), None)),
                    d = date(&day),
                    state = if done { "saved — change and save again" } else { "not taken yet" },
                    student = esc(t.student),
                    ic = svg("check"),
                    print = svg("open"),
                    month = esc(&day[..7]),
                )
            }
        }
    };
    let body = format!("{}{}{picker}{main}", head(&state, &actor, "attendance", None, "").await, flash_banner(&q));
    screen(&actor, "Attendance", body)
}

pub(crate) async fn attendance_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let get = |k: &str| f.iter().find(|(x, _)| x == k).map(|(_, v)| v.clone()).unwrap_or_default();
    let Some(section) = Some(get("section")).filter(|v| is_id(v)) else {
        return flash_to(ATTENDANCE, "error", "Choose a section.");
    };
    let day = rules::date_or_empty(&get("day"));
    if day.is_empty() {
        return flash_to(ATTENDANCE, "error", "Choose a day.");
    }
    if day > today() {
        return flash_to(
            &format!("{ATTENDANCE}?section={section}"),
            "error",
            "A register cannot be taken for a day still to come.",
        );
    }
    let back = format!("{ATTENDANCE}?section={section}&day={day}");
    let students = repo::students_in_section(&state.db, &section).await;
    let marks: Vec<(String, String, String)> = students
        .iter()
        .map(|st| {
            let status = rules::pick(rules::ATTENDANCE, &get(&format!("m_{}", st.id))).to_string();
            let note = vuuut_core::directory::clean(&get(&format!("n_{}", st.id)), 200);
            (st.id.clone(), status, note)
        })
        .collect();
    match repo::save_register(&state.db, Some(&section), &day, &marks).await {
        Ok(n) => {
            let absent = marks.iter().filter(|m| m.1 == "absent").count();
            flash_to(&back, "ok", &format!("Register saved: {n} marked, {absent} absent."))
        }
        Err(_) => flash_to(&back, "error", "That could not be saved."),
    }
}

/// A month's register for a section: one row per student, one column per
/// day, P / A / L / E, with the totals.
pub(crate) async fn attendance_sheet(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = ims_settings(&state);
    let Some(section) = id_of(q.get("section")) else {
        return not_found_page_for(actor.role, &actor.user, "Choose a section.");
    };
    let month = q
        .get("month")
        .filter(|m| rules::valid_date(&format!("{m}-01")))
        .cloned()
        .unwrap_or_else(|| today()[..7].to_string());
    let first = chrono::NaiveDate::parse_from_str(&format!("{month}-01"), "%Y-%m-%d")
        .unwrap_or_else(|_| chrono::Utc::now().date_naive());
    let days: Vec<String> = (0..31)
        .filter_map(|i| first.checked_add_days(chrono::Days::new(i)))
        .filter(|d| d.format("%Y-%m").to_string() == month)
        .map(|d| d.format("%Y-%m-%d").to_string())
        .collect();
    let students = repo::students_in_section(&state.db, &section).await;
    let ids: Vec<String> = students.iter().map(|x| x.id.clone()).collect();
    let mut by_day = Vec::new();
    for d in &days {
        by_day.push(repo::register(&state.db, &ids, d).await);
    }
    let head_cells: String = days.iter().map(|d| format!(r#"<th class="n">{}</th>"#, &d[8..])).collect();
    let rows: String = students
        .iter()
        .map(|st| {
            let mut counts: Vec<(String, i64)> = Vec::new();
            let cells: String = by_day
                .iter()
                .map(|m| match m.get(&st.id) {
                    Some((status, _)) => {
                        match counts.iter_mut().find(|(k, _)| k == status) {
                            Some(c) => c.1 += 1,
                            None => counts.push((status.clone(), 1)),
                        }
                        format!(r#"<td class="n">{}</td>"#, status.chars().next().unwrap_or(' ').to_ascii_uppercase())
                    }
                    None => r#"<td class="n"></td>"#.to_string(),
                })
                .collect();
            let att = rules::attendance(&counts);
            format!(
                r#"<tr><td>{}</td><td>{}</td>{cells}<td class="n"><b>{}%</b></td></tr>"#,
                esc(&st.roll_no),
                esc(&st.name),
                att.rate
            )
        })
        .collect();
    let programs = repo::programs(&state.db).await;
    let sections = repo::sections(&state.db).await;
    let label = section_label(&programs, &sections, Some(&section), None);
    let body = format!(
        r#"<h1>Attendance — {label}</h1><p class="muted">{month} · P present · A absent · L late · E excused</p><table class="tight"><thead><tr><th>Roll</th><th>Name</th>{head_cells}<th class="n">%</th></tr></thead><tbody>{rows}</tbody></table>"#,
        label = esc(&label),
        month = esc(&first.format("%B %Y").to_string()),
    );
    printable(&s, &format!("Attendance — {label}"), &body)
}
