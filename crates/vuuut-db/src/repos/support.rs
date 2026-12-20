//! Live Chat & Customer Support: visitors, conversations and their
//! messages, canned replies, help articles and agent presence.
//!
//! Every value is bound; the few fragments written into SQL come from fixed
//! lists here. Numbers that need adding up (wait times, ratings) are worked
//! out in Rust, never with `SUM()`/`AVG()`, which come back as DECIMAL on
//! MySQL. A message's `seq` and a conversation's `number` are each "the
//! highest so far plus one" under a UNIQUE index, retried on a collision,
//! so two writers at once cannot share one. The rules for every column are
//! `vuuut_core::support`.

use super::dberr;
use crate::types::Text;
use crate::Db;
use std::collections::HashMap;
use vuuut_core::support::{ArticleInput, CannedInput, VisitorInput};
use vuuut_core::{dates, ids, Result};

fn unique(e: &sqlx::Error) -> bool {
    e.as_database_error().map(|d| d.is_unique_violation()).unwrap_or(false)
}

// ---------------------------------------------------------------------------
// visitors
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Visitor {
    pub id: String,
    pub name: String,
    pub email: String,
    pub member_id: String,
    pub blocked: i64,
    pub ip_hash: String,
    pub user_agent: String,
    pub last_page: String,
    pub first_seen_at: String,
    pub last_seen_at: String,
}

impl Visitor {
    pub fn is_blocked(&self) -> bool {
        self.blocked != 0
    }
}

const VCOLS: &str = "id, name, email, COALESCE(member_id, '') AS member_id, blocked, ip_hash, user_agent, last_page, first_seen_at, last_seen_at";

