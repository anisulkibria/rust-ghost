//! Whole-database snapshots, for backups that can be restored.
//!
//! [`crate::transfer`] moves *content* between sites and merges it into
//! whatever is there. A backup is a different promise: put this site back
//! exactly as it was. So a snapshot is every table, every row and every
//! column — credentials and operational state included — and restoring one
//! replaces each table's contents rather than merging into them.
//!
//! It is a logical dump rather than a copy of the database file because the
//! site may be on SQLite or MySQL, and because a file copy cannot be taken
//! safely while the pool is writing. Rows are read through the same `Any`
//! decoding as the content export, so both engines produce the same JSON.
//!
//! Restoring across a schema change is tolerated in one direction: a column
//! the backup has and the database no longer has is dropped, and one the
//! database has and the backup lacks gets its default. A table the backup
//! does not mention is left alone.
use crate::Db;
use vuuut_core::database::Engine;
use vuuut_core::{GhostError, Result};
use serde_json::{json, Map, Value};
use sqlx::any::AnyTypeInfoKind;
use sqlx::{Column, Row, ValueRef};

/// Tables a snapshot never carries: the migration ledger belongs to the
/// binary, not to the data.
const NEVER: &[&str] = &["_sqlx_migrations"];

/// Tables written to by triggers when *other* tables are inserted into. A
/// restore fills these last, after wiping them again, so the trigger rows the
/// restore itself provoked are not left behind — for `click_outbox` that
/// would mean re-sending every member signup in the backup.
const TRIGGER_TARGETS: &[&str] = &["click_outbox"];

fn db(e: sqlx::Error) -> GhostError {
    GhostError::Db(e.to_string())
}

fn quoted(table: &str) -> String {
    match crate::pool::engine() {
        Engine::Sqlite => format!("\"{}\"", table.replace('"', "")),
        Engine::MySql => format!("`{}`", table.replace('`', "")),
    }
}

async fn tables(conn: &mut sqlx::AnyConnection) -> Result<Vec<String>> {
    let names: Vec<String> = match crate::pool::engine() {
        Engine::Sqlite => sqlx::query_scalar(
            "SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name",
        )
        .fetch_all(&mut *conn)
        .await
        .map_err(db)?,
        Engine::MySql => sqlx::query_scalar(
            "SELECT table_name AS name FROM information_schema.tables \
             WHERE table_schema = DATABASE() AND table_type = 'BASE TABLE' ORDER BY table_name",
        )
        .fetch_all(&mut *conn)
        .await
        .map_err(db)?,
    };
    Ok(names.into_iter().filter(|n| !NEVER.contains(&n.as_str())).collect())
}

async fn columns(conn: &mut sqlx::AnyConnection, table: &str) -> Result<Vec<String>> {
    Ok(match crate::pool::engine() {
        Engine::Sqlite => sqlx::query(&format!("PRAGMA table_info({})", quoted(table)))
            .fetch_all(&mut *conn)
            .await
            .map_err(db)?
            .iter()
            .map(|r| r.get::<String, _>("name"))
            .collect(),
        Engine::MySql => sqlx::query_scalar(
            "SELECT column_name AS name FROM information_schema.columns \
             WHERE table_schema = DATABASE() AND table_name = ? ORDER BY ordinal_position",
        )
        .bind(table)
        .fetch_all(&mut *conn)
        .await
        .map_err(db)?,
    })
}

fn decode(row: &sqlx::any::AnyRow, i: usize) -> Result<Value> {
    let raw = row.try_get_raw(i).map_err(db)?;
    if raw.is_null() {
        return Ok(Value::Null);
    }
    Ok(match raw.type_info().kind() {
        k if k.is_integer() || k == AnyTypeInfoKind::Bool => json!(row.try_get::<i64, _>(i).map_err(db)?),
        AnyTypeInfoKind::Real | AnyTypeInfoKind::Double => json!(row.try_get::<f64, _>(i).map_err(db)?),
        AnyTypeInfoKind::Blob => json!(row.try_get::<crate::types::Text, _>(i).map_err(db)?.0),
        _ => json!(row.try_get::<String, _>(i).map_err(db)?),
    })
}

