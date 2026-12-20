//! The Danger zone's bulk deletes beyond Ghost's own: every uploaded file,
//! every member, every staff account but the Owner — and the menus that
//! "Delete all content" now clears as well.

use super::*;

/// Every menu the site has, and the empty value each one goes back to.
/// `navigation_locales_shared` is an option rather than a menu, so it stays.
const MENU_SETTINGS: &[(&str, &str)] = &[
    ("navigation", "[]"),
    ("secondary_navigation", "[]"),
    ("navigation_locales", "{}"),
    ("secondary_navigation_locales", "{}"),
    ("navigation_extra", "[]"),
    ("mega_menu_primary", "\"\""),
];

/// Empty every menu (the menus tool's mega menus are a table, and go with the
/// rest of the content).
pub(crate) async fn clear_menus(state: &AppState) {
    for (key, empty) in MENU_SETTINGS {
        let value: serde_json::Value = serde_json::from_str(empty).unwrap_or_default();
        let _ = state.settings.set(&state.db, key, &value).await;
    }
}

/// Folders under `content/` that hold only what people uploaded or what was
/// derived from an upload. Themes, data, logs and backups are not here.
fn upload_dirs(config: &vuuut_core::config::Config) -> Vec<std::path::PathBuf> {
    let mut dirs: Vec<_> = archive_media_paths(config).into_iter().map(|(d, _)| d).collect();
    let data = config.data_dir();
    dirs.extend([
        data.join("image-originals"),
        data.join("svg-originals"),
        data.join("job-resumes"),
        config.content_path().join("cache").join("resized-images"),
    ]);
    dirs
}

/// Empty `dir` but keep it, returning how many files went.
fn empty_dir(dir: &std::path::Path) -> usize {
    fn count(p: &std::path::Path) -> usize {
        match std::fs::symlink_metadata(p) {
            Ok(m) if m.is_dir() => {
                std::fs::read_dir(p).map(|rd| rd.flatten().map(|e| count(&e.path())).sum()).unwrap_or(0)
            }
            Ok(_) => 1,
            Err(_) => 0,
        }
    }
    let Ok(entries) = std::fs::read_dir(dir) else { return 0 };
    let mut gone = 0;
    for entry in entries.flatten() {
        let path = entry.path();
        let n = count(&path);
        // symlink_metadata: a link is removed as a link, never followed
        let removed = match std::fs::symlink_metadata(&path) {
            Ok(m) if m.is_dir() => std::fs::remove_dir_all(&path).is_ok(),
            Ok(_) => std::fs::remove_file(&path).is_ok(),
            Err(_) => false,
        };
        if removed {
            gone += n;
        }
    }
    gone
}

/// A setting whose whole value is a link to an uploaded file (logo, icon,
/// cover, social images…). Code injection that merely mentions one is not.
fn is_upload_link(value: &str) -> bool {
    let v = value.trim();
    if v.is_empty() || v.len() > 500 || v.chars().any(|c| c.is_whitespace() || c == '<' || c == '"') {
        return false;
    }
    ["/content/images/", "/content/media/", "/content/files/"].iter().any(|p| {
        v.find(p).is_some_and(|at| {
            let before = &v[..at];
            before.is_empty()
                || before == "__GHOST_URL__"
                || before
                    .strip_prefix("https://")
                    .or_else(|| before.strip_prefix("http://"))
                    .is_some_and(|host| !host.is_empty() && !host.contains('/'))
        })
    })
}

pub(crate) async fn danger_delete_files(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_role(&state, &headers, Role::Administrator).await {
        Ok(a) => a.user,
        Err(r) => return r,
    };
    let dirs = upload_dirs(&state.config);
    let files =
        tokio::task::spawn_blocking(move || dirs.iter().map(|d| empty_dir(d)).sum::<usize>()).await.unwrap_or(0);
    // What described those files, and the attachments that pointed at them.
    let _ = wipe_tables(&state.db, &["media_meta", "notice_files", "ecom_files"]).await;
    let links: Vec<(String, vuuut_db::types::Text)> = sqlx::query_as(&format!(
        "SELECT `key`, value FROM ({}) s WHERE value LIKE '%/content/%'",
        vuuut_db::settings_store::READ_ALL
    ))
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();
    for (key, value) in links.into_iter().map(|(k, v)| (k, v.0)) {
        if is_upload_link(&value) {
            let _ = state.settings.set(&state.db, &key, &serde_json::json!("")).await;
        }
    }
    let _ = state.settings.reload(&state.db).await;
    vuuut_db::content::touch();
    let _ = repos::actions::record(&state.db, "db", "files", &user.id, "deleted").await;
    settings_flash(
        "danger",
        "ok",
        &match files {
            0 => "There were no uploaded files to delete.".to_string(),
            1 => "1 file deleted.".to_string(),
            n => format!("{n} files deleted."),
        },
    )
}

