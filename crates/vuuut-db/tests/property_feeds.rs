//! IDX listings, favourites and saved searches, on SQLite by default and on
//! MySQL when VUUUT_TEST_MYSQL_URL is set.
use serde_json::json;
use std::collections::HashSet;
use vuuut_core::property_feeds::{map_record, FeedInput};
use vuuut_db::pool::connect_test;
use vuuut_db::repos::properties as props;
use vuuut_db::repos::property_feeds as idx;

fn feed_input() -> FeedInput {
    FeedInput {
        name: "Maine MLS".into(),
        kind: "reso".into(),
        url: "https://api.mls.test/odata".into(),
        token: Some("secret".into()),
        resource: "Property".into(),
        auto_publish: true,
        sync_minutes: 60,
        status: "active".into(),
        ..Default::default()
    }
}

fn record(key: &str, status: &str, price: i64, modified: &str) -> serde_json::Value {
    json!({
        "ListingKey": key, "ListingId": format!("ME-{key}"), "StandardStatus": status, "PropertyType": "Residential", "PropertySubType": "Single Family Residence",
        "ListPrice": price, "BedroomsTotal": 3, "BathroomsTotalInteger": 2, "LivingArea": 1500, "UnparsedAddress": format!("{key} Main St"), "City": "Portland",
        "StateOrProvince": "ME", "Latitude": 43.66, "Longitude": -70.25, "PublicRemarks": "A lovely home with a long description of its charms.",
        "ListOfficeName": "Coastal Realty", "ListAgentFullName": "Jane Doe", "ModificationTimestamp": modified,
        "Media": [{"MediaURL": "https://cdn.test/a.jpg", "Order": 0}]
    })
}

#[tokio::test]
async fn feeds_bring_listings_in_keep_staff_choices_and_take_them_down() {
    let test = connect_test().await.unwrap();
    let db = test.pool();
    let feed_id = idx::save_feed(&db, None, &feed_input()).await.unwrap();
    let feed = idx::find_feed(&db, &feed_id).await.unwrap();
    assert_eq!(feed.token, "secret");
    // A blank token on save keeps the stored one.
    idx::save_feed(&db, Some(&feed_id), &FeedInput { token: None, name: "Maine Listings".into(), ..feed_input() })
        .await
        .unwrap();
    let feed = idx::find_feed(&db, &feed_id).await.unwrap();
    assert_eq!((feed.name.as_str(), feed.token.as_str()), ("Maine Listings", "secret"));
    assert!(feed.due(chrono::Utc::now()) && feed.full_due(chrono::Utc::now()), "never synced: due");

    let fref = idx::props_feed::FeedRef { id: &feed_id, auto_publish: true, include_closed: false };
    let one = map_record(&record("101", "Active", 400_000, "2026-11-01T00:00:00Z")).unwrap();
    assert!(matches!(idx::upsert_listing(&db, &fref, &one).await.unwrap(), idx::Upsert::Added));
    let p = idx::find_by_key(&db, &feed_id, "101").await.unwrap();
    assert_eq!(
        (p.source.as_str(), p.mls_number.as_str(), p.list_office.as_str(), p.status.as_str()),
        ("idx", "ME-101", "Coastal Realty", "published")
    );
    assert!(props::type_by_slug(&db, "house").await.is_some(), "the type is made on the way in");
    // The same timestamp again changes nothing.
    assert!(matches!(idx::upsert_listing(&db, &fref, &one).await.unwrap(), idx::Upsert::Unchanged));
    // Staff feature it and take it off the site; the next update keeps that.
    let mut by_hand = props::input_of(&p);
    by_hand.featured = true;
    by_hand.status = "draft".into();
    by_hand.seo_title = "Our pick".into();
    props::update(&db, &p.id, &by_hand).await.unwrap();
    let cheaper = map_record(&record("101", "Pending", 389_000, "2026-11-02T00:00:00Z")).unwrap();
    assert!(matches!(idx::upsert_listing(&db, &fref, &cheaper).await.unwrap(), idx::Upsert::Updated));
    let p = props::find(&db, &p.id).await.unwrap();
    assert_eq!(
        (p.price_cents, p.market.as_str(), p.is_featured(), p.status.as_str(), p.seo_title.as_str()),
        (38_900_000, "under_offer", true, "draft", "Our pick")
    );
    assert_eq!(idx::high_water(&db, &feed_id).await.as_deref(), Some("2026-11-02T00:00:00Z"));
    // A second listing; then the MLS withdraws the first and closes nothing else.
    idx::upsert_listing(&db, &fref, &map_record(&record("102", "Active", 250_000, "2026-11-03T00:00:00Z")).unwrap())
        .await
        .unwrap();
    let second = idx::find_by_key(&db, &feed_id, "102").await.unwrap();
    let member = vuuut_core::ids::new_id();
    assert!(idx::toggle_favorite(&db, &member, &second.id).await.unwrap());
    let gone = map_record(&record("101", "Withdrawn", 0, "2026-11-04T00:00:00Z")).unwrap();
    assert!(matches!(idx::upsert_listing(&db, &fref, &gone).await.unwrap(), idx::Upsert::Removed));
    assert!(idx::find_by_key(&db, &feed_id, "101").await.is_none());
    // Sold listings come down unless the feed keeps them.
    let sold = map_record(&record("102", "Closed", 250_000, "2026-11-05T00:00:00Z")).unwrap();
    let keep = idx::props_feed::FeedRef { include_closed: true, ..fref };
    assert!(matches!(idx::upsert_listing(&db, &keep, &sold).await.unwrap(), idx::Upsert::Updated));
    assert_eq!(idx::find_by_key(&db, &feed_id, "102").await.unwrap().market, "sold");
    // A full sync that no longer sees 102 takes it — and members' favourites of it — down.
    let seen: HashSet<String> = ["999".to_string()].into_iter().collect();
    assert_eq!(idx::remove_missing(&db, &feed_id, &seen).await.unwrap(), 1);
    assert!(idx::favorite_ids(&db, &member).await.is_empty());
    // Runs are recorded on the feed.
    let run = idx::start_run(&db, &feed_id, true).await.unwrap();
    idx::finish_run(&db, &run, &feed_id, true, idx::Tally { added: 2, updated: 1, removed: 1, skipped: 0 }, None)
        .await
        .unwrap();
    let feed = idx::find_feed(&db, &feed_id).await.unwrap();
    assert_eq!((feed.last_status.as_str(), feed.last_message.as_str()), ("ok", "2 new, 1 updated, 1 taken down"));
    assert!(!feed.due(chrono::Utc::now()) && !feed.full_due(chrono::Utc::now()));
    idx::upsert_listing(&db, &fref, &map_record(&record("103", "Active", 1, "2026-11-06T00:00:00Z")).unwrap())
        .await
        .unwrap();
    assert_eq!(idx::delete_feed(&db, &feed_id).await.unwrap(), 1, "deleting a feed takes its listings");
}

