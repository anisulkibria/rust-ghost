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
use serde_json::{json, Map, Value};
use sqlx::any::AnyTypeInfoKind;
use sqlx::{Column, Row, ValueRef};
use vuuut_core::database::Engine;
use vuuut_core::{Result, VuuutError};

/// Tables a snapshot never carries: the migration ledger belongs to the
/// binary, not to the data.
const NEVER: &[&str] = &["_sqlx_migrations"];

/// Tables written to by triggers when *other* tables are inserted into. A
/// restore fills these last, after wiping them again, so the trigger rows the
/// restore itself provoked are not left behind — for `click_outbox` that
/// would mean re-sending every member signup in the backup.
const TRIGGER_TARGETS: &[&str] = &["click_outbox"];

fn db(e: sqlx::Error) -> VuuutError {
    VuuutError::Db(e.to_string())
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
        let rows = sqlx::query(&format!("SELECT * FROM {}", quoted(table))).fetch_all(&mut *tx).await.map_err(db)?;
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

fn bind<'q>(
    q: sqlx::query::Query<'q, sqlx::Any, sqlx::any::AnyArguments<'q>>,
    v: &Value,
) -> sqlx::query::Query<'q, sqlx::Any, sqlx::any::AnyArguments<'q>> {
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
        .ok_or_else(|| VuuutError::BadRequest("This backup holds no database snapshot.".into()))?;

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
        let cols: Vec<&str> =
            spec["columns"].as_array().map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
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
            q.execute(&mut *tx).await.map_err(|e| VuuutError::Db(format!("restoring {table}: {e}")))?;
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
    (
        "notices",
        "Notice board",
        "Notices, their categories and their downloads (the files stay in content/files)",
        &["notices", "notice_"],
    ),
    ("docs", "Docs & updates", "Documentation, help articles, updates and what readers said", &["docs_"]),
    ("directory", "Directory", "Listings and categories", &["directory_"]),
    ("properties", "Properties", "Listings, agents, types, enquiries and saved searches", &["properties", "property_"]),
    ("podcast", "Podcast", "Shows, episodes, people and sponsors", &["podcast_"]),
    ("portfolio", "Portfolio", "Projects, services, clients and team", &["portfolio_"]),
    (
        "moderation",
        "Moderation decisions",
        "What staff decided about reported comments (forum and network reports travel with their apps)",
        &["moderation_marks"],
    ),
    (
        "people",
        "Team & People",
        "Every profile the apps share — staff, agents, hosts and guests, the team, teachers",
        &["people"],
    ),
    (
        "reviews",
        "Reviews, calendars & maps",
        "Every review and testimonial, calendars and their dates, maps and their places",
        &["reviews", "calendars", "calendar_entries", "maps", "map_places"],
    ),
    ("crm", "CRM", "Contacts, companies, deals, activities, segments and journeys", &["crm_"]),
    ("support", "Live chat & support", "Conversations, help articles and canned replies", &["support_"]),
    ("affiliates", "Affiliates", "Affiliates, links, referrals, orders and payouts", &["affiliates", "affiliate_"]),
    ("ads", "Advertising", "Advertisers, ads and daily reports", &["ads", "ad_"]),
    (
        "forms",
        "Forms, popups & polls",
        "Forms, responses, popups and their leads, polls and their votes",
        &["forms", "form_submissions", "popups", "popup_leads", "polls", "poll_"],
    ),
    (
        "design",
        "Site design",
        "Page builder layouts, sliders, mega menus, tables, custom fields, workflows and announcements",
        &[
            "builder_",
            "sliders",
            "mega_menus",
            "data_tables",
            "custom_field_groups",
            "workflow_",
            "cookie_declarations",
            "announcements",
        ],
    ),
];

/// Each tool's settings: the `site_settings` groups an export of that tool
/// carries (never a row flagged `SECRET`, nor a key that looks like a
/// credential), and an import merges back by key. Settings ids differ from
/// site to site, so the key is what identifies a setting.
pub const TOOL_SETTINGS: &[(&str, &[&str])] = &[
    ("shop", &["ecom"]),
    ("courses", &["lms"]),
    ("forums", &["forums"]),
    ("community", &["community"]),
    ("booking", &["booking"]),
    ("events", &["events"]),
    ("jobs", &["jobs"]),
    ("ims", &["ims"]),
    ("docs", &["docs"]),
    ("directory", &["directory"]),
    ("properties", &["properties"]),
    ("podcast", &["podcast"]),
    ("portfolio", &["portfolio"]),
    ("reviews", &["reviews", "maps"]),
    ("crm", &["crm"]),
    ("support", &["support"]),
    ("affiliates", &["affiliates"]),
    ("ads", &["ads"]),
    ("forms", &["forms", "popups"]),
    ("design", &["builder", "workflows", "cookies"]),
];