/// Tables named only by trusted code or the schema; never a user string.
fn safe_ident(t: &str) -> bool {
    !t.is_empty() && t.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Every table with a column called `column`.
async fn tables_with(db: &vuuut_db::Db, column: &str) -> Vec<String> {
    let sql = match vuuut_db::pool::engine() {
        vuuut_core::database::Engine::Sqlite => {
            "SELECT m.name AS name FROM sqlite_master m JOIN pragma_table_info(m.name) p \
             WHERE m.type = 'table' AND p.name = ?"
        }
        vuuut_core::database::Engine::MySql => {
            "SELECT table_name AS name FROM information_schema.columns \
             WHERE table_schema = DATABASE() AND column_name = ?"
        }
    };
    let mut v: Vec<String> = sqlx::query_scalar(sql).bind(column).fetch_all(db).await.unwrap_or_default();
    v.retain(|t| safe_ident(t));
    v
}

/// Rows that are the member's own — their state, and what they wrote — and go
/// with them. Every other table keeps its row with the link to them cleared.
const MEMBER_OWN: &[&str] = &[
    "comments",
    "comment_likes",
    "comment_reports",
    "network_profiles",
    "community_posts",
    "network_likes",
    "community_messages",
    "network_notifications",
    "community_group_members",
    "community_thread_members",
    "forum_topics",
    "forum_posts",
    "forum_reads",
    "forum_subscriptions",
    "forum_bookmarks",
    "property_favorites",
    "property_saved_searches",
    "lms_enrollments",
    "ecom_downloads",
    "ecom_download_log",
    "automation_runs",
    "automated_email_recipients",
    "email_recipient_failures",
    "affiliates",
    "poll_votes",
    "recommendation_click_events",
    "recommendation_subscribe_events",
];

pub(crate) async fn delete_all_members(db: &vuuut_db::Db) -> i64 {
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM members").fetch_one(db).await.unwrap_or(0);
    let mut own: Vec<String> = Vec::new();
    let mut linked: Vec<(String, &str)> = Vec::new();
    for col in ["member_id", "last_member_id"] {
        for t in tables_with(db, col).await {
            if t == "members" {
                continue;
            }
            if col == "member_id" && (t.starts_with("members_") || MEMBER_OWN.contains(&t.as_str())) {
                own.push(t);
            } else {
                linked.push((t, col));
            }
        }
    }
    // Links first: NULL where the column allows it, '' where it is NOT NULL
    // without a foreign key, and only then the row itself.
    for (t, col) in &linked {
        let cond = format!("{col} IS NOT NULL AND {col} <> ''");
        let tries = [
            format!("UPDATE {t} SET {col} = NULL WHERE {cond}"),
            format!("UPDATE {t} SET {col} = '' WHERE {cond}"),
            format!("DELETE FROM {t} WHERE {cond}"),
        ];
        for sql in &tries {
            if sqlx::query(sql).execute(db).await.is_ok() {
                break;
            }
        }
    }
    // Then the member's own rows, in passes so foreign keys between them
    // (a forum post inside a member's topic) settle whatever the order.
    for _ in 0..6 {
        let mut failed = 0;
        for t in &own {
            if sqlx::query(&format!("DELETE FROM {t} WHERE member_id IS NOT NULL AND member_id <> ''"))
                .execute(db)
                .await
                .is_err()
            {
                failed += 1;
            }
        }
        if sqlx::query("DELETE FROM members").execute(db).await.is_ok() && failed == 0 {
            break;
        }
    }
    let _ = sqlx::query("UPDATE community_groups SET member_count = 0").execute(db).await;
    vuuut_db::content::touch();
    count
}

pub(crate) async fn danger_delete_members(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_role(&state, &headers, Role::Administrator).await {
        Ok(a) => a.user,
        Err(r) => return r,
    };
    let n = delete_all_members(&state.db).await;
    let _ = repos::actions::record(&state.db, "db", "members", &user.id, "deleted").await;
    settings_flash(
        "danger",
        "ok",
        &match n {
            0 => "There were no members to delete.".to_string(),
            1 => "1 member deleted.".to_string(),
            n => format!("{n} members deleted."),
        },
    )
}

/// Columns that say which staff member made or owns a row. Their rows stay and
/// are handed to the Owner.
const STAFF_BY: &[&str] = &["published_by", "author_id", "created_by", "updated_by", "owner_id", "user_id"];
/// Rows that only make sense for the person themselves.
const STAFF_OWN: &[&str] = &[
    "sessions",
    "api_keys",
    "saved_views",
    "staff_password_resets",
    "support_presence",
    "roles_users",
    "permissions_users",
    "staff_role_assignments",
    "staff_user_overrides",
];

/// Remove every staff account but the Owner's. Returns how many went.
pub(crate) async fn delete_all_staff(db: &vuuut_db::Db, owner: &str) -> usize {
    let doomed: Vec<String> =
        sqlx::query_scalar("SELECT id FROM users WHERE id <> ?").bind(owner).fetch_all(db).await.unwrap_or_default();
    if doomed.is_empty() {
        let _ = sqlx::query("DELETE FROM invites").execute(db).await;
        return 0;
    }
    // A post whose every author is leaving gets the Owner as its author.
    let orphans: Vec<String> = sqlx::query_scalar(
        "SELECT DISTINCT post_id FROM posts_authors WHERE author_id <> ? \
         AND post_id NOT IN (SELECT post_id FROM posts_authors WHERE author_id = ?)",
    )
    .bind(owner)
    .bind(owner)
    .fetch_all(db)
    .await
    .unwrap_or_default();
    for post in &orphans {
        let _ = sqlx::query("INSERT INTO posts_authors (id, post_id, author_id, sort_order) VALUES (?, ?, ?, 0)")
            .bind(vuuut_core::ids::new_id())
            .bind(post)
            .bind(owner)
            .execute(db)
            .await;
    }
    let _ = sqlx::query("DELETE FROM posts_authors WHERE author_id <> ?").bind(owner).execute(db).await;
    for t in STAFF_OWN {
        let _ = sqlx::query(&format!("DELETE FROM {t} WHERE user_id <> ?")).bind(owner).execute(db).await;
    }
    for col in STAFF_BY {
        for t in tables_with(db, col).await {
            if t.starts_with("members") || t == "posts_authors" || STAFF_OWN.contains(&t.as_str()) {
                continue;
            }
            // Only values that are a staff id — `owner_id` in the CRM, say,
            // is a staff id too, but the column name alone does not promise it.
            let sql = format!("UPDATE {t} SET {col} = ? WHERE {col} <> ? AND {col} IN (SELECT id FROM users)");
            let _ = sqlx::query(&sql).bind(owner).bind(owner).execute(db).await;
        }
    }
    let _ = sqlx::query("DELETE FROM invites").execute(db).await;
    let mut gone = 0;
    for id in &doomed {
        if repos::staff::delete_staff(db, id).await.is_ok() {
            gone += 1;
        }
    }
    vuuut_db::content::touch();
    gone
}

pub(crate) async fn danger_delete_staff(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let (user, role) = match require_role(&state, &headers, Role::Administrator).await {
        Ok(a) => (a.user, a.role),
        Err(r) => return r,
    };
    if role != Role::Owner {
        return settings_flash("danger", "error", "Only the Owner can delete all staff.");
    }
    let n = delete_all_staff(&state.db, &user.id).await;
    let _ = repos::actions::record(&state.db, "db", "staff", &user.id, "deleted").await;
    settings_flash(
        "danger",
        "ok",
        &match n {
            0 => "There was no other staff to delete.".to_string(),
            1 => "1 staff user deleted. Their posts are now yours.".to_string(),
            n => format!("{n} staff users deleted. Their posts are now yours."),
        },
    )
}

#[cfg(test)]
mod tests {
    use super::is_upload_link;

    #[test]
    fn only_a_whole_link_to_an_upload_counts() {
        assert!(is_upload_link("/content/images/2026/11/logo.png"));
        assert!(is_upload_link("__GHOST_URL__/content/images/icon.png"));
        assert!(is_upload_link("https://example.com/content/media/a.mp4"));
        assert!(!is_upload_link("<img src=\"/content/images/a.png\">"));
        assert!(!is_upload_link("https://example.com/blog/content/images/a.png"));
        assert!(!is_upload_link("/assets/logo.png"));
        assert!(!is_upload_link(""));
    }
}