#[tokio::test]
async fn saved_searches_find_new_matches_once() {
    let test = connect_test().await.unwrap();
    let db = test.pool();
    let member = vuuut_core::ids::new_id();
    let id = idx::save_search(&db, &member, "3+ bed homes in Portland", "beds=3&city=Portland", "daily").await.unwrap();
    assert_eq!(idx::searches(&db, &member).await.len(), 1);
    assert_eq!(idx::alerting_searches(&db).await.len(), 1);
    let ids = vec!["a".repeat(24), "b".repeat(24)];
    idx::mark_sent(&db, &id, &ids[..1], true).await.unwrap();
    assert_eq!(idx::unsent(&db, &id, &ids).await, vec!["b".repeat(24)], "never the same listing twice");
    assert!(idx::find_search(&db, &id).await.unwrap().last_sent_at.is_some());
    idx::set_frequency(&db, &id, "off").await.unwrap();
    assert!(idx::alerting_searches(&db).await.is_empty());
    idx::delete_search(&db, &id).await.unwrap();
    assert!(idx::searches(&db, &member).await.is_empty());
    // Published-since narrows a search to new listings.
    let mut input = vuuut_core::properties::PropertyInput {
        title: "New home".into(),
        slug: "new-home".into(),
        status: "published".into(),
        purpose: "sale".into(),
        market: "available".into(),
        price_cents: 100,
        ..Default::default()
    };
    input.city = "Portland".into();
    props::insert(&db, &input).await.unwrap();
    let future = vuuut_core::dates::to_db_string(&(chrono::Utc::now() + chrono::Duration::days(1)));
    let past = vuuut_core::dates::to_db_string(&(chrono::Utc::now() - chrono::Duration::days(1)));
    let count = |since: String| {
        let db = db.clone();
        async move {
            props::browse(&db, &props::Browse { public: true, since: Some(&since), limit: 10, ..Default::default() })
                .await
                .unwrap()
                .1
        }
    };
    assert_eq!((count(past).await, count(future).await), (1, 0));
}