/// Summary numbers for a snapshot, for the backup list.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Counts {
    pub tables: usize,
    pub rows: usize,
}

/// Read every table into one JSON document:
/// `{"engine": "...", "tables": {"posts": {"columns": [...], "rows": [[...], ...]}}}`.
///
/// Read inside one transaction so the snapshot is a single moment, not a
/// smear across whatever was written while it ran.
pub async fn dump(pool: &Db) -> Result<(Value, Counts)> {
    let mut tx = pool.begin().await.map_err(db)?;
    let names = tables(&mut tx).await?;
    let mut out = Map::new();
    let mut counts = Counts::default();
    for table in &names {
        let rows = sqlx::query(&format!("SELECT * FROM {}", quoted(table)))
            .fetch_all(&mut *tx)
            .await
            .map_err(db)?;
        let cols: Vec<String> = match rows.first() {
            Some(r) => r.columns().iter().map(|c| c.name().to_string()).collect(),
            None => columns(&mut tx, table).await?,
        };
        let mut values = Vec::with_capacity(rows.len());
        for row in &rows {
            let mut cells = Vec::with_capacity(cols.len());
            for i in 0..cols.len() {
                cells.push(decode(row, i)?);
            }
            values.push(Value::Array(cells));
        }
        counts.tables += 1;
        counts.rows += values.len();
        out.insert(table.clone(), json!({"columns": cols, "rows": values}));
    }
    // The schema the rows are shaped for. Tables get merged over time (see
    // docs/table-consolidation.md), so a restore needs to know which shape it
    // is holding before it can bring an older backup forward.
    let schema_version: Option<i64> =
        sqlx::query_scalar("SELECT MAX(version) FROM _sqlx_migrations").fetch_one(&mut *tx).await.unwrap_or(None);
    tx.commit().await.map_err(db)?;
    let engine = match crate::pool::engine() {
        Engine::Sqlite => "sqlite",
        Engine::MySql => "mysql",
    };
    Ok((json!({"engine": engine, "schema_version": schema_version, "tables": out}), counts))
}

fn bind<'q>(q: sqlx::query::Query<'q, sqlx::Any, sqlx::any::AnyArguments<'q>>, v: &Value) -> sqlx::query::Query<'q, sqlx::Any, sqlx::any::AnyArguments<'q>> {
    match v {
        Value::Null => q.bind(None::<String>),
        Value::Bool(b) => q.bind(*b as i64),
        Value::Number(n) => match n.as_i64() {
            Some(i) => q.bind(i),
            None => q.bind(n.as_f64().unwrap_or_default()),
        },
        Value::String(s) => q.bind(s.clone()),
        other => q.bind(other.to_string()),
    }
}

/// Replace the database's contents with a snapshot's.
///
/// One transaction: either every table is restored or none is. Tables in
/// `keep` are left as they are (the caller keeps `sessions`, so whoever is
/// restoring stays signed in). Foreign keys are checked at commit rather
/// than row by row, since tables are refilled in name order, not dependency
/// order.
pub async fn restore(pool: &Db, snapshot: &Value, keep: &[&str]) -> Result<Counts> {
    let source = snapshot
        .get("tables")
        .and_then(Value::as_object)
        .ok_or_else(|| GhostError::BadRequest("This backup holds no database snapshot.".into()))?;

    let mut conn = pool.acquire().await.map_err(db)?;
    if crate::pool::engine() == Engine::MySql {
        sqlx::query("SET FOREIGN_KEY_CHECKS = 0").execute(&mut *conn).await.map_err(db)?;
    }
    let result = restore_on(&mut conn, source, keep).await;
    if crate::pool::engine() == Engine::MySql {
        let _ = sqlx::query("SET FOREIGN_KEY_CHECKS = 1").execute(&mut *conn).await;
    }
    result
}

