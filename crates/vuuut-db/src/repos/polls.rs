//! Polls (Tools → Polls): the polls, their ballots and the answers on them.
//!
//! A poll is one row with its document in `data` (`MEDIUMTEXT` on MySQL, so
//! read through [`crate::types::Text`]); documents go in only after
//! `vuuut_core::polls::normalise` and come out through `polls::parse`.
//!
//! A ballot is a `poll_votes` row; each answer it names is a `poll_picks`
//! row, so results are `GROUP BY` queries rather than JSON read back. Sums
//! are added up here, not with `SUM()`: MySQL returns `SUM` of an integer as
//! `DECIMAL`, which the `Any` driver cannot read.
//!
//! Every write to a poll empties the page cache (`content::touch`) — polls
//! show on pages that were not themselves edited. Votes do not: the page
//! holds the poll, and the counts are asked for by the runtime.

use super::dberr;
use crate::types::Text;
use crate::Db;
use std::collections::HashMap;
use vuuut_core::polls::{self as rules, Ballot, Phase, Poll, Tally};
use vuuut_core::{dates, ids, Result};

#[derive(Debug, Clone)]
pub struct PollRow {
    pub id: String,
    pub name: String,
    pub slug: String,
    /// `draft`, `active` or `closed`.
    pub status: String,
    pub kind: String,
    pub votes: u64,
    pub last_vote_at: String,
    pub data: Poll,
    pub created_at: String,
    pub updated_at: String,
}

impl PollRow {
    pub fn phase(&self) -> Phase {
        rules::phase(&self.status, &self.data, &dates::now_db(), self.votes)
    }
}

type Row = (String, String, String, String, String, i64, String, Text, String, String);
const COLS: &str = "id, name, slug, status, kind, votes, last_vote_at, data, created_at, updated_at";

fn to_row((id, name, slug, status, kind, votes, last_vote_at, data, created_at, updated_at): Row) -> PollRow {
    PollRow {
        id,
        name,
        slug,
        status,
        kind,
        votes: votes.max(0) as u64,
        last_vote_at,
        data: rules::parse(&data),
        created_at,
        updated_at,
    }
}

/// Every poll, newest edit first.
pub async fn list(pool: &Db) -> Result<Vec<PollRow>> {
    let rows: Vec<Row> = sqlx::query_as(&format!("SELECT {COLS} FROM polls ORDER BY updated_at DESC"))
        .fetch_all(pool)
        .await
        .map_err(dberr)?;
    Ok(rows.into_iter().map(to_row).collect())
}

