//! The forums repository, on SQLite by default and on MySQL when
//! VUUUT_TEST_MYSQL_URL is set.
use vuuut_core::forums::ForumInput;
use vuuut_db::pool::connect_test;
use vuuut_db::repos::forums as repo;

async fn person(db: &vuuut_db::Db, name: &str) -> String {
    let id = vuuut_core::ids::new_id();
    repo::ensure_profile(db, &id, name, &format!("{}@example.test", name.to_lowercase())).await.unwrap();
    id
}

async fn forum(db: &vuuut_db::Db, name: &str, parent: Option<&str>) -> String {
    repo::save_forum(
        db,
        None,
        &ForumInput {
            kind: "forum".into(),
            name: name.into(),
            slug: name.to_lowercase(),
            tint: "blue".into(),
            read_access: "everyone".into(),
            post_access: "members".into(),
            layout: "qa".into(),
            moderation: "inherit".into(),
            ..Default::default()
        },
        parent,
    )
    .await
    .unwrap()
}

#[tokio::test]
async fn topics_posts_and_counters_stay_true() {
    let test = connect_test().await.unwrap();
    let db = test.pool();
    let ada = person(&db, "Ada").await;
    let ben = person(&db, "Ben").await;
    assert_eq!(repo::profile(&db, &ada).await.unwrap().username, "ada");
    let other = repo::ensure_profile(&db, &vuuut_core::ids::new_id(), "Ada", "ada2@example.test").await.unwrap();
    assert_eq!(other.username, "ada2", "a taken username gets a number");
    let f = forum(&db, "Help", None).await;
    let tags = vec!["setup".to_string(), "sync".to_string()];
    let (t, first) = repo::create_topic(
        &db,
        &repo::NewTopic {
            forum_id: &f,
            member_id: &ada,
            title: "How do I start?",
            tags: &tags,
            body: "Long *markdown* body\n\nwith lines",
            status: "published",
        },
    )
    .await
    .unwrap();
    assert_eq!((first.number, t.slug.as_str(), t.tags()), (1, "how-do-i-start", tags.clone()));
    assert_eq!(
        repo::find_post(&db, &first.id).await.unwrap().body,
        "Long *markdown* body\n\nwith lines",
        "long text survives the read"
    );
    let (t2, _) = repo::create_topic(
        &db,
        &repo::NewTopic {
            forum_id: &f,
            member_id: &ben,
            title: "How do I start?",
            tags: &[],
            body: "again",
            status: "published",
        },
    )
    .await
    .unwrap();
    assert_eq!(t2.slug, "how-do-i-start-2", "slugs stay unique");
    let r1 = repo::create_post(
        &db,
        &repo::NewPost {
            topic_id: &t.id,
            member_id: &ben,
            body: "Like this",
            reply_to: Some(&first.id),
            status: "published",
        },
    )
    .await
    .unwrap();
    let held = repo::create_post(
        &db,
        &repo::NewPost { topic_id: &t.id, member_id: &ben, body: "held", reply_to: None, status: "pending" },
    )
    .await
    .unwrap();
    assert_eq!((r1.number, held.number), (2, 3));
    assert!(repo::toggle_like(&db, &r1.id, &ada).await.unwrap());
    repo::set_solved(&db, &t.id, Some(&r1.id)).await.unwrap();
    let t = repo::find_topic(&db, &t.id).await.unwrap();
    assert_eq!((t.reply_count, t.like_count, t.last_number), (1, 1, 2), "a held reply is not counted");
    let fo = repo::find_forum(&db, &f).await.unwrap();
    assert_eq!((fo.topic_count, fo.post_count, fo.last_post_id.is_some()), (2, 3, true));
    let pb = repo::profile(&db, &ben).await.unwrap();
    assert_eq!((pb.post_count, pb.topic_count, pb.likes_received, pb.solutions), (2, 1, 1, 1));
    // The reader sees published posts and their own held one; a moderator sees all.
    assert_eq!(repo::topic_posts(&db, &t.id, Some(&ada), false, 20, 0).await.1, 2);
    assert_eq!(repo::topic_posts(&db, &t.id, Some(&ben), false, 20, 0).await.1, 3);
    assert_eq!(repo::topic_posts(&db, &t.id, None, true, 20, 0).await.1, 3);
    assert_eq!(repo::position_in_topic(&db, &t.id, 2, None, false).await, 2);
    // Approving recounts.
    repo::set_post_status(&db, &held.id, "published").await.unwrap();
    assert_eq!(repo::find_topic(&db, &t.id).await.unwrap().reply_count, 2);
    // Deleting the accepted answer clears it; deleting the opening post deletes the topic.
    repo::delete_post(&db, &r1.id).await.unwrap();
    assert!(repo::find_topic(&db, &t.id).await.unwrap().solved_post_id.is_none());
    assert_eq!(repo::profile(&db, &ben).await.unwrap().solutions, 0);
    repo::delete_post(&db, &first.id).await.unwrap();
    assert!(repo::find_topic(&db, &t.id).await.is_none());
    assert_eq!(repo::find_forum(&db, &f).await.unwrap().topic_count, 1);
}

