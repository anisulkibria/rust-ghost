//! Serve CSS/JS straight from the source tree while developing, so a style or
//! script change needs a browser refresh instead of a rebuild.
//!
//! Off unless `VUUUT_DEV_ASSETS` is set (`./run.sh` sets it locally). When
//! off, or when the file can't be read, the copy embedded in the binary is
//! served, so production behaves exactly as before.

use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// Whether assets come off disk. Read once: `VUUUT_DEV_ASSETS` set to
/// anything but empty, `0` or `false`.
pub fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        std::env::var("VUUUT_DEV_ASSETS")
            .map(|v| !matches!(v.trim(), "" | "0" | "false"))
            .unwrap_or(false)
    })
}

/// The `Cache-Control` to send with an asset: immutable normally, `no-store`
/// in dev mode (the `?v=` hash in its URL is of the embedded copy and doesn't
/// change when the file on disk does).
pub fn cache_control() -> &'static str {
    if enabled() {
        "no-store"
    } else {
        "public, max-age=31536000, immutable"
    }
}

/// The asset's current text: the files on disk in dev mode, else `embedded`.
///
/// `file` is the calling source file (`file!()`), `manifest` its crate's
/// directory (`env!("CARGO_MANIFEST_DIR")`), and each of `rel` a path relative
/// to the calling file, as `include_str!` takes it. Several paths are joined in
/// order, for assets embedded with `concat!(include_str!(…), …)`.
pub fn load(embedded: &'static str, file: &str, manifest: &str, rel: &[&str]) -> Cow<'static, str> {
    if !enabled() {
        return Cow::Borrowed(embedded);
    }
    let mut out = String::new();
    for r in rel {
        match locate(file, manifest, r).and_then(|p| std::fs::read_to_string(p).ok()) {
            Some(text) => out.push_str(&text),
            None => return Cow::Borrowed(embedded),
        }
    }
    Cow::Owned(out)
}

/// `file!()` is relative to the workspace root when built by cargo, so try it
/// against each ancestor of the crate directory until the file exists.
fn locate(file: &str, manifest: &str, rel: &str) -> Option<PathBuf> {
    let joined = Path::new(file).parent()?.join(rel);
    if joined.is_absolute() {
        return joined.exists().then_some(joined);
    }
    Path::new(manifest).ancestors().map(|a| a.join(&joined)).find(|p| p.exists())
}

/// `dev_asset!(EMBEDDED, "path/relative/to/this/file.css", …)` → the asset's
/// current text as a `Cow<'static, str>`. See [`load`].
#[macro_export]
macro_rules! dev_asset {
    ($embedded:expr, $($rel:literal),+ $(,)?) => {
        $crate::dev_assets::load($embedded, file!(), env!("CARGO_MANIFEST_DIR"), &[$($rel),+])
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_a_file_relative_to_its_caller() {
        let p = locate(file!(), env!("CARGO_MANIFEST_DIR"), "builder/builder.css").expect("found");
        assert!(p.ends_with("src/builder/builder.css"));
    }
}
