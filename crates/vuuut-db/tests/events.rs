//! The events repository, on SQLite by default and on MySQL when
//! VUUUT_TEST_MYSQL_URL is set.
use chrono::{Duration, TimeZone, Utc};
use vuuut_core::events::{EventInput, Recurrence, TicketRow};
use vuuut_db::pool::connect_test;
use vuuut_db::repos::events as repo;

fn input(title: &str, start: chrono::DateTime<Utc>) -> EventInput {
    EventInput {
        title: title.into(),
        slug: vuuut_core::directory::slugify(title),
        starts_at: start,
        ends_at: start + Duration::hours(2),
        mode: "in_person".into(),
        registration: "rsvp".into(),
        capacity: 10,
        waitlist: true,
        max_per_order: 4,
        status: "published".into(),
        visibility: "public".into(),
        description: "A long description\nwith lines".into(),
        ..Default::default()
    }
}

fn line(qty: i64) -> repo::Line {
    repo::Line { quantity: qty, ..Default::default() }
}

async fn sign_up(
    db: &vuuut_db::Db,
    event: &str,
    at: chrono::DateTime<Utc>,
    email: &str,
    qty: i64,
    status: &str,
) -> repo::Registration {
    repo::insert_registration(
        db,
        &repo::NewRegistration {
            event_id: event,
            occurrence: at,
            lines: &[line(qty)],
            name: "Ada Lovelace",
            email,
            phone: "",
            answers: &[("Diet".into(), "Vegan".into())],
            status,
            payment_status: "none",
            member_id: None,
            source: "site",
        },
    )
    .await
    .unwrap()
}