#[tokio::test]
async fn lists_reads_watching_and_search() {
    let test = connect_test().await.unwrap();
    let db = test.pool();
    let ada = person(&db, "Ada").await;
    let ben = person(&db, "Ben").await;
    let open = forum(&db, "Open", None).await;
    let closed = forum(&db, "Closed", None).await;
    let one = vec!["rust".to_string()];
    let (a, _) = repo::create_topic(
        &db,
        &repo::NewTopic {
            forum_id: &open,
            member_id: &ada,
            title: "Borrow checker help",
            tags: &one,
            body: "lifetimes confuse me",
            status: "published",
        },
    )
    .await
    .unwrap();
    let (b, _) = repo::create_topic(
        &db,
        &repo::NewTopic {
            forum_id: &closed,
            member_id: &ada,
            title: "Secret plans",
            tags: &[],
            body: "shh",
            status: "published",
        },
    )
    .await
    .unwrap();
    repo::create_topic(
        &db,
        &repo::NewTopic {
            forum_id: &open,
            member_id: &ben,
            title: "Held topic",
            tags: &[],
            body: "wait",
            status: "pending",
        },
    )
    .await
    .unwrap();
    let readable = vec![open.clone()];
    let titles = |v: Vec<repo::Topic>| v.into_iter().map(|t| t.title).collect::<Vec<_>>();
    let (list, total) =
        repo::topics(&db, &repo::TopicQuery { forum_ids: Some(&readable), limit: 20, ..Default::default() }).await;
    assert_eq!(
        (titles(list), total),
        (vec!["Borrow checker help".to_string()], 1),
        "unreadable forums and held topics stay out"
    );
    let (mine, _) = repo::topics(
        &db,
        &repo::TopicQuery { forum_ids: Some(&readable), pending_for: Some(&ben), limit: 20, ..Default::default() },
    )
    .await;
    assert_eq!(mine.len(), 2, "the author sees their own held topic");
    assert_eq!(
        repo::topics(
            &db,
            &repo::TopicQuery { forum_ids: Some(&readable), tag: Some("rust"), limit: 20, ..Default::default() }
        )
        .await
        .1,
        1
    );
    assert_eq!(
        repo::topics(&db, &repo::TopicQuery { forum_ids: Some(&[]), limit: 20, ..Default::default() }).await.1,
        0
    );
    assert_eq!(
        repo::topics(
            &db,
            &repo::TopicQuery { forum_ids: Some(&readable), unanswered: true, limit: 20, ..Default::default() }
        )
        .await
        .1,
        1
    );
    // Search finds post text, only in readable forums.
    let (hits, n) = repo::search_posts(&db, "LIFETIMES", &readable, 20, 0).await;
    assert_eq!((n, hits[0].topic_id.as_str()), (1, a.id.as_str()));
    assert_eq!(repo::search_posts(&db, "shh", &readable, 20, 0).await.1, 0);
    // Unread: Ben read topic a up to post 1, then Ada replies.
    repo::mark_read(&db, &ben, &a.id, 1).await;
    repo::mark_read(&db, &ben, &a.id, 0).await;
    assert_eq!(
        repo::reads(&db, &ben, std::slice::from_ref(&a.id)).await.get(&a.id),
        Some(&1),
        "reading never goes backwards"
    );
    assert_eq!(
        repo::topics(
            &db,
            &repo::TopicQuery { forum_ids: Some(&readable), unread_for: Some(&ben), limit: 20, ..Default::default() }
        )
        .await
        .1,
        0
    );
    repo::create_post(
        &db,
        &repo::NewPost { topic_id: &a.id, member_id: &ada, body: "more", reply_to: None, status: "published" },
    )
    .await
    .unwrap();
    assert_eq!(
        repo::topics(
            &db,
            &repo::TopicQuery { forum_ids: Some(&readable), unread_for: Some(&ben), limit: 20, ..Default::default() }
        )
        .await
        .1,
        1
    );
    repo::mark_all_read(&db, &ben, &readable).await;
    assert_eq!(
        repo::topics(
            &db,
            &repo::TopicQuery { forum_ids: Some(&readable), unread_for: Some(&ben), limit: 20, ..Default::default() }
        )
        .await
        .1,
        0
    );
    // Watching, bookmarks, notifications.
    repo::watch(&db, &ben, "topic", &a.id).await.unwrap();
    repo::watch(&db, &ben, "topic", &a.id).await.unwrap();
    assert_eq!(repo::watchers(&db, "topic", &a.id).await, vec![ben.clone()]);
    assert_eq!(
        repo::topics(
            &db,
            &repo::TopicQuery { forum_ids: Some(&readable), watched_by: Some(&ben), limit: 20, ..Default::default() }
        )
        .await
        .1,
        1
    );
    let first = a.first_post_id.clone().unwrap();
    assert!(repo::toggle_bookmark(&db, &ben, &first).await.unwrap());
    assert_eq!(repo::bookmarks(&db, &ben, 10).await.len(), 1);
    repo::notify(&db, &ada, Some(&ben), "like", Some(&a.id), Some(&first)).await;
    repo::notify(&db, &ada, Some(&ben), "like", Some(&a.id), Some(&first)).await;
    repo::notify(&db, &ben, Some(&ben), "like", Some(&a.id), Some(&first)).await;
    assert_eq!(
        (repo::unread_notifications(&db, &ada).await, repo::unread_notifications(&db, &ben).await),
        (1, 0),
        "no repeats, nothing for oneself"
    );
    repo::mark_notifications_read(&db, &ada, Some(&a.id)).await;
    assert_eq!(repo::unread_notifications(&db, &ada).await, 0);
    // Moving recounts both forums; deleting a forum takes its topics.
    repo::move_topic(&db, &b.id, &open).await.unwrap();
    assert_eq!(
        (
            repo::find_forum(&db, &open).await.unwrap().topic_count,
            repo::find_forum(&db, &closed).await.unwrap().topic_count
        ),
        (2, 0)
    );
    repo::delete_forum(&db, &open).await.unwrap();
    assert!(repo::find_topic(&db, &a.id).await.is_none() && repo::bookmarks(&db, &ben, 10).await.is_empty());
    assert_eq!(repo::popular_tags(&db, &readable, 5).await, Vec::<(String, i64)>::new());
}
