//! The samples: a school's board, a university's two (notices, tenders) and
//! a public office's three (notices, tenders, recruitment), with
//! notices, each with real files to download (small PDFs, CSV sheets and RTF
//! forms written by `vuuut_core::notices::sample_*` into
//! `content/files/notices-sample/`).
//!
//! Also the Demo content keys `notices-school`, `notices-university` and
//! `notices-office`, which themes ask for in their demo header.

use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeSample {
    School,
    University,
    Office,
}

impl NoticeSample {
    pub const ALL: [NoticeSample; 3] = [NoticeSample::School, NoticeSample::University, NoticeSample::Office];
    pub fn key(self) -> &'static str {
        match self {
            NoticeSample::School => "school",
            NoticeSample::University => "university",
            NoticeSample::Office => "office",
        }
    }
    pub fn from_key(k: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.key() == k)
    }
    pub fn label(self) -> &'static str {
        match self {
            NoticeSample::School => "A school's notices",
            NoticeSample::University => "A university's notices",
            NoticeSample::Office => "A public office's notices",
        }
    }
    pub fn hint(self) -> &'static str {
        match self {
            NoticeSample::School => "Admissions, exam routines, fee schedules and holidays, with forms and timetables to download.",
            NoticeSample::University => "Admission circulars, exam schedules, scholarships, recruitment and tenders.",
            NoticeSample::Office => "Tenders, recruitment, circulars and public notices — for a government office, council or NGO.",
        }
    }
    fn plan(self) -> &'static Plan {
        match self {
            NoticeSample::School => &SCHOOL,
            NoticeSample::University => &UNIVERSITY,
            NoticeSample::Office => &OFFICE,
        }
    }
}

/// A file on a sample notice: its name and kind (`pdf`, `csv`, `rtf`).
type F = (&'static str, &'static str);

struct Item {
    title: &'static str,
    cat: usize,
    summary: &'static str,
    body: &'static str,
    reference: &'static str,
    issued_by: &'static str,
    audience: &'static str,
    priority: &'static str,
    pinned: bool,
    /// Published this many days ago (negative = scheduled ahead).
    days_ago: i64,
    /// Expires this many days from today (negative = already archived).
    expires: Option<i64>,
    files: &'static [F],
}

struct Plan {
    org: &'static str,
    /// name, address, introduction
    boards: &'static [(&'static str, &'static str, &'static str)],
    /// board (index into `boards`), name, tint, description
    categories: &'static [(usize, &'static str, &'static str, &'static str)],
    items: &'static [Item],
}