/// Rows a tool owns in a table several tools share: `(tool, table, column,
/// value)` means the tool's data includes the rows of `table` whose `column`
/// is `value`. The export carries just those rows, demo removal and the row
/// counts see them, and an import accepts them. (A shared table is not in any
/// [`TOOL_GROUPS`] entry, so a tool can never export another tool's rows.)
pub const SHARED_ROWS: &[(&str, &str, &str, &str)] = &[
    ("booking", "categories", "app", "booking"),
    ("docs", "categories", "app", "docs"),
    ("directory", "categories", "app", "directory"),
    ("jobs", "categories", "app", "jobs"),
    ("courses", "categories", "app", "lms"),
    ("portfolio", "categories", "app", "portfolio"),
    ("properties", "categories", "app", "properties"),
    ("notices", "categories", "app", "notices"),
    ("community", "network_likes", "app", "community"),
    ("forums", "network_likes", "app", "forums"),
    ("community", "network_reports", "app", "community"),
    ("forums", "network_reports", "app", "forums"),
    ("community", "network_notifications", "app", "community"),
    ("forums", "network_notifications", "app", "forums"),
    ("community", "network_profiles", "app", "community"),
    ("forums", "network_profiles", "app", "forums"),
    // An app's staff are its roles; their profiles travel with Team & People.
    ("booking", "people_roles", "app", "booking"),
    ("properties", "people_roles", "app", "properties"),
    ("podcast", "people_roles", "app", "podcast"),
    ("portfolio", "people_roles", "app", "portfolio"),
    ("ims", "people_roles", "app", "ims"),
];

/// The tables listed in [`SHARED_ROWS`], once each.
pub fn shared_tables() -> Vec<&'static str> {
    let mut out: Vec<&str> = SHARED_ROWS.iter().map(|r| r.1).collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// The `site_settings` groups of the named tools.
fn settings_groups(keys: &[&str]) -> Vec<&'static str> {
    TOOL_SETTINGS.iter().filter(|(k, _)| keys.contains(k)).flat_map(|(_, g)| g.iter().copied()).collect()
}

