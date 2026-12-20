//! Social Networking: what the site and the admin share.
//!
//! * [`can_view_group`], [`visible_groups`] — who may read which group: a
//!   public group is open to everyone; a private or hidden group's posts
//!   only to its active members (and staff screens, which do not ask).
//! * [`publish`] — a post or comment by a member: the author must be an
//!   active profile, a group post needs an active membership, the text is
//!   cleaned against the blocked words, moderation may hold it, and the
//!   people it concerns are notified (mentions; the post's author and
//!   earlier commenters on a comment).
//! * [`can_message`] / [`send_message`] — private messages respect the
//!   tool's switch, blocks, and each recipient's own setting.
//!
//! Everything here runs for a signed-in site member whose community profile
//! has been loaded; the public router checks the session and the origin.

use crate::AppState;
use vuuut_core::community::{self as rules, Moderation, Settings};
use vuuut_db::repos::community as repo;

pub fn settings(state: &AppState) -> Settings {
    Settings::read(|k| state.settings.get_str(k))
}

/// May `viewer` (a member id, or nobody) read `group`'s posts?
pub async fn can_view_group(state: &AppState, group: &repo::Group, viewer: Option<&str>) -> bool {
    if group.privacy == "public" {
        return true;
    }
    match viewer {
        Some(v) => repo::membership(&state.db, &group.id, v).await.is_some_and(|m| m.active()),
        None => false,
    }
}

/// The groups whose posts may appear in `viewer`'s main feed.
pub async fn visible_groups(state: &AppState, viewer: Option<&str>) -> Vec<String> {
    let mut v = repo::public_group_ids(&state.db).await;
    if let Some(m) = viewer {
        for g in repo::member_group_ids(&state.db, m).await {
            if !v.contains(&g) {
                v.push(g);
            }
        }
    }
    v
}

/// Publish a post (`parent` None) or a comment. Returns the post and
/// whether it is held for moderation.
pub async fn publish(
    state: &AppState,
    author: &repo::Profile,
    group: Option<&repo::Group>,
    parent: Option<&repo::Post>,
    body: &str,
    image: &str,
) -> Result<(repo::Post, bool), String> {
    let s = settings(state);
    if !author.active() {
        return Err("Your account can't post right now. Please contact the site owner.".into());
    }
    if let Some(g) = group {
        if g.status != "active" {
            return Err("This group is archived; it no longer takes posts.".into());
        }
        if !repo::membership(&state.db, &g.id, &author.member_id).await.is_some_and(|m| m.active()) {
            return Err("Join the group to post in it.".into());
        }
    }
    if let Some(p) = parent {
        if p.status != "published" {
            return Err("That post can't take comments.".into());
        }
        if repo::blocked_between(&state.db, &author.member_id, &p.member_id).await {
            return Err("You can't comment on this post.".into());
        }
    }
    let max = if parent.is_some() { 2000 } else { rules::MAX_POST };
    let text = rules::clean_post(body, max, &s.blocked_words)?;
    let image = vuuut_core::directory::safe_image(image).unwrap_or_default();
    let held = match s.moderation {
        Moderation::Off => false,
        Moderation::All => true,
        Moderation::NewMembers => repo::published_count(&state.db, &author.member_id).await < rules::NEW_MEMBER_POSTS,
    };
    let post = repo::create_post(
        &state.db,
        &repo::NewPost {
            member_id: &author.member_id,
            group_id: group.map(|g| g.id.as_str()).or(parent.and_then(|p| p.group_id.as_deref())),
            parent_id: parent.map(|p| p.id.as_str()),
            kind: "status",
            body: &text,
            image: if parent.is_some() { "" } else { &image },
            status: if held { "pending" } else { "published" },
        },
    )
    .await
    .map_err(|e| {
        tracing::error!("community: saving a post failed: {}", e.message());
        "Your post could not be saved. Please try again.".to_string()
    })?;
    if !held {
        announce(state, &post, parent).await;
    }
    Ok((post, held))
}

/// Notifications for a post that has just become visible: mentions, and for
/// a comment, the post's author and the people who commented before.
pub async fn announce(state: &AppState, post: &repo::Post, parent: Option<&repo::Post>) {
    let target = parent.map(|p| p.id.as_str()).unwrap_or(post.id.as_str());
    let handles = rules::mentions(&post.body);
    let mut told: Vec<String> = vec![post.member_id.clone()];
    for h in handles.iter().take(20) {
        if let Some(p) = repo::profile_by_handle(&state.db, h).await {
            if !told.contains(&p.member_id) {
                repo::notify(
                    &state.db,
                    &p.member_id,
                    Some(&post.member_id),
                    "mention",
                    Some(target),
                    post.group_id.as_deref(),
                    None,
                )
                .await;
                told.push(p.member_id);
            }
        }
    }
    if let Some(p) = parent {
        if !told.contains(&p.member_id) {
            repo::notify(
                &state.db,
                &p.member_id,
                Some(&post.member_id),
                "comment",
                Some(&p.id),
                p.group_id.as_deref(),
                None,
            )
            .await;
            told.push(p.member_id.clone());
        }
        for c in repo::commenter_ids(&state.db, &p.id).await.into_iter().take(50) {
            if !told.contains(&c) {
                repo::notify(&state.db, &c, Some(&post.member_id), "reply", Some(&p.id), p.group_id.as_deref(), None)
                    .await;
                told.push(c);
            }
        }
    }
}

