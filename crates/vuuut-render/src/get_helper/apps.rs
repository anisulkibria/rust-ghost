//! `{{#get}}` for the apps: directory, booking, forms, forums, community, properties, jobs, institute, tools, notices, events, podcast, portfolio, courses.

use super::*;

/// The public directory for themes. Nothing while the directory is off.
///
/// * `listings` — visible listings, as `vuuut_db::repos::directory::listing_json`
///   (`title`, `url`, `feature_image`, `summary`, `category.slug`, `place.slug`,
///   `price_signs`, `hours`, …). `order`: `featured` (default: featured first,
///   then newest), `newest`, `title asc`, `views desc`.
/// * `listing_categories` — categories with `count` (visible listings),
///   `url`, `feature_image`; empty ones too, so filter `count:>0` to hide them.
/// * `listing_places` — the towns listings are in: `name`, `slug`, `count`,
///   `url`, `feature_image` (a picture from one of its listings).
///
/// `filter` is NQL over those fields, e.g. `featured:true`,
/// `category.slug:cafes`, `place.slug:lisbon`.
pub(crate) async fn browse_directory(
    deps: &HelperDeps,
    resource: &str,
    filter: Option<&vuuut_nql::Expr>,
    order: Option<&str>,
    limit: i64,
    page: i64,
) -> vuuut_core::Result<(Value, Value)> {
    use vuuut_core::directory as rules;
    use vuuut_db::repos::directory as repo;

    let per_page = if limit > 0 { limit } else { 15 };
    let stored: std::collections::HashMap<String, String> =
        vuuut_db::repos::settings::all(&deps.pool).await?.into_iter().map(|s| (s.key, s.value)).collect();
    let settings = rules::Settings::read(|k| stored.get(k).cloned());
    if !settings.enabled {
        return Ok((Value::Array(vec![]), vuuut_core::models::pagination_json(1, per_page, 0)));
    }
    let now = vuuut_core::dates::now_db();
    let cats = repo::categories(&deps.pool).await?;
    let mut items: Vec<Value> = match resource {
        "listing_categories" => {
            let counts: std::collections::HashMap<String, i64> =
                repo::category_counts(&deps.pool, &now).await.into_iter().collect();
            cats.iter().map(|c| repo::category_json(&settings, c, counts.get(&c.id).copied().unwrap_or(0))).collect()
        }
        "listing_places" => repo::places(&deps.pool, &now)
            .await
            .iter()
            .map(|(name, n, img)| repo::place_json(&settings, name, *n, Some(img)))
            .collect(),
        _ => {
            let (rows, _) =
                repo::browse(&deps.pool, &repo::Browse { visible_at: Some(&now), limit: 500, ..Default::default() })
                    .await?;
            let mut rows = rows;
            match order.unwrap_or("").trim().to_ascii_lowercase().as_str() {
                "newest" | "published_at desc" => rows.sort_by(|a, b| b.published_at.cmp(&a.published_at)),
                "title" | "title asc" => rows.sort_by_key(|a| a.title.to_lowercase()),
                "views desc" | "popular" => rows.sort_by(|a, b| b.views.cmp(&a.views)),
                _ => {}
            }
            rows.iter().map(|l| repo::listing_json(&settings, l, &cats)).collect()
        }
    };
    if let Some(f) = filter {
        items.retain(|i| vuuut_nql::evaluate(f, i));
    }
    let total = items.len() as i64;
    let items: Vec<Value> = if limit < 0 {
        items
    } else {
        items.into_iter().skip(((page.max(1) - 1) * per_page) as usize).take(per_page as usize).collect()
    };
    Ok((Value::Array(items), vuuut_core::models::pagination_json(page, per_page, total)))
}

/// The booking pages for themes. Nothing while booking is off.
///
/// * `services` — bookable services as `vuuut_db::repos::booking::service_json`
///   (`name`, `url`, `book_url`, `feature_image`, `summary`, `duration`,
///   `price_label`, `free`, `group`, `category.slug`, `staff`, `featured`…).
/// * `service_categories` — categories with `count` and their `services`.
/// * `booking_staff` — the team: `name`, `title`, `photo`, `bio`, `url`,
///   `services`, `hours`.
pub(crate) async fn browse_booking(
    deps: &HelperDeps,
    resource: &str,
    filter: Option<&vuuut_nql::Expr>,
    limit: i64,
    page: i64,
) -> vuuut_core::Result<(Value, Value)> {
    use vuuut_db::repos::booking as repo;
    let per_page = if limit > 0 { limit } else { 15 };
    let stored: std::collections::HashMap<String, String> =
        vuuut_db::repos::settings::all(&deps.pool).await?.into_iter().map(|s| (s.key, s.value)).collect();
    let s = vuuut_core::booking::Settings::read(|k| stored.get(k).cloned());
    if !s.enabled {
        return Ok((Value::Array(vec![]), vuuut_core::models::pagination_json(1, per_page, 0)));
    }
    let services = repo::services(&deps.pool, true).await;
    let staff = repo::staff(&deps.pool, true).await;
    let cats = repo::categories(&deps.pool).await;
    let links = repo::links(&deps.pool).await;
    let people_for = |sid: &str| -> Vec<&repo::Staff> {
        let l: Vec<&String> = links.iter().filter(|(s, _)| s == sid).map(|(_, p)| p).collect();
        staff.iter().filter(|p| l.is_empty() || l.contains(&&p.id)).collect()
    };
    let mut items: Vec<Value> = match resource {
        "booking_staff" => staff
            .iter()
            .map(|p| {
                let offered: Vec<&repo::Service> =
                    services.iter().filter(|v| people_for(&v.id).iter().any(|x| x.id == p.id)).collect();
                repo::staff_json(&s, p, &offered)
            })
            .collect(),
        "service_categories" => cats
            .iter()
            .map(|c| {
                let list: Vec<Value> = services
                    .iter()
                    .filter(|v| v.category_id.as_deref() == Some(c.id.as_str()))
                    .map(|v| repo::service_json(&s, v, &cats, &people_for(&v.id)))
                    .collect();
                let mut j = repo::category_json(&s, c, list.len());
                j["services"] = Value::Array(list);
                j
            })
            .collect(),
        _ => services.iter().map(|v| repo::service_json(&s, v, &cats, &people_for(&v.id))).collect(),
    };
    if let Some(f) = filter {
        items.retain(|i| vuuut_nql::evaluate(f, i));
    }
    let total = items.len() as i64;
    let items: Vec<Value> = if limit < 0 {
        items
    } else {
        items.into_iter().skip(((page.max(1) - 1) * per_page) as usize).take(per_page as usize).collect()
    };
    Ok((Value::Array(items), vuuut_core::models::pagination_json(page, per_page, total)))
}

/// The site's forms (Tools → Forms), so a theme can put one on any page —
/// a quote request in a hero, say — without a post to hold it: `id`,
/// `name`, `fields` (how many) and `embed`, the form card's placeholder,
/// which the renderer swaps for the live form with a fresh token exactly as
/// it does in a post. Use it unescaped: `{{{embed}}}`. Closed forms are left
/// out. Filter by name, e.g. `filter="name:'Free estimate'"`.
pub(crate) async fn browse_forms(
    deps: &HelperDeps,
    filter: Option<&vuuut_nql::Expr>,
    limit: i64,
    page: i64,
) -> vuuut_core::Result<(Value, Value)> {
    let items: Vec<Value> = vuuut_db::repos::forms::list(&deps.pool)
        .await
        .unwrap_or_default()
        .into_iter()
        .filter(|f| f.status == "active")
        .filter_map(|f| {
            let embed = crate::lexical::form_placeholder(&f.id)?;
            Some(json!({ "id": f.id, "name": f.name, "fields": f.fields.len(), "embed": embed }))
        })
        .collect();
    Ok(page_of(items, filter, limit, page))
}