async fn restore_on(conn: &mut sqlx::AnyConnection, source: &Map<String, Value>, keep: &[&str]) -> Result<Counts> {
    use sqlx::Connection;
    let mut tx = conn.begin().await.map_err(db)?;
    if crate::pool::engine() == Engine::Sqlite {
        sqlx::query("PRAGMA defer_foreign_keys = ON").execute(&mut *tx).await.map_err(db)?;
    }
    let mut present = tables(&mut tx).await?;
    present.retain(|t| source.contains_key(t) && !keep.contains(&t.as_str()));
    // trigger targets last
    present.sort_by_key(|t| TRIGGER_TARGETS.contains(&t.as_str()));

    // Empty everything first, so no restored row trips over a stale one.
    for table in &present {
        sqlx::query(&format!("DELETE FROM {}", quoted(table))).execute(&mut *tx).await.map_err(db)?;
    }
    let mut counts = Counts::default();
    for table in &present {
        if TRIGGER_TARGETS.contains(&table.as_str()) {
            sqlx::query(&format!("DELETE FROM {}", quoted(table))).execute(&mut *tx).await.map_err(db)?;
        }
        let spec = &source[table];
        let cols: Vec<&str> = spec["columns"].as_array().map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
        let live = columns(&mut tx, table).await?;
        // positions in the backup row of the columns the table still has
        let keep_cols: Vec<(usize, &str)> =
            cols.iter().enumerate().filter(|(_, c)| live.iter().any(|l| l == *c)).map(|(i, c)| (i, *c)).collect();
        counts.tables += 1;
        let rows = spec["rows"].as_array().cloned().unwrap_or_default();
        if keep_cols.is_empty() || rows.is_empty() {
            continue;
        }
        let col_list = keep_cols.iter().map(|(_, c)| quoted(c)).collect::<Vec<_>>().join(", ");
        let one = format!("({})", vec!["?"; keep_cols.len()].join(", "));
        // well under SQLite's oldest bound-parameter limit of 999
        let per_batch = (900 / keep_cols.len()).max(1);
        for chunk in rows.chunks(per_batch) {
            let sql = format!(
                "INSERT INTO {} ({col_list}) VALUES {}",
                quoted(table),
                vec![one.as_str(); chunk.len()].join(", ")
            );
            let mut q = sqlx::query(&sql);
            for row in chunk {
                let cells = row.as_array().map(|a| a.as_slice()).unwrap_or(&[]);
                for (i, _) in &keep_cols {
                    q = bind(q, cells.get(*i).unwrap_or(&Value::Null));
                }
            }
            q.execute(&mut *tx).await.map_err(|e| GhostError::Db(format!("restoring {table}: {e}")))?;
            counts.rows += chunk.len();
        }
    }
    tx.commit().await.map_err(db)?;
    Ok(counts)
}

// ---------------------------------------------------------------------------
// Tools' data, for the portable export
// ---------------------------------------------------------------------------

