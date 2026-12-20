//! "Load a sample community": ten members of a makers' community with
//! photos and bios, four groups (public, private and hidden), who follows
//! whom, two weeks of posts with pictures, @mentions, #hashtags, comments
//! and likes, a conversation, one post awaiting approval and one open
//! report — so every screen, here and on the site, can be seen working.
//! The members are `@example.com` addresses and are never emailed.

use super::*;

const IMG: &str = "https://images.unsplash.com/photo-";

/// name, handle, headline, location, bio, portrait.
const PEOPLE: &[(&str, &str, &str, &str, &str, &str)] = &[
    (
        "Maya Chen",
        "maya",
        "Product designer · weekend potter",
        "Bristol",
        "Designing calm software by day, throwing wonky bowls by night. Ask me about glazes.",
        "1494790108377-be9c29b29330",
    ),
    (
        "Daniel Okoro",
        "danielo",
        "Founder at Northfield Studio",
        "London",
        "Building a small studio that makes tools for small teams. Runner, slow reader.",
        "1500648767791-00dcc994a43e",
    ),
    (
        "Sofia Reyes",
        "sofia",
        "Photographer",
        "Lisbon",
        "Street and film photography. Always chasing the last half hour of light.",
        "1438761681033-6461ffad8d80",
    ),
    (
        "Liam Walsh",
        "liamw",
        "Engineer · Rust and coffee",
        "Dublin",
        "Backend engineer. I like boring technology and interesting problems.",
        "1507003211169-0a1dd7228f2d",
    ),
    (
        "Aisha Khan",
        "aisha",
        "Writer and editor",
        "Manchester",
        "Editing a newsletter about craft and work. Book club organiser.",
        "1544005313-94ddf0286df2",
    ),
    (
        "Tom Becker",
        "tomb",
        "Woodworker",
        "Bath",
        "Chairs, spoons and the occasional table. Learning to sharpen properly.",
        "1472099645785-5658abf4ff4e",
    ),
    (
        "Ella Morgan",
        "ella",
        "Illustrator",
        "Edinburgh",
        "Ink, watercolour and too many sketchbooks.",
        "1534528741775-53994a69daeb",
    ),
    (
        "Ravi Patel",
        "ravi",
        "Data scientist",
        "Leeds",
        "Charts, cycling and very strong opinions about tea.",
        "1506794778202-cad84cf45f1d",
    ),
    (
        "Grace Hart",
        "grace",
        "Community lead",
        "Bath",
        "Here to help. Ping me if anything feels off.",
        "1517841905240-472988babdf9",
    ),
    (
        "Hugo Lowe",
        "hugo",
        "Student · new here",
        "Cardiff",
        "Studying product design and trying everything once.",
        "1519345182560-3f2917c472ef",
    ),
];

/// name, privacy, tint, description, cover, members (indexes), owner.
const GROUPS: &[(&str, &str, &str, &str, &str, &[usize], usize)] = &[
    (
        "Photography Club",
        "public",
        "amber",
        "Share your shots, ask for feedback, plan photo walks. Film and digital welcome.",
        "1452587925148-ce544e77e70d",
        &[2, 0, 4, 6, 7, 9],
        2,
    ),
    (
        "Makers & Workshop",
        "public",
        "teal",
        "Clay, wood, metal, fabric — show what you're making and how.",
        "1416879595882-3373a0480b5b",
        &[5, 0, 6, 8, 9],
        5,
    ),
    (
        "Founders Circle",
        "private",
        "purple",
        "A quiet room for people running small companies. What's said here stays here.",
        "1517248135467-4c7edcad34c4",
        &[1, 3, 7],
        1,
    ),
    (
        "Book Club",
        "public",
        "blue",
        "One book a month, discussed slowly. This month: The Craftsman.",
        "1512820790803-83ca734da794",
        &[4, 0, 3, 8],
        4,
    ),
];