/// The forums for themes: only what the visitor in hand may read (public
/// forums, plus members-only and paid ones for members who qualify), and
/// nothing while the forums are off or the whole board is members-only and
/// nobody is signed in.
///
/// * `forum_topics` — published topics, newest activity first (`order`:
///   `new`, `top`, `views`), announcements included: `title`, `url`,
///   `excerpt`, `tags` (`name`, `url`), `replies`, `views`, `likes`,
///   `posts`, `sticky`, `announcement`, `locked`, `solved`, `hot`, `ago`,
///   `last_ago`, `created_at`, `last_post_at`, `forum` (`name`, `slug`,
///   `url`, `icon`, `tint`), `author` and `last` (`name`, `username`,
///   `avatar` or `initials` and `tint`, `url`, `title`) and `participants`
///   (up to five people). Filter with NQL, e.g. `filter="solved:true"`,
///   `filter="forum.slug:help"`, `filter="announcement:false"`.
/// * `forum_boards` — forums (not categories): `name`, `slug`, `url`,
///   `description`, `icon`, `tint`, `topics`, `posts`, `qa`, `locked`,
///   `restricted`, `category` (`name`, `slug`, `tint`), `last` (`title`,
///   `url`, `ago`, `by`).
/// * `forum_categories` — top-level categories with their `forums` (as
///   above) and summed `topics` / `posts`.
/// * `forum_members` — active members, most liked first (`order="new"` for
///   the newest, `order="posts"` for the most posts): `name`, `username`,
///   `url`, `avatar`/`initials`/`tint`, `title`, `moderator`, `posts`,
///   `topics`, `likes`, `solutions`, `joined_ago`, `online`.
/// * `forum_tags` — popular tags: `tag`, `count`, `url`.
pub(crate) async fn browse_forums(
    deps: &HelperDeps,
    resource: &str,
    filter: Option<&vuuut_nql::Expr>,
    order: Option<&str>,
    limit: i64,
    page: i64,
    member_status: Option<&str>,
) -> vuuut_core::Result<(Value, Value)> {
    use std::collections::HashMap;
    use vuuut_core::forums as rules;
    use vuuut_db::repos::forums as repo;
    let per_page = if limit > 0 { limit } else { 15 };
    let empty = || Ok((Value::Array(vec![]), vuuut_core::models::pagination_json(1, per_page, 0)));
    let stored: HashMap<String, String> =
        vuuut_db::repos::settings::all(&deps.pool).await?.into_iter().map(|s| (s.key, s.value)).collect();
    let s = rules::Settings::read(|k| stored.get(k).cloned());
    if !s.enabled || (s.visibility == "members" && member_status.is_none()) {
        return empty();
    }
    let link = |p: &str| vuuut_core::url::base(&s.paths.public_path(p));
    let viewer = rules::Viewer::new(member_status, false, false);
    let tree = repo::all_forums(&deps.pool).await;
    let can_read = |f: &repo::Forum| {
        let mut cur = Some(f);
        let mut hops = 0;
        while let Some(x) = cur {
            if !x.access().allows(&viewer) {
                return false;
            }
            hops += 1;
            if hops > 8 {
                break;
            }
            cur = x.parent_id.as_ref().and_then(|p| tree.iter().find(|y| &y.id == p));
        }
        true
    };
    let readable: Vec<String> = tree.iter().filter(|f| !f.is_category() && can_read(f)).map(|f| f.id.clone()).collect();
    let now = chrono::Utc::now();
    let ago = |t: &str| repo::parse_time(t).map(|d| vuuut_core::community::ago(d, now)).unwrap_or_default();
    let tint_of = |name: &str| {
        let n: u32 = name.bytes().map(u32::from).sum();
        rules::TINTS[(n as usize) % rules::TINTS.len()]
    };
    let online_since = vuuut_core::dates::to_db_string(&(now - chrono::Duration::minutes(15)));
    let person = |p: &repo::Profile| {
        json!({
            "name": p.display_name,
            "username": p.username,
            "url": link(&format!("/forums/u/{}/", p.username)),
            "avatar": p.avatar,
            "initials": vuuut_core::community::initials(&p.display_name),
            "tint": tint_of(&p.username),
            "title": p.title,
            "moderator": p.moderator(),
            "posts": p.post_count,
            "topics": p.topic_count,
            "likes": p.likes_received,
            "solutions": p.solutions,
            "joined_ago": ago(&p.created_at),
            "online": p.last_seen_at.as_deref().is_some_and(|t| t >= online_since.as_str()),
        })
    };
    let category_of = |f: &repo::Forum| -> Option<&repo::Forum> {
        let mut cur = f.parent_id.as_ref().and_then(|p| tree.iter().find(|y| &y.id == p));
        while let Some(x) = cur {
            if x.is_category() {
                return Some(x);
            }
            cur = x.parent_id.as_ref().and_then(|p| tree.iter().find(|y| &y.id == p));
        }
        None
    };
    let board = |f: &repo::Forum, topics: &HashMap<String, repo::Topic>, people: &HashMap<String, repo::Profile>| {
        let last = f.last_topic_id.as_ref().and_then(|id| topics.get(id)).map(|t| {
            json!({
                "title": t.title,
                "url": f.last_post_id.as_deref().map(|p| link(&format!("/forums/p/{p}/"))).unwrap_or_else(|| link(&format!("/forums/t/{}/", t.slug))),
                "ago": ago(f.last_post_at.as_deref().unwrap_or("")),
                "by": f.last_member_id.as_ref().and_then(|m| people.get(m)).map(person),
            })
        });
        json!({
            "name": f.name,
            "slug": f.slug,
            "url": link(&format!("/forums/f/{}/", f.slug)),
            "description": f.description,
            "icon": f.icon,
            "glyph": if f.icon.is_empty() { vuuut_core::community::initials(&f.name).chars().take(1).collect::<String>() } else { f.icon.clone() },
            "tint": if f.tint.is_empty() { "blue" } else { f.tint.as_str() },
            "topics": f.topic_count,
            "posts": f.post_count,
            "qa": f.qa(),
            "locked": f.locked != 0,
            "restricted": f.access().badge(),
            "category": category_of(f).map(|c| json!({ "name": c.name, "slug": c.slug, "tint": c.tint })),
            "last": last,
        })
    };
    let items: Vec<Value> = match resource {
        "forum_tags" => repo::popular_tags(&deps.pool, &readable, 30)
            .await
            .into_iter()
            .map(|(t, n)| json!({ "tag": t, "count": n, "url": link(&format!("/forums/tags/{t}/")) }))
            .collect(),
        "forum_members" => {
            let o = match order {
                Some("new") => "new",
                Some("posts") => "posts",
                _ => "likes",
            };
            let (mut list, _) = repo::profiles(
                &deps.pool,
                &repo::Browse { order: o, status: Some("active"), limit: 200, ..Default::default() },
            )
            .await;
            match o {
                "likes" => list.sort_by(|a, b| (b.likes_received, b.post_count).cmp(&(a.likes_received, a.post_count))),
                "posts" => list.sort_by(|a, b| b.post_count.cmp(&a.post_count)),
                _ => {}
            }
            list.iter().map(person).collect()
        }
        "forum_boards" | "forum_categories" => {
            let ids: Vec<String> = tree.iter().filter_map(|f| f.last_topic_id.clone()).collect();
            let topics = repo::topics_by_ids(&deps.pool, &ids).await;
            let pids: Vec<String> = tree.iter().filter_map(|f| f.last_member_id.clone()).collect();
            let people = repo::profiles_by_ids(&deps.pool, &pids).await;
            let forums: Vec<&repo::Forum> =
                tree.iter().filter(|f| !f.is_category() && readable.contains(&f.id)).collect();
            if resource == "forum_boards" {
                forums.iter().map(|f| board(f, &topics, &people)).collect()
            } else {
                tree.iter()
                    .filter(|c| c.is_category() && c.parent_id.is_none() && can_read(c))
                    .filter_map(|c| {
                        let inside: Vec<&&repo::Forum> = forums
                            .iter()
                            .filter(|f| category_of(f).map(|x| x.id.as_str()) == Some(c.id.as_str()))
                            .collect();
                        if inside.is_empty() {
                            return None;
                        }
                        Some(json!({
                            "name": c.name,
                            "slug": c.slug,
                            "description": c.description,
                            "icon": c.icon,
                            "tint": if c.tint.is_empty() { "blue" } else { c.tint.as_str() },
                            "url": format!("{}#c-{}", link("/forums/"), c.slug),
                            "topics": inside.iter().map(|f| f.topic_count).sum::<i64>(),
                            "posts": inside.iter().map(|f| f.post_count).sum::<i64>(),
                            "forums": inside.iter().map(|f| board(f, &topics, &people)).collect::<Vec<_>>(),
                        }))
                    })
                    .collect()
            }
        }
        _ => {
            let o = match order {
                Some("new") => "new",
                Some("top") => "top",
                Some("views") => "views",
                _ => "latest",
            };
            // Enough rows for the page asked for, and for a filter to
            // narrow, without reading the whole board.
            let want = (per_page * page.max(1)).clamp(1, 60) + if filter.is_some() { 120 } else { 0 };
            let (topics, _) = repo::topics(
                &deps.pool,
                &repo::TopicQuery { forum_ids: Some(&readable), order: o, limit: want, ..Default::default() },
            )
            .await;
            let first: Vec<String> = topics.iter().filter_map(|t| t.first_post_id.clone()).collect();
            let posts = repo::posts_by_ids(&deps.pool, &first).await;
            let mut who: Vec<String> =
                topics.iter().flat_map(|t| [Some(t.member_id.clone()), t.last_member_id.clone()]).flatten().collect();
            let mut parts: HashMap<String, Vec<String>> = HashMap::new();
            for t in topics.iter().take(24) {
                let ids = repo::participant_ids(&deps.pool, &t.id).await;
                who.extend(ids.iter().cloned());
                parts.insert(t.id.clone(), ids);
            }
            let people = repo::profiles_by_ids(&deps.pool, &who).await;
            let hot_since = vuuut_core::dates::to_db_string(&(now - chrono::Duration::days(3)));
            topics
                .iter()
                .filter_map(|t| {
                    let f = tree.iter().find(|f| f.id == t.forum_id)?;
                    let author = people.get(&t.member_id);
                    let mut participants: Vec<Value> = Vec::new();
                    if let Some(a) = author {
                        participants.push(person(a));
                    }
                    for id in parts.get(&t.id).map(Vec::as_slice).unwrap_or(&[]) {
                        if participants.len() >= 5 || id == &t.member_id {
                            continue;
                        }
                        if let Some(p) = people.get(id) {
                            participants.push(person(p));
                        }
                    }
                    let body = t.first_post_id.as_ref().and_then(|id| posts.get(id)).map(|p| {
                        // Line by line, so "platform.\nWhat's" reads as two sentences.
                        let flat = p.body.split('\n').map(rules::plain_text).filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" ");
                        if flat.chars().count() > 220 { format!("{}…", flat.chars().take(220).collect::<String>().trim_end()) } else { flat }
                    }).unwrap_or_default();
                    Some(json!({
                        "id": t.id,
                        "title": t.title,
                        "slug": t.slug,
                        "url": link(&format!("/forums/t/{}/", t.slug)),
                        "last_url": t.last_post_id.as_deref().map(|p| link(&format!("/forums/p/{p}/"))).unwrap_or_else(|| link(&format!("/forums/t/{}/", t.slug))),
                        "excerpt": body,
                        "tags": t.tags().iter().map(|g| json!({ "name": g, "url": link(&format!("/forums/tags/{g}/")) })).collect::<Vec<_>>(),
                        "replies": t.reply_count,
                        "posts": t.reply_count + 1,
                        "views": t.view_count,
                        "likes": t.like_count,
                        "sticky": t.sticky == 1,
                        "announcement": t.sticky == 2,
                        "locked": t.locked != 0,
                        "solved": t.solved_post_id.is_some(),
                        "hot": t.last_post_at.as_str() >= hot_since.as_str() && t.reply_count >= 5,
                        "ago": ago(&t.created_at),
                        "last_ago": ago(&t.last_post_at),
                        "created_at": t.created_at,
                        "last_post_at": t.last_post_at,
                        "forum": board(f, &HashMap::new(), &HashMap::new()),
                        "author": author.map(person),
                        "last": t.last_member_id.as_ref().and_then(|m| people.get(m)).map(person),
                        "participants": participants,
                    }))
                })
                .collect()
        }
    };
    Ok(page_of(items, filter, limit, page))
}