const SCHOOL: Plan = Plan {
    org: "Brightwater International School",
    boards: &[("Notice board", "notices", "Circulars, forms and term dates for families and students. Every download is right on the list.")],
    categories: &[
        (0, "Admissions", "blue", "Visits, applications and assessments, Playgroup to A level."),
        (0, "Exams & results", "purple", "Routines, syllabuses and results."),
        (0, "Fees", "green", "Fee schedules and payment notices."),
        (0, "Events", "amber", "Sports day, concerts and meetings."),
        (0, "Holidays", "teal", "Closures and the term calendar."),
        (0, "General", "slate", "Everything else from the school office."),
    ],
    items: &[
        Item { title: "Admissions open for 2027–28: Playgroup to A level", cat: 0, summary: "Book a visit and apply online. Assessments for Playgroup to Class 8 run through January.", body: "Applications for the 2027–28 school year are now open for every class from Playgroup to A Level — Year 1.\n\nPlease read the admission policy and complete the application form. Assessments for Playgroup to Class 8 take place in January; O and A level applicants are invited for an interview with the Head of Section.\n\nThe Admissions Office is open from 8.30 am to 3 pm, Sunday to Thursday.", reference: "BIS/ADM/2026/031", issued_by: "Admissions Office", audience: "Parents and applicants", priority: "important", pinned: true, days_ago: 2, expires: Some(60),
            files: &[("Admission policy 2027–28", "pdf"), ("Application form", "rtf"), ("Fees and seats by class", "csv")] },
        Item { title: "Half-yearly examination routine, Class 6 to A level", cat: 1, summary: "Examinations begin on Sunday. Students should arrive by 8.15 am with their admit card.", body: "The half-yearly examinations for Class 6 to A Level — Year 2 follow the attached routine. Students must bring their admit card and a clear pencil case.\n\nThe syllabus for each subject is in the second file. Students who miss an examination through illness should bring a doctor's note to the Section Office within three days.", reference: "BIS/EXM/2026/112", issued_by: "Examinations Office", audience: "Students and parents", priority: "normal", pinned: false, days_ago: 5, expires: Some(25),
            files: &[("Examination routine", "pdf"), ("Routine as a spreadsheet", "csv"), ("Syllabus by subject", "pdf")] },
        Item { title: "Fee schedule for 2027 and payment deadlines", cat: 2, summary: "Monthly tuition, admission and development fees for every class, with the payment calendar.", body: "The governing body has approved the fee schedule for 2027. Tuition is payable monthly by the 10th; a late fee applies after the 15th.\n\nFees can be paid at the bank counter, by transfer or online through the parent portal. Sibling and merit scholarships are explained in the attached schedule.", reference: "BIS/ACC/2026/018", issued_by: "Accounts Office", audience: "Parents", priority: "normal", pinned: false, days_ago: 9, expires: None,
            files: &[("Fee schedule 2027", "pdf"), ("Fees by class", "csv")] },
        Item { title: "Annual Sports Day: programme and house lists", cat: 3, summary: "Every house, every year group and a parents' race. Families are welcome from 8.30 am.", body: "Sports Day is on the main field. The programme lists every event by time; house lists show which events each child runs.\n\nPlease send your child in house colours with a water bottle and a cap.", reference: "BIS/EVT/2026/044", issued_by: "Physical Education Department", audience: "Families", priority: "normal", pinned: false, days_ago: 3, expires: Some(12),
            files: &[("Sports Day programme", "pdf"), ("House lists", "csv")] },
        Item { title: "School closed for Victory Day", cat: 4, summary: "The campus is closed on 16 December. Classes resume on the next working day.", body: "The school will remain closed on 16 December for Victory Day. The Victory Day assembly will be held on the last working day before.", reference: "BIS/GEN/2026/090", issued_by: "Principal's Office", audience: "Everyone", priority: "normal", pinned: false, days_ago: 6, expires: Some(6), files: &[] },
        Item { title: "Term calendar, January to June 2027", cat: 4, summary: "Term dates, holidays, examination weeks and parent–teacher meetings for the second term.", body: "The calendar for the second term is attached, with every holiday, examination week and meeting date.", reference: "BIS/GEN/2026/093", issued_by: "Principal's Office", audience: "Everyone", priority: "normal", pinned: false, days_ago: 11, expires: None,
            files: &[("Term calendar 2027", "pdf")] },
        Item { title: "Parent–teacher meetings: book your slot", cat: 3, summary: "Ten-minute meetings with each teacher. Booking closes two days before.", body: "Parent–teacher meetings are held next week. Book a slot with each of your child's teachers through the parent portal, or return the form to the class teacher.", reference: "BIS/EVT/2026/047", issued_by: "Section Heads", audience: "Parents", priority: "normal", pinned: false, days_ago: 1, expires: Some(8),
            files: &[("Meeting booking form", "rtf")] },
        Item { title: "Bus routes and pick-up times from January", cat: 5, summary: "Two new routes and earlier pick-ups on route 3. Check your child's stop.", body: "The transport office has revised the bus routes for January. Routes 7 and 8 are new; route 3 picks up ten minutes earlier.", reference: "BIS/TRN/2026/012", issued_by: "Transport Office", audience: "Parents", priority: "important", pinned: false, days_ago: 4, expires: Some(40),
            files: &[("Bus routes and times", "csv"), ("Route map", "pdf")] },
        Item { title: "Cambridge O level results: 74% of grades at A* or A", cat: 1, summary: "Congratulations to our O level students, and thank you to their teachers and families.", body: "Our second-year O level students received their Cambridge results this week. Almost three quarters of all grades were A* or A, and every student passed English and mathematics.", reference: "BIS/EXM/2026/098", issued_by: "Principal's Office", audience: "Everyone", priority: "normal", pinned: false, days_ago: 40, expires: Some(-10),
            files: &[("Results summary", "pdf")] },
    ],
};

