//! "Load a sample institute": a made-up school, college or university with
//! departments, programs, sections, subjects, staff, about a hundred
//! students with guardians, a week of timetable, two weeks of attendance, a
//! published exam with marks, fee plans with invoices and payments,
//! notices, the academic calendar and a few applications — so every screen
//! and the public site can be seen working. Every address is at
//! `example.com` and nobody is ever emailed.

use super::*;

/// What the loader made.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Loaded {
    pub students: usize,
    pub staff: usize,
    pub programs: usize,
}

const FIRST: &[&str] = &[
    "Aisha", "Rafi", "Nadia", "Tanvir", "Maya", "Arif", "Leila", "Samir", "Zara", "Imran", "Priya", "Daniel", "Sofia", "Omar", "Hana", "Lucas",
    "Ruhi", "Farhan", "Emma", "Kabir", "Noor", "Yusuf", "Ira", "Adnan", "Mina", "Theo", "Sara", "Ayaan", "Lina", "Rohan", "Tara", "Ishaan",
];
const LAST: &[&str] = &["Rahman", "Chowdhury", "Ahmed", "Hossain", "Karim", "Sen", "Das", "Islam", "Khan", "Roy", "Patel", "Martin", "Silva", "Haque", "Bose", "Mirza"];

/// A small, repeatable random sequence, so the sample is the same each time.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n.max(1)
    }
}

struct Plan {
    name: &'static str,
    tagline: &'static str,
    about: &'static str,
    head: (&'static str, &'static str, &'static str),
    /// name, kind, summary
    departments: &'static [(&'static str, &'static str, &'static str)],
    /// name, code, department index, level, duration, summary, fee label, sections
    programs: &'static [(&'static str, &'static str, usize, &'static str, &'static str, &'static str, &'static str, &'static [&'static str])],
    /// name, code, department index, credits
    subjects: &'static [(&'static str, &'static str, usize, i64)],
    /// name, designation, department index
    staff: &'static [(&'static str, &'static str, usize)],
    per_section: usize,
    fee: (&'static str, i64, &'static str),
    exam: (&'static str, &'static str, i64),
}

const SCHOOL: Plan = Plan {
    name: "Greenfield Model School",
    tagline: "Learning to think, growing to lead",
    about: "Greenfield Model School has taught children from Grade 6 to Grade 10 since 1998. Small classes, well-equipped science labs, a library of twelve thousand books and a strong tradition in debate, football and music.\n\nWe follow the national curriculum with an English-medium stream, and every child has a class teacher who knows them and their family.",
    head: ("Dr. Farzana Haque", "Principal", "Every child who walks through our gate brings something the world needs. Our job is to help them find it — with patience, high expectations and a lot of encouragement."),
    departments: &[
        ("Science & Mathematics", "department", "Physics, chemistry, biology and mathematics, with three labs."),
        ("Languages", "department", "English and Bangla language and literature."),
        ("Humanities & Arts", "department", "History, geography, civics, art and music."),
        ("Administration", "office", "Admissions, accounts and the front office."),
    ],
    programs: &[
        ("Grade 6", "G6", 0, "Junior secondary", "1 year", "The first year of secondary school.", "৳3,500 a month", &["A", "B"]),
        ("Grade 7", "G7", 0, "Junior secondary", "1 year", "Building strong foundations in every subject.", "৳3,500 a month", &["A", "B"]),
        ("Grade 8", "G8", 0, "Junior secondary", "1 year", "Ends with the junior certificate examination.", "৳3,800 a month", &["A", "B"]),
        ("Grade 9", "G9", 0, "Secondary", "1 year", "Science, business and humanities groups begin.", "৳4,200 a month", &["Science", "Business"]),
        ("Grade 10", "G10", 0, "Secondary", "1 year", "Preparation for the secondary certificate.", "৳4,200 a month", &["Science", "Business"]),
    ],
    subjects: &[("English", "ENG", 1, 0), ("Mathematics", "MATH", 0, 0), ("General Science", "SCI", 0, 0), ("Bangla", "BAN", 1, 0), ("Social Studies", "SOC", 2, 0), ("ICT", "ICT", 0, 0)],
    staff: &[
        ("Mahmud Hasan", "Vice Principal", 3), ("Shirin Akter", "Senior Teacher, Mathematics", 0), ("Ravi Menon", "Teacher, Physics", 0),
        ("Nusrat Jahan", "Teacher, Biology", 0), ("Helen Brooks", "Head of English", 1), ("Abdul Karim", "Teacher, Bangla", 1),
        ("Tania Sultana", "Teacher, Social Studies", 2), ("Kamal Uddin", "Teacher, ICT", 0), ("Rina Das", "Art & Music", 2), ("Jamal Ahmed", "Accounts Officer", 3),
    ],
    per_section: 10,
    fee: ("Tuition", 350_000, "monthly"),
    exam: ("Half-yearly Examination", "Term 1", 100),
};

