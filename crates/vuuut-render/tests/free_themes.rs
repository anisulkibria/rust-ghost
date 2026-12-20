//! The themes that ship free with Vuuut pass the theme checker with no
//! errors and no warnings. Paid themes are checked in their own repository.

use std::path::Path;

/// Every theme that ships with the CMS.
const FREE_THEMES: &[&str] = &["wayletter"];

#[test]
fn free_themes_scan_clean() {
    let themes = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/themes");
    for theme in FREE_THEMES {
        let report = vuuut_render::vscan::scan(&themes.join(theme));
        let problems: Vec<String> = report
            .errors()
            .chain(report.warnings())
            .map(|f| format!("{} {}: {}", f.code, f.rule, f.failures.join(", ")))
            .collect();
        assert!(problems.is_empty(), "{theme}:\n{}", problems.join("\n"));
    }
}