const UNIVERSITY: Plan = Plan {
    org: "Northbridge University",
    boards: &[
        ("Notice board", "notices", "Official circulars from the Registrar, the Controller of Examinations and the university's offices."),
        ("Tenders", "tenders", "Procurement notices from the university's Procurement Office, with every bid document."),
    ],
    categories: &[
        (0, "Admissions", "blue", "Undergraduate and postgraduate admission circulars."),
        (0, "Examinations", "purple", "Schedules, results and examination rules."),
        (0, "Scholarships", "green", "Merit, need-based and research awards."),
        (0, "Recruitment", "amber", "Faculty and staff positions."),
        (1, "Tenders", "red", "Procurement and tender notices."),
        (0, "Circulars", "slate", "Registrar's circulars and office orders."),
    ],
    items: &[
        Item { title: "Undergraduate admission circular, Spring 2027", cat: 0, summary: "Applications open for every undergraduate programme. Admission tests on 20 and 21 January.", body: "Northbridge University invites applications for its undergraduate programmes for the Spring 2027 intake. Eligibility, seats and the test syllabus are in the circular.\n\nApply online; the application fee is payable through the online portal.", reference: "NU/REG/ADM/2026/77", issued_by: "Office of the Registrar", audience: "Applicants", priority: "important", pinned: true, days_ago: 3, expires: Some(45),
            files: &[("Admission circular Spring 2027", "pdf"), ("Seats by programme", "csv")] },
        Item { title: "Final examination schedule, Autumn 2026", cat: 1, summary: "The schedule for every undergraduate course, with rooms.", body: "Final examinations for the Autumn 2026 semester follow the attached schedule. Students must carry their ID card; no student is admitted thirty minutes after the start.", reference: "NU/COE/2026/214", issued_by: "Controller of Examinations", audience: "Students", priority: "normal", pinned: false, days_ago: 6, expires: Some(30),
            files: &[("Examination schedule", "pdf"), ("Schedule as a spreadsheet", "csv")] },
        Item { title: "Vice-Chancellor's merit scholarship 2027: call for applications", cat: 2, summary: "Full and half tuition waivers for the top students in each faculty.", body: "Students with a CGPA of 3.75 or above may apply for the Vice-Chancellor's merit scholarship. Complete the form and attach your transcript.", reference: "NU/SCH/2026/09", issued_by: "Scholarship Committee", audience: "Students", priority: "normal", pinned: false, days_ago: 8, expires: Some(20),
            files: &[("Scholarship guidelines", "pdf"), ("Application form", "rtf")] },
        Item { title: "Recruitment: Lecturers in Computer Science and Public Health", cat: 3, summary: "Six positions. Applications by email by the closing date.", body: "The university invites applications for the posts of Lecturer in the Department of Computer Science and Engineering (4 posts) and the School of Public Health (2 posts).", reference: "NU/HR/2026/31", issued_by: "Human Resources", audience: "Applicants", priority: "normal", pinned: false, days_ago: 4, expires: Some(21),
            files: &[("Job description", "pdf"), ("Application form", "rtf")] },
        Item { title: "Tender: supply and installation of laboratory equipment", cat: 4, summary: "Sealed tenders invited for the new engineering laboratories.", body: "Sealed tenders are invited from qualified suppliers for the supply, installation and commissioning of laboratory equipment. The tender schedule and the bill of quantities are attached.", reference: "NU/PROC/2026/58", issued_by: "Procurement Office", audience: "Suppliers", priority: "normal", pinned: false, days_ago: 10, expires: Some(14),
            files: &[("Tender notice", "pdf"), ("Bill of quantities", "csv")] },
        Item { title: "Office order: winter vacation", cat: 5, summary: "Academic activities are suspended from 24 December to 6 January.", body: "The university remains closed for winter vacation. Offices will run with essential staff.", reference: "NU/REG/2026/301", issued_by: "Office of the Registrar", audience: "Students and staff", priority: "normal", pinned: false, days_ago: 2, expires: Some(26), files: &[] },
        Item { title: "Convocation 2026: registration for graduates", cat: 5, summary: "Graduates of 2025 and 2026 register for the convocation by the deadline.", body: "Registration for the 2026 convocation is open. The gown collection schedule is in the attached notice.", reference: "NU/REG/2026/288", issued_by: "Convocation Committee", audience: "Graduates", priority: "important", pinned: false, days_ago: 15, expires: Some(-2),
            files: &[("Convocation notice", "pdf")] },
    ],
};

