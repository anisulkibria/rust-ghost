//! How much room this site takes up, and whether there is any left.
//!
//! A hosting plan comes with an amount of storage. The platform measures the
//! whole site folder, so this measures the same one: content, database and
//! backups. Walking it for every upload would be slow on a large library, so
//! the figure is kept for a few minutes and added to as files arrive.
use crate::AppState;
use serde::Serialize;
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};

const FRESH_FOR: Duration = Duration::from_secs(300);

static LAST: Mutex<Option<(Instant, u64)>> = Mutex::new(None);

/// Bytes per part of the site.
#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct Usage {
    pub images: u64,
    pub media: u64,
    pub files: u64,
    pub themes: u64,
    pub database: u64,
    pub backups: u64,
    pub other: u64,
}

impl Usage {
    pub fn total(&self) -> u64 {
        self.images + self.media + self.files + self.themes + self.database + self.backups + self.other
    }
}

/// Add up everything under `root`, without following links out of it.
fn walk(root: &Path, each: &mut impl FnMut(&Path, u64)) {
    let Ok(entries) = std::fs::read_dir(root) else { return };
    for entry in entries.flatten() {
        let Ok(meta) = entry.metadata() else { continue };
        if meta.is_dir() {
            walk(&entry.path(), each);
        } else if meta.is_file() {
            each(&entry.path(), meta.len());
        }
    }
}

fn measure(content: &Path) -> Usage {
    let mut u = Usage::default();
    walk(content, &mut |path, bytes| {
        let part = path.strip_prefix(content).ok().and_then(|p| p.components().next());
        let part = part.map(|c| c.as_os_str().to_string_lossy().into_owned()).unwrap_or_default();
        *match part.as_str() {
            "images" => &mut u.images,
            "media" => &mut u.media,
            "files" => &mut u.files,
            "themes" => &mut u.themes,
            "data" => &mut u.database,
            "backups" => &mut u.backups,
            _ => &mut u.other,
        } += bytes;
    });
    u
}

/// Measure the site now.
pub async fn usage(state: &AppState) -> Usage {
    let content = state.config.content_path();
    let u = tokio::task::spawn_blocking(move || measure(&content)).await.unwrap_or_default();
    *LAST.lock().unwrap_or_else(|p| p.into_inner()) = Some((Instant::now(), u.total()));
    u
}

/// Refuse to keep `adding` more bytes when the plan has no room for them.
///
/// Costs nothing on a site with no storage limit, which is every site that is
/// not on a hosting platform.
pub async fn refuse_if_full(state: &AppState, adding: u64) -> vuuut_core::Result<()> {
    if !state.limits.is_limited("storage") {
        return Ok(());
    }
    let known =
        LAST.lock().unwrap_or_else(|p| p.into_inner()).filter(|(at, _)| at.elapsed() < FRESH_FOR).map(|(_, n)| n);
    let used = match known {
        Some(n) => n,
        None => usage(state).await.total(),
    };
    let check = vuuut_db::limits::Check::of_size((used + adding) as i64);
    state.limits.error_if_is_over(&state.db, "storage", check).await?;
    if let Some((_, n)) = LAST.lock().unwrap_or_else(|p| p.into_inner()).as_mut() {
        *n += adding;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storage_is_counted_by_part() {
        let root = std::env::temp_dir().join(format!("vuuut-disk-{}", vuuut_core::ids::new_id()));
        for (path, n) in
            [("images/2026/01/a.jpg", 100), ("data/vuuut.db", 50), ("backups/x.zip", 30), ("routes.yaml", 5)]
        {
            let path = root.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, vec![0u8; n]).unwrap();
        }
        let u = measure(&root);
        assert_eq!((u.images, u.database, u.backups, u.other), (100, 50, 30, 5));
        assert_eq!(u.total(), 185);
        std::fs::remove_dir_all(&root).unwrap();
    }
}
