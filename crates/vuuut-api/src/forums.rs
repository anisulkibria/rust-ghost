//! Forums & Discussion Boards: what the site and the admin share.
//!
//! * [`viewer`], [`readable`], [`can_read`], [`can_post`] — who may read
//!   and write where. A forum is readable when it and every forum above it
//!   allow the viewer; posting also needs the forum's post access, the
//!   board's "who can post", an unlocked forum and an active profile.
//!   Moderators (and staff screens, which do not ask) see everything.
//! * [`start_topic`] / [`reply`] — a member writes: the text is cleaned
//!   against the blocked words, moderation may hold it, and once visible
//!   [`announce`] tells the people it concerns (mentions, the post replied
//!   to, the topic's starter, everyone watching the topic or forum) and
//!   emails those who asked for it.
//! * [`approve`] — a moderator publishes a held post, which announces it.
//!
//! Everything here runs for a signed-in site member whose forum profile has
//! been loaded; the public router checks the session and the origin.

use crate::AppState;
use vuuut_core::forums::{self as rules, ForumModeration, Settings, Viewer};
use vuuut_db::repos::forums as repo;

pub fn settings(state: &AppState) -> Settings {
    Settings::read(|k| state.settings.get_str(k))
}

/// How the access rules see a visitor.
pub fn viewer(member_status: Option<&str>, profile: Option<&repo::Profile>) -> Viewer {
    Viewer::new(
        member_status,
        profile.is_some_and(|p| p.moderator() && p.active()),
        profile.is_some_and(|p| !p.active()),
    )
}

/// May `v` read `forum` (and every forum above it)?
pub fn can_read(tree: &[repo::Forum], forum: &repo::Forum, v: &Viewer) -> bool {
    let mut cur = Some(forum);
    let mut guard = 0;
    while let Some(f) = cur {
        if !f.access().allows(v) {
            return false;
        }
        guard += 1;
        if guard > 8 {
            break;
        }
        cur = f.parent_id.as_ref().and_then(|p| tree.iter().find(|x| &x.id == p));
    }
    true
}

/// The forums (not categories) `v` may read, by id.
pub fn readable(tree: &[repo::Forum], v: &Viewer) -> Vec<String> {
    tree.iter().filter(|f| !f.is_category() && can_read(tree, f, v)).map(|f| f.id.clone()).collect()
}

/// Why `v` may not start a topic or reply in `forum`, if they may not.
pub fn can_post(s: &Settings, tree: &[repo::Forum], forum: &repo::Forum, v: &Viewer) -> Result<(), String> {
    if !v.member {
        return Err("Sign in to take part.".into());
    }
    if v.suspended {
        return Err("Your account can't post right now. Please contact the site owner.".into());
    }
    if forum.is_category() {
        return Err("Pick a forum inside this category.".into());
    }
    if !can_read(tree, forum, v) {
        return Err("That forum could not be found.".into());
    }
    if v.moderator {
        return Ok(());
    }
    if forum.locked != 0 {
        return Err("This forum is locked; it no longer takes new posts.".into());
    }
    if s.who_can_post == "paid" && !v.paid {
        return Err("Posting is open to paid members. Upgrade your membership to join in.".into());
    }
    if !forum.posting().allows(v) {
        return Err(match forum.posting() {
            rules::PostAccess::Moderators => "Only moderators post here.".into(),
            _ => "Posting here is for paid members.".into(),
        });
    }
    Ok(())
}

async fn held(state: &AppState, s: &Settings, forum: &repo::Forum, author: &repo::Profile, v: &Viewer) -> bool {
    if v.moderator {
        return false;
    }
    let published = repo::published_count(&state.db, &author.member_id).await;
    rules::holds(s.moderation, ForumModeration::from_key(&forum.moderation), published)
}

fn saving_failed(e: vuuut_core::VuuutError) -> String {
    tracing::error!("forums: saving a post failed: {}", e.message());
    "Your post could not be saved. Please try again.".to_string()
}