const OFFICE: Plan = Plan {
    org: "Riverside District Office",
    boards: &[
        ("Notices & circulars", "notices", "Circulars, public notices and reports, with every document to download."),
        ("Tenders", "tenders", "Open tenders and procurement notices. Download the documents straight from the list."),
        ("Recruitment", "recruitment", "Vacancies, test results and viva schedules."),
    ],
    categories: &[
        (1, "Tenders", "red", "Open tenders and procurement notices."),
        (2, "Recruitment", "amber", "Vacancies and results of selection."),
        (0, "Circulars", "blue", "Government orders and circulars."),
        (0, "Public notices", "green", "Notices for residents."),
        (0, "Reports", "slate", "Annual reports and budgets."),
    ],
    items: &[
        Item { title: "e-Tender: rehabilitation of the river embankment road", cat: 0, summary: "Open tender for the 4.2 km embankment road. Bids close at 1 pm on the closing date.", body: "Sealed bids are invited from eligible contractors for the rehabilitation of the river embankment road (4.2 km). The tender schedule, technical specifications and bill of quantities can be downloaded below.\n\nA pre-bid meeting will be held in the conference room of the District Office.", reference: "RDO/PW/TEN/2026/41", issued_by: "Public Works Section", audience: "Contractors", priority: "important", pinned: true, days_ago: 2, expires: Some(18),
            files: &[("Tender notice", "pdf"), ("Technical specifications", "pdf"), ("Bill of quantities", "csv")] },
        Item { title: "Recruitment: 12 community health workers", cat: 1, summary: "Contract posts in six unions. Applications on the prescribed form.", body: "Applications are invited for 12 community health worker posts on contract. Candidates must live in the union they apply for.", reference: "RDO/HR/2026/17", issued_by: "Health Section", audience: "Applicants", priority: "normal", pinned: false, days_ago: 5, expires: Some(15),
            files: &[("Recruitment notice", "pdf"), ("Application form", "rtf")] },
        Item { title: "Circular: office hours during the winter months", cat: 2, summary: "Offices open at 9.30 am from 1 December to 28 February.", body: "In line with the government order, office hours change for the winter months. Public services counters will open at 9.30 am.", reference: "RDO/ADM/2026/203", issued_by: "Deputy Commissioner", audience: "Everyone", priority: "normal", pinned: false, days_ago: 9, expires: None,
            files: &[("Government order", "pdf")] },
        Item { title: "Public notice: water supply interruption in Wards 3 and 4", cat: 3, summary: "Supply will be off from 8 am to 4 pm on Saturday for pipeline repairs.", body: "Residents of Wards 3 and 4 are informed that the water supply will be interrupted for repairs to the main pipeline. Water tankers will be stationed at the ward offices.", reference: "RDO/WS/2026/66", issued_by: "Water Supply Section", audience: "Residents", priority: "urgent", pinned: false, days_ago: 1, expires: Some(3),
            files: &[("Affected streets", "csv")] },
        Item { title: "Result of the written test for office assistants", cat: 1, summary: "Roll numbers called for the viva, with dates and times.", body: "The candidates whose roll numbers are listed passed the written test and are called for the viva.", reference: "RDO/HR/2026/14", issued_by: "Selection Committee", audience: "Candidates", priority: "normal", pinned: false, days_ago: 12, expires: Some(10),
            files: &[("Result and viva schedule", "pdf"), ("Roll numbers", "csv")] },
        Item { title: "Annual report and budget 2025–26", cat: 4, summary: "Income, spending and projects of the district for the last financial year.", body: "The annual report sets out the district's projects, income and spending for 2025–26.", reference: "RDO/FIN/2026/05", issued_by: "Finance Section", audience: "Everyone", priority: "normal", pinned: false, days_ago: 30, expires: None,
            files: &[("Annual report 2025–26", "pdf"), ("Budget figures", "csv")] },
        Item { title: "Tender: supply of office furniture (re-tender)", cat: 0, summary: "Re-tender after the first call drew no responsive bid.", body: "The earlier call for office furniture is cancelled and re-tendered on the same terms.", reference: "RDO/PROC/2026/38", issued_by: "Procurement Section", audience: "Suppliers", priority: "normal", pinned: false, days_ago: 35, expires: Some(-5),
            files: &[("Re-tender notice", "pdf")] },
    ],
};