/// The community for themes: only what anyone may read, so nothing at all
/// while it is off or open to signed-in members only.
///
/// * `community_posts` — published posts, newest first, outside any group or
///   in public groups, by active members, as
///   `vuuut_db::repos::community::post_json`: `body_html`, `excerpt`,
///   `image`, `likes`, `comments`, `ago`, `url`, `author` (`name`, `handle`,
///   `avatar` or `initials` and `tint`, `url`), `group`. `order="popular"`
///   puts the most-liked first.
/// * `community_members` — active members, most-followed first (`order="new"`
///   for the newest): `name`, `handle`, `headline`, `avatar`, `followers`…
/// * `community_groups` — listed groups (not hidden), featured and biggest
///   first: `name`, `description`, `cover`, `private`, `members`, `url`.
/// * `community_tags` — trending #tags of the last two weeks: `tag`,
///   `count`, `url`.
pub(crate) async fn browse_community(
    deps: &HelperDeps,
    resource: &str,
    filter: Option<&vuuut_nql::Expr>,
    order: Option<&str>,
    limit: i64,
    page: i64,
) -> vuuut_core::Result<(Value, Value)> {
    use vuuut_db::repos::community as repo;
    let per_page = if limit > 0 { limit } else { 15 };
    let stored: std::collections::HashMap<String, String> =
        vuuut_db::repos::settings::all(&deps.pool).await?.into_iter().map(|s| (s.key, s.value)).collect();
    let s = vuuut_core::community::Settings::read(|k| stored.get(k).cloned());
    if !s.enabled || s.visibility != "public" {
        return Ok((Value::Array(vec![]), vuuut_core::models::pagination_json(1, per_page, 0)));
    }
    let items: Vec<Value> = match resource {
        "community_members" => {
            let o = if order == Some("new") { "new" } else { "popular" };
            let (list, _) = repo::profiles(
                &deps.pool,
                &repo::Browse { order: o, status: Some("active"), limit: 200, ..Default::default() },
            )
            .await;
            list.iter().map(|p| repo::profile_json(&s, p)).collect()
        }
        "community_groups" => repo::groups(&deps.pool, None, true, None)
            .await
            .iter()
            .filter(|g| g.privacy != "hidden")
            .map(|g| repo::group_json(&s, g))
            .collect(),
        "community_tags" => {
            let base = vuuut_core::url::base(&s.paths.public_path("/community/"));
            repo::trending_tags(&deps.pool, 14, 20).await.into_iter().map(|(t, n)| serde_json::json!({ "tag": t, "count": n, "url": format!("{base}?tag={}", vuuut_core::social_media::encode(&t)) })).collect()
        }
        _ => {
            let public = repo::public_group_ids(&deps.pool).await;
            let mut posts =
                repo::feed(&deps.pool, &repo::Feed { visible_groups: Some(&public), limit: 200, ..Default::default() })
                    .await;
            if order == Some("popular") {
                posts.sort_by(|a, b| (b.like_count + b.comment_count).cmp(&(a.like_count + a.comment_count)));
            }
            let ids: Vec<String> = posts.iter().map(|p| p.member_id.clone()).collect();
            let authors = repo::profiles_by_ids(&deps.pool, &ids).await;
            let groups = repo::groups(&deps.pool, None, false, None).await;
            posts
                .iter()
                .filter_map(|p| {
                    let a = authors.get(&p.member_id).filter(|a| a.active())?;
                    let g = p.group_id.as_deref().and_then(|id| groups.iter().find(|g| g.id == id));
                    Some(repo::post_json(&s, p, Some(a), g))
                })
                .collect()
        }
    };
    Ok(page_of(items, filter, limit, page))
}