const COLLEGE: Plan = Plan {
    name: "Riverside College",
    tagline: "Where the next step begins",
    about: "Riverside College prepares students for university and work with two-year higher-secondary programmes in science, business studies and humanities.\n\nOur graduates go on to the country's leading universities, and our alumni network spans medicine, engineering, law and the arts.",
    head: ("Prof. Anwar Hossain", "Principal", "College is where you choose who you will become. We will challenge you, support you and expect a great deal — because we know what you are capable of."),
    departments: &[
        ("Science", "department", "Physics, chemistry, biology, higher mathematics."),
        ("Business Studies", "department", "Accounting, finance, management and marketing."),
        ("Humanities", "department", "Economics, history, logic and civics."),
        ("Languages", "department", "English and Bangla for every group."),
    ],
    programs: &[
        ("HSC Science", "SCI", 0, "Higher secondary", "2 years", "For future doctors, engineers and scientists.", "৳5,500 a month", &["First year", "Second year"]),
        ("HSC Business Studies", "BUS", 1, "Higher secondary", "2 years", "Accounting, finance and management.", "৳4,800 a month", &["First year", "Second year"]),
        ("HSC Humanities", "HUM", 2, "Higher secondary", "2 years", "Economics, history and civics.", "৳4,500 a month", &["First year", "Second year"]),
    ],
    subjects: &[("English", "ENG", 3, 0), ("Bangla", "BAN", 3, 0), ("Physics", "PHY", 0, 0), ("Chemistry", "CHEM", 0, 0), ("Accounting", "ACC", 1, 0), ("Economics", "ECON", 2, 0), ("ICT", "ICT", 0, 0)],
    staff: &[
        ("Dr. Selina Parvin", "Vice Principal", 2), ("Md. Rashed Khan", "Head of Science", 0), ("Ananya Sen", "Lecturer, Chemistry", 0),
        ("Tariq Aziz", "Lecturer, Physics", 0), ("Monira Begum", "Head of Business Studies", 1), ("David Clarke", "Lecturer, English", 3),
        ("Shahnaz Parveen", "Lecturer, Bangla", 3), ("Imtiaz Ali", "Lecturer, Economics", 2), ("Faria Rahman", "Lecturer, ICT", 0),
    ],
    per_section: 12,
    fee: ("Tuition", 500_000, "monthly"),
    exam: ("Test Examination", "Year-end", 100),
};