/// The bytes of one sample file.
fn sample_file(org: &str, item: &Item, name: &str, kind: &str) -> Vec<u8> {
    let meta = format!("Ref. {} · {} · {}", item.reference, item.issued_by, item.audience);
    match kind {
        "csv" => {
            let lower = name.to_lowercase();
            if lower.contains("routine") || lower.contains("schedule") {
                rules::sample_csv(&[&["Date", "Day", "Time", "Subject / course", "Room"], &["Sun 14 Dec", "Sunday", "09:00–11:00", "English", "Hall A"], &["Mon 15 Dec", "Monday", "09:00–11:00", "Mathematics", "Hall A"], &["Wed 17 Dec", "Wednesday", "09:00–11:00", "Physics / Science", "Hall B"], &["Thu 18 Dec", "Thursday", "09:00–11:00", "Bangla", "Hall A"], &["Sun 21 Dec", "Sunday", "09:00–11:00", "Chemistry", "Lab 2"]])
            } else if lower.contains("fee") || lower.contains("seat") {
                rules::sample_csv(&[&["Class / programme", "Seats", "Admission fee", "Monthly fee"], &["Playgroup", "20", "25,000", "9,500"], &["KG", "20", "25,000", "11,500"], &["Class 1", "30", "30,000", "13,000"], &["Class 6", "30", "35,000", "16,000"], &["O Level — Year 1", "40", "40,000", "19,000"], &["A Level — Year 1", "40", "45,000", "22,000"]])
            } else if lower.contains("bus") {
                rules::sample_csv(&[&["Route", "First stop", "Pick-up", "Drop-off"], &["1", "Lake Road", "06:55", "14:45"], &["3", "Station Square", "06:40", "14:50"], &["7", "Riverside", "07:05", "14:40"], &["8", "Old Town", "07:00", "14:55"]])
            } else if lower.contains("quantit") || lower.contains("budget") {
                rules::sample_csv(&[&["Item", "Unit", "Quantity", "Rate", "Amount"], &["Earthwork", "m³", "1,200", "450", "540,000"], &["Brick soling", "m²", "3,400", "620", "2,108,000"], &["Bituminous carpeting", "m²", "3,400", "980", "3,332,000"], &["Road markings", "km", "4.2", "35,000", "147,000"]])
            } else {
                rules::sample_csv(&[&["No.", "Name / roll", "Group", "Note"], &["1", "1024", "A", ""], &["2", "1031", "A", ""], &["3", "1047", "B", ""], &["4", "1052", "B", ""], &["5", "1068", "C", ""]])
            }
        }
        "rtf" => rules::sample_rtf(
            &format!("{org} — {name}"),
            &["Full name: ______________________________", "Date of birth: ____________   Phone: ____________", "Address: ______________________________________", "Class / post applied for: ______________________", "Signature: ____________________   Date: __________", &format!("Ref. {}", item.reference)],
        ),
        _ => rules::sample_pdf(org, &format!("{name}"), &meta, &format!("{}\n\n{}\n\n{}", item.title, item.summary, item.body)),
    }
}