/// Start a topic. Returns it and whether it is held for moderation.
pub async fn start_topic(
    state: &AppState,
    author: &repo::Profile,
    v: &Viewer,
    forum: &repo::Forum,
    input: &rules::TopicInput,
) -> Result<(repo::Topic, bool), String> {
    let s = settings(state);
    let tree = repo::all_forums(&state.db).await;
    can_post(&s, &tree, forum, v)?;
    let held = held(state, &s, forum, author, v).await;
    let (topic, post) = repo::create_topic(
        &state.db,
        &repo::NewTopic {
            forum_id: &forum.id,
            member_id: &author.member_id,
            title: &input.title,
            tags: &input.tags,
            body: &input.body,
            status: if held { "pending" } else { "published" },
        },
    )
    .await
    .map_err(saving_failed)?;
    let _ = repo::watch(&state.db, &author.member_id, "topic", &topic.id).await;
    repo::mark_read(&state.db, &author.member_id, &topic.id, 1).await;
    if !held {
        announce(state, &topic, &post).await;
    }
    Ok((topic, held))
}

/// Reply in a topic. Returns the post and whether it is held.
pub async fn reply(
    state: &AppState,
    author: &repo::Profile,
    v: &Viewer,
    topic: &repo::Topic,
    forum: &repo::Forum,
    body: &str,
    reply_to: Option<&repo::Post>,
) -> Result<(repo::Post, bool), String> {
    let s = settings(state);
    let tree = repo::all_forums(&state.db).await;
    can_post(&s, &tree, forum, v)?;
    if topic.status != "published" {
        return Err("This topic isn't open for replies yet.".into());
    }
    if topic.locked != 0 && !v.moderator {
        return Err("This topic is closed to new replies.".into());
    }
    let text = rules::clean_body(body, &s.blocked_words)?;
    let reply_to = reply_to.filter(|p| p.topic_id == topic.id && p.status == "published");
    let held = held(state, &s, forum, author, v).await;
    let post = repo::create_post(
        &state.db,
        &repo::NewPost {
            topic_id: &topic.id,
            member_id: &author.member_id,
            body: &text,
            reply_to: reply_to.map(|p| p.id.as_str()),
            status: if held { "pending" } else { "published" },
        },
    )
    .await
    .map_err(saving_failed)?;
    let _ = repo::watch(&state.db, &author.member_id, "topic", &topic.id).await;
    repo::mark_read(&state.db, &author.member_id, &topic.id, post.number).await;
    if !held {
        announce(state, topic, &post).await;
    }
    Ok((post, held))
}

/// Notifications (and emails) for a post that has just become visible.
pub async fn announce(state: &AppState, topic: &repo::Topic, post: &repo::Post) {
    let actor = post.member_id.as_str();
    let mut told: Vec<String> = vec![actor.to_string()];
    let mut email_to: Vec<String> = Vec::new();
    for u in rules::mentions(&post.body).iter().take(20) {
        if let Some(p) = repo::profile_by_username(&state.db, u).await {
            if !told.contains(&p.member_id) {
                repo::notify(&state.db, &p.member_id, Some(actor), "mention", Some(&topic.id), Some(&post.id)).await;
                told.push(p.member_id);
            }
        }
    }
    if post.number > 1 {
        if let Some(r) = match &post.reply_to_id {
            Some(id) => repo::find_post(&state.db, id).await,
            None => None,
        } {
            if !told.contains(&r.member_id) {
                repo::notify(&state.db, &r.member_id, Some(actor), "reply", Some(&topic.id), Some(&post.id)).await;
                email_to.push(r.member_id.clone());
                told.push(r.member_id);
            }
        }
        if !told.contains(&topic.member_id) {
            repo::notify(&state.db, &topic.member_id, Some(actor), "reply", Some(&topic.id), Some(&post.id)).await;
            email_to.push(topic.member_id.clone());
            told.push(topic.member_id.clone());
        }
        for w in repo::watchers(&state.db, "topic", &topic.id).await.into_iter().take(500) {
            if !told.contains(&w) {
                repo::notify(&state.db, &w, Some(actor), "watching", Some(&topic.id), Some(&post.id)).await;
                email_to.push(w.clone());
                told.push(w);
            }
        }
    } else {
        for w in repo::watchers(&state.db, "forum", &topic.forum_id).await.into_iter().take(500) {
            if !told.contains(&w) {
                repo::notify(&state.db, &w, Some(actor), "new_topic", Some(&topic.id), Some(&post.id)).await;
                email_to.push(w.clone());
                told.push(w);
            }
        }
    }
    email_replies(state, topic, post, &email_to).await;
}

