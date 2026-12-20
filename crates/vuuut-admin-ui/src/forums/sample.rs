//! "Load a sample board": the community forums of Fieldnotes, a made-up
//! note-taking app — four categories, ten forums (one a subforum, one Q&A,
//! one for paid members, one for staff announcements), ten members with
//! photos, ranks and a moderator, and two weeks of topics with Markdown
//! replies, quotes, @mentions, code, likes, tags, accepted answers, a
//! pinned topic, an announcement, a closed topic, a reply awaiting approval
//! and an open report — so every screen, here and on the site, can be seen
//! working. The members are `@example.com` addresses and are never emailed.

use super::*;

const IMG: &str = "https://images.unsplash.com/photo-";

/// name, username, title, portrait, signature.
const PEOPLE: &[(&str, &str, &str, &str, &str)] = &[
    ("Maya Chen", "maya", "", "1494790108377-be9c29b29330", "Designer. Notes are thinking you can see."),
    ("Daniel Okoro", "danielo", "", "1500648767791-00dcc994a43e", ""),
    ("Sofia Reyes", "sofia", "Beta tester", "1438761681033-6461ffad8d80", "Shooting film, taking notes, losing pens."),
    ("Liam Walsh", "liamw", "", "1507003211169-0a1dd7228f2d", "`cargo build` and coffee."),
    ("Aisha Khan", "aisha", "", "1544005313-94ddf0286df2", ""),
    ("Tom Becker", "tomb", "", "1472099645785-5658abf4ff4e", ""),
    ("Ella Morgan", "ella", "", "1534528741775-53994a69daeb", "Sketchbook #47 and counting."),
    ("Ravi Patel", "ravi", "Power user", "1506794778202-cad84cf45f1d", "Graphs or it didn't happen."),
    ("Grace Hart", "grace", "Community team", "1517841905240-472988babdf9", "Here to help — ping me with @grace."),
    ("Hugo Lowe", "hugo", "", "1519345182560-3f2917c472ef", ""),
];
const MODERATOR: usize = 8;

/// kind, parent (index), name, description, icon, tint, read, post, layout.
type Board = (
    &'static str,
    Option<usize>,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
);
const BOARD: &[Board] = &[
    (
        "category",
        None,
        "Welcome",
        "News from the team, and the place to say hello.",
        "👋",
        "blue",
        "everyone",
        "members",
        "discussion",
    ),
    (
        "forum",
        Some(0),
        "Announcements",
        "Releases, roadmaps and news from the Fieldnotes team.",
        "📣",
        "blue",
        "everyone",
        "moderators",
        "discussion",
    ),
    (
        "forum",
        Some(0),
        "Introductions",
        "New here? Tell us who you are and what you write down.",
        "🙌",
        "teal",
        "everyone",
        "members",
        "discussion",
    ),
    (
        "category",
        None,
        "Help & Support",
        "Ask questions and get answers from the team and other members.",
        "🛟",
        "green",
        "everyone",
        "members",
        "discussion",
    ),
    (
        "forum",
        Some(3),
        "Getting started",
        "Your first notebooks, shortcuts and the basics. Mark the answer that helped.",
        "❓",
        "green",
        "everyone",
        "members",
        "qa",
    ),
    (
        "forum",
        Some(3),
        "Troubleshooting",
        "Something not working? Describe what you expected and what happened.",
        "🛠",
        "amber",
        "everyone",
        "members",
        "qa",
    ),
    (
        "forum",
        Some(5),
        "Sync & backups",
        "Everything about syncing between devices and keeping your notes safe.",
        "☁️",
        "teal",
        "everyone",
        "members",
        "qa",
    ),
    (
        "category",
        None,
        "Community",
        "Workflows, ideas and everything else.",
        "✨",
        "purple",
        "everyone",
        "members",
        "discussion",
    ),
    (
        "forum",
        Some(7),
        "Show & tell",
        "Share your setups, templates and the systems that work for you.",
        "🎨",
        "pink",
        "everyone",
        "members",
        "discussion",
    ),
    (
        "forum",
        Some(7),
        "Feature requests",
        "Ideas for Fieldnotes. Like the ones you want most.",
        "💡",
        "amber",
        "everyone",
        "members",
        "discussion",
    ),
    (
        "forum",
        Some(7),
        "Off-topic",
        "Books, pens, coffee — anything that isn't Fieldnotes.",
        "☕",
        "slate",
        "everyone",
        "members",
        "discussion",
    ),
    (
        "forum",
        Some(7),
        "Supporters' lounge",
        "A quiet room for paid supporters: early builds and a direct line to the team.",
        "💎",
        "purple",
        "paid",
        "paid",
        "discussion",
    ),
];

