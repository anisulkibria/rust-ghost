//! Exams and results: exams per session (term tests, finals, semesters),
//! marks entered per section and subject, the tabulation sheet with
//! totals, grades and positions, and publishing — once an exam is
//! published its results show in the portal and the public lookup.

use super::*;

const EXAMS: &str = "/vuuut/ims/exams/";

pub(crate) async fn exams_page(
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
    let exams = repo::exams(&state.db).await;
    let programs = repo::programs(&state.db).await;
    let sessions = repo::sessions(&state.db).await;
    let edit = exams.iter().find(|e| Some(&e.id) == q.get("edit")).cloned();
    let rows: String = exams
        .iter()
        .map(|e| format!(
            r#"<tr><td><a href="{EXAMS}{id}/"><b>{n}</b></a><br><small class="muted">{term}{sess}</small></td><td>{prog}</td><td>{when}</td><td class="ec-num">{max}</td><td>{pubc}</td></tr>"#,
            id = esc(&e.id), n = esc(&e.name), term = esc(&e.term),
            sess = e.session_id.as_deref().and_then(|i| sessions.iter().find(|x| x.id == i)).map(|x| format!(" · {}", esc(&x.name))).unwrap_or_default(),
            prog = esc(&e.program_id.as_deref().and_then(|i| programs.iter().find(|p| p.id == i)).map(|p| p.name.clone()).unwrap_or_else(|| "All".into())),
            when = esc(&rules::date_range(&e.starts_on, &e.ends_on)), max = e.max_marks,
            pubc = if e.is_published() { chip("published", "Published") } else { chip("draft", "Draft") }))
        .collect();
    let e = edit.clone().unwrap_or(repo::Exam {
        max_marks: 100,
        weight: 100,
        session_id: sessions.iter().find(|x| x.current()).map(|x| x.id.clone()),
        ..Default::default()
    });
    let form = format!(
        r#"<form method="post" action="{EXAMS}" class="ims-inline">{id}{name}{term}{prog}{sess}{a}{b}{max}<button class="btn tonal" type="submit">{label}</button></form>"#,
        id = if e.id.is_empty() {
            String::new()
        } else {
            format!(r#"<input type="hidden" name="id" value="{}">"#, esc(&e.id))
        },
        name = input("name", "Name (Half-yearly, Final, Midterm)", &e.name, r#" required maxlength="120""#),
        term = input("term", &format!("{} (Term 1, Semester 2)", t.term), &e.term, r#" maxlength="60""#),
        prog = select(
            "program",
            t.program,
            &program_options(&programs),
            e.program_id.as_deref().unwrap_or(""),
            Some("All"),
            false
        ),
        sess = select(
            "session",
            t.session,
            &session_options(&sessions),
            e.session_id.as_deref().unwrap_or(""),
            Some("—"),
            false
        ),
        a = input("starts_on", "Starts", &e.starts_on, r#" type="date""#),
        b = input("ends_on", "Ends", &e.ends_on, r#" type="date""#),
        max = input(
            "max_marks",
            "Full marks per subject",
            &e.max_marks.to_string(),
            r#" type="number" min="1" max="1000" required"#
        ),
        label = if e.id.is_empty() { "Add exam" } else { "Save" },
    );
    let body = format!(
        r#"{head}{banner}<div class="card ec-table-card rise" style="--i:2">{table}<div class="ims-inline-wrap">{form}</div></div>"#,
        head = head(&state, &actor, "exams", None, "").await,
        banner = flash_banner(&q),
        table = if rows.is_empty() {
            r#"<p class="muted" style="padding:16px;margin:0">No exams yet.</p>"#.to_string()
        } else {
            format!(
                r#"<table class="ec-table"><thead><tr><th>Exam</th><th>{}</th><th>Dates</th><th class="ec-num">Full marks</th><th></th></tr></thead><tbody>{rows}</tbody></table>"#,
                esc(t.program)
            )
        },
    );
    screen(&actor, "Exams & results", body)
}

pub(crate) async fn exam_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let get = |k: &str| f.get(k).cloned().unwrap_or_default();
    let name = vuuut_core::directory::clean(&get("name"), 120);
    if name.is_empty() {
        return flash_to(EXAMS, "error", "Name the exam.");
    }
    let id = id_of(f.get("id"));
    let published = match &id {
        Some(i) => repo::find_exam(&state.db, i).await.map(|e| e.published).unwrap_or(0),
        None => 0,
    };
    let e = repo::Exam {
        name,
        session_id: id_of(f.get("session")),
        program_id: id_of(f.get("program")),
        term: vuuut_core::directory::clean(&get("term"), 60),
        starts_on: rules::date_or_empty(&get("starts_on")),
        ends_on: rules::date_or_empty(&get("ends_on")),
        max_marks: get("max_marks").trim().parse::<i64>().unwrap_or(100).clamp(1, 1000),
        weight: 100,
        published,
        ..Default::default()
    };
    match repo::save_exam(&state.db, id.as_deref(), &e).await {
        Ok(id) => flash_to(&format!("{EXAMS}{id}/"), "ok", "Saved. Choose a section and subject to enter marks."),
        Err(_) => flash_to(EXAMS, "error", "That could not be saved."),
    }
}

pub(crate) async fn exam_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(exam) = (if is_id(&id) { repo::find_exam(&state.db, &id).await } else { None }) else {
        return not_found_page_for(actor.role, &actor.user, "That exam could not be found.");
    };
    let s = ims_settings(&state);
    let t = s.terms();
    let programs = repo::programs(&state.db).await;
    let all_sections = repo::sections(&state.db).await;
    let sections: Vec<repo::Section> = all_sections
        .iter()
        .filter(|x| exam.program_id.is_none() || exam.program_id.as_deref() == Some(x.program_id.as_str()))
        .cloned()
        .collect();
    let section = id_of(q.get("section"))
        .filter(|i| sections.iter().any(|x| &x.id == i))
        .or_else(|| sections.first().map(|x| x.id.clone()));
    let subjects_all = repo::subjects(&state.db).await;
    let sec = section.as_deref().and_then(|i| sections.iter().find(|x| x.id == i));
    let subjects: Vec<repo::Subject> = subjects_all
        .iter()
        .filter(|x| {
            x.program_id.is_none() || sec.is_some_and(|sec| x.program_id.as_deref() == Some(sec.program_id.as_str()))
        })
        .cloned()
        .collect();
    let subject = id_of(q.get("subject")).filter(|i| subjects.iter().any(|x| &x.id == i));
    let view = q.get("view").map(String::as_str).unwrap_or(if subject.is_some() { "marks" } else { "results" });
    let scores = repo::scores_for_exam(&state.db, &exam.id).await;
    let students = match &section {
        Some(sid) => repo::students_in_section(&state.db, sid).await,
        None => Vec::new(),
    };

    let picker = format!(
        r#"<form class="ims-filters rise" style="--i:2" method="get" action="{EXAMS}{id}/">{sec}{sub}<button class="btn tonal" type="submit">{ic} Enter marks</button><button class="btn text" type="submit" name="view" value="results">Results sheet</button></form>"#,
        id = esc(&exam.id),
        sec = select(
            "section",
            t.section,
            &section_options(&programs, &sections),
            section.as_deref().unwrap_or(""),
            None,
            true
        ),
        sub = select(
            "subject",
            t.subject,
            &subjects.iter().map(|x| (x.id.clone(), x.name.clone())).collect::<Vec<_>>(),
            subject.as_deref().unwrap_or(""),
            Some("—"),
            false
        ),
        ic = svg("edit"),
    );

    let main = if view == "marks" && subject.is_some() && section.is_some() {
        let subject_id = subject.clone().unwrap_or_default();
        let rows: String = students
            .iter()
            .map(|st| {
                let sc = scores.iter().find(|x| x.student_id == st.id && x.subject_id == subject_id);
                format!(
                    r#"<tr><td class="ec-num muted">{roll}</td><td><b>{name}</b> <small class="muted">{no}</small></td><td><input class="ims-score" name="s_{id}" value="{v}" inputmode="decimal" aria-label="Score for {name}"> <small class="muted">/ {max}</small></td><td><label class="ims-check"><input type="checkbox" name="a_{id}" value="1"{ab}> Absent</label></td><td><input class="ims-note" name="r_{id}" value="{remark}" maxlength="120" placeholder="Remark"></td></tr>"#,
                    roll = esc(&st.roll_no),
                    name = esc(&st.name),
                    no = esc(&st.admission_no),
                    id = esc(&st.id),
                    v = sc.filter(|x| x.absent == 0).map(|x| rules::score_label(x.score)).unwrap_or_default(),
                    max = exam.max_marks,
                    ab = if sc.is_some_and(|x| x.absent != 0) { " checked" } else { "" },
                    remark = esc(sc.map(|x| x.remark.as_str()).unwrap_or("")),
                )
            })
            .collect();
        format!(
            r#"<form method="post" action="{EXAMS}{eid}/marks/"><input type="hidden" name="section" value="{sid}"><input type="hidden" name="subject" value="{subid}">
<div class="card ec-table-card"><div class="ec-bulk-bar"><b>{sub_name}</b><span class="muted">{sec_label} · out of {max}. Leave a score blank to clear it.</span></div>
<table class="ec-table"><thead><tr><th class="ec-num">Roll</th><th>{student}</th><th>Score</th><th></th><th>Remark</th></tr></thead><tbody>{rows}</tbody></table></div>
<p style="margin-top:14px"><button class="btn" type="submit">{ic} Save marks</button></p></form>"#,
            eid = esc(&exam.id),
            sid = esc(section.as_deref().unwrap_or("")),
            subid = esc(&subject_id),
            sub_name = esc(&subjects.iter().find(|x| x.id == subject_id).map(|x| x.name.clone()).unwrap_or_default()),
            sec_label = esc(&section_label(&programs, &all_sections, section.as_deref(), None)),
            max = exam.max_marks,
            student = esc(t.student),
            ic = svg("check"),
        )
    } else {
        // tabulation: students × subjects with total, %, grade, GPA, position
        let scale = repo::scale(&state.db, s.kind).await;
        let used: Vec<&repo::Subject> = subjects
            .iter()
            .filter(|x| {
                scores.iter().any(|sc| sc.subject_id == x.id && students.iter().any(|st| st.id == sc.student_id))
            })
            .collect();
        let mut table: Vec<(&repo::Student, Vec<String>, rules::Summary)> = students
            .iter()
            .map(|st| {
                let mut lines = Vec::new();
                let cells: Vec<String> = used
                    .iter()
                    .map(|sub| match scores.iter().find(|x| x.student_id == st.id && x.subject_id == sub.id) {
                        Some(x) => {
                            lines.push(rules::Line {
                                score: x.score,
                                max: exam.max_marks,
                                absent: x.absent != 0,
                                credits: sub.credits.max(1),
                            });
                            if x.absent != 0 {
                                "Ab".into()
                            } else {
                                rules::score_label(x.score)
                            }
                        }
                        None => "—".into(),
                    })
                    .collect();
                (st, cells, rules::summarise(&lines, &scale, s.pass_percent))
            })
            .collect();
        let mut order: Vec<usize> = (0..table.len()).collect();
        order.sort_by(|a, b| table[*b].2.total.partial_cmp(&table[*a].2.total).unwrap_or(std::cmp::Ordering::Equal));
        let mut rank = vec![0usize; table.len()];
        for (pos, i) in order.iter().enumerate() {
            rank[*i] = if pos > 0 && table[order[pos - 1]].2.total == table[*i].2.total {
                rank[order[pos - 1]]
            } else {
                pos + 1
            };
        }
        let head_cells: String = used
            .iter()
            .map(|x| {
                format!(
                    r#"<th class="ec-num" title="{}">{}</th>"#,
                    esc(&x.name),
                    esc(if x.code.is_empty() { &x.name } else { &x.code })
                )
            })
            .collect();
        let passed = table.iter().filter(|r| r.2.passed && r.2.subjects > 0).count();
        let sat = table.iter().filter(|r| r.2.subjects > 0).count();
        table.sort_by_key(|r| r.0.roll_no.parse::<i64>().unwrap_or(i64::MAX));
        let rows: String = table
            .iter()
            .map(|(st, cells, sum)| {
                let i = students.iter().position(|x| x.id == st.id).unwrap_or(0);
                let pos = order.iter().position(|o| *o == i).map(|_| rank[i]).unwrap_or(0);
                format!(
                    r#"<tr><td class="ec-num muted">{roll}</td><td><a href="/vuuut/ims/students/{id}/">{name}</a></td>{cells}<td class="ec-num"><b>{total}</b></td><td class="ec-num">{pct}%</td><td><b>{grade}</b></td><td class="ec-num">{gpa}</td><td>{res}</td><td class="ec-num">{pos}</td><td><a class="btn text small" target="_blank" href="/vuuut/ims/students/{id}/report/{eid}/">Card</a></td></tr>"#,
                    roll = esc(&st.roll_no),
                    id = esc(&st.id),
                    name = esc(&st.name),
                    cells = cells.iter().map(|c| format!(r#"<td class="ec-num">{}</td>"#, esc(c))).collect::<String>(),
                    total = rules::score_label(sum.total),
                    pct = sum.percent,
                    grade = esc(&sum.grade),
                    gpa = sum.gpa,
                    res = if sum.subjects == 0 { String::new() } else if sum.passed { chip("published", "Pass") } else { chip("error", &format!("{} failed", sum.failed)) },
                    pos = if sum.subjects == 0 { String::new() } else { pos.to_string() },
                    eid = esc(&exam.id),
                )
            })
            .collect();
        format!(
            r#"<div class="dr-tiles">{a}{b}{c}</div><div class="card ec-table-card ims-scroll"><table class="ec-table"><thead><tr><th class="ec-num">Roll</th><th>{student}</th>{head_cells}<th class="ec-num">Total</th><th class="ec-num">%</th><th>Grade</th><th class="ec-num">GPA</th><th>Result</th><th class="ec-num">Pos.</th><th></th></tr></thead><tbody>{rows}</tbody></table></div>
<p style="margin-top:10px"><a class="btn text" href="{EXAMS}{eid}/results.csv?section={sid}">{dl} Export CSV</a></p>"#,
            a = tile("Sat", &sat.to_string(), &format!("of {}", students.len()), None, "group", "blue"),
            b = tile(
                "Passed",
                &passed.to_string(),
                &(passed * 100).checked_div(sat).map(|p| format!("{p}%")).unwrap_or_else(|| "—".into()),
                None,
                "check",
                "green"
            ),
            c = tile(t.subjects, &used.len().to_string(), "with marks", None, "list", "purple"),
            student = esc(t.student),
            eid = esc(&exam.id),
            sid = esc(section.as_deref().unwrap_or("")),
            dl = svg("import"),
        )
    };

    let actions = format!(
        r#"<a class="btn text" href="{EXAMS}?edit={id}">{edit} Edit</a><form method="post" action="{EXAMS}{id}/publish/" style="display:inline"><input type="hidden" name="published" value="{next}"><button class="btn{cls}" type="submit">{label}</button></form>"#,
        id = esc(&exam.id),
        edit = svg("edit"),
        next = if exam.is_published() { "0" } else { "1" },
        cls = if exam.is_published() { " tonal" } else { "" },
        label = if exam.is_published() { "Unpublish results" } else { "Publish results" },
    );
    let body = format!(
        r#"{head}{banner}<div class="ims-exam-head"><h2>{name}</h2><p class="muted">{term} {when} · full marks {max} · {status}</p></div>{picker}{main}
<form method="post" action="{EXAMS}{id}/delete/" style="margin-top:18px" data-confirm="Delete {name}|Every mark entered for it is deleted too."><button class="btn tonal danger small" type="submit">{del} Delete exam</button></form>"#,
        head = crate::tools::tool_head_back("ims", EXAMS, None, &actions),
        banner = flash_banner(&q),
        name = esc(&exam.name),
        term = esc(&exam.term),
        when = esc(&rules::date_range(&exam.starts_on, &exam.ends_on)),
        max = exam.max_marks,
        status = if exam.is_published() { chip("published", "Published") } else { chip("draft", "Not published") },
        id = esc(&exam.id),
        del = svg("delete"),
    );
    screen(&actor, &exam.name, body)
}

pub(crate) async fn marks_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let Some(exam) = (if is_id(&id) { repo::find_exam(&state.db, &id).await } else { None }) else {
        return flash_to(EXAMS, "error", "That exam could not be found.");
    };
    let get = |k: &str| f.iter().find(|(x, _)| x == k).map(|(_, v)| v.clone()).unwrap_or_default();
    let (section, subject) = (get("section"), get("subject"));
    if !is_id(&section) || !is_id(&subject) {
        return flash_to(&format!("{EXAMS}{id}/"), "error", "Choose a section and a subject.");
    }
    let back = format!("{EXAMS}{id}/?section={section}&subject={subject}");
    let students = repo::students_in_section(&state.db, &section).await;
    let mut rows = Vec::new();
    for st in &students {
        let raw = get(&format!("s_{}", st.id));
        let absent = get(&format!("a_{}", st.id)) == "1";
        let score = if raw.trim().is_empty() || absent {
            None
        } else {
            match rules::parse_score(&raw, exam.max_marks) {
                Some(v) => Some(v),
                None => {
                    return flash_to(
                        &back,
                        "error",
                        &format!("{}'s score must be a number from 0 to {}.", st.name, exam.max_marks),
                    )
                }
            }
        };
        rows.push((st.id.clone(), score, absent, vuuut_core::directory::clean(&get(&format!("r_{}", st.id)), 120)));
    }
    match repo::save_scores(&state.db, &exam.id, &subject, &rows).await {
        Ok(n) => flash_to(&back, "ok", &format!("Saved {n} {}.", if n == 1 { "mark" } else { "marks" })),
        Err(_) => flash_to(&back, "error", "That could not be saved."),
    }
}

pub(crate) async fn exam_publish(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let back = format!("{EXAMS}{id}/");
    let on = f.get("published").is_some_and(|v| v == "1");
    if is_id(&id) && repo::set_exam_published(&state.db, &id, on).await.is_ok() {
        return flash_to(
            &back,
            "ok",
            if on {
                "Results published: they show in the portal and the result lookup."
            } else {
                "Results unpublished."
            },
        );
    }
    flash_to(&back, "error", "That could not be changed.")
}

pub(crate) async fn exam_delete(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if is_id(&id) && repo::delete_exam(&state.db, &id).await.is_ok() {
        return flash_to(EXAMS, "ok", "Exam deleted.");
    }
    flash_to(EXAMS, "error", "That could not be deleted.")
}

pub(crate) async fn results_csv(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, false).await {
        return r;
    }
    let Some(exam) = (if is_id(&id) { repo::find_exam(&state.db, &id).await } else { None }) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let s = ims_settings(&state);
    let scale = repo::scale(&state.db, s.kind).await;
    let scores = repo::scores_for_exam(&state.db, &exam.id).await;
    let subjects = repo::subjects(&state.db).await;
    let students = match id_of(q.get("section")) {
        Some(sid) => repo::students_in_section(&state.db, &sid).await,
        None => {
            repo::browse_students(
                &state.db,
                &repo::StudentQuery { limit: 5000, status: Some("active"), ..Default::default() },
            )
            .await
            .0
        }
    };
    let used: Vec<&repo::Subject> = subjects.iter().filter(|x| scores.iter().any(|sc| sc.subject_id == x.id)).collect();
    let mut out = format!(
        "Admission no,Roll no,Name,{},Total,Percent,Grade,GPA,Result\n",
        used.iter().map(|x| csv(&x.name)).collect::<Vec<_>>().join(",")
    );
    for st in &students {
        let mut lines = Vec::new();
        let cells: Vec<String> = used
            .iter()
            .map(|sub| match scores.iter().find(|x| x.student_id == st.id && x.subject_id == sub.id) {
                Some(x) => {
                    lines.push(rules::Line {
                        score: x.score,
                        max: exam.max_marks,
                        absent: x.absent != 0,
                        credits: sub.credits.max(1),
                    });
                    if x.absent != 0 {
                        "Ab".into()
                    } else {
                        rules::score_label(x.score)
                    }
                }
                None => String::new(),
            })
            .collect();
        if lines.is_empty() {
            continue;
        }
        let sum = rules::summarise(&lines, &scale, s.pass_percent);
        let mut row = vec![csv(&st.admission_no), csv(&st.roll_no), csv(&st.name)];
        row.extend(cells.iter().map(|c| csv(c)));
        row.extend([
            rules::score_label(sum.total),
            sum.percent.to_string(),
            csv(&sum.grade),
            sum.gpa.to_string(),
            (if sum.passed { "Pass" } else { "Fail" }).to_string(),
        ]);
        out.push_str(&row.join(","));
        out.push('\n');
    }
    csv_response(&format!("results-{}", vuuut_core::directory::slugify(&exam.name)), out)
}