/// The property catalogue for themes. Nothing while it is off.
///
/// * `properties` — published listings (sold and let ones only when the
///   catalogue shows them), newest first, as
///   `vuuut_db::repos::properties::property_json`: `title`, `url`, `price`,
///   `badge`, `for_sale`/`for_rent`, `feature_image`, `images`,
///   `bedrooms`, `baths`, `area_label`, `type.slug`, `agent`, `location`,
///   `city`, `featured`, `new`, `open_houses`… `order`: `featured` (featured
///   first), `price` (lowest first), `-price` (highest first). Filter with
///   NQL, e.g. `filter="featured:true"`, `filter="purpose:rent"`,
///   `filter="type.slug:house"` or `filter="city:Portland"`.
/// * `property_types` — types with `count` (published listings) and `url`.
/// * `agents` — active agents with `count` (their listings), `photo` or
///   `initials`, `url`; contact details only when the site shows them.
/// * `property_cities` — places with listings: `name`, `count`, `url`.
pub(crate) async fn browse_properties(
    deps: &HelperDeps,
    resource: &str,
    filter: Option<&vuuut_nql::Expr>,
    order: Option<&str>,
    limit: i64,
    page: i64,
) -> vuuut_core::Result<(Value, Value)> {
    use vuuut_db::repos::properties as repo;
    let per_page = if limit > 0 { limit } else { 15 };
    let stored: std::collections::HashMap<String, String> =
        vuuut_db::repos::settings::all(&deps.pool).await?.into_iter().map(|s| (s.key, s.value)).collect();
    let s = vuuut_core::properties::Settings::read(|k| stored.get(k).cloned());
    if !s.enabled {
        return Ok((Value::Array(vec![]), vuuut_core::models::pagination_json(1, per_page, 0)));
    }
    let types = repo::types(&deps.pool).await;
    let items: Vec<Value> = match resource {
        "property_types" => {
            let counts = repo::type_counts(&deps.pool, true).await;
            types.iter().map(|t| repo::type_json(&s, t, counts.get(&t.id).copied().unwrap_or(0))).collect()
        }
        "agents" => {
            let counts = repo::agent_counts(&deps.pool).await;
            repo::agents(&deps.pool, true)
                .await
                .iter()
                .filter(|a| a.is_active())
                .map(|a| repo::agent_json(&s, a, counts.get(&a.id).copied().unwrap_or(0)))
                .collect()
        }
        "property_cities" => {
            let base = vuuut_core::url::base(&s.paths.public_path("/properties/"));
            repo::cities(&deps.pool).await.into_iter().map(|(name, n)| serde_json::json!({ "name": name, "count": n, "url": format!("{base}?city={}", vuuut_core::social_media::encode(&name)) })).collect()
        }
        _ => {
            let agents = repo::agents(&deps.pool, true).await;
            // The catalogue's own sorts: "" is featured first.
            let sort = match order {
                Some("featured") => "",
                Some("price") => "price_asc",
                Some("-price") => "price_desc",
                _ => "newest",
            };
            let (list, _) = repo::browse(
                &deps.pool,
                &repo::Browse { public: true, show_sold: s.show_sold, sort, limit: 500, ..Default::default() },
            )
            .await?;
            list.iter().map(|p| repo::property_json(&s, p, &types, &agents)).collect()
        }
    };
    Ok(page_of(items, filter, limit, page))
}

/// The job board for themes. Nothing while the board is off.
///
/// * `jobs` — jobs visitors can see today, newest first (featured first with
///   `order="featured"`), as `vuuut_db::repos::jobs::job_json`: `title`,
///   `url`, `company.name`/`logo`/`initials`/`hue`, `category.slug`, `tint`,
///   `location`, `workplace` (`onsite`, `hybrid`, `remote`), `types`,
///   `salary`, `salary_short`, `level`, `featured`, `new`, `filled`, `posted`,
///   `skills`… Filter with NQL, e.g. `filter="featured:true"`,
///   `filter="workplace:remote"`, `filter="category.slug:design"` or
///   `filter="company.slug:lumen-health"`.
/// * `job_categories` — categories with `count` (open jobs) and `url`.
///   `order="count"` puts the busiest first.
/// * `companies` — active companies with `open_jobs`, `logo` or `initials` and
///   `hue`, `url`. `order="open"` puts the ones hiring most first; featured
///   companies come first otherwise.
pub(crate) async fn browse_jobs(
    deps: &HelperDeps,
    resource: &str,
    filter: Option<&vuuut_nql::Expr>,
    order: Option<&str>,
    limit: i64,
    page: i64,
) -> vuuut_core::Result<(Value, Value)> {
    use vuuut_db::repos::jobs as repo;
    let per_page = if limit > 0 { limit } else { 15 };
    let stored: std::collections::HashMap<String, String> =
        vuuut_db::repos::settings::all(&deps.pool).await?.into_iter().map(|s| (s.key, s.value)).collect();
    let s = vuuut_core::jobs::Settings::read(|k| stored.get(k).cloned());
    if !s.enabled {
        return Ok((Value::Array(vec![]), vuuut_core::models::pagination_json(1, per_page, 0)));
    }
    let today = chrono::Utc::now().format("%Y-%m-%d").to_string();
    let categories = repo::categories(&deps.pool).await;
    let items: Vec<Value> = match resource {
        "job_categories" => {
            let counts = repo::category_counts(&deps.pool, true).await;
            let mut cats: Vec<(&repo::Category, i64)> =
                categories.iter().map(|c| (c, counts.get(&c.id).copied().unwrap_or(0))).collect();
            if order == Some("count") {
                cats.sort_by(|a, b| b.1.cmp(&a.1));
            }
            cats.into_iter().map(|(c, n)| repo::category_json(&s, c, n)).collect()
        }
        "companies" => {
            let counts = repo::company_counts(&deps.pool, true).await;
            let mut cos: Vec<(repo::Company, i64)> = repo::companies(&deps.pool, true)
                .await
                .into_iter()
                .filter(|c| c.is_active())
                .map(|c| {
                    let n = counts.get(&c.id).copied().unwrap_or(0);
                    (c, n)
                })
                .collect();
            if order == Some("open") {
                cos.sort_by(|a, b| b.1.cmp(&a.1));
            } else {
                cos.sort_by_key(|(c, _)| c.featured == 0);
            }
            cos.iter().map(|(c, n)| repo::company_json(&s, c, *n)).collect()
        }
        _ => {
            let companies = repo::companies(&deps.pool, false).await;
            let (mut jobs, _) = repo::browse(
                &deps.pool,
                &repo::Browse { public: true, hide_filled: s.hide_filled, limit: 500, ..Default::default() },
            )
            .await?;
            if order == Some("featured") {
                jobs.sort_by_key(|j| !j.is_featured());
            }
            jobs.iter()
                .map(|j| {
                    let company = j.company_id.as_deref().and_then(|id| companies.iter().find(|c| c.id == id));
                    let category = j.category_id.as_deref().and_then(|id| categories.iter().find(|c| c.id == id));
                    repo::job_json(&s, j, company, category, &today)
                })
                .collect()
        }
    };
    Ok(page_of(items, filter, limit, page))
}