/// Approve a held post: publish it and send its notifications.
pub async fn approve(state: &AppState, post: &repo::Post) -> Result<(), String> {
    repo::set_post_status(&state.db, &post.id, "published").await.map_err(|_| "That did not work.".to_string())?;
    let parent = match &post.parent_id {
        Some(p) => repo::find_post(&state.db, p).await,
        None => None,
    };
    announce(state, post, parent.as_ref()).await;
    Ok(())
}

/// Why `from` may not write to `to`, if they may not.
pub async fn can_message(state: &AppState, from: &repo::Profile, to: &repo::Profile) -> Result<(), String> {
    let s = settings(state);
    if !s.messaging {
        return Err("Private messages are switched off in this community.".into());
    }
    if from.member_id == to.member_id {
        return Err("That's you!".into());
    }
    if !from.active() {
        return Err("Your account can't send messages right now.".into());
    }
    if !to.active() || repo::blocked_between(&state.db, &from.member_id, &to.member_id).await {
        return Err(format!("You can't message {}.", to.display_name));
    }
    match rules::MessagePolicy::from_key(&to.messages) {
        rules::MessagePolicy::Everyone => Ok(()),
        rules::MessagePolicy::Nobody => Err(format!("{} doesn't take private messages.", to.display_name)),
        rules::MessagePolicy::Following => {
            if repo::is_following(&state.db, &to.member_id, &from.member_id).await {
                Ok(())
            } else {
                Err(format!("{} only takes messages from people they follow.", to.display_name))
            }
        }
    }
}

/// Write to someone: their existing conversation with `from`, or a new one.
/// Returns the thread id.
pub async fn send_message(
    state: &AppState,
    from: &repo::Profile,
    to: &repo::Profile,
    body: &str,
) -> Result<String, String> {
    can_message(state, from, to).await?;
    let s = settings(state);
    let text = rules::clean_post(body, rules::MAX_MESSAGE, &s.blocked_words)?;
    let thread = match repo::direct_thread(&state.db, &from.member_id, &to.member_id).await {
        Some(t) => {
            repo::add_message(&state.db, &t, &from.member_id, &text)
                .await
                .map_err(|_| "Your message could not be sent.".to_string())?;
            t
        }
        None => repo::start_thread(&state.db, &from.member_id, std::slice::from_ref(&to.member_id), "", &text)
            .await
            .map_err(|_| "Your message could not be sent.".to_string())?,
    };
    repo::notify(&state.db, &to.member_id, Some(&from.member_id), "message", None, None, Some(&thread)).await;
    Ok(thread)
}

/// Reply in a conversation `from` is part of.
pub async fn reply(state: &AppState, from: &repo::Profile, thread: &str, body: &str) -> Result<(), String> {
    let s = settings(state);
    if !s.messaging {
        return Err("Private messages are switched off in this community.".into());
    }
    if !from.active() {
        return Err("Your account can't send messages right now.".into());
    }
    if !repo::is_participant(&state.db, thread, &from.member_id).await {
        return Err("That conversation could not be found.".into());
    }
    let others: Vec<String> =
        repo::thread_member_ids(&state.db, thread).await.into_iter().filter(|m| m != &from.member_id).collect();
    for o in &others {
        if repo::blocked_between(&state.db, &from.member_id, o).await {
            return Err("You can't write in this conversation any more.".into());
        }
    }
    let text = rules::clean_post(body, rules::MAX_MESSAGE, &s.blocked_words)?;
    repo::add_message(&state.db, thread, &from.member_id, &text)
        .await
        .map_err(|_| "Your message could not be sent.".to_string())?;
    for o in others {
        repo::notify(&state.db, &o, Some(&from.member_id), "message", None, None, Some(thread)).await;
    }
    Ok(())
}

/// Email the address in Settings (if any) about a new report.
pub fn email_report(state: &AppState, reporter: &repo::Profile, what: &str, reason: &str) {
    let s = settings(state);
    if s.notify_email.is_empty() {
        return;
    }
    let site_title = state.settings.get_str("title").unwrap_or_default();
    let cfg = vuuut_mail::MailConfig::from_settings(&state.settings, &site_title, &state.site_url());
    let admin = format!("{}/{}/networks/reports/", state.site_url().trim_end_matches('/'), state.admin_slug());
    let esc = |x: &str| x.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;");
    let html = format!(
        r#"<p><b>{who}</b> (@{h}) reported {what}.</p>{reason}<p><a href="{admin}">Review reports</a></p>"#,
        who = esc(&reporter.display_name),
        h = esc(&reporter.handle),
        what = esc(what),
        reason = if reason.is_empty() { String::new() } else { format!("<blockquote>{}</blockquote>", esc(reason)) },
    );
    let text = format!("{} (@{}) reported {what}.\n\n{reason}\n\n{admin}", reporter.display_name, reporter.handle);
    let msg =
        vuuut_mail::Message { to: s.notify_email.clone(), subject: format!("Community report: {what}"), html, text };
    tokio::spawn(async move {
        if let Err(e) = vuuut_mail::send(&cfg, &msg).await {
            tracing::warn!("community: report email failed: {}", e.message());
        }
    });
}