/// The tools whose data the export can carry, each with the tables that are
/// its data. A name ending in `_` is a prefix. A backup needs none of this —
/// it takes every table there is — but the export is chosen piece by piece,
/// and a tool added after the export was written would otherwise never be in
/// it. Add a tool here when it gains tables.
pub const TOOL_GROUPS: &[(&str, &str, &str, &[&str])] = &[
    ("shop", "Shop", "Products, variants, collections, orders, customers, discounts and downloads", &["ecom_"]),
    ("courses", "Courses", "Courses, lessons, quizzes, enrolments, progress and reviews", &["lms_"]),
    ("forums", "Forums", "Boards, topics, replies, profiles and reports", &["forum_"]),
    ("community", "Social network", "Profiles, posts, groups, follows and messages", &["community_"]),
    ("booking", "Bookings", "Services, staff, hours, time off and appointments", &["booking_"]),
    ("events", "Events", "Events, venues, calendars, tickets and registrations", &["events", "event_"]),
    ("jobs", "Jobs", "Jobs, companies, categories, applications and alerts", &["jobs", "job_"]),
    ("ims", "Institute", "Students, staff, academics, attendance, exams, fees, admissions and notices", &["ims_"]),
    ("notices", "Notice board", "Notices, their categories and their downloads (the files stay in content/files)", &["notices", "notice_"]),
    ("directory", "Directory", "Listings and categories", &["directory_"]),
    ("properties", "Properties", "Listings, agents, types, enquiries and saved searches", &["properties", "property_"]),
    ("podcast", "Podcast", "Shows, episodes, people and sponsors", &["podcast_"]),
    ("portfolio", "Portfolio", "Projects, services, clients and team", &["portfolio_"]),
    ("moderation", "Moderation decisions", "What staff decided about reported comments (forum and network reports travel with their apps)", &["moderation_marks"]),
    ("people", "Team & People", "Every profile the apps share — staff, agents, hosts and guests, the team, teachers", &["people"]),
    ("reviews", "Reviews, calendars & maps", "Every review and testimonial, calendars and their dates, maps and their places", &["reviews", "calendars", "calendar_entries", "maps", "map_places"]),
    ("crm", "CRM", "Contacts, companies, deals, activities, segments and journeys", &["crm_"]),
    ("support", "Live chat & support", "Conversations, help articles and canned replies", &["support_"]),
    ("affiliates", "Affiliates", "Affiliates, links, referrals, orders and payouts", &["affiliates", "affiliate_"]),
    ("ads", "Advertising", "Advertisers, ads and daily reports", &["ads", "ad_"]),
    ("forms", "Forms, popups & polls", "Forms, responses, popups and their leads, polls and their votes", &["forms", "forms_config", "form_submissions", "popups", "popup_leads", "polls", "poll_"]),
    ("design", "Site design", "Page builder layouts, sliders, mega menus, tables, custom fields, workflows and announcements", &[
        "builder_", "sliders", "mega_menus", "data_tables", "custom_field_groups", "workflow_", "cookie_declarations", "announcements",
    ]),
];

/// The tables of the named groups that this database has.
pub fn tool_tables(present: &[String], keys: &[&str]) -> Vec<String> {
    present
        .iter()
        .filter(|t| {
            TOOL_GROUPS.iter().filter(|(k, ..)| keys.contains(k)).any(|(_, _, _, names)| {
                names.iter().any(|n| if n.ends_with('_') { t.starts_with(n) } else { t.as_str() == *n })
            })
        })
        .cloned()
        .collect()
}

/// Every tool table this database has (all of [`TOOL_GROUPS`]): its name,
/// whether it has an `id` column, and its `*_id` columns. Demo content uses
/// it to find, and later remove, the rows a tool's own sample loader made.
pub async fn tool_table_shapes(pool: &Db) -> Result<Vec<(String, bool, Vec<String>)>> {
    let mut conn = pool.acquire().await.map_err(db)?;
    let present = tables(&mut conn).await?;
    let keys: Vec<&str> = TOOL_GROUPS.iter().map(|g| g.0).collect();
    let mut out = Vec::new();
    for t in tool_tables(&present, &keys) {
        let cols = columns(&mut conn, &t).await?;
        let has_id = cols.iter().any(|c| c == "id");
        out.push((t, has_id, cols.into_iter().filter(|c| c.ends_with("_id")).collect()));
    }
    Ok(out)
}

/// A table name quoted for this engine.
pub fn quote_table(table: &str) -> String {
    quoted(table)
}