/// The institute for themes (Apps → Institute Management System). Nothing
/// while its website is off.
///
/// * `ims_programs` — public programs (`vuuut_db::repos::ims::program_json`):
///   `name`, `code`, `level`, `duration`, `fee`, `summary`, `url`,
///   `apply_url`, `admissions_open`, `department.slug`…
/// * `ims_departments` — with `head`, `programs` and `staff` counts.
/// * `ims_staff` — the listed staff, with `department.slug`.
/// * Notices moved to the Notice board tool: `{{#get "notices"}}` (below).
/// * `ims_calendar` — the academic calendar, which lives in Tools →
///   Calendars now (see [`browse_tools`]).
/// * `ims_institute` — one item: the institute itself
///   (`vuuut_db::repos::ims::institute_json`: `name`, `tagline`, `head`,
///   `established`, the `*_url`s…) plus headline `counts`, so a homepage can
///   show the head's message and the figures.
pub(crate) async fn browse_institute(
    deps: &HelperDeps,
    resource: &str,
    filter: Option<&vuuut_nql::Expr>,
    limit: i64,
    page: i64,
) -> vuuut_core::Result<(Value, Value)> {
    use vuuut_db::repos::ims as repo;
    let per_page = if limit > 0 { limit } else { 15 };
    let stored: std::collections::HashMap<String, String> =
        vuuut_db::repos::settings::all(&deps.pool).await?.into_iter().map(|s| (s.key, s.value)).collect();
    let s = vuuut_core::ims::Settings::read(|k| stored.get(k).cloned());
    if !s.enabled {
        return Ok((Value::Array(vec![]), vuuut_core::models::pagination_json(1, per_page, 0)));
    }
    let departments = repo::departments(&deps.pool).await;
    let dept = |id: Option<&str>| id.and_then(|i| departments.iter().find(|d| d.id == i));
    let items: Vec<Value> = match resource {
        "ims_departments" => {
            let programs = repo::programs(&deps.pool).await;
            let staff = repo::staff(&deps.pool).await;
            departments
                .iter()
                .map(|d| {
                    let p = programs
                        .iter()
                        .filter(|x| x.is_public() && x.department_id.as_deref() == Some(d.id.as_str()))
                        .count() as i64;
                    let n = staff
                        .iter()
                        .filter(|x| x.listed() && x.department_id.as_deref() == Some(d.id.as_str()))
                        .count() as i64;
                    let head = d.head_id.as_deref().and_then(|h| staff.iter().find(|x| x.id == h));
                    repo::department_json(&s, d, head, p, n)
                })
                .collect()
        }
        "ims_staff" if s.show_staff => repo::staff(&deps.pool)
            .await
            .iter()
            .filter(|p| p.listed())
            .map(|p| repo::staff_json(&s, p, dept(p.department_id.as_deref())))
            .collect(),
        "ims_staff" => Vec::new(),
        "ims_institute" => {
            let mut inst = repo::institute_json(&s);
            inst["counts"] = serde_json::json!(repo::headline_counts(&deps.pool).await);
            vec![inst]
        }
        _ => repo::programs(&deps.pool)
            .await
            .iter()
            .filter(|p| p.is_public())
            .map(|p| repo::program_json(&s, p, dept(p.department_id.as_deref()), 0))
            .collect(),
    };
    Ok(page_of(items, filter, limit, page))
}

/// Tools → Reviews, Calendars and Maps for themes.
///
/// * `reviews` — published reviews, featured first, as
///   `vuuut_core::reviews::review_json` (`author`, `initials`, `byline`,
///   `photo`, `rating`, `stars`, `stars_percent`, `title`, `body`,
///   `paragraphs`, `excerpt`, `source_label`, `verified`, `reply`,
///   `date_label`, `subject`, `subject_id`) plus `quote` (the body). Filter
///   with NQL: `filter="subject:site"`, `filter="rating:>=4+featured:true"`.
/// * `testimonials` — what Portfolio themes always read: reviews of the
///   business and of projects, the same fields plus `quote`.
/// * `review_summary` — scores: the business first (`subject:site`), then
///   each kind (`subject:course`, no `subject_id`), then each reviewed thing.
///   `average` ("4.8"), `count`, `count_label`, `percent`, `bars`.
/// * `calendars` — the public calendars, with `url`, `feed_url`, `count`.
/// * `calendar_entries` — what's coming up on the public calendars, soonest
///   first (repeats expanded), as `vuuut_core::calendars::item_json`:
///   `title`, `when`, `day`, `month`, `weekday`, `time`, `kind_label`,
///   `tint`, `location`, `url`, `calendar.slug`… Filter with
///   `filter="calendar.slug:term-dates"`.
/// * `ims_calendar` — the same, for the Institute app's academic calendar.
/// * `maps` — the live maps: `name`, `slug`, `places`, `address`,
///   `directions_url` (to the first place) and `embed` (`{{{embed}}}` draws it).
/// * `map_places` — every place on the live maps, with `map.slug`.
/// * `people` — Team & People: everyone shown, in their order, as
///   `vuuut_core::people::person_json`: `name`, `title`, `photo`,
///   `initials`, `bio_html`, `website`, `links` (`url`, `label`), `apps`.
///   Filter with `filter="apps:booking"`.
pub(crate) async fn browse_tools(
    deps: &HelperDeps,
    resource: &str,
    filter: Option<&vuuut_nql::Expr>,
    limit: i64,
    page: i64,
) -> vuuut_core::Result<(Value, Value)> {
    use vuuut_db::repos::{calendars as cal_repo, maps as map_repo, reviews as rev_repo};
    let items: Vec<Value> = match resource {
        "reviews" | "testimonials" => {
            let rows = rev_repo::published(&deps.pool, None, None, false, 500).await;
            rows.iter()
                .filter(|r| resource == "reviews" || r.subject == "site" || r.subject == "project")
                .map(|r| {
                    let mut v = vuuut_core::reviews::review_json(&r.view());
                    v["quote"] = Value::String(r.body.clone());
                    v
                })
                .collect()
        }
        "review_summary" => {
            let rows = rev_repo::all_ratings(&deps.pool).await;
            let mut by_kind: std::collections::BTreeMap<String, Vec<i64>> = std::collections::BTreeMap::new();
            let mut by_one: std::collections::BTreeMap<(String, String), Vec<i64>> = std::collections::BTreeMap::new();
            for (subject, id, r) in rows {
                by_kind.entry(subject.clone()).or_default().push(r);
                if subject != "site" {
                    by_one.entry((subject, id)).or_default().push(r);
                }
            }
            let item = |subject: &str, id: &str, ratings: Vec<i64>| {
                let mut v = vuuut_core::reviews::Summary::of(ratings).json();
                v["subject"] = Value::String(subject.to_string());
                v["subject_id"] = Value::String(id.to_string());
                v
            };
            let mut out = vec![item("site", "", by_kind.remove("site").unwrap_or_default())];
            out.extend(by_kind.into_iter().map(|(k, r)| item(&k, "", r)));
            out.extend(by_one.into_iter().map(|((k, id), r)| item(&k, &id, r)));
            out
        }
        "calendars" => {
            let counts = cal_repo::entry_counts(&deps.pool).await;
            cal_repo::list(&deps.pool)
                .await?
                .iter()
                .filter(|c| c.is_public())
                .map(|c| {
                    serde_json::json!({
                        "id": c.id, "name": c.name, "slug": c.slug, "description": c.description, "tint": c.tint,
                        "url": vuuut_core::url::base(&format!("/calendars/{}/", c.slug)),
                        "feed_url": format!("{}{}", deps.site_origin.trim_end_matches('/'), vuuut_core::url::base(&format!("/calendars/{}.ics", c.slug))),
                        "count": counts.get(&c.id).copied().unwrap_or(0),
                    })
                })
                .collect()
        }
        "calendar_entries" | "ims_calendar" => {
            let tz: chrono_tz::Tz = vuuut_db::repos::settings::all(&deps.pool)
                .await?
                .into_iter()
                .find(|s| s.key == "timezone")
                .map(|s| s.value)
                .unwrap_or_default()
                .parse()
                .unwrap_or(chrono_tz::UTC);
            let today = chrono::Utc::now().with_timezone(&tz).date_naive();
            let cals: Vec<cal_repo::Calendar> = if resource == "ims_calendar" {
                cal_repo::of_app(&deps.pool, "ims").await.into_iter().collect()
            } else {
                cal_repo::list(&deps.pool).await?.into_iter().filter(|c| c.is_public()).collect()
            };
            let mut all: Vec<(vuuut_core::calendars::Item, String)> = Vec::new();
            for c in &cals {
                let url = vuuut_core::url::base(&format!("/calendars/{}/", c.slug));
                for i in cal_repo::items(&deps.pool, c, today, today + chrono::Duration::days(366), tz.name()).await {
                    all.push((i, url.clone()));
                }
            }
            all.sort_by(|a, b| (a.0.start, &a.0.time).cmp(&(b.0.start, &b.0.time)));
            all.truncate(500);
            all.iter().map(|(i, url)| vuuut_core::calendars::item_json(i, url)).collect()
        }
        "maps" => {
            let counts = map_repo::place_counts(&deps.pool).await;
            let mut out = Vec::new();
            for m in map_repo::list(&deps.pool).await?.into_iter().filter(|m| m.is_active()) {
                let first = if m.source == "places" {
                    map_repo::places(&deps.pool, &m.id).await.into_iter().next()
                } else {
                    None
                };
                out.push(serde_json::json!({
                    "id": m.id, "name": m.name, "slug": m.slug, "source": m.source,
                    "places": counts.get(&m.id).copied().unwrap_or(0),
                    "address": first.as_ref().map(|p| p.address.clone()).unwrap_or_default(),
                    "phone": first.as_ref().map(|p| p.phone.clone()).unwrap_or_default(),
                    "directions_url": first.as_ref().and_then(|p| p.pin()).map(|p| vuuut_core::maps::directions_url(p.lat, p.lng)),
                    "embed": vuuut_core::maps::placeholder(&m.slug).unwrap_or_default(),
                }));
            }
            out
        }
        "map_places" => {
            let mut out = Vec::new();
            for m in map_repo::list(&deps.pool).await?.into_iter().filter(|m| m.is_active() && m.source == "places") {
                for p in map_repo::places(&deps.pool, &m.id).await {
                    // An app's listing, property or venue reads from the app (0085).
                    let pin = if p.is_linked() {
                        map_repo::linked_row(&deps.pool, &p.app, &p.item_id).await.and_then(|r| r.pin())
                    } else {
                        p.pin()
                    };
                    let Some(pin) = pin else { continue };
                    let p = if p.is_linked() {
                        map_repo::Place {
                            title: pin.title.clone(),
                            address: pin.address.clone(),
                            phone: pin.phone.clone(),
                            image: pin.image.clone(),
                            category: pin.category.clone(),
                            ..p
                        }
                    } else {
                        p
                    };
                    out.push(serde_json::json!({
                        "id": p.id, "title": p.title, "address": p.address, "description": p.description, "url": p.url, "phone": p.phone,
                        "image": if p.image.is_empty() { Value::Null } else { Value::String(p.image.clone()) }, "category": p.category,
                        "latitude": pin.lat, "longitude": pin.lng, "directions_url": vuuut_core::maps::directions_url(pin.lat, pin.lng),
                        "map": { "name": m.name, "slug": m.slug },
                    }));
                }
            }
            out
        }
        "people" => {
            vuuut_db::repos::people::views(&deps.pool).await.iter().map(vuuut_core::people::person_json).collect()
        }
        _ => Vec::new(),
    };
    Ok(page_of(items, filter, limit, page))
}