/// The named tools' rows in shared tables: table → (column, values).
fn shared_slices(keys: &[&str]) -> Vec<(&'static str, &'static str, Vec<&'static str>)> {
    let mut out: Vec<(&str, &str, Vec<&str>)> = Vec::new();
    for (tool, table, col, value) in SHARED_ROWS {
        if !keys.contains(tool) {
            continue;
        }
        match out.iter_mut().find(|(t, c, _)| t == table && c == col) {
            Some(slice) => slice.2.push(value),
            None => out.push((table, col, vec![value])),
        }
    }
    out
}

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
    let shared = shared_tables().into_iter().map(str::to_string).filter(|t| present.contains(t));
    for t in tool_tables(&present, &keys).into_iter().chain(shared) {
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
            n += sqlx::query_scalar::<_, i64>(&format!("SELECT COUNT(*) FROM {}", quoted(&t)))
                .fetch_one(&mut *conn)
                .await
                .unwrap_or(0);
        }
        for (table, col, values) in shared_slices(&[key]) {
            if present.iter().any(|t| t == table) {
                let sql = format!(
                    "SELECT COUNT(*) FROM {} WHERE {} IN ({})",
                    quoted(table),
                    quoted(col),
                    vec!["?"; values.len()].join(", ")
                );
                let mut q = sqlx::query_scalar::<_, i64>(&sql);
                for v in &values {
                    q = q.bind(*v);
                }
                n += q.fetch_one(&mut *conn).await.unwrap_or(0);
            }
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
    let present = tables(&mut tx).await?;
    let whole: Vec<(String, String, Vec<String>)> =
        tool_tables(&present, keys).into_iter().map(|t| (t, String::new(), Vec::new())).collect();
    let sliced: Vec<(String, String, Vec<String>)> = shared_slices(keys)
        .into_iter()
        .filter(|(t, ..)| present.iter().any(|p| p == t))
        .map(|(t, c, v)| (t.to_string(), c.to_string(), v.into_iter().map(str::to_string).collect()))
        .collect();
    let groups = settings_groups(keys);
    let settings: Vec<(String, String, Vec<String>)> = if groups.is_empty() {
        Vec::new()
    } else {
        vec![(
            crate::settings_store::SITE.to_string(),
            "group".to_string(),
            groups.iter().map(|g| g.to_string()).collect(),
        )]
    };
    let mut out = Map::new();
    let mut counts = Counts::default();
    for (table, col, values) in whole.iter().chain(&sliced).chain(&settings) {
        let is_settings = table == crate::settings_store::SITE;
        let mut sql = format!("SELECT * FROM {}", quoted(table));
        if !col.is_empty() {
            sql.push_str(&format!(" WHERE {} IN ({})", quoted(col), vec!["?"; values.len()].join(", ")));
        }
        if is_settings {
            sql.push_str(" AND COALESCE(flags, '') <> 'SECRET'");
        }
        let mut q = sqlx::query(&sql);
        for v in values {
            q = q.bind(v.clone());
        }
        let mut rows = q.fetch_all(&mut *tx).await.map_err(db)?;
        if is_settings {
            // A credential-looking key never leaves, whatever its flags say.
            rows.retain(|r| r.try_get::<String, _>("key").map(|k| !secret_column(&k)).unwrap_or(false));
        }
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

/// Merge a tools file's `site_settings` rows by key: an existing key's value
/// and type are replaced, a missing one is added. Only rows of the tools'
/// settings groups count, never a Ghost key, a secret or a credential-looking
/// key, whatever the file says. Returns how many settings were written.
async fn merge_settings(conn: &mut sqlx::AnyConnection, spec: &Value, groups: &[&str]) -> Result<usize> {
    let cols: Vec<&str> =
        spec["columns"].as_array().map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
    let at = |name: &str| cols.iter().position(|c| *c == name);
    let (Some(gi), Some(ki), Some(vi)) = (at("group"), at("key"), at("value")) else { return Ok(0) };
    let (ti, fi) = (at("type"), at("flags"));
    let now = vuuut_core::dates::now_db();
    let mut n = 0;
    for row in spec["rows"].as_array().into_iter().flatten() {
        let cells = row.as_array().map(|a| a.as_slice()).unwrap_or(&[]);
        let text = |i: usize| cells.get(i).and_then(Value::as_str).unwrap_or("");
        let (group, key) = (text(gi), text(ki));
        let secret = fi.is_some_and(|i| text(i) == crate::settings_store::SECRET);
        if key.is_empty()
            || !groups.contains(&group)
            || secret
            || secret_column(key)
            || crate::settings_store::is_ghost(key)
        {
            continue;
        }
        let value = cells.get(vi).and_then(Value::as_str).map(str::to_string);
        let typ = ti.map(text).filter(|t| !t.is_empty()).unwrap_or("string");
        let updated = sqlx::query("UPDATE site_settings SET value = ?, type = ?, updated_at = ? WHERE `key` = ?")
            .bind(value.clone())
            .bind(typ)
            .bind(&now)
            .bind(key)
            .execute(&mut *conn)
            .await
            .map_err(db)?;
        if updated.rows_affected() == 0 {
            sqlx::query(
                "INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at) VALUES (?, ?, ?, ?, ?, NULL, ?, ?)",
            )
            .bind(vuuut_core::ids::new_id())
            .bind(group)
            .bind(key)
            .bind(value)
            .bind(typ)
            .bind(&now)
            .bind(&now)
            .execute(&mut *conn)
            .await
            .map_err(db)?;
        }
        n += 1;
    }
    Ok(n)
}

/// Add a [`dump_tools`] file's rows to this site: a row whose id is already
/// here is updated, any other is added, nothing is deleted. Only tables that
/// belong to a tool group are touched, whatever else the file names, and an
/// emptied credential never overwrites the one this site has.
pub async fn merge_tools(pool: &Db, file: &Value) -> Result<Counts> {
    let source = file
        .get("tables")
        .and_then(Value::as_object)
        .ok_or_else(|| VuuutError::BadRequest("That tools file holds no tables.".into()))?;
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
        let mut allowed = tool_tables(&present, &all_keys);
        allowed.extend(shared_tables().into_iter().map(str::to_string).filter(|t| present.contains(t)));
        let mut counts = Counts::default();
        if let Some(spec) = source.get(crate::settings_store::SITE) {
            let n = merge_settings(&mut tx, spec, &settings_groups(&all_keys)).await?;
            if n > 0 {
                counts.tables += 1;
                counts.rows += n;
            }
        }
        for table in allowed.iter().filter(|t| source.contains_key(t.as_str())) {
            let spec = &source[table.as_str()];
            let cols: Vec<&str> =
                spec["columns"].as_array().map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
            let live = columns(&mut tx, table).await?;
            let keep: Vec<(usize, &str)> =
                cols.iter().enumerate().filter(|(_, c)| live.iter().any(|l| l == *c)).map(|(i, c)| (i, *c)).collect();
            if !keep.iter().any(|(_, c)| *c == "id") {
                continue;
            }
            // In a shared table, only rows some tool owns (SHARED_ROWS).
            let owner: Vec<(usize, Vec<&str>)> = SHARED_ROWS
                .iter()
                .filter(|r| r.1 == table.as_str())
                .filter_map(|r| cols.iter().position(|c| *c == r.2).map(|i| (i, r.3)))
                .fold(Vec::new(), |mut acc: Vec<(usize, Vec<&str>)>, (i, v)| {
                    match acc.iter_mut().find(|(j, _)| *j == i) {
                        Some(e) => e.1.push(v),
                        None => acc.push((i, vec![v])),
                    }
                    acc
                });
            let is_shared = SHARED_ROWS.iter().any(|r| r.1 == table.as_str());
            if is_shared && owner.is_empty() {
                continue;
            }
            counts.tables += 1;
            for row in spec["rows"].as_array().into_iter().flatten() {
                let cells = row.as_array().map(|a| a.as_slice()).unwrap_or(&[]);
                if is_shared
                    && !owner
                        .iter()
                        .any(|(i, values)| cells.get(*i).and_then(Value::as_str).is_some_and(|v| values.contains(&v)))
                {
                    continue;
                }
                // an emptied credential is left out, so the existing value stays
                let used: Vec<(usize, &str)> = keep
                    .iter()
                    .copied()
                    .filter(|(i, c)| !(secret_column(c) && cells.get(*i).is_some_and(|v| v.as_str() == Some(""))))
                    .collect();
                let updates: Vec<String> = used
                    .iter()
                    .filter(|(_, c)| *c != "id")
                    .map(|(_, c)| format!("{0}=excluded.{0}", quoted(c)))
                    .collect();
                let sql = format!(
                    "INSERT INTO {} ({}) VALUES ({}) ON CONFLICT(id) DO {}",
                    quoted(table),
                    used.iter().map(|(_, c)| quoted(c)).collect::<Vec<_>>().join(", "),
                    vec!["?"; used.len()].join(", "),
                    if updates.is_empty() {
                        "NOTHING".to_string()
                    } else {
                        format!("UPDATE SET {}", updates.join(", "))
                    }
                );
                let sql = crate::dialect::sql_owned(&sql);
                let mut q = sqlx::query(&sql);
                for (i, _) in &used {
                    q = bind(q, cells.get(*i).unwrap_or(&Value::Null));
                }
                q.execute(&mut *tx).await.map_err(|e| VuuutError::Db(format!("importing {table}: {e}")))?;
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
        let tags_then: Vec<String> =
            sqlx::query_scalar("SELECT name FROM tags ORDER BY name").fetch_all(&pool).await.unwrap();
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

        let names: Vec<String> =
            sqlx::query_scalar("SELECT name FROM tags ORDER BY name").fetch_all(&pool).await.unwrap();
        assert_eq!(names, tags_then);
        let settings_after: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM settings").fetch_one(&pool).await.unwrap();
        assert_eq!(settings_before, settings_after);
    }

    #[test]
    fn tool_groups_pick_their_own_tables() {
        let present: Vec<String> = [
            "ecom_orders",
            "ecom_products",
            "events",
            "event_tickets",
            "eventsx",
            "posts",
            "ads",
            "ad_daily",
            "adverts",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        assert_eq!(tool_tables(&present, &["shop"]), vec!["ecom_orders", "ecom_products"]);
        assert_eq!(tool_tables(&present, &["events", "ads"]), vec!["events", "event_tickets", "ads", "ad_daily"]);
        assert!(tool_tables(&present, &["nope"]).is_empty());
        assert!(secret_column("access_token") && secret_column("stripe_secret_key") && !secret_column("title"));
    }
}