/// How many rows each tool group has, for the export screen.
pub async fn tool_counts(pool: &Db) -> Vec<(&'static str, i64)> {
    let Ok(mut conn) = pool.acquire().await else { return Vec::new() };
    let Ok(present) = tables(&mut conn).await else { return Vec::new() };
    let mut out = Vec::new();
    for (key, ..) in TOOL_GROUPS {
        let mut n = 0;
        for t in tool_tables(&present, &[key]) {
            n += sqlx::query_scalar::<_, i64>(&format!("SELECT COUNT(*) FROM {}", quoted(&t))).fetch_one(&mut *conn).await.unwrap_or(0);
        }
        out.push((*key, n));
    }
    out
}

/// A column a portable file must not carry the value of.
fn secret_column(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    ["token", "secret", "password", "api_key", "private_key", "webhook"].iter().any(|s| n.contains(s))
}

/// The named tools' tables, in [`dump`]'s format, with any credential-like
/// column emptied.
pub async fn dump_tools(pool: &Db, keys: &[&str]) -> Result<(Value, Counts)> {
    let mut tx = pool.begin().await.map_err(db)?;
    let names = tool_tables(&tables(&mut tx).await?, keys);
    let mut out = Map::new();
    let mut counts = Counts::default();
    for table in &names {
        let rows = sqlx::query(&format!("SELECT * FROM {}", quoted(table))).fetch_all(&mut *tx).await.map_err(db)?;
        let cols: Vec<String> = match rows.first() {
            Some(r) => r.columns().iter().map(|c| c.name().to_string()).collect(),
            None => columns(&mut tx, table).await?,
        };
        let mut values = Vec::with_capacity(rows.len());
        for row in &rows {
            let mut cells = Vec::with_capacity(cols.len());
            for (i, c) in cols.iter().enumerate() {
                let v = decode(row, i)?;
                cells.push(if secret_column(c) && !v.is_null() { json!("") } else { v });
            }
            values.push(Value::Array(cells));
        }
        counts.tables += 1;
        counts.rows += values.len();
        out.insert(table.clone(), json!({"columns": cols, "rows": values}));
    }
    tx.commit().await.map_err(db)?;
    Ok((json!({"format": "vuuut-tools", "version": 1, "groups": keys, "tables": out}), counts))
}