/// The notice boards for themes (Tools → Notice board). A site may run
/// several boards (Notices, Tenders, Recruitment…); hidden boards give
/// nothing.
///
/// * `notices` — public notices across the visible boards, pinned first then
///   newest, as `vuuut_db::repos::notices::notice_json`: `title`, `url`,
///   `summary`, `reference`, `date_label`, `day`, `month`, `pinned`,
///   `urgent`, `new`, `board.slug`, `board.name`, `category.name`, and
///   `files` — each with `name`, `ext_label`, `type` (pdf, doc, sheet…),
///   `size_label` and a download `url` — so a theme can offer the downloads
///   right on the list. Filter with NQL, e.g. `filter="board.slug:tenders"`,
///   `filter="category.slug:exams"` or `filter="has_files:true"`.
/// * `notice_categories` — with `count`, `url` and `board` (the board slug).
/// * `notice_boards` — visible boards with `name`, `slug`, `url`, `count`.
pub(crate) async fn browse_notices(
    deps: &HelperDeps,
    resource: &str,
    filter: Option<&vuuut_nql::Expr>,
    limit: i64,
    page: i64,
) -> vuuut_core::Result<(Value, Value)> {
    use vuuut_db::repos::notices as repo;
    let boards: Vec<vuuut_core::notices::Board> =
        repo::boards(&deps.pool).await.into_iter().filter(|b| b.visible).collect();
    let items: Vec<Value> = match resource {
        "notice_boards" => {
            let counts = repo::board_counts(&deps.pool).await;
            boards.iter().map(|b| repo::board_json(b, counts.get(&b.id).copied())).collect()
        }
        "notice_categories" => {
            let counts = repo::category_counts(&deps.pool).await;
            let mut out = Vec::new();
            for b in &boards {
                for c in repo::categories(&deps.pool, Some(&b.id)).await {
                    out.push(repo::category_json(b, &c, counts.get(&c.id).copied()));
                }
            }
            out
        }
        _ => {
            let list = repo::latest_everywhere(&deps.pool, &boards, 200).await;
            repo::notices_json(&deps.pool, &boards, &list).await
        }
    };
    Ok(page_of(items, filter, limit, page))
}