/// author, group (index or none), hours ago, body, image, likers, comments [(author, body)].
type Sample =
    (usize, Option<usize>, i64, &'static str, &'static str, &'static [usize], &'static [(usize, &'static str)]);
const POSTS: &[Sample] = &[
    (8, None, 300, "Welcome to the community, everyone! 👋 Introduce yourself below — who you are, what you make, and one thing you'd like to learn this year. #introductions", "", &[0, 1, 2, 3, 4, 5], &[(9, "Hi all! Hugo, product design student in Cardiff. This year I want to learn to throw on the wheel. @maya any tips?"), (0, "Welcome @hugo! Start with small amounts of clay and keep everything wet. Come to the Makers group, we'll help."), (7, "Ravi here — data, bikes, tea. Want to learn woodworking basics.")]),
    (2, Some(0), 200, "Last light over the harbour on Sunday. Shot on Portra 400, slightly underexposed on purpose. #filmphotography #goldenhour", "1500530855697-b586d89ba3ee", &[0, 4, 6, 7, 9], &[(6, "The colours! That pink in the water is unreal."), (7, "Underexposing Portra… brave. Works beautifully here.")]),
    (0, Some(1), 170, "First set of bowls out of the kiln 🎉 Two cracked, three survived. Learning that drying slowly really matters. #pottery", "1565193566173-7a0ee3dbe261", &[5, 6, 8, 9, 2], &[(5, "Three out of five is a great first firing. Cover them loosely with plastic next time."), (9, "These look amazing. Saving this for when I start.")]),
    (1, None, 150, "Small teams don't need more tools, they need fewer, better ones. We cut our stack from 14 apps to 5 this quarter and nobody misses the other 9. What did you drop this year? #work", "", &[3, 4, 7], &[(3, "We dropped our second chat app. Peace restored."), (4, "Notifications. All of them. Batch twice a day.")]),
    (4, Some(3), 140, "This month's book is The Craftsman by Richard Sennett. We'll meet on the 20th to talk about chapters 1–4. Who's in? #bookclub", "", &[0, 3, 8], &[(0, "In! Halfway through chapter 2 already."), (8, "Count me in, I'll bring biscuits.")]),
    (5, Some(1), 120, "Finished my first Windsor chair after six weekends. The spindles are a bit uneven but I love it. #woodworking", "1503602642458-232111445657", &[0, 1, 6, 7, 8, 9], &[(7, "Six weekends well spent. That curve on the back is gorgeous."), (6, "Can I draw it? 😄")]),
    (3, None, 96, "Hot take: the best feature you can ship this month is deleting one. #engineering", "", &[1, 7], &[(1, "Agree. We deleted settings nobody touched in a year and support tickets went down.")]),
    (6, Some(0), 72, "Sketched the market this morning before the crowds arrived. Ink and a quick wash. #illustration", "1513364776144-60967b0f800f", &[2, 0, 4], &[]),
    (7, None, 60, "Made a little chart of how this community has grown since launch — mostly so I could procrastinate on actual work. @grace want it for the newsletter? #data", "", &[8, 1], &[(8, "Yes please! Send it over.")]),
    (1, Some(2), 48, "Pricing question for the circle: did anyone move from per-seat to flat pricing? How did existing customers take it?", "", &[3], &[(3, "We grandfathered everyone for a year. Almost no complaints.")]),
    (9, None, 30, "Signed up for the beginners' pottery workshop on Saturday after reading @maya's post. Wish me luck 🤞 #pottery", "", &[0, 5], &[(0, "You'll love it! Report back.")]),
    (2, None, 20, "Photo walk this Saturday, 4pm, meeting by the bandstand in Riverside Park. All cameras and phones welcome. #photowalk", "1452587925148-ce544e77e70d", &[0, 6, 7, 9], &[(9, "I'll be there with my phone!")]),
    (4, None, 8, "Reading about apprenticeship and how long it takes to get good at anything. Ten thousand hours is a myth; ten thousand mistakes isn't. #craft", "", &[0, 5], &[]),
    (0, None, 3, "Morning coffee in my own mug, finally. Small wins. #pottery", "1514228742587-6b1558fcca3d", &[5, 9, 2], &[]),
];

/// follower → followed pairs.
const FOLLOWS: &[(usize, usize)] = &[
    (9, 0),
    (9, 2),
    (9, 5),
    (0, 2),
    (0, 5),
    (0, 4),
    (2, 0),
    (2, 6),
    (3, 1),
    (1, 3),
    (4, 0),
    (6, 2),
    (7, 1),
    (7, 8),
    (8, 0),
    (8, 1),
    (8, 2),
    (5, 0),
    (1, 7),
];

pub(crate) async fn community_sample_load(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    match load_sample(&state.db, &state.settings).await {
        Ok(0) => flash_to(BASE, "ok", "The sample community is already here."),
        Ok(n) => flash_to(BASE, "ok", &format!("Loaded a sample community of {n} members and opened it.")),
        Err(e) => {
            tracing::error!("community: loading the sample failed: {}", e.message());
            flash_to(BASE, "error", "The sample could not be loaded.")
        }
    }
}

/// `vuuut seed-community`: the sample, when nobody has joined yet.
pub async fn seed_sample_community(db: &vuuut_db::Db, settings: &vuuut_db::SettingsCache) -> vuuut_core::Result<usize> {
    if repo::stats(db).await.members > 0 {
        return Ok(0);
    }
    load_sample(db, settings).await
}

/// Creates whatever of the sample is missing (profiles matched by handle)
/// and opens the community. Returns how many profiles it made.
pub async fn load_sample(db: &vuuut_db::Db, settings: &vuuut_db::SettingsCache) -> vuuut_core::Result<usize> {
    let now = Utc::now();
    let mut ids: Vec<String> = Vec::new();
    let mut made = 0;
    for (i, (name, handle, headline, location, bio, photo)) in PEOPLE.iter().enumerate() {
        if let Some(p) = repo::profile_by_handle(db, handle).await {
            ids.push(p.member_id);
            continue;
        }
        let email = format!("{handle}@example.com");
        let joined = vuuut_core::dates::to_db_string(&(now - Duration::days(40 - i as i64)));
        let member = match vuuut_db::repos::demos::insert_member(db, name, &email, &joined).await? {
            Some(id) => id,
            None => match repo::member_id_by_email(db, &email).await {
                Some(id) => id,
                None => continue,
            },
        };
        let mut fields = HashMap::new();
        fields.insert("company".to_string(), headline.split(" at ").nth(1).unwrap_or("").to_string());
        fields.retain(|_, v| !v.is_empty());
        repo::save_profile(
            db,
            &member,
            &rules::ProfileInput {
                handle: handle.to_string(),
                display_name: name.to_string(),
                headline: headline.to_string(),
                bio: bio.to_string(),
                avatar: format!("{IMG}{photo}?w=240&h=240&q=80&auto=format&fit=crop&crop=faces"),
                cover: String::new(),
                location: location.to_string(),
                website: String::new(),
                fields,
                messages: "everyone".into(),
            },
        )
        .await?;
        ids.push(member);
        made += 1;
    }
    if made == 0 {
        return Ok(0);
    }
    // Groups.
    let mut group_ids: Vec<String> = Vec::new();
    for (name, privacy, tint, desc, cover, members, owner) in GROUPS {
        let slug = vuuut_core::directory::slugify(name);
        let id = match repo::group_by_slug(db, &slug).await {
            Some(g) => g.id,
            None => {
                let id = repo::save_group(
                    db,
                    None,
                    &rules::GroupInput {
                        name: name.to_string(),
                        slug,
                        description: desc.to_string(),
                        avatar: format!("{IMG}{cover}?w=240&h=240&q=80&auto=format&fit=crop"),
                        cover: format!("{IMG}{cover}?w=1400&q=80&auto=format&fit=crop"),
                        tint: tint.to_string(),
                        privacy: privacy.to_string(),
                    },
                    ids.get(*owner).map(String::as_str),
                )
                .await?;
                for m in members.iter().filter(|m| **m != *owner) {
                    if let Some(mid) = ids.get(*m) {
                        repo::join_group(db, &id, mid, if *m == 8 { "moderator" } else { "member" }, "active").await?;
                    }
                }
                id
            }
        };
        group_ids.push(id);
    }
    // A pending join request on the private group.
    if let (Some(g), Some(h)) = (group_ids.get(2), ids.get(9)) {
        if repo::membership(db, g, h).await.is_none() {
            repo::join_group(db, g, h, "member", "pending").await?;
        }
    }
    repo::set_group_flags(db, &group_ids[0], "active", true).await?;
    // Follows.
    for (a, b) in FOLLOWS {
        if let (Some(a), Some(b)) = (ids.get(*a), ids.get(*b)) {
            let _ = repo::follow(db, a, b).await;
        }
    }
    // Members joining, oldest first.
    for (i, id) in ids.iter().enumerate() {
        let p = repo::create_post(
            db,
            &repo::NewPost {
                member_id: id,
                group_id: None,
                parent_id: None,
                kind: "new_member",
                body: "",
                image: "",
                status: "published",
            },
        )
        .await?;
        repo::set_post_time(db, &p.id, now - Duration::hours(320 - (i as i64) * 2)).await?;
    }
    // Posts, comments, likes.
    for (author, group, hours, body, image, likers, comments) in POSTS {
        let Some(a) = ids.get(*author) else { continue };
        let p = repo::create_post(
            db,
            &repo::NewPost {
                member_id: a,
                group_id: group.and_then(|g| group_ids.get(g)).map(String::as_str),
                parent_id: None,
                kind: "status",
                body,
                image: &if image.is_empty() {
                    String::new()
                } else {
                    format!("{IMG}{image}?w=1400&q=80&auto=format&fit=crop")
                },
                status: "published",
            },
        )
        .await?;
        repo::set_post_time(db, &p.id, now - Duration::hours(*hours)).await?;
        for l in likers.iter() {
            if let Some(lid) = ids.get(*l) {
                if lid != a {
                    repo::toggle_like(db, &p.id, lid).await?;
                    repo::notify(db, a, Some(lid), "like", Some(&p.id), None, None).await;
                }
            }
        }
        for (n, (c_author, c_body)) in comments.iter().enumerate() {
            let Some(ca) = ids.get(*c_author) else { continue };
            let c = repo::create_post(
                db,
                &repo::NewPost {
                    member_id: ca,
                    group_id: p.group_id.as_deref(),
                    parent_id: Some(&p.id),
                    kind: "status",
                    body: c_body,
                    image: "",
                    status: "published",
                },
            )
            .await?;
            repo::set_post_time(db, &c.id, now - Duration::hours(*hours) + Duration::minutes(20 + 35 * n as i64))
                .await?;
            repo::notify(db, a, Some(ca), "comment", Some(&p.id), None, None).await;
        }
    }
    // A post awaiting approval, and a report.
    if let Some(h) = ids.get(9) {
        repo::create_post(
            db,
            &repo::NewPost {
                member_id: h,
                group_id: None,
                parent_id: None,
                kind: "status",
                body: "Does anyone want to buy my old camera? DM me, cheap!! #forsale",
                image: "",
                status: "pending",
            },
        )
        .await?;
    }
    if let (Some(rep), Some(target)) = (ids.get(7), ids.get(3)) {
        let posts = repo::feed(db, &repo::Feed { author: Some(target), limit: 1, ..Default::default() }).await;
        if let Some(p) = posts.first() {
            repo::report(db, rep, "post", &p.id, "A bit of a hot take for the main feed — maybe belongs in a group?")
                .await?;
        }
    }
    // A conversation.
    if let (Some(a), Some(b)) = (ids.get(9), ids.first()) {
        if repo::direct_thread(db, a, b).await.is_none() {
            let t = repo::start_thread(
                db,
                a,
                std::slice::from_ref(b),
                "",
                "Hi Maya! Saw your bowls — which clay body do you use for beginners?",
            )
            .await?;
            repo::add_message(
                db,
                &t,
                b,
                "Hi Hugo! A smooth stoneware, nothing with grog to start. Bring an old towel on Saturday 🙂",
            )
            .await?;
            repo::add_message(db, &t, a, "Perfect, thank you! See you there.").await?;
        }
    }
    repo::recount_all(db).await;
    settings.set_many(db, &[
        (rules::SETTING_ENABLED, serde_json::json!(true)),
        (rules::SETTING_TITLE, serde_json::json!("The Makers' Table")),
        (rules::SETTING_INTRO, serde_json::json!("A friendly place to share what you're making, ask questions and meet people who make things too.")),
        (rules::SETTING_PROFILE_FIELDS, serde_json::json!(serde_json::to_string(&rules::profile_fields_from_lines("Company\nWhat I make: Ceramics, Wood, Photography, Illustration, Software, Other\nPortfolio (link)")).unwrap_or_default())),
        (rules::SETTING_GUIDELINES, serde_json::json!("Be kind and assume good intent.\n\nShare your own work, and credit others'.\n\nNo selling or self-promotion outside the Marketplace thread.\n\nReport anything that feels off — moderators read every report.")),
    ]).await?;
    Ok(made)
}
