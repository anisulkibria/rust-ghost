//! Institute Management System, on SQLite by default and on MySQL when
//! VUUUT_TEST_MYSQL_URL is set.
use vuuut_core::ims::{self as rules, ApplicationInput};
use vuuut_db::pool::connect_test;
use vuuut_db::repos::ims as repo;

async fn student(db: &vuuut_db::Db, name: &str, email: &str, program: &str, section: &str) -> String {
    let no = repo::next_admission_number(db, 2026).await;
    repo::save_student(
        db,
        None,
        &repo::Student {
            admission_no: no,
            name: name.into(),
            email: email.into(),
            guardian_email: format!("parent.{email}"),
            dob: "2014-03-02".into(),
            program_id: Some(program.into()),
            section_id: Some(section.into()),
            status: "active".into(),
            ..Default::default()
        },
    )
    .await
    .unwrap()
}

#[tokio::test]
async fn an_institute_runs_from_admission_to_report_card_and_fees() {
    let test = connect_test().await.unwrap();
    let db = test.pool();

    let session = repo::save_session(&db, None, "2026–27", "2026-08-01", "2027-06-30", true).await.unwrap();
    assert_eq!(repo::current_session(&db).await.unwrap().id, session);
    let dept = repo::save_department(
        &db,
        None,
        &repo::DepartmentInput {
            name: "Sciences".into(),
            slug: "sciences".into(),
            kind: "department".into(),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let program = repo::save_program(
        &db,
        None,
        &repo::Program {
            name: "Grade 6".into(),
            slug: "grade-6".into(),
            department_id: Some(dept.clone()),
            admissions_open: 1,
            public: 1,
            description: "Long ".repeat(2000),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(repo::program_by_slug(&db, "grade-6").await.unwrap().description.len(), 10_000, "long text round-trips");
    assert_eq!(repo::unique_slug(&db, "ims_programs", "Grade 6", None).await, "grade-6-2");
    let section = repo::save_section(
        &db,
        None,
        &repo::Section {
            program_id: program.clone(),
            session_id: Some(session.clone()),
            name: "A".into(),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let teacher = repo::save_staff(
        &db,
        None,
        &repo::Staff {
            name: "Ruth Mensah".into(),
            slug: "ruth-mensah".into(),
            kind: "teaching".into(),
            status: "active".into(),
            public: 1,
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let maths = repo::save_subject(
        &db,
        None,
        &repo::Subject {
            code: "MAT6".into(),
            name: "Mathematics".into(),
            program_id: Some(program.clone()),
            credits: 4,
            kind: "core".into(),
            teacher_id: Some(teacher.clone()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let english = repo::save_subject(
        &db,
        None,
        &repo::Subject {
            code: "ENG6".into(),
            name: "English".into(),
            program_id: Some(program.clone()),
            credits: 2,
            kind: "core".into(),
            ..Default::default()
        },
    )
    .await
    .unwrap();

    // An application from the site becomes a student.
    let input = ApplicationInput {
        program_id: program.clone(),
        name: "Amara Okafor".into(),
        email: "amara@example.com".into(),
        dob: "2014-03-02".into(),
        ..Default::default()
    };
    let (app, reference) = repo::insert_application(&db, &input, Some(&session), 2026).await.unwrap();
    assert_eq!(reference, "APP-2026-0001");
    let (_, second) = repo::insert_application(&db, &input, Some(&session), 2026).await.unwrap();
    assert_eq!(second, "APP-2026-0002");
    assert!(repo::application_by_ref(&db, "app-2026-0001", "AMARA@example.com").await.is_some());
    assert!(
        repo::application_by_ref(&db, "APP-2026-0001", "someone@else.com").await.is_none(),
        "a number alone reveals nothing"
    );
    let amara = student(&db, "Amara Okafor", "amara@example.com", &program, &section).await;
    repo::link_application(&db, &app, &amara).await.unwrap();
    assert_eq!(repo::find_application(&db, &app).await.unwrap().status, "enrolled");
    let ben = student(&db, "Ben Ito", "ben@example.com", &program, &section).await;
    assert_eq!(repo::find_student(&db, &ben).await.unwrap().admission_no, "2026-0002");
    assert_eq!(repo::students_in_section(&db, &section).await.len(), 2);
    assert_eq!(
        repo::students_for_member(&db, "", "PARENT.ben@example.com").await.len(),
        1,
        "a guardian sees their child"
    );
    assert!(repo::students_for_member(&db, "", "").await.is_empty());
    let (found, total) =
        repo::browse_students(&db, &repo::StudentQuery { q: "okaf", limit: 10, ..Default::default() }).await;
    assert_eq!((found.len(), total), (1, 1));

    // Timetable clashes catch a double-booked teacher.
    let p = repo::Period {
        section_id: section.clone(),
        day: 1,
        starts: "09:00".into(),
        ends: "09:45".into(),
        subject_id: Some(maths.clone()),
        teacher_id: Some(teacher.clone()),
        ..Default::default()
    };
    repo::add_period(&db, &p).await.unwrap();
    let other =
        repo::Period { section_id: "elsewhere".into(), starts: "09:30".into(), ends: "10:15".into(), ..p.clone() };
    assert_eq!(repo::clashes(&db, &other).await.len(), 1);
    let later = repo::Period { starts: "09:45".into(), ends: "10:30".into(), ..other };
    assert!(repo::clashes(&db, &later).await.is_empty(), "back-to-back is not a clash");

    // Attendance: taking the register twice replaces it.
    for day in ["2026-09-01", "2026-09-02", "2026-09-03"] {
        repo::save_register(
            &db,
            Some(&section),
            day,
            &[(amara.clone(), "present".into(), String::new()), (ben.clone(), "absent".into(), String::new())],
        )
        .await
        .unwrap();
    }
    repo::save_register(&db, Some(&section), "2026-09-03", &[(ben.clone(), "late".into(), "bus".into())])
        .await
        .unwrap();
    let ben_days = rules::attendance(&repo::attendance_counts(&db, &ben, "2026-01-01").await);
    assert_eq!((ben_days.absent, ben_days.late), (2, 1));
    assert_eq!(
        repo::register(&db, std::slice::from_ref(&ben), "2026-09-03").await[&ben],
        ("late".to_string(), "bus".to_string())
    );
    assert_eq!(repo::registers_taken(&db, "2026-09-01").await, vec![section.clone()]);

    // Marks and the report card.
    let exam = repo::save_exam(
        &db,
        None,
        &repo::Exam {
            name: "Term 1".into(),
            session_id: Some(session.clone()),
            max_marks: 100,
            weight: 100,
            ..Default::default()
        },
    )
    .await
    .unwrap();
    repo::save_scores(
        &db,
        &exam,
        &maths,
        &[(amara.clone(), Some(92.5), false, String::new()), (ben.clone(), None, true, "ill".into())],
    )
    .await
    .unwrap();
    repo::save_scores(
        &db,
        &exam,
        &english,
        &[(amara.clone(), Some(78.0), false, String::new()), (ben.clone(), None, false, String::new())],
    )
    .await
    .unwrap();
    let scores = repo::scores_for_exam(&db, &exam).await;
    assert_eq!(scores.len(), 3, "an empty box is no score");
    let mine: Vec<_> = scores.iter().filter(|s| s.student_id == amara).collect();
    let scale = repo::scale(&db, rules::Kind::School).await;
    let summary = rules::summarise(
        &mine
            .iter()
            .map(|s| rules::Line { score: s.score, max: 100, absent: s.absent != 0, credits: 1 })
            .collect::<Vec<_>>(),
        &scale,
        40,
    );
    assert_eq!(summary.total, 170.5);
    assert!(summary.passed);
    repo::save_scale(&db, &[rules::Grade { letter: "P".into(), min_percent: 50, point: 1.0, remark: String::new() }])
        .await
        .unwrap();
    assert_eq!(repo::scale(&db, rules::Kind::School).await.len(), 1);

    // Fees: two part payments settle an invoice.
    let plan = repo::save_fee_plan(
        &db,
        None,
        &repo::FeePlan {
            name: "Term fee".into(),
            amount_cents: 50_000,
            frequency: "term".into(),
            active: 1,
            product_id: Some("prod1".into()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let inv = repo::insert_invoice(&db, &amara, Some(&plan), "Term 1 fee", 50_000, "2026-09-01", "2026-09-15", "")
        .await
        .unwrap();
    let second_inv = repo::insert_invoice(&db, &ben, Some(&plan), "Term 1 fee", 50_000, "2026-09-01", "2026-09-15", "")
        .await
        .unwrap();
    assert_eq!(repo::find_invoice(&db, &inv).await.unwrap().number, "INV-2026-00001");
    assert_eq!(repo::find_invoice(&db, &second_inv).await.unwrap().number, "INV-2026-00002");
    let invoice = repo::find_invoice(&db, &inv).await.unwrap();
    repo::record_payment(&db, &invoice, 20_000, "cash", "", "2026-09-05", "", None).await.unwrap();
    assert_eq!(repo::find_invoice(&db, &inv).await.unwrap().status, "partial");
    let pay =
        repo::record_payment(&db, &invoice, 30_000, "online", "", "2026-09-06", "", Some("order1")).await.unwrap();
    let settled = repo::find_invoice(&db, &inv).await.unwrap();
    assert_eq!((settled.status.as_str(), settled.paid_cents, settled.balance()), ("paid", 50_000, 0));
    assert!(repo::order_recorded(&db, "order1").await);
    assert_eq!(repo::plans_for_products(&db, &["prod1".into()]).await.len(), 1);
    let totals = repo::fee_totals(&db, "2026-10-01").await;
    assert_eq!(
        (totals.billed, totals.collected, totals.outstanding, totals.overdue_count),
        (100_000, 50_000, 50_000, 1)
    );
    repo::delete_payment(&db, &pay).await.unwrap();
    assert_eq!(
        repo::find_invoice(&db, &inv).await.unwrap().status,
        "partial",
        "removing a payment reopens the invoice"
    );
    let (overdue, _) = repo::browse_invoices(
        &db,
        &repo::InvoiceQuery { overdue_on: Some("2026-10-01"), limit: 10, ..Default::default() },
    )
    .await;
    assert_eq!(overdue.len(), 2);
    let (by_name, _) =
        repo::browse_invoices(&db, &repo::InvoiceQuery { q: "ben ito", limit: 10, ..Default::default() }).await;
    assert_eq!(by_name.len(), 1);

    // Deleting a student takes their records with them.
    repo::delete_student(&db, &amara).await.unwrap();
    assert!(repo::find_invoice(&db, &inv).await.is_none());
    assert!(repo::scores_for_student(&db, &amara).await.is_empty());
    assert!(repo::find_application(&db, &app).await.unwrap().student_id.is_none());

    // Deleting a program keeps its people.
    repo::delete_program(&db, &program).await.unwrap();
    assert!(repo::find_student(&db, &ben).await.unwrap().program_id.is_none());
    assert!(repo::find_section(&db, &section).await.is_none());
}