/// Docs & Updates for themes. Nothing while the app is off, and only spaces
/// everybody can read.
///
/// * `doc_articles` — published pages as `vuuut_db::repos::docs::article_json`:
///   `title`, `url`, `summary`, `section.name`, `space.slug`, `space.kind`,
///   `featured`, and for updates `date`, `date_label`, `version`, `labels`.
///   In reading order; `order="new"` puts the newest first,
///   `order="updated"` the last changed and `order="popular"` the most read.
///   Filter with NQL, e.g.
///   `filter="space.slug:docs+section.slug:start"` or
///   `filter="space.kind:updates"`.
/// * `doc_sections` — sections that have pages, with `count` and `articles`.
/// * `doc_spaces` — the spaces with `name`, `url`, `kind`, `intro`, `count`.
pub(crate) async fn browse_docs(
    deps: &HelperDeps,
    resource: &str,
    filter: Option<&vuuut_nql::Expr>,
    order: Option<&str>,
    limit: i64,
    page: i64,
) -> vuuut_core::Result<(Value, Value)> {
    use vuuut_db::repos::docs as repo;
    let stored: std::collections::HashMap<String, String> =
        vuuut_db::repos::settings::all(&deps.pool).await?.into_iter().map(|s| (s.key, s.value)).collect();
    let on = vuuut_core::docs::Settings::read(|k| stored.get(k).cloned().map(Value::String)).enabled;
    if !on {
        return Ok(page_of(Vec::new(), filter, limit, page));
    }
    let spaces: Vec<_> =
        repo::spaces(&deps.pool).await.into_iter().filter(|s| s.visible && s.access == "public").collect();
    let sections = repo::sections(&deps.pool, None).await;
    let all: Vec<repo::Article> =
        repo::articles(&deps.pool, None).await.into_iter().filter(|a| a.is_published()).collect();
    let of = |s: &vuuut_core::docs::Space, x: Option<&repo::Section>| -> Vec<Value> {
        let id = x.map(|x| x.id.as_str()).unwrap_or("");
        all.iter().filter(|a| a.space_id == s.id && a.section_id == id).map(|a| repo::article_json(s, a, x)).collect()
    };
    let mut items: Vec<Value> = Vec::new();
    for s in &spaces {
        let mine = sections.iter().filter(|x| x.board_id == s.id);
        match resource {
            "doc_spaces" => {
                let n = all.iter().filter(|a| a.space_id == s.id).count();
                items.push(repo::space_json(s, Some(n as i64)));
            }
            "doc_sections" => items.extend(mine.filter_map(|x| {
                let pages = of(s, Some(x));
                (!pages.is_empty()).then(|| repo::section_json(s, x, pages))
            })),
            _ if s.is_updates() || matches!(order, Some("new" | "updated" | "popular")) => {
                let list = repo::by_date(all.iter().filter(|a| a.space_id == s.id).cloned().collect());
                items.extend(list.iter().map(|a| {
                    let mut j = repo::article_json(s, a, sections.iter().find(|x| x.id == a.section_id));
                    j["views"] = serde_json::json!(a.views);
                    j
                }));
            }
            _ => {
                items.extend(of(s, None));
                for x in mine {
                    items.extend(of(s, Some(x)));
                }
            }
        }
    }
    if resource == "doc_articles" {
        match order {
            Some("popular") => items.sort_by_key(|j| -j["views"].as_i64().unwrap_or(0)),
            Some("new") => items.sort_by(|a, b| b["published_at"].as_str().cmp(&a["published_at"].as_str())),
            Some("updated") => items.sort_by(|a, b| b["updated_at"].as_str().cmp(&a["updated_at"].as_str())),
            _ => {}
        }
        for j in &mut items {
            if let Some(o) = j.as_object_mut() {
                o.remove("views");
            }
        }
    }
    Ok(page_of(items, filter, limit, page))
}

/// The events calendar for themes. Nothing while events are off.
///
/// * `events` — upcoming sessions (a repeating event appears once per
///   session) as `vuuut_db::repos::events::event_json`: `title`, `url`,
///   `when`, `day`, `month`, `time`, `feature_image`, `summary`, `location`,
///   `venue`, `calendar.slug`, `price_label`, `places_left`, `sold_out`,
///   `featured`, `recurring`… Filter with NQL, e.g. `filter="featured:true"`
///   or `filter="calendar.slug:workshops"`.
/// * `event_calendars` — public calendars with `count`, `url`, `feed_url`.
pub(crate) async fn browse_events(
    deps: &HelperDeps,
    resource: &str,
    filter: Option<&vuuut_nql::Expr>,
    limit: i64,
    page: i64,
) -> vuuut_core::Result<(Value, Value)> {
    use vuuut_db::repos::events as repo;
    let per_page = if limit > 0 { limit } else { 15 };
    let stored: std::collections::HashMap<String, String> =
        vuuut_db::repos::settings::all(&deps.pool).await?.into_iter().map(|s| (s.key, s.value)).collect();
    let s = vuuut_core::events::Settings::read(|k| stored.get(k).cloned());
    if !s.enabled {
        return Ok((Value::Array(vec![]), vuuut_core::models::pagination_json(1, per_page, 0)));
    }
    let zone = s.tz(stored.get("timezone").map(String::as_str).unwrap_or(""));
    let cals = repo::calendars(&deps.pool).await;
    let public_cal =
        |e: &repo::Event| e.calendar_id.as_deref().is_none_or(|id| cals.iter().any(|c| c.id == id && c.public != 0));
    let events: Vec<repo::Event> =
        repo::events(&deps.pool, true).await.into_iter().filter(|e| e.is_listed() && public_cal(e)).collect();
    let now = chrono::Utc::now();
    let items: Vec<Value> = match resource {
        "event_calendars" => cals
            .iter()
            .filter(|c| c.public != 0)
            .map(|c| {
                repo::calendar_json(
                    &s,
                    c,
                    events.iter().filter(|e| e.calendar_id.as_deref() == Some(c.id.as_str())).count(),
                )
            })
            .collect(),
        _ => {
            let venues = repo::venues(&deps.pool).await;
            let tickets = repo::all_tickets(&deps.pool).await;
            let taken = repo::taken_all(&deps.pool).await;
            let mut sessions: Vec<(&repo::Event, vuuut_core::events::Occurrence)> = events
                .iter()
                .flat_map(|e| {
                    e.sessions(zone, now, now + chrono::Duration::days(366)).into_iter().take(60).map(move |o| (e, o))
                })
                .collect();
            sessions.sort_by_key(|(_, o)| o.start);
            sessions
                .into_iter()
                .take(500)
                .map(|(e, o)| {
                    let cal = e.calendar_id.as_deref().and_then(|id| cals.iter().find(|c| c.id == id));
                    let venue = e.venue_id.as_deref().and_then(|id| venues.iter().find(|v| v.id == id));
                    let t: Vec<repo::Ticket> = if e.registration == "tickets" {
                        tickets.iter().filter(|t| t.event_id == e.id).cloned().collect()
                    } else {
                        Vec::new()
                    };
                    let n = taken.get(&(e.id.clone(), repo::db_time(o.start))).copied().unwrap_or(0);
                    repo::event_json(&s, zone, e, &o, cal, venue, &t, n, now)
                })
                .collect()
        }
    };
    Ok(page_of(items, filter, limit, page))
}

pub(crate) fn page_of(items: Vec<Value>, filter: Option<&vuuut_nql::Expr>, limit: i64, page: i64) -> (Value, Value) {
    let per_page = if limit > 0 { limit } else { 15 };
    let mut items = items;
    if let Some(f) = filter {
        items.retain(|i| vuuut_nql::evaluate(f, i));
    }
    let total = items.len() as i64;
    let items: Vec<Value> = if limit < 0 {
        items
    } else {
        items.into_iter().skip(((page.max(1) - 1) * per_page) as usize).take(per_page as usize).collect()
    };
    (Value::Array(items), vuuut_core::models::pagination_json(page, per_page, total))
}

