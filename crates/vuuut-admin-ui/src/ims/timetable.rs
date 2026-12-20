//! The weekly timetable of a section: periods by day, with the subject, the
//! teacher and the room. A period that overlaps another of the same
//! section, teacher or room is refused, naming the clash.

use super::*;

const TIMETABLE: &str = "/vuuut/ims/timetable/";

pub(crate) async fn timetable_page(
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
    let section = id_of(q.get("section"))
        .filter(|id| sections.iter().any(|x| &x.id == id))
        .or_else(|| sections.first().map(|x| x.id.clone()));
    let picker = format!(
        r#"<form class="ims-filters rise" style="--i:2" method="get" action="{TIMETABLE}">{}<button class="btn tonal" type="submit">Show</button>{print}</form>"#,
        select(
            "section",
            t.section,
            &section_options(&programs, &sections),
            section.as_deref().unwrap_or(""),
            None,
            true
        ),
        print = section
            .as_deref()
            .map(|id| format!(
                r#"<a class="btn text" target="_blank" href="{TIMETABLE}print/?section={}">{} Print</a>"#,
                esc(id),
                svg("open")
            ))
            .unwrap_or_default(),
    );
    let Some(section) = section else {
        let body = format!(
            r#"{}{}<div class="card padded"><p class="muted" style="margin:0">Add {} in <a href="/vuuut/ims/academics/#sections">Academics</a> first.</p></div>"#,
            head(&state, &actor, "timetable", None, "").await,
            flash_banner(&q),
            esc(&t.sections.to_lowercase())
        );
        return screen(&actor, "Timetable", body);
    };
    let periods = repo::timetable(&state.db, &section).await;
    let subjects = repo::subjects(&state.db).await;
    let staff = repo::staff(&state.db).await;
    let sec = sections.iter().find(|x| x.id == section).cloned().unwrap_or_default();
    let grid = grid(&s, &periods, &subjects, &staff, true);
    let program_subjects: Vec<(String, String)> = subjects
        .iter()
        .filter(|x| x.program_id.is_none() || x.program_id.as_deref() == Some(sec.program_id.as_str()))
        .map(|x| (x.id.clone(), if x.code.is_empty() { x.name.clone() } else { format!("{} — {}", x.code, x.name) }))
        .collect();
    // the school week first, then any day off (a Saturday club, say)
    let days: Vec<(String, String)> = s
        .week_order()
        .into_iter()
        .map(|n| {
            (
                n.to_string(),
                if s.is_school_day(n) {
                    rules::day_name(n).to_string()
                } else {
                    format!("{} (day off)", rules::day_name(n))
                },
            )
        })
        .collect();
    let body = format!(
        r#"{head}{banner}{picker}
<div class="card padded rise" style="--i:3">{grid}</div>
<div class="section">Add a period</div><div class="card padded"><form method="post" action="{TIMETABLE}add/" class="ims-inline"><input type="hidden" name="section" value="{sid}">{day}{starts}{ends}{subject}{teacher}{room}<button class="btn tonal" type="submit">{add} Add</button></form>
<p class="muted" style="margin:8px 0 0">The teacher defaults to the {subject_l}'s; the room to the {section_l}'s.</p></div>"#,
        head = head(&state, &actor, "timetable", None, "").await,
        banner = flash_banner(&q),
        sid = esc(&section),
        day = select(
            "day",
            "Day",
            &days,
            &q.get("day").cloned().unwrap_or_else(|| s.school_days().first().copied().unwrap_or(1).to_string()),
            None,
            true
        ),
        starts = input(
            "starts",
            "Starts",
            q.get("starts").map(String::as_str).unwrap_or("09:00"),
            r#" type="time" required"#
        ),
        ends = input("ends", "Ends", q.get("ends").map(String::as_str).unwrap_or("09:45"), r#" type="time" required"#),
        subject = select("subject", t.subject, &program_subjects, "", Some("— (break, assembly…)"), false),
        teacher = select("teacher", t.staff, &staff_options(&staff), "", Some("Default"), false),
        room = input("room", "Room", "", r#" maxlength="40""#),
        add = svg("add"),
        subject_l = esc(&t.subject.to_lowercase()),
        section_l = esc(&t.section.to_lowercase()),
    );
    screen(&actor, "Timetable", body)
}

/// The week as columns of days. With `actions`, each period has a remove
/// button (the admin); without, it is the printable / portal view.
pub(crate) fn grid(
    s: &Settings,
    periods: &[repo::Period],
    subjects: &[repo::Subject],
    staff: &[repo::Staff],
    actions: bool,
) -> String {
    // The school week in its own order; a day off shows only when something is on it.
    let used: Vec<i64> =
        s.week_order().into_iter().filter(|d| s.is_school_day(*d) || periods.iter().any(|p| p.day == *d)).collect();
    let cols: String = used
        .iter()
        .map(|d| {
            let cells: String = periods
                .iter()
                .filter(|p| p.day == *d)
                .map(|p| {
                    let sub = p.subject_id.as_deref().and_then(|i| subjects.iter().find(|x| x.id == i));
                    let teacher = p.teacher_id.as_deref().and_then(|i| staff.iter().find(|x| x.id == i)).map(|x| x.name.as_str()).unwrap_or("");
                    format!(
                        r#"<div class="ims-period" style="--h:{h}"><b>{name}</b><span>{a}–{b}</span><small>{teacher}{room}</small>{rm}</div>"#,
                        h = sub.map(|x| rules::hue(&x.name)).unwrap_or(210),
                        name = esc(sub.map(|x| x.name.as_str()).unwrap_or("Break")),
                        a = esc(&p.starts),
                        b = esc(&p.ends),
                        teacher = esc(teacher),
                        room = if p.room.is_empty() { String::new() } else { format!(" · {}", esc(&p.room)) },
                        rm = if actions { format!(r#"<form method="post" action="{TIMETABLE}{}/delete/?section={}"><button class="ims-x" type="submit" aria-label="Remove">×</button></form>"#, esc(&p.id), esc(&p.section_id)) } else { String::new() },
                    )
                })
                .collect();
            format!(r#"<div class="ims-day-col"><h4>{}</h4>{}</div>"#, rules::day_name(*d), if cells.is_empty() { r#"<p class="muted">—</p>"#.to_string() } else { cells })
        })
        .collect();
    format!(r#"<div class="ims-week">{cols}</div>"#)
}

pub(crate) async fn timetable_print(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = ims_settings(&state);
    let programs = repo::programs(&state.db).await;
    let sections = repo::sections(&state.db).await;
    let Some(section) = id_of(q.get("section")).filter(|id| sections.iter().any(|x| &x.id == id)) else {
        return not_found_page_for(actor.role, &actor.user, "Choose a section.");
    };
    let periods = repo::timetable(&state.db, &section).await;
    let label = section_label(&programs, &sections, Some(&section), None);
    let body = format!(
        "<h1>Timetable — {}</h1>{}",
        esc(&label),
        grid(&s, &periods, &repo::subjects(&state.db).await, &repo::staff(&state.db).await, false)
    );
    printable(&s, &format!("Timetable — {label}"), &body)
}

pub(crate) async fn period_add(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let Some(section_id) = id_of(f.get("section")) else {
        return flash_to(TIMETABLE, "error", "Choose a section.");
    };
    let get = |k: &str| f.get(k).cloned().unwrap_or_default();
    let back_q = |extra: &str| format!("{TIMETABLE}?section={section_id}{extra}");
    let Some(sec) = repo::find_section(&state.db, &section_id).await else {
        return flash_to(TIMETABLE, "error", "That section could not be found.");
    };
    let day = get("day").parse::<i64>().unwrap_or(0);
    if !(1..=7).contains(&day) {
        return flash_to(&back_q(""), "error", "Choose a day.");
    }
    let (starts, ends) = (get("starts"), get("ends"));
    if !rules::valid_time(&starts) || !rules::valid_time(&ends) || ends <= starts {
        return flash_to(&back_q(""), "error", "Give a start and an end time, the end after the start.");
    }
    let subject = match id_of(f.get("subject")) {
        Some(id) => repo::find_subject(&state.db, &id).await,
        None => None,
    };
    let teacher = id_of(f.get("teacher")).or_else(|| subject.as_ref().and_then(|x| x.teacher_id.clone()));
    let room = {
        let r = vuuut_core::directory::clean(&get("room"), 40);
        if r.is_empty() {
            sec.room.clone()
        } else {
            r
        }
    };
    let p = repo::Period {
        section_id: section_id.clone(),
        day,
        starts: starts.clone(),
        ends: ends.clone(),
        subject_id: subject.map(|x| x.id),
        teacher_id: teacher,
        room,
        ..Default::default()
    };
    let next = format!("&day={day}&starts={ends}");
    let clashes = repo::clashes(&state.db, &p).await;
    if let Some(c) = clashes.first() {
        let programs = repo::programs(&state.db).await;
        let sections = repo::sections(&state.db).await;
        let why = if c.section_id == p.section_id {
            "this section already has a period then".to_string()
        } else if c.teacher_id.is_some() && c.teacher_id == p.teacher_id {
            format!("the teacher is with {} then", section_label(&programs, &sections, Some(&c.section_id), None))
        } else {
            format!(
                "room {} is used by {} then",
                p.room,
                section_label(&programs, &sections, Some(&c.section_id), None)
            )
        };
        return flash_to(
            &back_q(&format!("&day={day}&starts={starts}&ends={ends}")),
            "error",
            &format!("That clashes: {why} ({}–{}).", c.starts, c.ends),
        );
    }
    match repo::add_period(&state.db, &p).await {
        Ok(_) => flash_to(&back_q(&next), "ok", "Period added."),
        Err(_) => flash_to(&back_q(""), "error", "That could not be saved."),
    }
}

pub(crate) async fn period_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let back = match id_of(q.get("section")) {
        Some(s) => format!("{TIMETABLE}?section={s}"),
        None => TIMETABLE.to_string(),
    };
    if is_id(&id) && repo::delete_period(&state.db, &id).await.is_ok() {
        return flash_to(&back, "ok", "Period removed.");
    }
    flash_to(&back, "error", "That could not be removed.")
}