/// A reply: author, hours after the topic started, body, likers.
type Reply = (usize, i64, &'static str, &'static [usize]);
/// forum, author, hours ago, title, tags, body, views, likers, sticky, locked, replies, accepted reply.
type Sample = (
    usize,
    usize,
    i64,
    &'static str,
    &'static str,
    &'static str,
    i64,
    &'static [usize],
    i64,
    bool,
    &'static [Reply],
    Option<usize>,
);

const TOPICS: &[Sample] = &[
    (1, MODERATOR, 330, "Welcome to the Fieldnotes forums 👋", "welcome, guidelines",
     "Hi everyone, and welcome!\n\nThis is the place to ask questions, share how you work, and tell us what to build next. A few things to know:\n\n- **Search first** — there's a good chance someone has asked already.\n- In **Getting started** and **Troubleshooting**, mark the reply that solved it with *Accept answer*, so the next person finds it fast.\n- Be kind. We have [a short set of guidelines](https://example.com/guidelines) and moderators read every report.\n\nIntroduce yourself in **Introductions** — we'd love to know what you write down. 🙂",
     1840, &[0, 1, 2, 3, 4, 5, 6, 7, 9], 2, false,
     &[(0, 2, "Thanks @grace! Happy to be here.", &[8]), (9, 30, "Just found this. Is there a dark mode for the forums too? 😄", &[]), (MODERATOR, 31, "@hugo the forums follow your system setting — try switching your OS to dark.", &[9])], None),
    (1, MODERATOR, 50, "Fieldnotes 3.2 is out: backlinks, faster search and a new export", "release, changelog",
     "Version **3.2** is rolling out today on every platform.\n\n### What's new\n\n1. **Backlinks** — every note now shows the notes that link to it.\n2. **Search** is up to 4× faster on large libraries.\n3. **Export to Markdown** keeps your folders and attachments.\n\n### Fixed\n\n- Sync could stall after waking from sleep (thanks @sofia for the logs!)\n- Pasting tables from spreadsheets keeps their columns\n\nAs always, tell us what you think below.",
     960, &[0, 2, 3, 4, 7, 9], 1, false,
     &[(7, 3, "Backlinks! Finally. My Zettelkasten thanks you.", &[0, 3, 8]), (2, 5, "Confirmed the sync fix on my laptop — no more stalls after sleep. 🎉", &[8, 3]), (3, 7, "Search is noticeably snappier on my 9,000-note library. Nice work.", &[8])], None),
    (2, 9, 300, "Hello from Cardiff — student, notebook hoarder", "introductions",
     "Hi all! I'm Hugo, studying product design. I've got about six half-filled paper notebooks and I'm trying to move everything into Fieldnotes. Any tips for a beginner?",
     210, &[0, 8, 6], 0, false,
     &[(0, 1, "Welcome Hugo! Start small: one notebook for *inbox*, one for *projects*. Move things out of the inbox once a week.", &[9, 8, 2]), (6, 4, "Photograph the paper pages and attach them — searching handwriting works better than you'd think.", &[9, 0]), (9, 6, "Both great tips, thank you!", &[])], None),
    (2, 7, 140, "Data scientist, cyclist, tea snob", "introductions",
     "Ravi here. I use Fieldnotes for lab notes and ride logs. Happy to help anyone who wants to chart things from their notes.", 160, &[0, 3, 8], 0, false,
     &[(3, 2, "Ride logs in notes is a great idea. Do you use templates?", &[7]), (7, 3, "@liamw yes — I'll post mine in **Show & tell**.", &[3])], None),
    (4, 9, 120, "How do I make a note appear in two notebooks?", "notebooks, tags, beginner",
     "I want a note about a class project to live in both *University* and *Projects*. Is that possible or do I have to duplicate it?",
     340, &[], 0, false,
     &[(0, 1, "Notes live in one notebook, but you can **tag** them and use a saved search. Tag it `#projects`, then save a search for that tag — it behaves like a second notebook.", &[9, 8, 7, 2]), (7, 2, "Or link it: type `[[` in any note and pick it. With 3.2 you'll see the backlink from the other side.", &[9, 0]), (9, 3, "Tags + saved search is exactly what I needed. Thanks @maya!", &[0])], Some(0)),
    (4, 4, 80, "Keyboard shortcut to jump between notes?", "shortcuts",
     "Is there a quick way to jump to a note without the mouse? Something like a command palette?", 190, &[], 0, false,
     &[(3, 1, "`Ctrl/⌘ + K` opens the quick switcher. Start typing the title and press Enter.", &[4, 0, 7]), (4, 2, "Life changing. Thank you!", &[3])], Some(0)),
    (5, 2, 160, "Images missing after importing from another app", "import, images",
     "I imported ~400 notes from a ZIP export and the text came through, but every image shows a broken icon. The images *are* in the ZIP, in a folder called `assets`.\n\nAny idea what's going on?", 280, &[], 0, false,
     &[(3, 2, "Is the `assets` folder next to the notes, or inside a parent folder? The importer looks for paths relative to each note.", &[2]),
       (2, 3, "It was one level up. Moving it next to the notes and re-importing… worked for half of them.", &[]),
       (MODERATOR, 5, "The other half are probably images with spaces in their names. The importer in 3.1 didn't decode `%20`. That's fixed in **3.2** — update, delete the imported notebook and import again.\n\n```\nFieldnotes → Settings → Import → Choose ZIP\n```", &[2, 3, 7, 0]),
       (2, 9, "Updated to 3.2, re-imported, every image is there. Thank you @grace! 🙏", &[8])], Some(2)),
    (6, 3, 70, "Sync conflict copies keep appearing", "sync, conflicts",
     "Every few days I find notes called `Meeting notes (conflict)`. I only edit on my laptop and phone, never at the same time. What causes this?", 220, &[], 0, false,
     &[(7, 2, "Do you have the phone set to sync only on Wi-Fi? If it edits offline and syncs later, a later laptop edit can conflict.", &[3]),
       (3, 4, "That's it — Wi-Fi only was on. I'll turn it off and see.", &[]),
       (MODERATOR, 6, "Good catch @ravi. One more thing: open **Settings → Sync → Conflicts** and choose *Keep the newest* if you'd rather not get copies at all.", &[3, 7])], Some(2)),
    (8, 7, 110, "My ride-log template (with a chart)", "templates, workflow",
     "As promised in my intro, here's the template I use for every ride:\n\n```markdown\n# Ride — {{date}}\n- Distance: \n- Time: \n- Avg HR: \n- How it felt: \n```\n\nOnce a month I export the notebook and chart distance over time. It's the most motivating thing I've built.\n\n> Tip: put the numbers first so they're easy to export.", 410, &[0, 3, 5, 6, 9], 0, false,
     &[(3, 2, "Stealing this for my running logs. Do you parse the export with a script?", &[7]), (7, 3, "@liamw a tiny Python script, yes — happy to share it.", &[3, 0]), (5, 6, "Lovely. I do the same for woodworking projects: materials, hours, what went wrong.", &[7, 6])], None),
    (8, 6, 60, "Sketchbook scans + Fieldnotes = ❤️", "art, workflow",
     "I scan every sketchbook page and drop it into a note with the date and the place. Being able to search \"market\" and see every market sketch from three years is magic.", 150, &[0, 2, 4, 8], 0, false, &[(2, 1, "This is beautiful. Do you tag by place too?", &[6]), (6, 2, "@sofia by place and by medium — `#ink`, `#watercolour`.", &[2])], None),
    (9, 1, 200, "Feature request: daily note that opens on launch", "feature-request, daily-notes",
     "I'd love an option to open today's daily note automatically when the app starts. Right now I click through to it every morning.", 520, &[0, 2, 3, 4, 5, 7, 9], 0, false,
     &[(0, 1, "+1, this is the one thing I miss from paper.", &[1]), (8, 4, "Thanks for the request! It's on our list for 3.3 — like this topic if you want it too, it really does help us prioritise.", &[1, 0, 7])], None),
    (9, 5, 40, "Handwriting input on tablets", "feature-request, tablets",
     "Would love to write with a stylus straight into a note and have it searchable.", 140, &[6, 9], 0, false, &[(6, 3, "Yes please. Even just ink without recognition would be a start.", &[5])], None),
    (10, 4, 90, "What are you reading this month?", "books",
     "I'm halfway through *The Craftsman* by Richard Sennett and taking far too many notes. What's on your nightstand?", 130, &[0, 3], 0, false,
     &[(3, 1, "*A Philosophy of Software Design* — short and very good.", &[4]), (0, 2, "Re-reading *How to Take Smart Notes*. Fitting, here. 😄", &[4, 7, 3])], None),
    (10, 5, 400, "Best pen for left-handers?", "pens",
     "Every pen I own smudges. Recommendations welcome.", 95, &[], 0, true,
     &[(6, 2, "Quick-drying gel ink — look for anything marketed as \"fast dry\".", &[5])], None),
    (11, 7, 30, "Early build: the new graph view", "beta, graph",
     "Supporters get the beta build of the graph view this week. Share screenshots and bugs here — the team reads every post.", 64, &[0, 2], 0, false, &[(2, 2, "Installed. The clustering by tag is gorgeous.", &[7])], None),
];