const UNIVERSITY: Plan = Plan {
    name: "Northbridge University",
    tagline: "Knowledge for a changing world",
    about: "Northbridge University is a research university with three faculties, eleven undergraduate and graduate programmes and more than four thousand students.\n\nWe are known for engineering and computing, a business school with strong industry links, and a growing programme in public health.",
    head: ("Prof. Margaret Okafor", "Vice-Chancellor", "A university is a promise: that curiosity will be taken seriously, that evidence matters, and that what you learn here will be of use to others. Welcome."),
    departments: &[
        ("Faculty of Engineering", "faculty", "Computer science, electrical and civil engineering."),
        ("Faculty of Business", "faculty", "Business administration, finance and economics."),
        ("Faculty of Health Sciences", "faculty", "Public health and nutrition."),
        ("Registrar's Office", "office", "Admissions, records and examinations."),
    ],
    programs: &[
        ("BSc in Computer Science & Engineering", "CSE", 0, "Undergraduate", "4 years", "Software, systems, AI and theory, with a capstone project.", "$2,400 a semester", &["Batch 2026", "Batch 2025"]),
        ("BSc in Electrical Engineering", "EEE", 0, "Undergraduate", "4 years", "Power, electronics and communications.", "$2,300 a semester", &["Batch 2026"]),
        ("Bachelor of Business Administration", "BBA", 1, "Undergraduate", "4 years", "Majors in finance, marketing, HR and supply chain.", "$2,100 a semester", &["Batch 2026", "Batch 2025"]),
        ("Master of Public Health", "MPH", 2, "Postgraduate", "2 years", "Epidemiology, biostatistics and health policy.", "$2,800 a semester", &["Batch 2026"]),
    ],
    subjects: &[("Programming Fundamentals", "CSE101", 0, 3), ("Discrete Mathematics", "MAT201", 0, 3), ("Data Structures", "CSE203", 0, 3), ("Principles of Management", "BUS101", 1, 3), ("Financial Accounting", "ACC101", 1, 3), ("Academic Writing", "ENG102", 3, 2)],
    staff: &[
        ("Prof. Kenji Watanabe", "Dean, Faculty of Engineering", 0), ("Dr. Amina Yusuf", "Associate Professor, CSE", 0), ("Dr. Paulo Mendes", "Assistant Professor, CSE", 0),
        ("Dr. Rehana Kabir", "Professor, EEE", 0), ("Dr. Thomas Reid", "Dean, Faculty of Business", 1), ("Nasrin Sultana", "Lecturer, Accounting", 1),
        ("Dr. Grace Mwangi", "Associate Professor, Public Health", 2), ("Leo Fischer", "Lecturer, English", 3), ("Shafiq Islam", "Registrar", 3),
    ],
    per_section: 12,
    fee: ("Semester tuition", 240_000, "term"),
    exam: ("Midterm Examination", "Spring semester", 100),
};

pub(crate) async fn sample_load(State(state): State<AppState>, headers: HeaderMap, Form(f): Form<HashMap<String, String>>) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    let kind = rules::Kind::from_key(f.get("kind").map(String::as_str).unwrap_or("school"));
    match seed_sample_institute(&state.db, &state.settings, kind).await {
        Ok(Loaded { students: 0, .. }) => flash_to(BASE, "ok", "The institute already has programs; the sample was not loaded."),
        Ok(l) => flash_to(BASE, "ok", &format!("Loaded a sample {}: {} programs, {} staff and {} students, and opened its website.", kind.label().to_lowercase(), l.programs, l.staff, l.students)),
        Err(e) => {
            tracing::error!("ims: loading the sample failed: {}", e.message());
            flash_to(BASE, "error", "The sample could not be loaded.")
        }
    }
}

fn day_offset(days: i64) -> String {
    (chrono::Utc::now() + chrono::Duration::days(days)).format("%Y-%m-%d").to_string()
}