pub async fn visitor_by_token(pool: &Db, token_hash: &str) -> Option<Visitor> {
    sqlx::query_as::<_, Visitor>(&format!("SELECT {VCOLS} FROM support_visitors WHERE token_hash = ?"))
        .bind(token_hash)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn find_visitor(pool: &Db, id: &str) -> Option<Visitor> {
    sqlx::query_as::<_, Visitor>(&format!("SELECT {VCOLS} FROM support_visitors WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub struct NewVisitor<'a> {
    pub token_hash: &'a str,
    pub input: &'a VisitorInput,
    pub member_id: Option<&'a str>,
    pub ip_hash: &'a str,
    pub user_agent: &'a str,
    pub page: &'a str,
}

pub async fn create_visitor(pool: &Db, v: &NewVisitor<'_>) -> Result<Visitor> {
    let id = ids::new_id();
    let now = dates::now_db();
    let ua: String = v.user_agent.chars().take(500).collect();
    let page: String = v.page.chars().take(500).collect();
    sqlx::query("INSERT INTO support_visitors (id, token_hash, name, email, member_id, blocked, ip_hash, user_agent, last_page, first_seen_at, last_seen_at) VALUES (?,?,?,?,?,0,?,?,?,?,?)")
        .bind(&id).bind(v.token_hash).bind(&v.input.name).bind(&v.input.email).bind(v.member_id).bind(v.ip_hash).bind(&ua).bind(&page).bind(&now).bind(&now)
        .execute(pool).await.map_err(dberr)?;
    find_visitor(pool, &id).await.ok_or_else(|| vuuut_core::VuuutError::Internal("visitor vanished".into()))
}

/// Seen again, on `page`. Name and email are only ever filled in, never
/// blanked — a visitor who said who they are once stays known.
pub async fn touch_visitor(pool: &Db, id: &str, page: &str, input: Option<&VisitorInput>, member_id: Option<&str>) {
    let page: String = page.chars().take(500).collect();
    let (name, email) = input.map(|i| (i.name.as_str(), i.email.as_str())).unwrap_or(("", ""));
    let _ = sqlx::query(
        "UPDATE support_visitors SET last_seen_at = ?, last_page = CASE WHEN ? = '' THEN last_page ELSE ? END, \
         name = CASE WHEN ? = '' THEN name ELSE ? END, email = CASE WHEN ? = '' THEN email ELSE ? END, \
         member_id = COALESCE(?, member_id) WHERE id = ?",
    )
    .bind(dates::now_db())
    .bind(&page)
    .bind(&page)
    .bind(name)
    .bind(name)
    .bind(email)
    .bind(email)
    .bind(member_id)
    .bind(id)
    .execute(pool)
    .await;
}

pub async fn set_visitor_details(pool: &Db, id: &str, name: &str, email: &str) -> Result<()> {
    sqlx::query("UPDATE support_visitors SET name = ?, email = ? WHERE id = ?")
        .bind(name)
        .bind(email)
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn set_blocked(pool: &Db, visitor_id: &str, blocked: bool) -> Result<()> {
    sqlx::query("UPDATE support_visitors SET blocked = ? WHERE id = ?")
        .bind(blocked as i64)
        .bind(visitor_id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

/// Whether a blocked visitor shares this address hash — so clearing the
/// cookie is not a way round a block.
pub async fn ip_blocked(pool: &Db, ip_hash: &str) -> bool {
    if ip_hash.is_empty() {
        return false;
    }
    sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM support_visitors WHERE ip_hash = ? AND blocked <> 0")
        .bind(ip_hash)
        .fetch_one(pool)
        .await
        .unwrap_or(0)
        > 0
}

pub async fn blocked_visitors(pool: &Db) -> Vec<Visitor> {
    sqlx::query_as::<_, Visitor>(&format!(
        "SELECT {VCOLS} FROM support_visitors WHERE blocked <> 0 ORDER BY last_seen_at DESC"
    ))
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

// ---------------------------------------------------------------------------
// conversations
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Conversation {
    pub id: String,
    pub number: i64,
    pub visitor_id: String,
    pub channel: String,
    pub status: String,
    pub assignee_id: String,
    pub assignee_name: String,
    pub page_url: String,
    pub referrer: String,
    pub labels: String,
    pub unread_agent: i64,
    pub last_from: String,
    pub last_preview: String,
    pub last_message_at: String,
    pub first_response_at: String,
    pub resolved_at: String,
    pub rating: i64,
    pub rating_comment: String,
    pub visitor_seen_at: String,
    pub visitor_typing_at: String,
    pub agent_typing_at: String,
    pub agent_typing_name: String,
    pub emailed_at: String,
    pub created_at: String,
    pub updated_at: String,
    // from the visitor
    pub name: String,
    pub email: String,
    pub member_id: String,
    pub blocked: i64,
    pub user_agent: String,
    pub last_page: String,
    pub last_seen_at: String,
}

impl Conversation {
    pub fn display_name(&self) -> String {
        vuuut_core::support::display_name(&self.name, &self.email, self.number)
    }
    pub fn initials(&self) -> String {
        if self.name.trim().is_empty() && self.email.trim().is_empty() {
            return "#".into();
        }
        vuuut_core::support::initials(&self.name, &self.email)
    }
    pub fn label_list(&self) -> Vec<&str> {
        self.labels.split(',').filter(|l| !l.is_empty()).collect()
    }
    /// Seconds from the first message to the first reply.
    pub fn first_response_seconds(&self) -> Option<i64> {
        let a = dates::from_db_string(&self.created_at)?;
        let b = dates::from_db_string(&self.first_response_at)?;
        Some((b - a).num_seconds().max(0))
    }
    pub fn is_blocked(&self) -> bool {
        self.blocked != 0
    }
}

const CCOLS: &str = "c.id, c.number, c.visitor_id, c.channel, c.status, COALESCE(c.assignee_id, '') AS assignee_id, COALESCE(u.name, '') AS assignee_name, \
c.page_url, c.referrer, c.labels, c.unread_agent, c.last_from, c.last_preview, c.last_message_at, COALESCE(c.first_response_at, '') AS first_response_at, \
COALESCE(c.resolved_at, '') AS resolved_at, c.rating, c.rating_comment, COALESCE(c.visitor_seen_at, '') AS visitor_seen_at, \
COALESCE(c.visitor_typing_at, '') AS visitor_typing_at, COALESCE(c.agent_typing_at, '') AS agent_typing_at, c.agent_typing_name, \
COALESCE(c.emailed_at, '') AS emailed_at, c.created_at, c.updated_at, \
COALESCE(v.name, '') AS name, COALESCE(v.email, '') AS email, COALESCE(v.member_id, '') AS member_id, COALESCE(v.blocked, 0) AS blocked, \
COALESCE(v.user_agent, '') AS user_agent, COALESCE(v.last_page, '') AS last_page, COALESCE(v.last_seen_at, '') AS last_seen_at";

const FROM: &str = "FROM support_conversations c LEFT JOIN support_visitors v ON v.id = c.visitor_id LEFT JOIN users u ON u.id = c.assignee_id";

pub async fn find(pool: &Db, id: &str) -> Option<Conversation> {
    sqlx::query_as::<_, Conversation>(&format!("SELECT {CCOLS} {FROM} WHERE c.id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

/// The visitor's most recent conversation — the one the widget shows.
pub async fn latest_for_visitor(pool: &Db, visitor_id: &str) -> Option<Conversation> {
    sqlx::query_as::<_, Conversation>(&format!(
        "SELECT {CCOLS} {FROM} WHERE c.visitor_id = ? ORDER BY c.created_at DESC, c.number DESC LIMIT 1"
    ))
    .bind(visitor_id)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()
}

pub async fn for_visitor(pool: &Db, visitor_id: &str) -> Vec<Conversation> {
    sqlx::query_as::<_, Conversation>(&format!(
        "SELECT {CCOLS} {FROM} WHERE c.visitor_id = ? ORDER BY c.created_at DESC, c.number DESC LIMIT 50"
    ))
    .bind(visitor_id)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

/// Open a conversation. Returns its id.
pub async fn create(pool: &Db, visitor_id: &str, channel: &str, page_url: &str, referrer: &str) -> Result<String> {
    let id = ids::new_id();
    let now = dates::now_db();
    let page: String = page_url.chars().take(500).collect();
    let referrer: String = referrer.chars().take(500).collect();
    for _ in 0..5 {
        let next: i64 = sqlx::query_scalar("SELECT COALESCE(MAX(number), 0) + 1 FROM support_conversations")
            .fetch_one(pool)
            .await
            .map_err(dberr)?;
        let r = sqlx::query("INSERT INTO support_conversations (id, number, visitor_id, channel, status, page_url, referrer, last_message_at, created_at, updated_at) VALUES (?,?,?,?,'open',?,?,?,?,?)")
            .bind(&id).bind(next).bind(visitor_id).bind(channel).bind(&page).bind(&referrer).bind(&now).bind(&now).bind(&now)
            .execute(pool)
            .await;
        match r {
            Ok(_) => return Ok(id),
            Err(e) if unique(&e) => continue,
            Err(e) => return Err(dberr(e)),
        }
    }
    Err(vuuut_core::VuuutError::Internal("could not number the conversation".into()))
}

/// Which conversations the inbox lists.
#[derive(Debug, Clone, Default)]
pub struct Filter<'a> {
    /// `open`, `pending`, `resolved`, or `None` for all.
    pub status: Option<&'a str>,
    /// `mine`, `unassigned`, or `None` for everybody's.
    pub owner: Option<&'a str>,
    pub me: &'a str,
    pub label: Option<&'a str>,
    pub q: Option<&'a str>,
    pub channel: Option<&'a str>,
}

pub async fn list(pool: &Db, f: &Filter<'_>, limit: i64) -> Vec<Conversation> {
    let mut sql = format!("SELECT {CCOLS} {FROM} WHERE 1 = 1");
    let mut binds: Vec<String> = Vec::new();
    if let Some(s) = f.status {
        sql.push_str(" AND c.status = ?");
        binds.push(s.into());
    }
    match f.owner {
        Some("mine") => {
            sql.push_str(" AND c.assignee_id = ?");
            binds.push(f.me.into());
        }
        Some("unassigned") => sql.push_str(" AND c.assignee_id IS NULL"),
        _ => {}
    }
    if let Some(c) = f.channel {
        sql.push_str(" AND c.channel = ?");
        binds.push(c.into());
    }
    if let Some(l) = f.label.filter(|l| !l.is_empty()) {
        sql.push_str(" AND (c.labels = ? OR c.labels LIKE ? OR c.labels LIKE ? OR c.labels LIKE ?)");
        binds.extend([l.to_string(), format!("{l},%"), format!("%,{l}"), format!("%,{l},%")]);
    }
    if let Some(q) = f.q.map(str::trim).filter(|q| !q.is_empty()) {
        let like = format!("%{}%", q.replace('%', "").replace('_', ""));
        sql.push_str(" AND (v.name LIKE ? OR v.email LIKE ? OR c.last_preview LIKE ? OR EXISTS (SELECT 1 FROM support_messages m WHERE m.conversation_id = c.id AND m.body LIKE ?)");
        binds.extend([like.clone(), like.clone(), like.clone(), like]);
        if let Ok(n) = q.trim_start_matches('#').parse::<i64>() {
            sql.push_str(&format!(" OR c.number = {n}"));
        }
        sql.push(')');
    }
    sql.push_str(" ORDER BY c.last_message_at DESC, c.number DESC LIMIT ?");
    let mut query = sqlx::query_as::<_, Conversation>(&sql);
    for b in &binds {
        query = query.bind(b);
    }
    query.bind(limit).fetch_all(pool).await.unwrap_or_default()
}

/// Counts for the inbox's folders.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Counts {
    pub open: i64,
    pub pending: i64,
    pub resolved: i64,
    pub mine: i64,
    pub unassigned: i64,
    /// Open conversations with visitor messages nobody has read.
    pub unread: i64,
}

pub async fn counts(pool: &Db, me: &str) -> Counts {
    let rows = sqlx::query_as::<_, (String, Option<String>, i64)>(
        "SELECT status, assignee_id, unread_agent FROM support_conversations WHERE status <> 'resolved'",
    )
    .fetch_all(pool)
    .await
    .unwrap_or_default();
    let mut c = Counts::default();
    for (status, assignee, unread) in rows {
        match status.as_str() {
            "open" => c.open += 1,
            "pending" => c.pending += 1,
            _ => {}
        }
        match assignee.as_deref() {
            Some(a) if a == me => c.mine += 1,
            None => c.unassigned += 1,
            _ => {}
        }
        if unread > 0 {
            c.unread += 1;
        }
    }
    c.resolved = sqlx::query_scalar("SELECT COUNT(*) FROM support_conversations WHERE status = 'resolved'")
        .fetch_one(pool)
        .await
        .unwrap_or(0);
    c
}

pub async fn set_status(pool: &Db, id: &str, status: &str) -> Result<()> {
    let now = dates::now_db();
    let resolved = (status == "resolved").then_some(now.clone());
    sqlx::query("UPDATE support_conversations SET status = ?, resolved_at = ?, updated_at = ? WHERE id = ?")
        .bind(status)
        .bind(resolved)
        .bind(&now)
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn assign(pool: &Db, id: &str, user_id: Option<&str>) -> Result<()> {
    sqlx::query("UPDATE support_conversations SET assignee_id = ?, updated_at = ? WHERE id = ?")
        .bind(user_id)
        .bind(dates::now_db())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn set_labels(pool: &Db, id: &str, labels: &str) -> Result<()> {
    sqlx::query("UPDATE support_conversations SET labels = ?, updated_at = ? WHERE id = ?")
        .bind(labels)
        .bind(dates::now_db())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

/// Every label in use, most used first.
pub async fn all_labels(pool: &Db) -> Vec<(String, i64)> {
    let mut n: HashMap<String, i64> = HashMap::new();
    for (l,) in sqlx::query_as::<_, (String,)>("SELECT labels FROM support_conversations WHERE labels <> ''")
        .fetch_all(pool)
        .await
        .unwrap_or_default()
    {
        for x in l.split(',').filter(|x| !x.is_empty()) {
            *n.entry(x.to_string()).or_default() += 1;
        }
    }
    let mut v: Vec<(String, i64)> = n.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v
}

pub async fn mark_read(pool: &Db, id: &str) {
    let _ = sqlx::query("UPDATE support_conversations SET unread_agent = 0 WHERE id = ? AND unread_agent <> 0")
        .bind(id)
        .execute(pool)
        .await;
}

pub async fn seen_by_visitor(pool: &Db, id: &str) {
    let _ = sqlx::query("UPDATE support_conversations SET visitor_seen_at = ? WHERE id = ?")
        .bind(dates::now_db())
        .bind(id)
        .execute(pool)
        .await;
}

pub async fn visitor_typing(pool: &Db, id: &str) {
    let _ = sqlx::query("UPDATE support_conversations SET visitor_typing_at = ? WHERE id = ?")
        .bind(dates::now_db())
        .bind(id)
        .execute(pool)
        .await;
}

pub async fn agent_typing(pool: &Db, id: &str, name: &str) {
    let _ = sqlx::query("UPDATE support_conversations SET agent_typing_at = ?, agent_typing_name = ? WHERE id = ?")
        .bind(dates::now_db())
        .bind(name)
        .bind(id)
        .execute(pool)
        .await;
}

pub async fn rate(pool: &Db, id: &str, rating: i64, comment: &str) -> Result<()> {
    sqlx::query("UPDATE support_conversations SET rating = ?, rating_comment = ?, updated_at = ? WHERE id = ?")
        .bind(rating.signum())
        .bind(comment)
        .bind(dates::now_db())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn delete(pool: &Db, id: &str) -> Result<()> {
    sqlx::query("DELETE FROM support_messages WHERE conversation_id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    sqlx::query("DELETE FROM support_conversations WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

/// Resolve conversations that are waiting on the visitor (the team spoke
/// last, or it is pending) and have been quiet since `before`. A visitor's
/// unanswered question is never closed for them.
pub async fn auto_close(pool: &Db, before: &str) -> u64 {
    let now = dates::now_db();
    sqlx::query("UPDATE support_conversations SET status = 'resolved', resolved_at = ?, updated_at = ? WHERE status IN ('open', 'pending') AND (last_from = 'agent' OR status = 'pending') AND last_message_at < ?")
        .bind(&now)
        .bind(&now)
        .bind(before)
        .execute(pool)
        .await
        .map(|r| r.rows_affected())
        .unwrap_or(0)
}

/// Conversations whose latest word is a reply the visitor has not seen,
/// sent before `before`, not emailed yet, from visitors with an address.
pub async fn missed_replies(pool: &Db, before: &str) -> Vec<Conversation> {
    sqlx::query_as::<_, Conversation>(&format!(
        "SELECT {CCOLS} {FROM} WHERE c.last_from = 'agent' AND COALESCE(v.email, '') <> '' AND COALESCE(v.blocked, 0) = 0 \
         AND c.last_message_at < ? AND (c.visitor_seen_at IS NULL OR c.visitor_seen_at < c.last_message_at) \
         AND (c.emailed_at IS NULL OR c.emailed_at < c.last_message_at) LIMIT 50"
    ))
    .bind(before)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

pub async fn mark_emailed(pool: &Db, id: &str) {
    let _ = sqlx::query("UPDATE support_conversations SET emailed_at = ? WHERE id = ?")
        .bind(dates::now_db())
        .bind(id)
        .execute(pool)
        .await;
}

// ---------------------------------------------------------------------------
// messages
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Message {
    pub id: String,
    pub conversation_id: String,
    pub seq: i64,
    pub author: String,
    pub user_id: String,
    pub author_name: String,
    #[sqlx(try_from = "Text")]
    pub body: String,
    pub created_at: String,
}

const MCOLS: &str = "id, conversation_id, seq, author, COALESCE(user_id, '') AS user_id, author_name, body, created_at";

/// Who wrote a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Author<'a> {
    Visitor,
    Agent {
        user_id: &'a str,
        name: &'a str,
    },
    /// A private note: staff only, never sent to the visitor.
    Note {
        user_id: &'a str,
        name: &'a str,
    },
    System,
}

impl Author<'_> {
    pub fn key(&self) -> &'static str {
        match self {
            Author::Visitor => "visitor",
            Author::Agent { .. } => "agent",
            Author::Note { .. } => "note",
            Author::System => "system",
        }
    }
}

/// Add a message and bring the conversation up to date: a visitor's
/// message reopens it and counts as unread; an agent's reply is the first
/// response if there was none; notes and system lines change neither.
pub async fn add_message(pool: &Db, conversation_id: &str, author: Author<'_>, body: &str) -> Result<Message> {
    let id = ids::new_id();
    let now = dates::now_db();
    let (user_id, name) = match author {
        Author::Agent { user_id, name } | Author::Note { user_id, name } => (Some(user_id), name),
        _ => (None, ""),
    };
    let mut seq = 0;
    for attempt in 0..6 {
        seq = sqlx::query_scalar::<_, i64>(
            "SELECT COALESCE(MAX(seq), 0) + 1 FROM support_messages WHERE conversation_id = ?",
        )
        .bind(conversation_id)
        .fetch_one(pool)
        .await
        .map_err(dberr)?;
        let r = sqlx::query("INSERT INTO support_messages (id, conversation_id, seq, author, user_id, author_name, body, created_at) VALUES (?,?,?,?,?,?,?,?)")
            .bind(&id).bind(conversation_id).bind(seq).bind(author.key()).bind(user_id).bind(name).bind(body).bind(&now)
            .execute(pool)
            .await;
        match r {
            Ok(_) => break,
            Err(e) if unique(&e) && attempt < 5 => continue,
            Err(e) => return Err(dberr(e)),
        }
    }
    let preview = vuuut_core::support::preview(body);
    match author {
        Author::Visitor => {
            sqlx::query("UPDATE support_conversations SET last_from = 'visitor', last_preview = ?, last_message_at = ?, unread_agent = unread_agent + 1, \
                         status = 'open', resolved_at = NULL, visitor_typing_at = NULL, visitor_seen_at = ?, updated_at = ? WHERE id = ?")
                .bind(&preview).bind(&now).bind(&now).bind(&now).bind(conversation_id)
                .execute(pool).await.map_err(dberr)?;
        }
        Author::Agent { .. } => {
            sqlx::query("UPDATE support_conversations SET last_from = 'agent', last_preview = ?, last_message_at = ?, unread_agent = 0, \
                         first_response_at = COALESCE(first_response_at, ?), agent_typing_at = NULL, updated_at = ? WHERE id = ?")
                .bind(&preview).bind(&now).bind(&now).bind(&now).bind(conversation_id)
                .execute(pool).await.map_err(dberr)?;
        }
        Author::Note { .. } | Author::System => {
            sqlx::query("UPDATE support_conversations SET updated_at = ? WHERE id = ?")
                .bind(&now)
                .bind(conversation_id)
                .execute(pool)
                .await
                .map_err(dberr)?;
        }
    }
    Ok(Message {
        id,
        conversation_id: conversation_id.into(),
        seq,
        author: author.key().into(),
        user_id: user_id.unwrap_or("").into(),
        author_name: name.into(),
        body: body.into(),
        created_at: now,
    })
}

/// Messages after `after_seq`, oldest first. Notes only for staff.
pub async fn messages(pool: &Db, conversation_id: &str, after_seq: i64, with_notes: bool) -> Vec<Message> {
    let sql = if with_notes {
        format!("SELECT {MCOLS} FROM support_messages WHERE conversation_id = ? AND seq > ? ORDER BY seq LIMIT 500")
    } else {
        format!("SELECT {MCOLS} FROM support_messages WHERE conversation_id = ? AND seq > ? AND author <> 'note' ORDER BY seq LIMIT 500")
    };
    sqlx::query_as::<_, Message>(&sql).bind(conversation_id).bind(after_seq).fetch_all(pool).await.unwrap_or_default()
}

pub async fn message_count(pool: &Db, conversation_id: &str) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM support_messages WHERE conversation_id = ?")
        .bind(conversation_id)
        .fetch_one(pool)
        .await
        .unwrap_or(0)
}

/// How many messages a visitor sent since `since` — for the rate limit.
pub async fn visitor_messages_since(pool: &Db, visitor_id: &str, since: &str) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM support_messages m JOIN support_conversations c ON c.id = m.conversation_id WHERE c.visitor_id = ? AND m.author = 'visitor' AND m.created_at >= ?")
        .bind(visitor_id)
        .bind(since)
        .fetch_one(pool)
        .await
        .unwrap_or(0)
}

/// Conversations started from one address hash since `since` — so a
/// script cannot open thousands by dropping its cookie each time.
pub async fn conversations_from_ip_since(pool: &Db, ip_hash: &str, since: &str) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM support_conversations c JOIN support_visitors v ON v.id = c.visitor_id WHERE v.ip_hash = ? AND c.created_at >= ?")
        .bind(ip_hash)
        .bind(since)
        .fetch_one(pool)
        .await
        .unwrap_or(0)
}

// ---------------------------------------------------------------------------
// reporting
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Stats {
    pub conversations: i64,
    pub resolved: i64,
    pub answered: i64,
    /// Mean seconds to the first reply, over the answered ones.
    pub first_response_avg: Option<i64>,
    pub median_first_response: Option<i64>,
    pub good: i64,
    pub bad: i64,
    pub missed: i64,
    pub messages: i64,
}

impl Stats {
    /// Satisfaction: good ratings as a percentage of all ratings.
    pub fn csat(&self) -> Option<i64> {
        let n = self.good + self.bad;
        (n > 0).then(|| (self.good * 100 + n / 2) / n)
    }
}

pub async fn stats(pool: &Db, since: &str) -> Stats {
    let rows = sqlx::query_as::<_, (String, String, Option<String>, i64)>(
        "SELECT status, created_at, first_response_at, rating FROM support_conversations WHERE created_at >= ?",
    )
    .bind(since)
    .fetch_all(pool)
    .await
    .unwrap_or_default();
    let mut s = Stats::default();
    let mut waits: Vec<i64> = Vec::new();
    for (status, created, first, rating) in rows {
        s.conversations += 1;
        if status == "resolved" {
            s.resolved += 1;
        }
        match first.as_deref().and_then(dates::from_db_string).zip(dates::from_db_string(&created)) {
            Some((f, c)) => {
                s.answered += 1;
                waits.push((f - c).num_seconds().max(0));
            }
            None => s.missed += 1,
        }
        match rating {
            r if r > 0 => s.good += 1,
            r if r < 0 => s.bad += 1,
            _ => {}
        }
    }
    if !waits.is_empty() {
        s.first_response_avg = Some(waits.iter().sum::<i64>() / waits.len() as i64);
        waits.sort_unstable();
        s.median_first_response = Some(waits[waits.len() / 2]);
    }
    s.messages = sqlx::query_scalar(
        "SELECT COUNT(*) FROM support_messages WHERE created_at >= ? AND author IN ('visitor', 'agent')",
    )
    .bind(since)
    .fetch_one(pool)
    .await
    .unwrap_or(0);
    s
}

/// New conversations per day since `since`.
pub async fn per_day(pool: &Db, since: &str) -> Vec<(String, i64)> {
    sqlx::query_as::<_, (String, i64)>("SELECT SUBSTR(created_at, 1, 10) AS d, COUNT(*) FROM support_conversations WHERE created_at >= ? GROUP BY SUBSTR(created_at, 1, 10) ORDER BY d")
        .bind(since)
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

/// Messages per hour of the day (0–23, UTC) since `since`: when people write.
pub async fn busy_hours(pool: &Db, since: &str) -> [i64; 24] {
    let mut out = [0i64; 24];
    for (h, n) in sqlx::query_as::<_, (String, i64)>("SELECT SUBSTR(created_at, 12, 2) AS h, COUNT(*) FROM support_messages WHERE author = 'visitor' AND created_at >= ? GROUP BY SUBSTR(created_at, 12, 2)")
        .bind(since)
        .fetch_all(pool)
        .await
        .unwrap_or_default()
    {
        if let Ok(i) = h.parse::<usize>() {
            if i < 24 {
                out[i] = n;
            }
        }
    }
    out
}

/// Replies and resolved conversations per agent since `since`.
pub async fn agent_stats(pool: &Db, since: &str) -> Vec<(String, String, i64, i64)> {
    let replies = sqlx::query_as::<_, (String, String, i64)>(
        "SELECT m.user_id, COALESCE(u.name, m.author_name), COUNT(*) FROM support_messages m LEFT JOIN users u ON u.id = m.user_id WHERE m.author = 'agent' AND m.user_id IS NOT NULL AND m.created_at >= ? GROUP BY m.user_id, COALESCE(u.name, m.author_name)",
    )
    .bind(since)
    .fetch_all(pool)
    .await
    .unwrap_or_default();
    let resolved: HashMap<String, i64> = sqlx::query_as::<_, (String, i64)>("SELECT assignee_id, COUNT(*) FROM support_conversations WHERE status = 'resolved' AND assignee_id IS NOT NULL AND resolved_at >= ? GROUP BY assignee_id")
        .bind(since)
        .fetch_all(pool)
        .await
        .unwrap_or_default()
        .into_iter()
        .collect();
    let mut out: Vec<(String, String, i64, i64)> = replies
        .into_iter()
        .map(|(id, name, n)| {
            let r = resolved.get(&id).copied().unwrap_or(0);
            (id, name, n, r)
        })
        .collect();
    out.sort_by(|a, b| b.2.cmp(&a.2));
    out
}

// ---------------------------------------------------------------------------
// canned replies
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Canned {
    pub id: String,
    pub shortcut: String,
    pub title: String,
    #[sqlx(try_from = "Text")]
    pub body: String,
    pub uses: i64,
    pub created_at: String,
    pub updated_at: String,
}

pub async fn canned(pool: &Db) -> Vec<Canned> {
    sqlx::query_as::<_, Canned>(
        "SELECT id, shortcut, title, body, uses, created_at, updated_at FROM support_canned ORDER BY shortcut",
    )
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

pub async fn find_canned(pool: &Db, id: &str) -> Option<Canned> {
    sqlx::query_as::<_, Canned>(
        "SELECT id, shortcut, title, body, uses, created_at, updated_at FROM support_canned WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()
}

/// Save a canned reply. `Ok(None)` when another one has the shortcut.
pub async fn save_canned(pool: &Db, id: Option<&str>, c: &CannedInput) -> Result<Option<String>> {
    let now = dates::now_db();
    let r = match id {
        Some(id) => {
            sqlx::query("UPDATE support_canned SET shortcut = ?, title = ?, body = ?, updated_at = ? WHERE id = ?")
                .bind(&c.shortcut)
                .bind(&c.title)
                .bind(&c.body)
                .bind(&now)
                .bind(id)
                .execute(pool)
                .await
                .map(|_| id.to_string())
        }
        None => {
            let id = ids::new_id();
            sqlx::query("INSERT INTO support_canned (id, shortcut, title, body, uses, created_at, updated_at) VALUES (?,?,?,?,0,?,?)").bind(&id).bind(&c.shortcut).bind(&c.title).bind(&c.body).bind(&now).bind(&now).execute(pool).await.map(|_| id)
        }
    };
    match r {
        Ok(id) => Ok(Some(id)),
        Err(e) if unique(&e) => Ok(None),
        Err(e) => Err(dberr(e)),
    }
}

pub async fn delete_canned(pool: &Db, id: &str) -> Result<()> {
    sqlx::query("DELETE FROM support_canned WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

pub async fn canned_used(pool: &Db, id: &str) {
    let _ = sqlx::query("UPDATE support_canned SET uses = uses + 1 WHERE id = ?").bind(id).execute(pool).await;
}

// ---------------------------------------------------------------------------
// help articles
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Article {
    pub id: String,
    pub title: String,
    #[sqlx(try_from = "Text")]
    pub body: String,
    pub category: String,
    pub status: String,
    pub position: i64,
    pub views: i64,
    pub helpful: i64,
    pub unhelpful: i64,
    pub created_at: String,
    pub updated_at: String,
}

impl Article {
    pub fn is_published(&self) -> bool {
        self.status == "published"
    }
}

const ACOLS: &str = "id, title, body, category, status, position, views, helpful, unhelpful, created_at, updated_at";

pub async fn articles(pool: &Db, published_only: bool) -> Vec<Article> {
    let w = if published_only { "WHERE status = 'published'" } else { "" };
    sqlx::query_as::<_, Article>(&format!(
        "SELECT {ACOLS} FROM support_articles {w} ORDER BY category, position, title"
    ))
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

/// Published articles matching every word of `q`, best first: a match in
/// the title counts for more than one in the body. Ranked in Rust.
pub async fn search_articles(pool: &Db, q: &str, limit: usize) -> Vec<Article> {
    let all = articles(pool, true).await;
    let words: Vec<String> =
        q.split_whitespace().map(|w| w.to_lowercase()).filter(|w| w.chars().count() > 1).take(8).collect();
    if words.is_empty() {
        let mut all = all;
        all.sort_by(|a, b| b.views.cmp(&a.views).then(a.position.cmp(&b.position)));
        all.truncate(limit);
        return all;
    }
    let mut scored: Vec<(i64, Article)> = all
        .into_iter()
        .filter_map(|a| {
            let (t, b, c) = (a.title.to_lowercase(), a.body.to_lowercase(), a.category.to_lowercase());
            let mut score = 0;
            for w in &words {
                let hit = (t.contains(w.as_str()) as i64) * 5
                    + (c.contains(w.as_str()) as i64) * 2
                    + (b.contains(w.as_str()) as i64);
                if hit == 0 {
                    return None;
                }
                score += hit;
            }
            Some((score, a))
        })
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.views.cmp(&a.1.views)));
    scored.into_iter().take(limit).map(|(_, a)| a).collect()
}

pub async fn find_article(pool: &Db, id: &str) -> Option<Article> {
    sqlx::query_as::<_, Article>(&format!("SELECT {ACOLS} FROM support_articles WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn save_article(pool: &Db, id: Option<&str>, a: &ArticleInput) -> Result<String> {
    let now = dates::now_db();
    let status = if a.published { "published" } else { "draft" };
    match id {
        Some(id) => {
            sqlx::query("UPDATE support_articles SET title = ?, body = ?, category = ?, status = ?, updated_at = ? WHERE id = ?").bind(&a.title).bind(&a.body).bind(&a.category).bind(status).bind(&now).bind(id).execute(pool).await.map_err(dberr)?;
            Ok(id.to_string())
        }
        None => {
            let id = ids::new_id();
            let pos: i64 = sqlx::query_scalar("SELECT COALESCE(MAX(position), 0) + 1 FROM support_articles")
                .fetch_one(pool)
                .await
                .unwrap_or(1);
            sqlx::query("INSERT INTO support_articles (id, title, body, category, status, position, views, helpful, unhelpful, created_at, updated_at) VALUES (?,?,?,?,?,?,0,0,0,?,?)")
                .bind(&id).bind(&a.title).bind(&a.body).bind(&a.category).bind(status).bind(pos).bind(&now).bind(&now)
                .execute(pool).await.map_err(dberr)?;
            Ok(id)
        }
    }
}

pub async fn delete_article(pool: &Db, id: &str) -> Result<()> {
    sqlx::query("DELETE FROM support_articles WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

pub async fn article_viewed(pool: &Db, id: &str) {
    let _ = sqlx::query("UPDATE support_articles SET views = views + 1 WHERE id = ? AND status = 'published'")
        .bind(id)
        .execute(pool)
        .await;
}

pub async fn article_vote(pool: &Db, id: &str, helpful: bool) {
    let sql = if helpful {
        "UPDATE support_articles SET helpful = helpful + 1 WHERE id = ? AND status = 'published'"
    } else {
        "UPDATE support_articles SET unhelpful = unhelpful + 1 WHERE id = ? AND status = 'published'"
    };
    let _ = sqlx::query(sql).bind(id).execute(pool).await;
}

// ---------------------------------------------------------------------------
// presence
// ---------------------------------------------------------------------------

/// An agent's inbox checked in. `away` is their own switch.
pub async fn heartbeat(pool: &Db, user_id: &str, away: Option<bool>) {
    let now = dates::now_db();
    let updated = match away {
        Some(a) => {
            sqlx::query("UPDATE support_presence SET last_seen_at = ?, away = ? WHERE user_id = ?")
                .bind(&now)
                .bind(a as i64)
                .bind(user_id)
                .execute(pool)
                .await
        }
        None => {
            sqlx::query("UPDATE support_presence SET last_seen_at = ? WHERE user_id = ?")
                .bind(&now)
                .bind(user_id)
                .execute(pool)
                .await
        }
    };
    if matches!(updated, Ok(r) if r.rows_affected() == 0) {
        let _ = sqlx::query("INSERT INTO support_presence (user_id, away, last_seen_at) VALUES (?,?,?)")
            .bind(user_id)
            .bind(away.unwrap_or(false) as i64)
            .bind(&now)
            .execute(pool)
            .await;
    }
}

pub async fn is_away(pool: &Db, user_id: &str) -> bool {
    sqlx::query_scalar::<_, i64>("SELECT away FROM support_presence WHERE user_id = ?")
        .bind(user_id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
        .unwrap_or(0)
        != 0
}

/// Agents seen since `since` and not away: (user id, name, avatar).
pub async fn online_agents(pool: &Db, since: &str) -> Vec<(String, String, String)> {
    sqlx::query_as::<_, (String, String, String)>(
        "SELECT p.user_id, COALESCE(u.name, ''), COALESCE(u.profile_image, '') FROM support_presence p JOIN users u ON u.id = p.user_id WHERE p.last_seen_at >= ? AND p.away = 0 ORDER BY p.last_seen_at DESC",
    )
    .bind(since)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

/// The staff an inbox can assign a conversation to.
pub async fn agents(pool: &Db) -> Vec<(String, String)> {
    sqlx::query_as::<_, (String, String)>(
        "SELECT id, name FROM users WHERE status NOT IN ('inactive', 'locked') ORDER BY name",
    )
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}