/// Email the people who asked to hear about replies.
async fn email_replies(state: &AppState, topic: &repo::Topic, post: &repo::Post, to: &[String]) {
    let s = settings(state);
    if !s.email_replies || to.is_empty() {
        return;
    }
    let people = repo::profiles_by_ids(&state.db, to).await;
    let wanted: Vec<String> =
        to.iter().filter(|m| people.get(*m).is_some_and(|p| p.email_replies != 0 && p.active())).cloned().collect();
    let contacts = repo::member_contacts(&state.db, &wanted).await;
    if contacts.is_empty() {
        return;
    }
    let author =
        repo::profile(&state.db, &post.member_id).await.map(|p| p.display_name).unwrap_or_else(|| "Someone".into());
    let site_title = state.settings.get_str("title").unwrap_or_default();
    let cfg = vuuut_mail::MailConfig::from_settings(&state.settings, &site_title, &state.site_url());
    let link = vuuut_core::url::absolute(
        &state.site_url(),
        &vuuut_core::url::base(&s.paths.public_path(&format!("/forums/p/{}/", post.id))),
    );
    let esc = |x: &str| x.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;");
    let excerpt = rules::excerpt(&post.body, 600);
    let what = if post.number == 1 { "started a new topic" } else { "replied to" };
    for (_, (email, _)) in contacts {
        if email.ends_with("@example.com") {
            continue;
        }
        let html = format!(
            r#"<p><b>{who}</b> {what} <b>{title}</b>:</p><blockquote>{body}</blockquote><p><a href="{link}">Read and reply</a></p><p style="color:#888;font-size:13px">You're getting this because you're watching this topic on {site}. Change this in your forum preferences.</p>"#,
            who = esc(&author),
            title = esc(&topic.title),
            body = esc(&excerpt),
            link = esc(&link),
            site = esc(&site_title),
        );
        let text = format!("{author} {what} \"{}\":\n\n{excerpt}\n\n{link}", topic.title);
        let msg = vuuut_mail::Message { to: email, subject: format!("[{}] {}", s.title, topic.title), html, text };
        let cfg = cfg.clone();
        tokio::spawn(async move {
            if let Err(e) = vuuut_mail::send(&cfg, &msg).await {
                tracing::warn!("forums: reply email failed: {}", e.message());
            }
        });
    }
}

/// Approve a held post (or topic): publish it and send its notifications.
pub async fn approve(state: &AppState, post: &repo::Post) -> Result<(), String> {
    repo::set_post_status(&state.db, &post.id, "published").await.map_err(|_| "That did not work.".to_string())?;
    if let Some(t) = repo::find_topic(&state.db, &post.topic_id).await {
        announce(state, &t, post).await;
    }
    Ok(())
}

/// Email the address in Settings (if any) about a new report.
pub fn email_report(state: &AppState, reporter: &repo::Profile, topic_title: &str, reason: &str) {
    let s = settings(state);
    if s.notify_email.is_empty() {
        return;
    }
    let site_title = state.settings.get_str("title").unwrap_or_default();
    let cfg = vuuut_mail::MailConfig::from_settings(&state.settings, &site_title, &state.site_url());
    let admin = format!("{}/{}/forums/reports/", state.site_url().trim_end_matches('/'), state.admin_slug());
    let esc = |x: &str| x.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;");
    let html = format!(
        r#"<p><b>{who}</b> (@{u}) reported a post in <b>{t}</b>.</p>{reason}<p><a href="{admin}">Review reports</a></p>"#,
        who = esc(&reporter.display_name),
        u = esc(&reporter.username),
        t = esc(topic_title),
        reason = if reason.is_empty() { String::new() } else { format!("<blockquote>{}</blockquote>", esc(reason)) },
    );
    let text = format!(
        "{} (@{}) reported a post in \"{topic_title}\".\n\n{reason}\n\n{admin}",
        reporter.display_name, reporter.username
    );
    let msg =
        vuuut_mail::Message { to: s.notify_email.clone(), subject: format!("Forum report: {topic_title}"), html, text };
    tokio::spawn(async move {
        if let Err(e) = vuuut_mail::send(&cfg, &msg).await {
            tracing::warn!("forums: report email failed: {}", e.message());
        }
    });
}