#[tokio::test]
async fn events_calendars_and_venues_round_trip_with_unique_slugs() {
    let test = connect_test().await.unwrap();
    let db = test.pool();
    let cal = repo::save_calendar(&db, None, "Workshops", "workshops", "Hands on", "amber", true, 0).await.unwrap();
    let venue = repo::save_venue(
        &db,
        None,
        &repo::VenueInput {
            name: "The Hall".into(),
            slug: "the-hall".into(),
            address: "1 Main St".into(),
            city: "Bath".into(),
            notes: "Step-free".into(),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let start = Utc.with_ymd_and_hms(2030, 3, 1, 18, 0, 0).unwrap();
    let mut i = input("Pottery night", start);
    i.calendar_id = Some(cal.clone());
    i.venue_id = Some(venue.clone());
    let a = repo::save_event(&db, None, &i).await.unwrap();
    let b = repo::save_event(&db, None, &i).await.unwrap();
    let ea = repo::find_event(&db, &a).await.unwrap();
    let eb = repo::find_event(&db, &b).await.unwrap();
    assert_eq!(ea.slug, "pottery-night");
    assert_eq!(eb.slug, "pottery-night-2", "a taken address gets a number");
    assert_eq!(ea.description, "A long description\nwith lines", "long text survives the TEXT/MEDIUMTEXT read");
    assert_eq!((ea.start(), ea.end()), (start, start + Duration::hours(2)));
    let mut reserved = input("Feed", start);
    reserved.slug = "feed".into();
    let r = repo::save_event(&db, None, &reserved).await.unwrap();
    assert_ne!(
        repo::find_event(&db, &r).await.unwrap().slug,
        "feed",
        "the events pages' own addresses are never an event's"
    );
    assert_eq!(repo::find_venue(&db, &venue).await.unwrap().full_address(), "1 Main St, Bath");
    // Deleting a calendar or venue keeps its events.
    repo::delete_calendar(&db, &cal).await.unwrap();
    repo::delete_venue(&db, &venue).await.unwrap();
    let ea = repo::find_event(&db, &a).await.unwrap();
    assert_eq!((ea.calendar_id, ea.venue_id), (None, None));
}

#[tokio::test]
async fn ticket_types_are_updated_in_place_added_and_removed() {
    let test = connect_test().await.unwrap();
    let db = test.pool();
    let mut i = input("Gala", Utc.with_ymd_and_hms(2030, 5, 1, 19, 0, 0).unwrap());
    i.registration = "tickets".into();
    i.tickets = vec![
        TicketRow { name: "Early".into(), price_cents: 1000, quantity: 5, ..Default::default() },
        TicketRow { name: "Standard".into(), price_cents: 2000, ..Default::default() },
    ];
    let id = repo::save_event(&db, None, &i).await.unwrap();
    let t = repo::tickets(&db, &id).await;
    assert_eq!(t.iter().map(|x| x.name.as_str()).collect::<Vec<_>>(), ["Early", "Standard"]);
    // Keep Standard (renamed), drop Early, add VIP.
    i.tickets = vec![
        TicketRow { id: t[1].id.clone(), name: "General".into(), price_cents: 2500, ..Default::default() },
        TicketRow { name: "VIP".into(), price_cents: 9000, quantity: 2, ..Default::default() },
    ];
    repo::save_event(&db, Some(&id), &i).await.unwrap();
    let after = repo::tickets(&db, &id).await;
    assert_eq!(after.len(), 2);
    assert_eq!(after[0].id, t[1].id, "an existing type keeps its id");
    assert_eq!((after[0].name.as_str(), after[0].price_cents), ("General", 2500));
    assert_eq!(after[1].name, "VIP");
    // A duplicate is a draft with copies of the types and no registrations.
    sign_up(&db, &id, i.starts_at, "a@x.io", 1, "confirmed").await;
    let copy = repo::duplicate_event(&db, &id).await.unwrap().unwrap();
    let c = repo::find_event(&db, &copy).await.unwrap();
    assert_eq!((c.status.as_str(), c.title.as_str()), ("draft", "Gala (copy)"));
    assert_eq!(repo::tickets(&db, &copy).await.len(), 2);
    assert!(repo::for_event(&db, &copy, None).await.is_empty());
    // Deleting an event takes its registrations and types with it.
    repo::delete_event(&db, &id).await.unwrap();
    assert!(repo::for_event(&db, &id, None).await.is_empty());
    assert!(repo::tickets(&db, &id).await.is_empty());
}

#[tokio::test]
async fn places_are_counted_per_session_and_by_status() {
    let test = connect_test().await.unwrap();
    let db = test.pool();
    let start = Utc.with_ymd_and_hms(2030, 1, 7, 18, 0, 0).unwrap();
    let mut i = input("Weekly meetup", start);
    i.recurrence = Recurrence { freq: "weekly".into(), interval: 1, days: vec![], until: None, count: 4 }.normalized();
    let id = repo::save_event(&db, None, &i).await.unwrap();
    let e = repo::find_event(&db, &id).await.unwrap();
    let sessions = e.sessions(vuuut_core::events::Tz::UTC, start - Duration::days(1), start + Duration::days(60));
    assert_eq!(sessions.len(), 4);
    let (one, two) = (sessions[0].start, sessions[1].start);
    sign_up(&db, &id, one, "a@x.io", 2, "confirmed").await;
    sign_up(&db, &id, one, "b@x.io", 1, "pending").await;
    sign_up(&db, &id, one, "c@x.io", 3, "waitlisted").await;
    sign_up(&db, &id, one, "d@x.io", 4, "cancelled").await;
    sign_up(&db, &id, two, "e@x.io", 1, "confirmed").await;
    let t = repo::taken(&db, &id, one).await;
    assert_eq!(
        (t.total, t.waitlisted),
        (3, 3),
        "confirmed + pending hold places; the waitlist and the cancelled do not"
    );
    assert_eq!(repo::taken(&db, &id, two).await.total, 1, "each session counts its own");
    let all = repo::taken_all(&db).await;
    assert_eq!(all.get(&(id.clone(), repo::db_time(one))), Some(&3));
    // Searching by reference, name or email.
    let r = repo::for_event(&db, &id, Some(one)).await.into_iter().find(|r| r.email == "a@x.io").unwrap();
    let (by_ref, _) =
        repo::browse(&db, &repo::Query { search: Some(&r.r#ref.to_lowercase()), ..Default::default() }).await;
    assert_eq!(by_ref.len(), 1);
    let (going, n) =
        repo::browse(&db, &repo::Query { event_id: Some(&id), status: Some("active"), ..Default::default() }).await;
    assert_eq!((going.len(), n), (3, 3));
    assert_eq!(r.answers(), vec![("Diet".to_string(), "Vegan".to_string())]);
    // The waitlist, oldest first.
    assert_eq!(repo::waitlist(&db, &id, one).await.len(), 1);
    // Check-in is clamped to the party size.
    repo::check_in(&db, &r.id, 99).await.unwrap();
    assert_eq!(repo::find_registration(&db, &r.id).await.unwrap().checked_in, 2);
    repo::check_in(&db, &r.id, 0).await.unwrap();
    let back = repo::find_registration(&db, &r.id).await.unwrap();
    assert_eq!((back.checked_in, back.checked_in_at), (0, None));
}

#[tokio::test]
async fn holds_expire_reminders_come_due_and_registrations_follow_a_moved_event() {
    let test = connect_test().await.unwrap();
    let db = test.pool();
    let soon = Utc::now() + Duration::hours(5);
    let id = repo::save_event(&db, None, &input("Soon", soon)).await.unwrap();
    let held = sign_up(&db, &id, soon, "pay@x.io", 1, "awaiting_payment").await;
    let fresh = sign_up(&db, &id, soon, "fresh@x.io", 1, "awaiting_payment").await;
    let going = sign_up(&db, &id, soon, "go@x.io", 1, "confirmed").await;
    // Age the first hold past the payment window.
    sqlx::query("UPDATE event_registrations SET created_at = ? WHERE id = ?")
        .bind(repo::db_time(Utc::now() - Duration::minutes(45)))
        .bind(&held.id)
        .execute(&db)
        .await
        .unwrap();
    let released = repo::expire_holds(&db).await;
    let soon_stored = repo::parse_time(&repo::db_time(soon)).unwrap();
    assert_eq!(released, vec![(id.clone(), soon_stored)], "the session that got a place back");
    assert_eq!(repo::find_registration(&db, &held.id).await.unwrap().status, "cancelled");
    assert_eq!(repo::find_registration(&db, &fresh.id).await.unwrap().status, "awaiting_payment");
    // Reminders: confirmed, starting inside the window, once.
    assert!(repo::due_reminders(&db, 2).await.is_empty());
    let due = repo::due_reminders(&db, 24).await;
    assert_eq!(due.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), [going.id.as_str()]);
    repo::mark_reminded(&db, &going.id).await;
    assert!(repo::due_reminders(&db, 24).await.is_empty());
    // Moving the event a day moves its registrations, and re-arms the reminder.
    assert_eq!(repo::shift_registrations(&db, &id, Duration::days(1)).await.unwrap(), 3);
    let moved = repo::find_registration(&db, &going.id).await.unwrap();
    assert_eq!(moved.at() - Duration::days(1), soon_stored);
    assert!(moved.reminded_at.is_none());
}

#[tokio::test]
async fn stats_add_up_in_rust_not_in_sql() {
    let test = connect_test().await.unwrap();
    let db = test.pool();
    let start = Utc::now() + Duration::days(3);
    let id = repo::save_event(&db, None, &input("Talk", start)).await.unwrap();
    let r = repo::insert_registration(
        &db,
        &repo::NewRegistration {
            event_id: &id,
            occurrence: start,
            lines: &[repo::Line { ticket_id: "t1".into(), name: "Standard".into(), quantity: 2, price_cents: 1500 }],
            name: "Bo",
            email: "bo@x.io",
            phone: "",
            answers: &[],
            status: "confirmed",
            payment_status: "paid",
            member_id: None,
            source: "site",
        },
    )
    .await
    .unwrap();
    assert_eq!((r.quantity, r.price_cents, r.what().as_str()), (2, 3000, "2 × Standard"));
    sign_up(&db, &id, start, "c@x.io", 1, "pending").await;
    let s = repo::stats(&db).await;
    assert_eq!((s.registrations_30d, s.places_30d, s.revenue_30d, s.pending, s.attendees), (2, 3, 3000, 1, 2));
    let per = repo::per_day(&db, &repo::db_time(Utc::now() - Duration::days(1))).await;
    assert_eq!(per.iter().map(|(_, n)| n).sum::<i64>(), 2);
}