pub(crate) async fn forums_sample_load(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    match load_sample(&state.db, &state.settings).await {
        Ok(0) => flash_to(BASE, "ok", "The sample board is already here."),
        Ok(n) => flash_to(BASE, "ok", &format!("Loaded a sample board with {n} topics and opened the forums.")),
        Err(e) => {
            tracing::error!("forums: loading the sample failed: {}", e.message());
            flash_to(BASE, "error", "The sample could not be loaded.")
        }
    }
}

/// `vuuut seed-forums`: the sample, when the board is empty.
pub async fn seed_sample_forums(db: &vuuut_db::Db, settings: &vuuut_db::SettingsCache) -> vuuut_core::Result<usize> {
    if repo::stats(db).await.forums > 0 {
        return Ok(0);
    }
    load_sample(db, settings).await
}

/// Creates the sample board (once — forums matched by address) and opens
/// the forums. Returns how many topics it made.
pub async fn load_sample(db: &vuuut_db::Db, settings: &vuuut_db::SettingsCache) -> vuuut_core::Result<usize> {
    if repo::forum_by_slug(db, "getting-started").await.is_some() {
        return Ok(0);
    }
    let now = Utc::now();
    // People.
    let mut ids: Vec<String> = Vec::new();
    for (i, (name, username, title, photo, signature)) in PEOPLE.iter().enumerate() {
        let email = format!("{username}@example.com");
        let joined = vuuut_core::dates::to_db_string(&(now - Duration::days(60 - i as i64 * 3)));
        let member = match vuuut_db::repos::demos::insert_member(db, name, &email, &joined).await? {
            Some(id) => id,
            None => match repo::member_id_by_email(db, &email).await {
                Some(id) => id,
                None => continue,
            },
        };
        let p = repo::ensure_profile(db, &member, name, &email).await?;
        let wanted =
            if repo::username_taken(db, username, &member).await { p.username.clone() } else { username.to_string() };
        repo::update_profile(
            db,
            &member,
            &repo::ProfileUpdate {
                username: &wanted,
                display_name: name,
                avatar: &format!("{IMG}{photo}?w=240&h=240&q=80&auto=format&fit=crop&crop=faces"),
                signature,
                email_replies: true,
            },
        )
        .await?;
        repo::set_profile_role(db, &member, if i == MODERATOR { "moderator" } else { "member" }, title).await?;
        ids.push(member);
    }
    if ids.len() < PEOPLE.len() {
        return Ok(0);
    }
    // The board.
    let mut forum_ids: Vec<String> = Vec::new();
    for (pos, (kind, parent, name, desc, icon, tint, read, post, layout)) in BOARD.iter().enumerate() {
        let input = rules::ForumInput {
            kind: kind.to_string(),
            name: name.to_string(),
            slug: vuuut_core::directory::slugify(name),
            description: desc.to_string(),
            icon: icon.to_string(),
            tint: tint.to_string(),
            position: pos as i64 * 10,
            read_access: read.to_string(),
            post_access: post.to_string(),
            layout: layout.to_string(),
            locked: false,
            moderation: "inherit".into(),
        };
        let id = repo::save_forum(db, None, &input, parent.and_then(|p| forum_ids.get(p)).map(String::as_str)).await?;
        forum_ids.push(id);
    }
    // Topics, replies, likes.
    let mut made = 0;
    let mut first_posts: Vec<(String, String)> = Vec::new();
    for (forum, author, hours, title, tags, body, views, likers, sticky, locked, replies, accepted) in TOPICS {
        let (Some(fid), Some(aid)) = (forum_ids.get(*forum), ids.get(*author)) else { continue };
        let started = now - Duration::hours(*hours);
        let (topic, first) = repo::create_topic(
            db,
            &repo::NewTopic {
                forum_id: fid,
                member_id: aid,
                title,
                tags: &rules::parse_tags(tags),
                body,
                status: "published",
            },
        )
        .await?;
        repo::set_post_time(db, &first.id, started).await?;
        let _ = repo::watch(db, aid, "topic", &topic.id).await;
        for l in likers.iter().filter_map(|l| ids.get(*l)).filter(|l| *l != aid) {
            repo::toggle_like(db, &first.id, l).await?;
        }
        let mut reply_ids: Vec<String> = Vec::new();
        for (n, (ra, after, rbody, rlikers)) in replies.iter().enumerate() {
            let Some(rid) = ids.get(*ra) else { continue };
            let reply_to = if n > 0 && rbody.contains('@') { reply_ids.last().map(String::as_str) } else { None };
            let p = repo::create_post(
                db,
                &repo::NewPost { topic_id: &topic.id, member_id: rid, body: rbody, reply_to, status: "published" },
            )
            .await?;
            repo::set_post_time(db, &p.id, started + Duration::hours(*after) + Duration::minutes(7 * n as i64)).await?;
            for l in rlikers.iter().filter_map(|l| ids.get(*l)).filter(|l| *l != rid) {
                repo::toggle_like(db, &p.id, l).await?;
            }
            let _ = repo::watch(db, rid, "topic", &topic.id).await;
            if rid != aid {
                repo::notify(db, aid, Some(rid), "reply", Some(&topic.id), Some(&p.id)).await;
            }
            reply_ids.push(p.id);
        }
        if let Some(a) = accepted.and_then(|i| reply_ids.get(i)) {
            repo::set_solved(db, &topic.id, Some(a)).await?;
        }
        repo::set_topic_flags(db, &topic.id, *sticky, *locked).await?;
        repo::set_topic_time(db, &topic.id, started, *views).await?;
        repo::recount_topic(db, &topic.id).await;
        first_posts.push((topic.id.clone(), first.id.clone()));
        made += 1;
    }
    // Reading positions: most people have read the older topics.
    let topics_all: Vec<(String, i64)> =
        sqlx::query_as("SELECT id, last_number FROM forum_topics").fetch_all(db).await.unwrap_or_default();
    for (i, m) in ids.iter().enumerate() {
        for (j, (t, last)) in topics_all.iter().enumerate() {
            if (i + j) % 3 != 0 {
                repo::mark_read(db, m, t, if (i + j) % 2 == 0 { *last } else { (*last - 1).max(1) }).await;
            }
        }
    }
    // A reply awaiting approval, a report, a forum watch, bookmarks.
    if let (Some((t, _)), Some(h)) = (first_posts.get(10), ids.get(9)) {
        repo::create_post(
            db,
            &repo::NewPost {
                topic_id: t,
                member_id: h,
                body: "Selling my old notebooks — DM me for prices!! cheap",
                reply_to: None,
                status: "pending",
            },
        )
        .await?;
    }
    if let (Some((_, p)), Some(r)) = (first_posts.get(13), ids.get(4)) {
        repo::report(
            db,
            r,
            p,
            "This topic is closed but still shows up first in Off-topic — could it be unpinned or archived?",
        )
        .await?;
    }
    if let (Some(f), Some(m)) = (forum_ids.get(9), ids.first()) {
        repo::watch(db, m, "forum", f).await?;
    }
    if let (Some((_, p)), Some(m)) = (first_posts.get(8), ids.get(3)) {
        repo::toggle_bookmark(db, m, p).await?;
    }
    // Last seen: a few people "online" now.
    for (i, m) in ids.iter().enumerate() {
        let seen = if i % 3 == 0 { now - Duration::minutes(i as i64) } else { now - Duration::hours(3 + i as i64 * 5) };
        repo::set_seen(db, m, seen, now - Duration::days(60 - i as i64 * 3)).await;
    }
    repo::recount_all(db).await;
    settings.set_many(db, &[
        (rules::SETTING_ENABLED, serde_json::json!(true)),
        (rules::SETTING_TITLE, serde_json::json!("Fieldnotes Community")),
        (rules::SETTING_INTRO, serde_json::json!("Questions, answers, workflows and ideas from people who write things down.")),
        (rules::SETTING_GUIDELINES, serde_json::json!("Be kind and assume good intent.\n\nSearch before you post, and mark the answer that solved your question.\n\nNo selling or self-promotion.\n\nReport anything that feels off — moderators read every report.")),
    ]).await?;
    Ok(made)
}