/// `vuuut seed-ims` and the Overview buttons: a sample institute, once —
/// nothing is loaded when the institute already has programs.
pub async fn seed_sample_institute(db: &vuuut_db::Db, settings: &vuuut_db::SettingsCache, kind: rules::Kind) -> vuuut_core::Result<Loaded> {
    if !repo::programs(db).await.is_empty() {
        return Ok(Loaded::default());
    }
    let plan = match kind {
        rules::Kind::School => &SCHOOL,
        rules::Kind::College => &COLLEGE,
        rules::Kind::University => &UNIVERSITY,
    };
    let mut rng = Rng(0x5eed_1ced);
    let year: i32 = chrono::Utc::now().format("%Y").to_string().parse().unwrap_or(2026);
    let session = repo::save_session(db, None, &format!("{year}–{}", (year + 1) % 100), &format!("{year}-01-01"), &format!("{year}-12-31"), true).await?;

    // staff
    let mut staff_ids = Vec::new();
    for (i, (name, desig, dept)) in plan.staff.iter().enumerate() {
        let slug = repo::unique_slug(db, "ims_staff", name, None).await;
        let id = repo::save_staff(db, None, &repo::Staff {
            name: name.to_string(),
            slug,
            designation: desig.to_string(),
            kind: if desig.contains("Officer") || desig.contains("Registrar") { "admin".into() } else { "teaching".into() },
            email: format!("{}@example.com", vuuut_core::directory::slugify(name).replace('-', ".")),
            phone: format!("+880 1711-{:06}", 100_000 + i * 7_919),
            bio: format!("{name} joined in {} and teaches with a focus on clear explanations and practical work.", year - 2 - i as i32 % 9),
            qualifications: if desig.contains("Prof") || name.starts_with("Dr") || name.starts_with("Prof") { "PhD".into() } else { "MSc, BEd".into() },
            joined_on: format!("{}-07-01", year - 2 - i as i32 % 9),
            status: "active".into(),
            public: 1,
            sort_order: i as i64,
            ..Default::default()
        }).await?;
        staff_ids.push((id, *dept));
    }
    // departments, headed by the first teacher in each
    let mut dept_ids = Vec::new();
    for (i, (name, kind_, summary)) in plan.departments.iter().enumerate() {
        let head = staff_ids.iter().find(|(_, d)| *d == i).map(|(id, _)| id.clone());
        let slug = repo::unique_slug(db, "ims_departments", name, None).await;
        let id = repo::save_department(db, None, &repo::DepartmentInput {
            name: name.to_string(),
            slug,
            kind: kind_.to_string(),
            head_id: head,
            summary: summary.to_string(),
            description: format!("{summary}\n\nThe {name} brings together experienced teachers and well-equipped rooms, and works closely with families."),
            email: format!("{}@example.com", vuuut_core::directory::slugify(name)),
            sort_order: i as i64,
            ..Default::default()
        }).await?;
        dept_ids.push(id);
    }
    let staff_by_dept: Vec<(String, String)> = staff_ids.iter().map(|(id, d)| (id.clone(), dept_ids[*d].clone())).collect();
    for (id, dept) in &staff_by_dept {
        if let Some(mut p) = repo::find_staff(db, id).await {
            p.department_id = Some(dept.clone());
            repo::save_staff(db, Some(id), &p).await?;
        }
    }

    // subjects shared by every program
    let mut subject_ids = Vec::new();
    for (i, (name, code, dept, credits)) in plan.subjects.iter().enumerate() {
        let teacher = staff_ids.iter().filter(|(_, d)| *d == *dept).nth(i % 2).or_else(|| staff_ids.iter().find(|(_, d)| *d == *dept)).map(|(id, _)| id.clone());
        let id = repo::save_subject(db, None, &repo::Subject {
            code: code.to_string(),
            name: name.to_string(),
            credits: *credits,
            kind: "core".into(),
            teacher_id: teacher,
            sort_order: i as i64,
            ..Default::default()
        }).await?;
        subject_ids.push(id);
    }

    // programs, sections, students
    let mut program_ids = Vec::new();
    let mut all_sections: Vec<(String, String)> = Vec::new(); // (section, program)
    let mut students: Vec<(String, String)> = Vec::new(); // (student id, section id)
    let mut n_student = 0usize;
    for (pi, (name, code, dept, level, duration, summary, fee, sections)) in plan.programs.iter().enumerate() {
        let slug = repo::unique_slug(db, "ims_programs", name, None).await;
        let pid = repo::save_program(db, None, &repo::Program {
            name: name.to_string(),
            slug,
            code: code.to_string(),
            department_id: Some(dept_ids[*dept].clone()),
            level: level.to_string(),
            duration: duration.to_string(),
            seats: (sections.len() * 40) as i64,
            fee_label: fee.to_string(),
            summary: summary.to_string(),
            description: format!("{summary}\n\nTaught by experienced {} in small groups, with regular assessment, feedback to families and plenty of activities beyond the classroom.", kind.terms().staff_plural.to_lowercase()),
            eligibility: "Completed the previous level, with a transcript and a birth certificate. Applicants may be invited to a short assessment and interview.".into(),
            admissions_open: 1,
            public: 1,
            sort_order: pi as i64,
            credits: if kind == rules::Kind::University { 140 } else { 0 },
            ..Default::default()
        }).await?;
        for (si, sname) in sections.iter().enumerate() {
            let teacher = staff_ids.get((pi * 2 + si) % staff_ids.len()).map(|(id, _)| id.clone());
            let sid = repo::save_section(db, None, &repo::Section {
                program_id: pid.clone(),
                session_id: Some(session.clone()),
                name: sname.to_string(),
                room: format!("{}{:02}", (b'A' + pi as u8) as char, si + 1),
                teacher_id: teacher,
                capacity: 40,
                ..Default::default()
            }).await?;
            for k in 0..plan.per_section {
                n_student += 1;
                let first = FIRST[rng.below(FIRST.len() as u64) as usize];
                let last = LAST[rng.below(LAST.len() as u64) as usize];
                let name = format!("{first} {last}");
                let age = match kind {
                    rules::Kind::School => 11 + pi as i32,
                    rules::Kind::College => 16 + si as i32,
                    rules::Kind::University => 19 + si as i32,
                };
                let guardian_first = ["Rashida", "Kamrul", "Salma", "Habib", "Anita", "Robert", "Fatima", "Joseph"][rng.below(8) as usize];
                let st = repo::Student {
                    admission_no: rules::admission_number(year, n_student as i64),
                    roll_no: (k + 1).to_string(),
                    name: name.clone(),
                    email: if kind == rules::Kind::School { String::new() } else { format!("{}.{}{}@example.com", first.to_lowercase(), last.to_lowercase(), n_student) },
                    phone: format!("+880 1812-{:06}", 200_000 + n_student * 3_301),
                    dob: format!("{}-{:02}-{:02}", year - age, 1 + rng.below(12), 1 + rng.below(28)),
                    gender: if rng.below(2) == 0 { "female".into() } else { "male".into() },
                    blood_group: ["A+", "B+", "O+", "AB+", "O-", "A-"][rng.below(6) as usize].into(),
                    address: format!("{} Lake Road, Dhanmondi", 10 + rng.below(90)),
                    guardian_name: format!("{guardian_first} {last}"),
                    guardian_relation: if rng.below(2) == 0 { "Mother".into() } else { "Father".into() },
                    guardian_phone: format!("+880 1912-{:06}", 300_000 + n_student * 4_111),
                    guardian_email: format!("{}.{}{}@example.com", guardian_first.to_lowercase(), last.to_lowercase(), n_student),
                    program_id: Some(pid.clone()),
                    section_id: Some(sid.clone()),
                    session_id: Some(session.clone()),
                    status: "active".into(),
                    admitted_on: format!("{year}-01-0{}", 2 + si % 7),
                    ..Default::default()
                };
                let id = repo::save_student(db, None, &st).await?;
                students.push((id, sid.clone()));
            }
            all_sections.push((sid, pid.clone()));
        }
        program_ids.push(pid);
    }

    // a week of timetable for every section: six periods a weekday
    let slots = [("09:00", "09:45"), ("09:50", "10:35"), ("10:55", "11:40"), ("11:45", "12:30"), ("13:15", "14:00"), ("14:05", "14:50")];
    for (si, (sid, _)) in all_sections.iter().enumerate() {
        for day in 1..=5i64 {
            for (k, (a, b)) in slots.iter().enumerate() {
                let sub = &subject_ids[(k + day as usize + si) % subject_ids.len()];
                let p = repo::Period { section_id: sid.clone(), day, starts: a.to_string(), ends: b.to_string(), subject_id: Some(sub.clone()), room: String::new(), ..Default::default() };
                // the subject's teacher, unless they are busy in another section then
                let subject = repo::find_subject(db, sub).await;
                let mut with_teacher = repo::Period { teacher_id: subject.and_then(|x| x.teacher_id), ..p.clone() };
                if !repo::clashes(db, &with_teacher).await.is_empty() {
                    with_teacher.teacher_id = None;
                }
                if repo::clashes(db, &with_teacher).await.is_empty() {
                    repo::add_period(db, &with_teacher).await?;
                }
            }
        }
    }

    // two weeks of registers
    let mut d = 1;
    let mut taken = 0;
    while taken < 10 && d < 30 {
        let day = day_offset(-d);
        d += 1;
        let weekday = chrono::NaiveDate::parse_from_str(&day, "%Y-%m-%d").map(|x| chrono::Datelike::weekday(&x).number_from_monday()).unwrap_or(1);
        if weekday > 5 {
            continue;
        }
        taken += 1;
        for (sid, _) in &all_sections {
            let marks: Vec<(String, String, String)> = students
                .iter()
                .filter(|(_, s)| s == sid)
                .map(|(id, _)| {
                    let r = rng.below(100);
                    let status = if r < 85 { "present" } else if r < 92 { "late" } else if r < 97 { "absent" } else { "excused" };
                    (id.clone(), status.to_string(), if status == "excused" { "Doctor's appointment".to_string() } else { String::new() })
                })
                .collect();
            repo::save_register(db, Some(sid), &day, &marks).await?;
        }
    }

    // one published exam with marks
    let exam = repo::save_exam(db, None, &repo::Exam {
        name: plan.exam.0.into(),
        session_id: Some(session.clone()),
        term: plan.exam.1.into(),
        starts_on: day_offset(-40),
        ends_on: day_offset(-30),
        max_marks: plan.exam.2,
        weight: 100,
        published: 1,
        ..Default::default()
    }).await?;
    for sub in &subject_ids {
        let rows: Vec<(String, Option<f64>, bool, String)> = students
            .iter()
            .map(|(id, _)| {
                let absent = rng.below(60) == 0;
                let base = 35 + rng.below(60) as i64;
                (id.clone(), if absent { None } else { Some(base.min(plan.exam.2) as f64) }, absent, String::new())
            })
            .collect();
        repo::save_scores(db, &exam, sub, &rows).await?;
    }
    repo::save_exam(db, None, &repo::Exam { name: "Final Examination".into(), session_id: Some(session.clone()), term: plan.exam.1.into(), starts_on: day_offset(60), ends_on: day_offset(70), max_marks: plan.exam.2, weight: 100, ..Default::default() }).await?;

    // fees: a plan, this period's invoices, most paid
    let fee_plan = repo::save_fee_plan(db, None, &repo::FeePlan { name: plan.fee.0.into(), amount_cents: plan.fee.1, frequency: plan.fee.2.into(), summary: "Billed at the start of each period.".into(), active: 1, ..Default::default() }).await?;
    repo::save_fee_plan(db, None, &repo::FeePlan { name: "Admission".into(), amount_cents: plan.fee.1 * 2, frequency: "once".into(), summary: "Once, on admission.".into(), active: 1, ..Default::default() }).await?;
    let issued = day_offset(-20);
    let due = day_offset(-6);
    for (i, (id, _)) in students.iter().enumerate() {
        let inv_id = repo::insert_invoice(db, id, Some(&fee_plan), plan.fee.0, plan.fee.1, &issued, &due, "").await?;
        let r = i % 10;
        if r < 7 {
            if let Some(inv) = repo::find_invoice(db, &inv_id).await {
                let method = ["cash", "bank", "mobile", "card"][i % 4];
                repo::record_payment(db, &inv, plan.fee.1, method, &format!("R-{:05}", 1000 + i), &day_offset(-(15 - (i % 10) as i64)), "", None).await?;
            }
        } else if r == 7 {
            if let Some(inv) = repo::find_invoice(db, &inv_id).await {
                repo::record_payment(db, &inv, plan.fee.1 / 2, "cash", &format!("R-{:05}", 1000 + i), &day_offset(-10), "", None).await?;
            }
        }
    }

    // notices and the calendar
    let results_title = format!("{} results published", plan.exam.0);
    let notices: &[(&str, &str, &str, &str, i64)] = &[
        ("Admissions open for next year", "admission", "public", "Applications are open online until the end of next month. Visit the admissions page to apply.", 1),
        (results_title.as_str(), "exam", "students", "Results are in the student portal. Report cards can be printed from there.", 0),
        ("Annual sports day", "event", "public", "Families are welcome to join us on the main field from 9 am.", 0),
        ("Holiday for the national day", "holiday", "public", "The campus will be closed. Classes resume the next working day.", 0),
        ("Staff meeting on Thursday", "general", "staff", "All teaching staff in the conference room at 3 pm.", 0),
    ];
    for (i, (title, cat, aud, summary, pinned)) in notices.iter().enumerate() {
        let slug = repo::unique_slug(db, "ims_notices", title, None).await;
        repo::save_notice(db, None, &repo::Notice {
            title: title.to_string(),
            slug,
            category: cat.to_string(),
            summary: summary.to_string(),
            body: format!("{summary}\n\nFor questions, contact the office during working hours."),
            audience: aud.to_string(),
            pinned: *pinned,
            status: "published".into(),
            published_at: Some(format!("{} 09:00:00", day_offset(-(i as i64) * 3))),
            ..Default::default()
        }).await?;
    }
    for (title, k, a, b) in [
        ("Classes begin", "term", -60, 0),
        (plan.exam.0, "exam", -40, -30),
        ("Annual sports day", "event", 12, 0),
        ("Admission test", "admission", 25, 0),
        ("Winter break", "holiday", 40, 54),
        ("Final Examination", "exam", 60, 70),
    ] {
        repo::save_entry(db, None, &repo::Entry { title: title.into(), kind: k.into(), starts_on: day_offset(a), ends_on: if b == 0 { String::new() } else { day_offset(b) }, summary: String::new(), ..Default::default() }).await?;
    }

    // a few applications
    for (i, (name, status)) in [("Arnav Mehta", "new"), ("Jasmine Noor", "new"), ("Eli Thompson", "reviewing"), ("Sumaiya Akter", "accepted"), ("Ryan Gomez", "rejected")].iter().enumerate() {
        let input = rules::ApplicationInput {
            program_id: program_ids[i % program_ids.len()].clone(),
            name: name.to_string(),
            email: format!("{}@example.com", vuuut_core::directory::slugify(name).replace('-', ".")),
            phone: format!("+880 1611-{:06}", 400_000 + i * 1_234),
            dob: format!("{}-05-1{}", year - if kind == rules::Kind::School { 12 } else { 18 }, i),
            gender: if i % 2 == 0 { "male".into() } else { "female".into() },
            address: "22 Park Avenue".into(),
            guardian_name: format!("Parent of {name}"),
            guardian_phone: "+880 1711-555000".into(),
            previous_school: "City Preparatory School".into(),
            previous_result: "GPA 4.8".into(),
            message: "We visited on the open day and loved the science labs.".into(),
            ..Default::default()
        };
        let (id, _) = repo::insert_application(db, &input, Some(&session), year).await?;
        if *status != "new" {
            repo::save_application(db, &id, status, "").await?;
        }
    }

    let terms = kind.terms();
    settings
        .set_many(db, &[
            (rules::SETTING_ENABLED, serde_json::json!(true)),
            (rules::SETTING_TYPE, serde_json::json!(kind.key())),
            (rules::SETTING_NAME, serde_json::json!(plan.name)),
            (rules::SETTING_TAGLINE, serde_json::json!(plan.tagline)),
            (rules::SETTING_ABOUT, serde_json::json!(plan.about)),
            (rules::SETTING_ESTABLISHED, serde_json::json!(match kind { rules::Kind::School => "1998", rules::Kind::College => "1972", rules::Kind::University => "2001" })),
            (rules::SETTING_ADDRESS, serde_json::json!("12 College Road, Dhaka 1205")),
            (rules::SETTING_PHONE, serde_json::json!("+880 2-5566-7788")),
            (rules::SETTING_EMAIL, serde_json::json!(format!("office@{}.example.com", vuuut_core::directory::slugify(plan.name)))),
            (rules::SETTING_HEAD_NAME, serde_json::json!(plan.head.0)),
            (rules::SETTING_HEAD_TITLE, serde_json::json!(if plan.head.1 == terms.head { "" } else { plan.head.1 })),
            (rules::SETTING_HEAD_MESSAGE, serde_json::json!(plan.head.2)),
        ])
        .await?;
    Ok(Loaded { students: students.len(), staff: staff_ids.len(), programs: program_ids.len() })
}