/// The podcast for themes. Nothing while the tool is off.
///
/// * `podcasts` — live shows as `vuuut_db::repos::podcast::show_json`
///   (`title`, `url`, `feed_url`, `artwork`, `subtitle`, `author`, `links`,
///   `hosts`, `episode_count`, …).
/// * `episodes` — published episodes, newest first, as `episode_json`
///   (`title`, `url`, `label`, `season`, `number`, `artwork`, `audio_url` —
///   only when the visitor may listen — `duration_label`, `date_label`,
///   `members_only`, `show.slug`, …). `order`: `oldest`, `popular`.
///   Filter e.g. `show.slug:my-show`, `featured:true`, `season:2`.
/// * `podcast_people` — hosts and guests with an episode: `name`, `url`,
///   `photo`, `title`.
pub(crate) async fn browse_podcast(
    deps: &HelperDeps,
    resource: &str,
    filter: Option<&vuuut_nql::Expr>,
    order: Option<&str>,
    limit: i64,
    page: i64,
    member_status: Option<&str>,
) -> vuuut_core::Result<(Value, Value)> {
    use vuuut_db::repos::podcast as repo;
    let stored: std::collections::HashMap<String, String> =
        vuuut_db::repos::settings::all(&deps.pool).await?.into_iter().map(|s| (s.key, s.value)).collect();
    let s = vuuut_core::podcast::Settings::read(|k| stored.get(k).cloned());
    if !s.enabled {
        return Ok((Value::Array(vec![]), vuuut_core::models::pagination_json(1, limit.max(1), 0)));
    }
    let shows = repo::shows(&deps.pool, true).await;
    let items: Vec<Value> = match resource {
        "podcasts" => {
            let counts = repo::episode_counts(&deps.pool).await;
            let mut v = Vec::new();
            for sh in &shows {
                let hosts = repo::credits(&deps.pool, "show", &sh.id).await;
                v.push(repo::show_json(&s, sh, &hosts, counts.get(&sh.id).map(|c| c.0).unwrap_or(0)));
            }
            v
        }
        "podcast_people" => {
            let credited = repo::all_credits(&deps.pool, "episode").await;
            let hosting = repo::all_credits(&deps.pool, "show").await;
            repo::people(&deps.pool)
                .await
                .iter()
                .filter(|p| credited.values().chain(hosting.values()).any(|v| v.iter().any(|(pid, _)| pid == &p.id)))
                .map(|p| repo::person_json(&s, p, None))
                .collect()
        }
        _ => {
            let sort = match order.unwrap_or("").trim().to_ascii_lowercase().as_str() {
                "oldest" | "published_at asc" => "oldest",
                "popular" | "downloads desc" => "popular",
                _ => "newest",
            };
            let (eps, _) = repo::episodes(
                &deps.pool,
                &repo::EpisodeQuery { live: true, order: sort, limit: 1000, ..Default::default() },
            )
            .await;
            eps.iter()
                .filter_map(|e| {
                    shows
                        .iter()
                        .find(|sh| sh.id == e.show_id)
                        .map(|sh| repo::episode_json(&s, sh, e, &[], &[], e.access().allows(member_status)))
                })
                .collect()
        }
    };
    Ok(page_of(items, filter, limit, page))
}

/// The portfolio for themes. Nothing while the tool is off.
///
/// * `projects` — listed projects as `vuuut_db::repos::portfolio::project_json`
///   (`title`, `url`, `cover`, `summary`, `client`, `year`, `categories`,
///   `category_slugs`, `tools`, `featured`, `locked`, …). A protected
///   project never carries its body or gallery here. `order`: `newest`,
///   `popular`, `title`, `year`; default is the order set in the admin.
///   Filter e.g. `featured:true`, `primary_category:Branding`.
/// * `project_categories` — disciplines with `count`.
/// * `portfolio_services`, `clients`, `testimonials`, `team_members`,
///   `resume` (experience, education, awards… — filter `kind:work`), `skills`.
pub(crate) async fn browse_portfolio(
    deps: &HelperDeps,
    resource: &str,
    filter: Option<&vuuut_nql::Expr>,
    order: Option<&str>,
    limit: i64,
    page: i64,
) -> vuuut_core::Result<(Value, Value)> {
    use vuuut_db::repos::portfolio as repo;
    let stored: std::collections::HashMap<String, String> =
        vuuut_db::repos::settings::all(&deps.pool).await?.into_iter().map(|s| (s.key, s.value)).collect();
    let s = vuuut_core::portfolio::Settings::read(|k| stored.get(k).cloned());
    if !s.enabled {
        return Ok((Value::Array(vec![]), vuuut_core::models::pagination_json(1, limit.max(1), 0)));
    }
    let items: Vec<Value> = match resource {
        "project_categories" => {
            let counts = repo::category_counts(&deps.pool).await;
            repo::categories(&deps.pool)
                .await
                .iter()
                .map(|c| repo::category_json(&s, c, counts.get(&c.id).copied().unwrap_or(0)))
                .collect()
        }
        "portfolio_services" => {
            repo::services(&deps.pool, true).await.iter().map(|v| repo::service_json(&s, v)).collect()
        }
        "clients" => repo::clients(&deps.pool).await.iter().map(repo::client_json).collect(),
        "team_members" => repo::team(&deps.pool, true).await.iter().map(|m| repo::member_json(&s, m)).collect(),
        "resume" => repo::entries(&deps.pool).await.iter().map(repo::entry_json).collect(),
        "skills" => repo::skills(&deps.pool).await.iter().map(repo::skill_json).collect(),
        _ => {
            let sort = match order.unwrap_or("").trim().to_ascii_lowercase().as_str() {
                "newest" | "published_at desc" => "newest",
                "popular" | "views desc" => "popular",
                "title" | "title asc" => "title",
                "year" | "year desc" => "year",
                _ => "",
            };
            let x = repo::Lookup::load(&deps.pool).await;
            let (rows, _) = repo::projects(
                &deps.pool,
                &repo::ProjectQuery { listed: true, order: sort, limit: 1000, ..Default::default() },
            )
            .await;
            rows.iter().map(|p| repo::project_json(&s, p, &x, !p.protected())).collect()
        }
    };
    Ok(page_of(items, filter, limit, page))
}

/// The LMS catalogue for themes. Nothing while the LMS is off.
///
/// * `courses` — published courses as `vuuut_db::repos::lms::course_json`
///   (`title`, `url`, `feature_image`, `subtitle`, `category.slug`, `level`,
///   `price`, `free`, `rating`, `students`, `lessons`, `duration`,
///   `instructor`, …). `order`: default (featured, then the staff order),
///   `newest`, `popular`, `title`, `price`.
/// * `course_categories` — categories with `count` (published courses).
///
/// `filter` is NQL over those fields, e.g. `featured:true`, `free:true`,
/// `category.slug:design`, `level:beginner`.
pub(crate) async fn browse_courses(
    deps: &HelperDeps,
    resource: &str,
    filter: Option<&vuuut_nql::Expr>,
    order: Option<&str>,
    limit: i64,
    page: i64,
) -> vuuut_core::Result<(Value, Value)> {
    use vuuut_db::repos::lms as repo;
    let per_page = if limit > 0 { limit } else { 15 };
    let stored: std::collections::HashMap<String, String> =
        vuuut_db::repos::settings::all(&deps.pool).await?.into_iter().map(|s| (s.key, s.value)).collect();
    let settings = vuuut_core::lms::Settings::read(|k| stored.get(k).cloned());
    if !settings.enabled {
        return Ok((Value::Array(vec![]), vuuut_core::models::pagination_json(1, per_page, 0)));
    }
    let x = repo::extras(&deps.pool).await;
    let mut items: Vec<Value> = match resource {
        "course_categories" => {
            let counts = repo::category_counts(&deps.pool).await;
            x.categories
                .iter()
                .map(|c| repo::category_json(&settings, c, counts.get(&c.id).copied().unwrap_or(0)))
                .collect()
        }
        _ => {
            let sort = match order.unwrap_or("").trim().to_ascii_lowercase().as_str() {
                "newest" | "published_at desc" => "newest",
                "popular" | "views desc" => "popular",
                "title" | "title asc" => "title",
                "price" | "price asc" => "price",
                _ => "",
            };
            let (rows, _) = repo::browse(
                &deps.pool,
                &repo::Browse { status: Some("published"), order: sort, limit: 500, ..Default::default() },
            )
            .await?;
            rows.iter().map(|c| repo::course_json(&settings, c, &x)).collect()
        }
    };
    if let Some(f) = filter {
        items.retain(|i| vuuut_nql::evaluate(f, i));
    }
    let total = items.len() as i64;
    let items: Vec<Value> = if limit < 0 {
        items
    } else {
        items.into_iter().skip(((page.max(1) - 1) * per_page) as usize).take(per_page as usize).collect()
    };
    Ok((Value::Array(items), vuuut_core::models::pagination_json(page, per_page, total)))
}