/// Add a [`dump_tools`] file's rows to this site: a row whose id is already
/// here is updated, any other is added, nothing is deleted. Only tables that
/// belong to a tool group are touched, whatever else the file names, and an
/// emptied credential never overwrites the one this site has.
pub async fn merge_tools(pool: &Db, file: &Value) -> Result<Counts> {
    let source = file
        .get("tables")
        .and_then(Value::as_object)
        .ok_or_else(|| GhostError::BadRequest("That tools file holds no tables.".into()))?;
    let all_keys: Vec<&str> = TOOL_GROUPS.iter().map(|(k, ..)| *k).collect();
    let mut conn = pool.acquire().await.map_err(db)?;
    if crate::pool::engine() == Engine::MySql {
        sqlx::query("SET FOREIGN_KEY_CHECKS = 0").execute(&mut *conn).await.map_err(db)?;
    }
    let result = async {
        use sqlx::Connection;
        let mut tx = conn.begin().await.map_err(db)?;
        if crate::pool::engine() == Engine::Sqlite {
            sqlx::query("PRAGMA defer_foreign_keys = ON").execute(&mut *tx).await.map_err(db)?;
        }
        let present = tables(&mut tx).await?;
        let allowed = tool_tables(&present, &all_keys);
        let mut counts = Counts::default();
        for table in allowed.iter().filter(|t| source.contains_key(t.as_str())) {
            let spec = &source[table.as_str()];
            let cols: Vec<&str> = spec["columns"].as_array().map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
            let live = columns(&mut tx, table).await?;
            let keep: Vec<(usize, &str)> = cols.iter().enumerate().filter(|(_, c)| live.iter().any(|l| l == *c)).map(|(i, c)| (i, *c)).collect();
            if !keep.iter().any(|(_, c)| *c == "id") {
                continue;
            }
            counts.tables += 1;
            for row in spec["rows"].as_array().into_iter().flatten() {
                let cells = row.as_array().map(|a| a.as_slice()).unwrap_or(&[]);
                // an emptied credential is left out, so the existing value stays
                let used: Vec<(usize, &str)> = keep
                    .iter()
                    .copied()
                    .filter(|(i, c)| !(secret_column(c) && cells.get(*i).is_some_and(|v| v.as_str() == Some(""))))
                    .collect();
                let updates: Vec<String> = used.iter().filter(|(_, c)| *c != "id").map(|(_, c)| format!("{0}=excluded.{0}", quoted(c))).collect();
                let sql = format!(
                    "INSERT INTO {} ({}) VALUES ({}) ON CONFLICT(id) DO {}",
                    quoted(table),
                    used.iter().map(|(_, c)| quoted(c)).collect::<Vec<_>>().join(", "),
                    vec!["?"; used.len()].join(", "),
                    if updates.is_empty() { "NOTHING".to_string() } else { format!("UPDATE SET {}", updates.join(", ")) }
                );
                let sql = crate::dialect::sql_owned(&sql);
                let mut q = sqlx::query(&sql);
                for (i, _) in &used {
                    q = bind(q, cells.get(*i).unwrap_or(&Value::Null));
                }
                q.execute(&mut *tx).await.map_err(|e| GhostError::Db(format!("importing {table}: {e}")))?;
                counts.rows += 1;
            }
        }
        tx.commit().await.map_err(db)?;
        Ok(counts)
    }
    .await;
    if crate::pool::engine() == Engine::MySql {
        let _ = sqlx::query("SET FOREIGN_KEY_CHECKS = 1").execute(&mut *conn).await;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_snapshot_puts_the_database_back() {
        let test = crate::pool::connect_test().await.unwrap();
        let pool = test.pool();
        crate::seed::seed_if_empty(&pool).await.unwrap();
        sqlx::query("INSERT INTO tags (id, name, slug, created_at, updated_at) VALUES ('t1', 'Before', 'before', '2026-01-01 00:00:00', '2026-01-01 00:00:00')")
            .execute(&pool)
            .await
            .unwrap();
        let tags_then: Vec<String> = sqlx::query_scalar("SELECT name FROM tags ORDER BY name").fetch_all(&pool).await.unwrap();
        assert!(tags_then.contains(&"Before".to_string()));
        let (snap, counts) = dump(&pool).await.unwrap();
        assert!(counts.tables > 10 && counts.rows > 0);

        sqlx::query("DELETE FROM tags").execute(&pool).await.unwrap();
        sqlx::query("INSERT INTO tags (id, name, slug, created_at, updated_at) VALUES ('t2', 'After', 'after', '2026-01-01 00:00:00', '2026-01-01 00:00:00')")
            .execute(&pool)
            .await
            .unwrap();
        let settings_before: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM settings").fetch_one(&pool).await.unwrap();

        // round-trip through text, as a backup file does
        let snap: Value = serde_json::from_str(&snap.to_string()).unwrap();
        restore(&pool, &snap, &["sessions"]).await.unwrap();

        let names: Vec<String> = sqlx::query_scalar("SELECT name FROM tags ORDER BY name").fetch_all(&pool).await.unwrap();
        assert_eq!(names, tags_then);
        let settings_after: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM settings").fetch_one(&pool).await.unwrap();
        assert_eq!(settings_before, settings_after);
    }

    #[test]
    fn tool_groups_pick_their_own_tables() {
        let present: Vec<String> = ["ecom_orders", "ecom_products", "events", "event_tickets", "eventsx", "posts", "ads", "ad_daily", "adverts"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(tool_tables(&present, &["shop"]), vec!["ecom_orders", "ecom_products"]);
        assert_eq!(tool_tables(&present, &["events", "ads"]), vec!["events", "event_tickets", "ads", "ad_daily"]);
        assert!(tool_tables(&present, &["nope"]).is_empty());
        assert!(secret_column("access_token") && secret_column("stripe_secret_key") && !secret_column("title"));
    }
}
