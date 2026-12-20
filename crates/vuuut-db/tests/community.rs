//! The community repository, on SQLite by default and on MySQL when
//! VUUUT_TEST_MYSQL_URL is set.
use std::collections::HashMap;
use vuuut_core::community::{GroupInput, ProfileInput};
use vuuut_db::pool::connect_test;
use vuuut_db::repos::community as repo;

async fn person(db: &vuuut_db::Db, handle: &str) -> String {
    let id = vuuut_core::ids::new_id();
    repo::save_profile(
        db,
        &id,
        &ProfileInput {
            handle: handle.into(),
            display_name: handle.to_uppercase(),
            bio: "Line one\nline two".into(),
            fields: HashMap::from([("company".to_string(), "Acme".to_string())]),
            messages: "everyone".into(),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    id
}

async fn say(db: &vuuut_db::Db, who: &str, group: Option<&str>, parent: Option<&str>, body: &str) -> repo::Post {
    repo::create_post(
        db,
        &repo::NewPost {
            member_id: who,
            group_id: group,
            parent_id: parent,
            kind: "status",
            body,
            image: "",
            status: "published",
        },
    )
    .await
    .unwrap()
}

#[tokio::test]
async fn counters_are_recomputed_and_profiles_round_trip() {
    let test = connect_test().await.unwrap();
    let db = test.pool();
    let a = person(&db, "ada").await;
    let b = person(&db, "ben").await;
    let p = repo::profile(&db, &a).await.unwrap();
    assert_eq!(
        (p.bio.as_str(), p.fields().get("company").map(String::as_str)),
        ("Line one\nline two", Some("Acme")),
        "long text and JSON survive the read"
    );
    assert!(repo::handle_taken(&db, "ada", &b).await && !repo::handle_taken(&db, "ada", &a).await);
    let post = say(&db, &a, None, None, "hello").await;
    say(&db, &b, None, Some(&post.id), "hi").await;
    say(&db, &b, None, Some(&post.id), "again").await;
    assert!(repo::toggle_like(&db, &post.id, &b).await.unwrap());
    assert!(!repo::toggle_like(&db, &post.id, &b).await.unwrap(), "a second tap unlikes");
    repo::toggle_like(&db, &post.id, &b).await.unwrap();
    repo::follow(&db, &b, &a).await.unwrap();
    assert!(!repo::follow(&db, &b, &a).await.unwrap(), "following twice is a no-op");
    let post = repo::find_post(&db, &post.id).await.unwrap();
    assert_eq!((post.like_count, post.comment_count), (1, 2));
    let (pa, pb) = (repo::profile(&db, &a).await.unwrap(), repo::profile(&db, &b).await.unwrap());
    assert_eq!((pa.post_count, pa.follower_count, pb.following_count), (1, 1, 1), "comments are not counted as posts");
    let existing = repo::existing_handles(&db, &["ada".into(), "zed".into()]).await;
    assert!(existing.contains("ada") && !existing.contains("zed"));
}

#[tokio::test]
async fn feeds_respect_groups_authors_blocks_and_status() {
    let test = connect_test().await.unwrap();
    let db = test.pool();
    let a = person(&db, "ada").await;
    let b = person(&db, "ben").await;
    let open = repo::save_group(
        &db,
        None,
        &GroupInput {
            name: "Open".into(),
            slug: "open".into(),
            privacy: "public".into(),
            tint: "blue".into(),
            ..Default::default()
        },
        Some(&a),
    )
    .await
    .unwrap();
    let closed = repo::save_group(
        &db,
        None,
        &GroupInput {
            name: "Closed".into(),
            slug: "closed".into(),
            privacy: "private".into(),
            tint: "blue".into(),
            ..Default::default()
        },
        Some(&a),
    )
    .await
    .unwrap();
    assert_eq!(repo::membership(&db, &closed, &a).await.unwrap().role, "owner");
    say(&db, &a, None, None, "main").await;
    say(&db, &a, Some(&open), None, "in open").await;
    say(&db, &a, Some(&closed), None, "in closed").await;
    let held = repo::create_post(
        &db,
        &repo::NewPost {
            member_id: &b,
            group_id: None,
            parent_id: None,
            kind: "status",
            body: "held",
            image: "",
            status: "pending",
        },
    )
    .await
    .unwrap();
    let bodies = |v: Vec<repo::Post>| v.into_iter().map(|p| p.body).collect::<Vec<_>>();
    let public = repo::public_group_ids(&db).await;
    let anyone =
        bodies(repo::feed(&db, &repo::Feed { visible_groups: Some(&public), limit: 20, ..Default::default() }).await);
    assert!(anyone.contains(&"main".to_string()) && anyone.contains(&"in open".to_string()));
    assert!(!anyone.contains(&"in closed".to_string()) && !anyone.contains(&"held".to_string()));
    let own = bodies(
        repo::feed(
            &db,
            &repo::Feed { visible_groups: Some(&public), pending_for: Some(&b), limit: 20, ..Default::default() },
        )
        .await,
    );
    assert!(own.contains(&"held".to_string()), "authors see their own held posts");
    let hidden = vec![a.clone()];
    assert!(repo::feed(&db, &repo::Feed { hide_authors: &hidden, limit: 20, ..Default::default() })
        .await
        .iter()
        .all(|p| p.member_id != a));
    assert_eq!(repo::feed(&db, &repo::Feed { search: Some("OPEN"), limit: 20, ..Default::default() }).await.len(), 1);
    assert_eq!(repo::find_group(&db, &open).await.unwrap().post_count, 1);
    repo::set_post_status(&db, &held.id, "published").await.unwrap();
    assert_eq!(repo::profile(&db, &b).await.unwrap().post_count, 1);
    // Blocks run both ways and end follows.
    repo::follow(&db, &a, &b).await.unwrap();
    repo::block(&db, &b, &a).await.unwrap();
    assert!(repo::blocked_between(&db, &a, &b).await && !repo::is_following(&db, &a, &b).await);
    assert_eq!(repo::hidden_from(&db, &a).await, vec![b.clone()]);
}

#[tokio::test]
async fn messages_notifications_and_removing_someone() {
    let test = connect_test().await.unwrap();
    let db = test.pool();
    let a = person(&db, "ada").await;
    let b = person(&db, "ben").await;
    let t = repo::start_thread(&db, &a, std::slice::from_ref(&b), "", "hi").await.unwrap();
    assert_eq!(repo::direct_thread(&db, &b, &a).await.as_deref(), Some(t.as_str()));
    assert_eq!((repo::unread_threads(&db, &b).await, repo::unread_threads(&db, &a).await), (1, 0));
    repo::mark_read(&db, &t, &b).await;
    assert_eq!(repo::unread_threads(&db, &b).await, 0);
    let list = repo::threads(&db, &b).await;
    assert_eq!((list.len(), list[0].last_body.as_str(), list[0].others.clone()), (1, "hi", vec![a.clone()]));
    repo::leave_thread(&db, &t, &b).await.unwrap();
    assert!(repo::threads(&db, &b).await.is_empty());
    repo::add_message(&db, &t, &a, "still there?").await.unwrap();
    assert_eq!(repo::threads(&db, &b).await.len(), 1, "a new message brings the conversation back");
    // Notifications: none to oneself, none twice while unread.
    repo::notify(&db, &a, Some(&a), "like", None, None, None).await;
    repo::notify(&db, &a, Some(&b), "follow", None, None, None).await;
    repo::notify(&db, &a, Some(&b), "follow", None, None, None).await;
    assert_eq!(repo::unread_notifications(&db, &a).await, 1);
    repo::mark_notifications_read(&db, &a).await;
    assert_eq!(repo::unread_notifications(&db, &a).await, 0);
    // Reports: one open report per person per thing.
    assert!(repo::report(&db, &b, "member", &a, "x").await.unwrap());
    assert!(!repo::report(&db, &b, "member", &a, "again").await.unwrap());
    repo::close_reports(&db, "member", &a, "resolved", "done").await.unwrap();
    assert!(repo::reports(&db, "open", 10).await.is_empty());
    // Removing Ben deletes what he wrote and every link to him.
    let p = say(&db, &a, None, None, "post").await;
    say(&db, &b, None, Some(&p.id), "comment").await;
    repo::follow(&db, &b, &a).await.unwrap();
    repo::delete_profile(&db, &b).await.unwrap();
    assert!(repo::profile(&db, &b).await.is_none());
    assert_eq!(repo::find_post(&db, &p.id).await.unwrap().comment_count, 0);
    assert_eq!(repo::profile(&db, &a).await.unwrap().follower_count, 0);
    let s = repo::stats(&db).await;
    assert_eq!(s.members, 1);
}