/// Load a sample: its boards (made, or taken over by address), their
/// categories, and the notices with their files. A board that already has
/// notices is left alone, and so are its sample notices; `Ok(0)` when every
/// board already had some.
pub async fn seed_sample_notices(db: &vuuut_db::Db, files_dir: &std::path::Path, kind: NoticeSample) -> vuuut_core::Result<usize> {
    let plan = kind.plan();
    let counts = repo::board_counts(db).await;
    // per plan board: its id, and whether to fill it
    let mut board_ids: Vec<(String, bool)> = Vec::new();
    for (i, (name, path, intro)) in plan.boards.iter().enumerate() {
        match repo::board_by_path(db, path).await {
            Some(b) if counts.get(&b.id).copied().unwrap_or(0) > 0 => board_ids.push((b.id, false)),
            existing => {
                // An empty board at the address (the first one, made hidden)
                // becomes the sample's.
                let b = Board { id: existing.map(|b| b.id).unwrap_or_default(), name: name.to_string(), path: path.to_string(), intro: intro.to_string(), sort_order: i as i64, ..Default::default() };
                board_ids.push((repo::save_board(db, &b).await?, true));
            }
        }
    }
    if board_ids.iter().all(|(_, fill)| !fill) {
        return Ok(0);
    }
    let dir = files_dir.join("notices-sample");
    tokio::fs::create_dir_all(&dir).await.map_err(|e| vuuut_core::GhostError::Internal(format!("cannot create {}: {e}", dir.display())))?;
    // per plan category: its board's index and its id
    let mut cat_ids: Vec<(usize, String)> = Vec::new();
    for (i, (bi, name, tint, desc)) in plan.categories.iter().enumerate() {
        let (board_id, fill) = &board_ids[*bi];
        let id = match repo::category_by_slug(db, board_id, &vuuut_core::directory::slugify(name)).await {
            Some(c) => c.id,
            None if *fill => repo::save_category(db, None, &repo::Category { board_id: board_id.clone(), name: name.to_string(), tint: tint.to_string(), description: desc.to_string(), sort_order: i as i64, ..Default::default() }).await?,
            None => String::new(),
        };
        cat_ids.push((*bi, id));
    }
    let now = chrono::Utc::now();
    let mut made = 0;
    for (k, item) in plan.items.iter().enumerate() {
        let Some((bi, category_id)) = cat_ids.get(item.cat).cloned() else { continue };
        let (board_id, fill) = &board_ids[bi];
        if !fill {
            continue;
        }
        let published = now - chrono::Duration::days(item.days_ago) - chrono::Duration::minutes(37 * k as i64);
        let n = Notice {
            title: item.title.to_string(),
            slug: repo::unique_slug(db, "", item.title, None).await,
            board_id: board_id.clone(),
            summary: item.summary.to_string(),
            body: vuuut_db::types::Text(item.body.to_string()),
            category_id,
            reference: item.reference.to_string(),
            issued_by: item.issued_by.to_string(),
            audience: item.audience.to_string(),
            priority: item.priority.to_string(),
            pinned: item.pinned as i64,
            status: "published".into(),
            published_at: vuuut_core::dates::to_db_string(&published),
            expires_on: item.expires.map(|d| (now + chrono::Duration::days(d)).format("%Y-%m-%d").to_string()).unwrap_or_default(),
            ..Default::default()
        };
        let id = repo::save(db, None, &n).await?;
        for (name, fkind) in item.files {
            let bytes = sample_file(plan.org, item, name, fkind);
            let file = format!("{}-{}.{fkind}", vuuut_core::directory::slugify(item.reference), vuuut_core::directory::slugify(name));
            tokio::fs::write(dir.join(&file), &bytes).await.map_err(|e| vuuut_core::GhostError::Internal(format!("cannot write {file}: {e}")))?;
            let (family, _) = rules::file_kind(fkind).unwrap_or(("file", "File"));
            repo::add_file(db, &repo::File {
                notice_id: id.clone(),
                name: name.to_string(),
                ext: fkind.to_string(),
                family: family.to_string(),
                size: bytes.len() as i64,
                path: format!("files/notices-sample/{file}"),
                url: vuuut_core::url::base(&format!("/content/files/notices-sample/{file}")),
                ..Default::default()
            })
            .await?;
        }
        made += 1;
    }
    Ok(made)
}
