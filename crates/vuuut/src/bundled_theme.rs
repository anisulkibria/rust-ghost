//! Wayletter, the free theme, built into the binary.
//!
//! A site needs at least one theme to start. When the themes folder has
//! none (a fresh install from a release archive, Docker, Homebrew or the
//! install script), Wayletter is written out from here. An installed theme
//! of any name means nothing is written, so a deleted Wayletter stays
//! deleted on a site that has another theme.

use std::path::Path;

include!(concat!(env!("OUT_DIR"), "/bundled_theme.rs"));

pub const NAME: &str = "wayletter";

/// Writes Wayletter into `themes_dir` when it holds no theme. Returns true
/// when it did.
pub fn install_if_none(themes_dir: &Path) -> std::io::Result<bool> {
    if FILES.is_empty() || has_a_theme(themes_dir) {
        return Ok(false);
    }
    let root = themes_dir.join(NAME);
    for (rel, bytes) in FILES {
        let path = root.join(rel);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, bytes)?;
    }
    Ok(true)
}

fn has_a_theme(themes_dir: &Path) -> bool {
    let Ok(entries) = std::fs::read_dir(themes_dir) else { return false };
    entries.flatten().any(|e| e.path().join("package.json").is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("vuuut-bundled-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn wayletter_is_written_into_an_empty_themes_folder() {
        let dir = scratch("empty");
        assert!(install_if_none(&dir).unwrap());
        let pkg = std::fs::read_to_string(dir.join("wayletter/package.json")).unwrap();
        assert!(pkg.contains("\"wayletter\""), "{pkg}");
        assert!(dir.join("wayletter/index.hbs").is_file());
        assert!(dir.join("wayletter/post.hbs").is_file());
        // A second start leaves it alone.
        assert!(!install_if_none(&dir).unwrap());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn any_installed_theme_means_nothing_is_written() {
        let dir = scratch("other");
        std::fs::create_dir_all(dir.join("mine")).unwrap();
        std::fs::write(dir.join("mine/package.json"), "{\"name\":\"mine\"}").unwrap();
        assert!(!install_if_none(&dir).unwrap());
        assert!(!dir.join("wayletter").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