pub async fn find(pool: &Db, id: &str) -> Result<Option<PollRow>> {
    let row: Option<Row> = sqlx::query_as(&format!("SELECT {COLS} FROM polls WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(dberr)?;
    Ok(row.map(to_row))
}

/// By id or by slug — what a card, a theme helper or a builder widget names.
pub async fn find_by_handle(pool: &Db, handle: &str) -> Result<Option<PollRow>> {
    let row: Option<Row> = sqlx::query_as(&format!("SELECT {COLS} FROM polls WHERE id = ? OR slug = ? LIMIT 1"))
        .bind(handle)
        .bind(handle)
        .fetch_optional(pool)
        .await
        .map_err(dberr)?;
    Ok(row.map(to_row))
}

/// A slug nobody else has: `favourite-topic`, else `favourite-topic-2`…
pub async fn free_slug(pool: &Db, wanted: &str, except_id: Option<&str>) -> Result<String> {
    let mut base: String = rules::slugify(wanted).chars().take(60).collect::<String>().trim_matches('-').to_string();
    if base.is_empty() {
        base = "poll".into();
    }
    for n in 1..500 {
        let candidate = if n == 1 { base.clone() } else { format!("{base}-{n}") };
        let taken: Option<(String,)> = sqlx::query_as("SELECT id FROM polls WHERE slug = ?")
            .bind(&candidate)
            .fetch_optional(pool)
            .await
            .map_err(dberr)?;
        match taken {
            None => return Ok(candidate),
            Some((id,)) if Some(id.as_str()) == except_id => return Ok(candidate),
            _ => {}
        }
    }
    Ok(format!("{base}-{}", ids::random_hex(4)))
}

fn encode(data: &Poll) -> (Poll, String) {
    let data = rules::normalise(data.clone());
    let json = serde_json::to_string(&data).unwrap_or_else(|_| "{}".into());
    (data, json)
}

pub async fn insert(pool: &Db, name: &str, status: &str, data: &Poll) -> Result<String> {
    let id = ids::new_id();
    let now = dates::now_db();
    let slug = free_slug(pool, name, None).await?;
    let (data, json) = encode(data);
    sqlx::query("INSERT INTO polls (id, name, slug, status, kind, starts_at, ends_at, votes, last_vote_at, data, created_at, updated_at) VALUES (?,?,?,?,?,?,?,0,'',?,?,?)")
        .bind(&id)
        .bind(name)
        .bind(&slug)
        .bind(status)
        .bind(&data.kind)
        .bind(&data.schedule.starts_at)
        .bind(&data.schedule.ends_at)
        .bind(Text(json))
        .bind(&now)
        .bind(&now)
        .execute(pool)
        .await
        .map_err(dberr)?;
    crate::content::touch();
    Ok(id)
}

pub async fn update(pool: &Db, id: &str, name: &str, slug: &str, status: &str, data: &Poll) -> Result<()> {
    let (data, json) = encode(data);
    let slug = free_slug(pool, if slug.is_empty() { name } else { slug }, Some(id)).await?;
    sqlx::query("UPDATE polls SET name = ?, slug = ?, status = ?, kind = ?, starts_at = ?, ends_at = ?, data = ?, updated_at = ? WHERE id = ?")
        .bind(name)
        .bind(&slug)
        .bind(status)
        .bind(&data.kind)
        .bind(&data.schedule.starts_at)
        .bind(&data.schedule.ends_at)
        .bind(Text(json))
        .bind(dates::now_db())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    crate::content::touch();
    Ok(())
}

pub async fn set_status(pool: &Db, id: &str, status: &str) -> Result<()> {
    sqlx::query("UPDATE polls SET status = ?, updated_at = ? WHERE id = ?")
        .bind(status)
        .bind(dates::now_db())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    crate::content::touch();
    Ok(())
}

/// The poll and every vote on it.
pub async fn delete(pool: &Db, id: &str) -> Result<()> {
    reset(pool, id).await?;
    sqlx::query("DELETE FROM polls WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    crate::content::touch();
    Ok(())
}

/// A copy named "… (copy)", as a draft with no votes.
pub async fn duplicate(pool: &Db, id: &str) -> Result<Option<String>> {
    let Some(row) = find(pool, id).await? else { return Ok(None) };
    insert(pool, &format!("{} (copy)", row.name), "draft", &row.data).await.map(Some)
}

/// Throw every vote away and start the count again.
pub async fn reset(pool: &Db, id: &str) -> Result<()> {
    sqlx::query("DELETE FROM poll_picks WHERE poll_id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    sqlx::query("DELETE FROM poll_votes WHERE poll_id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    sqlx::query("UPDATE polls SET votes = 0, last_vote_at = '' WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

// ---------------------------------------------------------------------------
// votes
// ---------------------------------------------------------------------------

/// The counts results are drawn from.
pub async fn tally(pool: &Db, poll_id: &str) -> Result<Tally> {
    let (ballots,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM poll_votes WHERE poll_id = ?")
        .bind(poll_id)
        .fetch_one(pool)
        .await
        .map_err(dberr)?;
    let rows: Vec<(String, i64, i64)> =
        sqlx::query_as("SELECT choice, position, COUNT(*) FROM poll_picks WHERE poll_id = ? GROUP BY choice, position")
            .bind(poll_id)
            .fetch_all(pool)
            .await
            .map_err(dberr)?;
    let mut t = Tally { ballots: ballots.max(0) as u64, ..Tally::default() };
    for (choice, position, n) in rows {
        let n = n.max(0) as u64;
        *t.counts.entry(choice.clone()).or_default() += n;
        *t.position_sums.entry(choice).or_default() += position.max(0) as u64 * n;
    }
    Ok(t)
}

/// This voter's latest ballot: `(id, created_at)`.
pub async fn latest_by_voter(pool: &Db, poll_id: &str, voter: &str) -> Result<Option<(String, String)>> {
    sqlx::query_as(
        "SELECT id, created_at FROM poll_votes WHERE poll_id = ? AND voter = ? ORDER BY created_at DESC LIMIT 1",
    )
    .bind(poll_id)
    .bind(voter)
    .fetch_optional(pool)
    .await
    .map_err(dberr)
}

/// Whether another voter on this network has already voted.
pub async fn network_voted(pool: &Db, poll_id: &str, net: &str, except_voter: &str) -> Result<bool> {
    if net.is_empty() {
        return Ok(false);
    }
    let row: Option<(String,)> =
        sqlx::query_as("SELECT id FROM poll_votes WHERE poll_id = ? AND net = ? AND voter <> ? LIMIT 1")
            .bind(poll_id)
            .bind(net)
            .bind(except_voter)
            .fetch_optional(pool)
            .await
            .map_err(dberr)?;
    Ok(row.is_some())
}

/// The answers a ballot named, in order.
pub async fn picks_of(pool: &Db, vote_id: &str) -> Result<Vec<String>> {
    let rows: Vec<(String,)> = sqlx::query_as("SELECT choice FROM poll_picks WHERE vote_id = ? ORDER BY position")
        .bind(vote_id)
        .fetch_all(pool)
        .await
        .map_err(dberr)?;
    Ok(rows.into_iter().map(|r| r.0).collect())
}

pub struct NewVote<'a> {
    pub poll_id: &'a str,
    pub voter: &'a str,
    pub member_id: &'a str,
    pub net: &'a str,
    pub page: &'a str,
    pub ballot: &'a Ballot,
}

/// File a ballot; `replace` is a ballot of the same voter's to take back
/// first (a changed vote).
pub async fn record(pool: &Db, v: &NewVote<'_>, replace: Option<&str>) -> Result<String> {
    let mut tx = pool.begin().await.map_err(dberr)?;
    if let Some(old) = replace {
        sqlx::query("DELETE FROM poll_picks WHERE vote_id = ?").bind(old).execute(&mut *tx).await.map_err(dberr)?;
        let gone = sqlx::query("DELETE FROM poll_votes WHERE id = ? AND poll_id = ?")
            .bind(old)
            .bind(v.poll_id)
            .execute(&mut *tx)
            .await
            .map_err(dberr)?;
        if gone.rows_affected() > 0 {
            sqlx::query("UPDATE polls SET votes = votes - 1 WHERE id = ? AND votes > 0")
                .bind(v.poll_id)
                .execute(&mut *tx)
                .await
                .map_err(dberr)?;
        }
    }
    let id = ids::new_id();
    let now = dates::now_db();
    let page: String = v.page.chars().take(190).collect();
    let answer: String = v.ballot.text.chars().take(1990).collect();
    sqlx::query("INSERT INTO poll_votes (id, poll_id, voter, member_id, net, answer, page, created_at) VALUES (?,?,?,?,?,?,?,?)")
        .bind(&id)
        .bind(v.poll_id)
        .bind(v.voter)
        .bind(v.member_id)
        .bind(v.net)
        .bind(&answer)
        .bind(&page)
        .bind(&now)
        .execute(&mut *tx)
        .await
        .map_err(dberr)?;
    for (choice, position) in &v.ballot.picks {
        sqlx::query("INSERT INTO poll_picks (vote_id, poll_id, choice, position) VALUES (?,?,?,?)")
            .bind(&id)
            .bind(v.poll_id)
            .bind(choice)
            .bind(*position as i64)
            .execute(&mut *tx)
            .await
            .map_err(dberr)?;
    }
    sqlx::query("UPDATE polls SET votes = votes + 1, last_vote_at = ? WHERE id = ?")
        .bind(&now)
        .bind(v.poll_id)
        .execute(&mut *tx)
        .await
        .map_err(dberr)?;
    tx.commit().await.map_err(dberr)?;
    Ok(id)
}

// ---------------------------------------------------------------------------
// reports
// ---------------------------------------------------------------------------

/// Ballots per day since `since` (`YYYY-MM-DD`).
pub async fn daily(pool: &Db, poll_id: &str, since: &str) -> Result<Vec<(String, u64)>> {
    let rows: Vec<(String, i64)> = sqlx::query_as("SELECT SUBSTR(created_at, 1, 10) AS day, COUNT(*) FROM poll_votes WHERE poll_id = ? AND created_at >= ? GROUP BY SUBSTR(created_at, 1, 10) ORDER BY day")
        .bind(poll_id)
        .bind(since)
        .fetch_all(pool)
        .await
        .map_err(dberr)?;
    Ok(rows.into_iter().map(|(d, n)| (d, n.max(0) as u64)).collect())
}

#[derive(Debug, Clone, Default)]
pub struct Audience {
    pub ballots: u64,
    pub voters: u64,
    pub members: u64,
    pub first: String,
    pub last: String,
}

pub async fn audience(pool: &Db, poll_id: &str) -> Result<Audience> {
    let (ballots, voters, members): (i64, i64, i64) = sqlx::query_as(
        "SELECT COUNT(*), COUNT(DISTINCT voter), COUNT(DISTINCT CASE WHEN member_id <> '' THEN member_id END) FROM poll_votes WHERE poll_id = ?",
    )
    .bind(poll_id)
    .fetch_one(pool)
    .await
    .map_err(dberr)?;
    let span: Option<(String, String)> =
        sqlx::query_as("SELECT MIN(created_at), MAX(created_at) FROM poll_votes WHERE poll_id = ? HAVING COUNT(*) > 0")
            .bind(poll_id)
            .fetch_optional(pool)
            .await
            .map_err(dberr)?;
    let (first, last) = span.unwrap_or_default();
    Ok(Audience {
        ballots: ballots.max(0) as u64,
        voters: voters.max(0) as u64,
        members: members.max(0) as u64,
        first,
        last,
    })
}

/// The pages votes came from, most first.
pub async fn pages(pool: &Db, poll_id: &str, limit: i64) -> Result<Vec<(String, u64)>> {
    let rows: Vec<(String, i64)> = sqlx::query_as("SELECT page, COUNT(*) AS n FROM poll_votes WHERE poll_id = ? AND page <> '' GROUP BY page ORDER BY n DESC LIMIT ?")
        .bind(poll_id)
        .bind(limit)
        .fetch_all(pool)
        .await
        .map_err(dberr)?;
    Ok(rows.into_iter().map(|(p, n)| (p, n.max(0) as u64)).collect())
}

#[derive(Debug, Clone)]
pub struct Written {
    pub id: String,
    pub answer: String,
    pub member_id: String,
    pub created_at: String,
}

/// Written answers ("Other" and open answers), newest first.
pub async fn written(pool: &Db, poll_id: &str, limit: i64, offset: i64) -> Result<(Vec<Written>, u64)> {
    let rows: Vec<(String, String, String, String)> = sqlx::query_as("SELECT id, answer, member_id, created_at FROM poll_votes WHERE poll_id = ? AND answer <> '' ORDER BY created_at DESC LIMIT ? OFFSET ?")
        .bind(poll_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await
        .map_err(dberr)?;
    let (n,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM poll_votes WHERE poll_id = ? AND answer <> ''")
        .bind(poll_id)
        .fetch_one(pool)
        .await
        .map_err(dberr)?;
    Ok((
        rows.into_iter()
            .map(|(id, answer, member_id, created_at)| Written { id, answer, member_id, created_at })
            .collect(),
        n.max(0) as u64,
    ))
}

/// Remove one ballot (spam in a written answer, say).
pub async fn delete_vote(pool: &Db, poll_id: &str, vote_id: &str) -> Result<bool> {
    let mut tx = pool.begin().await.map_err(dberr)?;
    sqlx::query("DELETE FROM poll_picks WHERE vote_id = ? AND poll_id = ?")
        .bind(vote_id)
        .bind(poll_id)
        .execute(&mut *tx)
        .await
        .map_err(dberr)?;
    let gone = sqlx::query("DELETE FROM poll_votes WHERE id = ? AND poll_id = ?")
        .bind(vote_id)
        .bind(poll_id)
        .execute(&mut *tx)
        .await
        .map_err(dberr)?;
    if gone.rows_affected() > 0 {
        sqlx::query("UPDATE polls SET votes = votes - 1 WHERE id = ? AND votes > 0")
            .bind(poll_id)
            .execute(&mut *tx)
            .await
            .map_err(dberr)?;
    }
    tx.commit().await.map_err(dberr)?;
    Ok(gone.rows_affected() > 0)
}

#[derive(Debug, Clone)]
pub struct ExportRow {
    pub id: String,
    pub created_at: String,
    pub voter: String,
    pub member_id: String,
    pub page: String,
    pub answer: String,
    pub picks: Vec<(String, i64)>,
}

/// Every ballot with what it named, oldest first — for the CSV.
pub async fn export(pool: &Db, poll_id: &str) -> Result<Vec<ExportRow>> {
    let votes: Vec<(String, String, String, String, String, String)> = sqlx::query_as(
        "SELECT id, created_at, voter, member_id, page, answer FROM poll_votes WHERE poll_id = ? ORDER BY created_at",
    )
    .bind(poll_id)
    .fetch_all(pool)
    .await
    .map_err(dberr)?;
    let picks: Vec<(String, String, i64)> =
        sqlx::query_as("SELECT vote_id, choice, position FROM poll_picks WHERE poll_id = ? ORDER BY position")
            .bind(poll_id)
            .fetch_all(pool)
            .await
            .map_err(dberr)?;
    let mut by_vote: HashMap<String, Vec<(String, i64)>> = HashMap::new();
    for (vote, choice, position) in picks {
        by_vote.entry(vote).or_default().push((choice, position));
    }
    Ok(votes
        .into_iter()
        .map(|(id, created_at, voter, member_id, page, answer)| ExportRow {
            picks: by_vote.remove(&id).unwrap_or_default(),
            id,
            created_at,
            voter,
            member_id,
            page,
            answer,
        })
        .collect())
}

/// Votes across every poll: all time, and since `since`.
pub async fn totals(pool: &Db, since: &str) -> Result<(u64, u64)> {
    let (all,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM poll_votes").fetch_one(pool).await.map_err(dberr)?;
    let (recent,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM poll_votes WHERE created_at >= ?")
        .bind(since)
        .fetch_one(pool)
        .await
        .map_err(dberr)?;
    Ok((all.max(0) as u64, recent.max(0) as u64))
}

/// Member addresses for the CSV and the written-answers list.
pub async fn member_emails(pool: &Db, ids: &[String]) -> Result<HashMap<String, String>> {
    let mut out = HashMap::new();
    for chunk in ids.chunks(200) {
        if chunk.is_empty() {
            continue;
        }
        let marks = vec!["?"; chunk.len()].join(",");
        let sql = format!("SELECT id, email FROM members WHERE id IN ({marks})");
        let mut q = sqlx::query_as::<_, (String, String)>(&sql);
        for id in chunk {
            q = q.bind(id);
        }
        for (id, email) in q.fetch_all(pool).await.map_err(dberr)? {
            out.insert(id, email);
        }
    }
    Ok(out)
}
