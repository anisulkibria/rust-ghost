//! VScan — Vuuut's theme validator.
//!
//! Its rules follow `gscan` 6.6.1, the tool Ghost runs when a theme is uploaded or
//! activated. Rule codes, levels, wording and the fatal/non-fatal split are
//! upstream's, so a code reported here can be looked up in Ghost's own
//! documentation and the answer applies.
//!
//! Scope: gscan carries 266 rules, and VScan carries all of them.
//!
//! An earlier cut of this module left out the ~100 `GS001-DEPR-*` rules on the
//! reasoning that they are an upgrade catalogue for Ghost 1.x–5.x themes and
//! so do not apply to a checker that does not claim to run those themes. Reading
//! gscan more closely showed that reasoning to be wrong, and in an instructive
//! way: its `specs/v6` is `_.merge({}, previousRules, rules)` over v5, which
//! merges v4, and so on down to v1. **Every deprecation rule is live when
//! checking against v6.** That is the point of them — they are not there to
//! describe old Ghost, they are there to tell the author of a theme being
//! brought forward which helper stopped working. A theme using
//! `{{twitter_url}}` or `{{author.cover}}` is told so by Ghost and was not
//! told so here.
//!
//! The rule table itself is generated from the real tool's own spec by
//! `tools/vscan-rules.js` into [`crate::vscan_rules`] — codes, levels,
//! fatal flags, regexes and wording. Transcribing 266 rules by hand is how a
//! port drifts from the thing it claims to match. What is written here is the
//! part gscan writes as code too: which check applies which rules, to which
//! files, and what it says when one fires.
use crate::vscan_rules::{self, Rule};
use once_cell::sync::Lazy;
use std::collections::{HashMap, HashSet};
use std::path::Path;

mod files;
mod package;
mod templates;
pub use files::*;
pub(crate) use package::*;
pub(crate) use templates::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Error,
    Warning,
    Recommendation,
}

impl Level {
    pub fn label(&self) -> &'static str {
        match self {
            Level::Error => "error",
            Level::Warning => "warning",
            Level::Recommendation => "recommendation",
        }
    }
}

/// One rule that fired, and every place it fired.
#[derive(Debug, Clone)]
pub struct Finding {
    pub code: &'static str,
    pub level: Level,
    /// Upstream's one-line statement of the rule.
    pub rule: String,
    /// What to do about it.
    pub details: String,
    /// `true` when the theme cannot be activated until this is fixed.
    pub fatal: bool,
    /// `file:line`, or just the file, for each occurrence.
    pub failures: Vec<String>,
}

/// Everything one scan found.
#[derive(Debug, Clone, Default)]
pub struct Report {
    pub findings: Vec<Finding>,
}

impl Report {
    pub fn errors(&self) -> impl Iterator<Item = &Finding> {
        self.findings.iter().filter(|f| f.level == Level::Error)
    }
    pub fn warnings(&self) -> impl Iterator<Item = &Finding> {
        self.findings.iter().filter(|f| f.level == Level::Warning)
    }
    pub fn recommendations(&self) -> impl Iterator<Item = &Finding> {
        self.findings.iter().filter(|f| f.level == Level::Recommendation)
    }
    /// Whether anything found would stop the theme being activated.
    pub fn is_fatal(&self) -> bool {
        self.findings.iter().any(|f| f.fatal)
    }
    /// The first fatal finding, worded for an error response.
    pub fn fatal_message(&self) -> Option<String> {
        self.findings.iter().find(|f| f.fatal).map(|f| {
            if f.failures.is_empty() {
                format!("{}: {}", f.code, f.rule)
            } else {
                format!("{}: {} ({})", f.code, f.rule, f.failures.join(", "))
            }
        })
    }
}

/// The helpers Ghost ships, from gscan's `knownHelpers` for v6.
///
/// Exposed so the renderer and the admin can agree on what counts as a known
/// helper rather than each keeping its own list. Generated with the rules, so
/// a helper added upstream arrives here by regenerating rather than by
/// somebody noticing.
pub use crate::vscan_rules::KNOWN_HELPERS;

/// `scan`, remembered until any file in the theme changes.
///
/// A full scan parses every template against 266 rules — tens of
/// milliseconds a theme — and the themes screen, the theme API and the
/// backups page each scanned every installed theme on every load (the themes
/// screen twice over). A theme's files rarely change between those loads, so
/// the report is kept against a fingerprint of every file's path, size and
/// modification time: a stat walk, far cheaper than the scan. Any edit,
/// upload or deletion changes the fingerprint and the next call rescans.
pub fn scan_cached(theme_dir: &Path) -> Report {
    static CACHE: Lazy<std::sync::Mutex<HashMap<std::path::PathBuf, (u64, Report)>>> = Lazy::new(Default::default);
    let print = fingerprint(theme_dir);
    if let Some((seen, report)) = CACHE.lock().unwrap().get(theme_dir) {
        if *seen == print {
            return report.clone();
        }
    }
    let report = scan(theme_dir);
    CACHE.lock().unwrap().insert(theme_dir.to_path_buf(), (print, report.clone()));
    report
}

fn fingerprint(theme_dir: &Path) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    let mut entries: Vec<_> = walkdir::WalkDir::new(theme_dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let meta = e.metadata().ok()?;
            Some((e.into_path(), meta.len(), meta.modified().ok(), meta.is_dir()))
        })
        .collect();
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    entries.hash(&mut hasher);
    hasher.finish()
}

pub fn scan(theme_dir: &Path) -> Report {
    let mut report = Report::default();
    let package = read_package_json(theme_dir);
    check_package_json(theme_dir, &mut report);
    check_structure(theme_dir, &mut report);
    let files = collect_files(theme_dir);
    let templates = templates_from(&files);
    let reachable = reachable_templates(&templates);
    check_templates(&templates, &reachable, &mut report);
    check_rules(&files, package.as_ref(), &mut report);
    check_references(&templates, &reachable, package.as_ref(), &mut report);
    check_assets(&files, theme_dir, &mut report);
    check_translations(&files, &mut report);
    check_custom_fonts(&files, &mut report);
    check_layout_recursion(&templates, &mut report);
    check_koenig_css(theme_dir, &mut report);
    report.findings.sort_by(|a, b| a.level.cmp(&b.level).then(a.code.cmp(b.code)));
    report
}

/// Compiled lazily and once: 200-odd regexes are cheap to hold and not cheap
/// to rebuild per theme, and a theme upload compiles the whole set.
///
/// A pattern that fails to compile is dropped with a log line rather than
/// panicking. The generator keeps the table faithful to upstream; if one ever
/// slips through, failing to report one rule is a far better outcome than
/// refusing to validate any theme at all. `every_generated_pattern_compiles`
/// is what makes sure that path stays unused.
static COMPILED: Lazy<HashMap<&'static str, regex::Regex>> = Lazy::new(|| {
    vscan_rules::RULES
        .iter()
        .filter_map(|rule| {
            let pattern = rule.regex?;
            match regex::Regex::new(pattern) {
                Ok(compiled) => Some((rule.code, compiled)),
                Err(error) => {
                    tracing::warn!("vscan rule {} has an unusable pattern: {error}", rule.code);
                    None
                }
            }
        })
        .collect()
});

/// Look a rule up by code, for the checks written out by hand.
///
/// They still take their level, fatal flag and wording from the generated
/// table — only the test is different — so there is one source for the text a
/// theme author reads.
fn rule_for(code: &str) -> Option<&'static Rule> {
    vscan_rules::RULES.iter().find(|rule| rule.code == code)
}

/// Record a finding from a table rule, if it fired anywhere.
fn add_rule(report: &mut Report, code: &str, failures: Vec<String>) {
    if failures.is_empty() {
        return;
    }
    let Some(rule) = rule_for(code) else { return };
    report.findings.push(Finding {
        code: rule.code,
        level: rule.level,
        rule: rule.rule.to_string(),
        details: rule.details.to_string(),
        fatal: rule.fatal,
        failures,
    });
}

/// Any theme file, not just the templates.
///
/// The deprecation rules reach into stylesheets (`GS001-DEPR-CSS-*`) and the
/// removed JS API check reads `.js`, so the file list cannot be `.hbs` alone.
pub(crate) struct ThemeFile {
    /// Path relative to the theme root, as upstream's `ref`.
    name: String,
    extension: String,
    content: String,
    symlink: bool,
}

fn collect_files(theme_dir: &Path) -> Vec<ThemeFile> {
    let mut found = Vec::new();
    let mut stack = vec![theme_dir.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            let file_name = entry.file_name().to_string_lossy().to_string();
            // Upstream reads a theme out of its zip, so there is no `.git` or
            // `node_modules` in it to begin with; skipping them here keeps a
            // theme checked out of version control scanning the same way.
            if file_name.starts_with('.') || file_name == "node_modules" {
                continue;
            }
            let symlink = entry.file_type().is_ok_and(|kind| kind.is_symlink());
            if path.is_dir() {
                if !symlink {
                    stack.push(path);
                }
                continue;
            }
            let name = path
                .strip_prefix(theme_dir)
                .map(|p| p.to_string_lossy().replace('\\', "/"))
                .unwrap_or_else(|_| file_name.clone());
            let extension = path.extension().and_then(|e| e.to_str()).map(|e| format!(".{e}")).unwrap_or_default();
            // A symlink is reported for being one; its target is not read.
            let content = if symlink { String::new() } else { std::fs::read_to_string(&path).unwrap_or_default() };
            found.push(ThemeFile { name, extension, content, symlink });
        }
    }
    found.sort_by(|a, b| a.name.cmp(&b.name));
    found
}

fn read_package_json(theme_dir: &Path) -> Option<serde_json::Value> {
    let raw = std::fs::read_to_string(theme_dir.join("package.json")).ok()?;
    serde_json::from_str(&raw).ok()
}

/// The `ghost-api` version a theme declares, which decides whether the
/// behaviour-change warnings apply to it.
///
/// gscan defaults this to its own current version, so a theme that says
/// nothing is treated as a current theme and is not warned about a change it
/// predates.
fn target_api(package: Option<&serde_json::Value>) -> String {
    package
        .and_then(|p| p.get("engines"))
        .and_then(|e| e.get("ghost-api"))
        .and_then(serde_json::Value::as_str)
        .unwrap_or("v5")
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn theme(files: &[(&str, &str)]) -> tempdir::Dir {
        let dir = tempdir::Dir::new();
        for (name, body) in files {
            let path = dir.path().join(name);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).unwrap();
            }
            fs::write(path, body).unwrap();
        }
        dir
    }

    /// A theme with nothing wrong with it, as a baseline for the rest.
    ///
    /// Every field here earns its place by silencing one rule, which is why
    /// it is longer than it looks like it needs to be: `keywords` for
    /// GS010-PJ-KEYWORDS, `author.email` for GS010-PJ-AUT-EM-REQ,
    /// `posts_per_page` for GS010-PJ-CONF-PPP, `card_assets` for
    /// GS010-PJ-GHOST-CARD-ASSETS-NOT-PRESENT, the two font properties for
    /// GS051, and `{{@page.show_title_and_feature_image}}` for GS110. The
    /// same files are checked against the real gscan in
    /// `tests/vscan_parity.rs`, so this baseline cannot quietly become one
    /// only Vuuut considers clean.
    fn good() -> Vec<(&'static str, &'static str)> {
        vec![
            // `card_assets: true` and the two untagged width classes are
            // what every current Ghost theme ships, Casper included. No
            // `engines.ghost-api`: in v6 declaring one is itself a finding.
            (
                "package.json",
                r#"{
                "name": "my-theme",
                "version": "1.0.0",
                "keywords": ["ghost-theme"],
                "author": {"email": "themes@example.com"},
                "config": {"posts_per_page": 5, "card_assets": true}
            }"#,
            ),
            ("index.hbs", "{{#foreach posts}}{{title}}{{/foreach}}"),
            ("post.hbs", "{{content}}"),
            ("page.hbs", "{{#if @page.show_title_and_feature_image}}{{title}}{{/if}}"),
            ("default.hbs", "<head>{{ghost_head}}</head><body>{{{body}}}{{ghost_foot}}</body>"),
            (
                "assets/screen.css",
                ":root{--gh-font-heading:serif;--gh-font-body:sans-serif}\
                                   .kg-width-wide{width:100%}.kg-width-full{width:100vw}",
            ),
        ]
    }

    fn codes(report: &Report) -> Vec<&str> {
        report.findings.iter().map(|f| f.code).collect()
    }

    #[test]
    fn a_sound_theme_reports_nothing() {
        let dir = theme(&good());
        let report = scan(dir.path());
        assert_eq!(codes(&report), Vec::<&str>::new(), "{:#?}", report.findings);
        assert!(!report.is_fatal());
    }

    #[test]
    fn missing_required_templates_are_fatal() {
        let dir = theme(&[("package.json", r#"{"name":"t","version":"1.0.0"}"#)]);
        let report = scan(dir.path());
        assert!(codes(&report).contains(&"GS020-INDEX-REQ"));
        assert!(codes(&report).contains(&"GS020-POST-REQ"));
        // Activation has to be refused: Ghost cannot serve a site without them.
        assert!(report.is_fatal());
        assert!(report.fatal_message().unwrap().contains("index.hbs"));
    }

    #[test]
    fn a_missing_default_layout_is_only_a_recommendation() {
        let mut files = good();
        files.retain(|(n, _)| *n != "default.hbs");
        let dir = theme(&files);
        let report = scan(dir.path());
        assert!(codes(&report).contains(&"GS020-DEF-REC"));
        assert!(!report.is_fatal(), "a theme without default.hbs still works");
    }

    #[test]
    fn package_metadata_is_checked_the_way_ghost_checks_it() {
        for (pkg, expected) in [
            (r#"{"version":"1.0.0"}"#, "GS010-PJ-NAME-REQ"),
            (r#"{"name":"t"}"#, "GS010-PJ-VERSION-REQ"),
            (r#"{"name":"My Theme","version":"1.0.0"}"#, "GS010-PJ-NAME-LC"),
            (r#"{"name":"t","version":"v1"}"#, "GS010-PJ-VERSION-SEM"),
            ("{not json}", "GS010-PJ-PARSE"),
        ] {
            let mut files = good();
            files[0] = ("package.json", pkg);
            let report = scan(theme(&files).path());
            assert!(codes(&report).contains(&expected), "{pkg} should report {expected}");
        }
    }

    /// A missing `package.json` fails every rule about it, not just "it is
    /// missing".
    ///
    /// This test previously asserted the opposite — one finding, and none of
    /// the property rules — which read as the tidier answer. Running the real
    /// gscan settled it: upstream reports all 23 non-conditional GS010 rules,
    /// and that is the more useful report, because it lists what the file has
    /// to contain rather than only that it is absent.
    #[test]
    fn a_missing_package_json_fails_every_rule_about_it() {
        let mut files = good();
        files.retain(|(name, _)| *name != "package.json");
        let report = scan(theme(&files).path());
        let found = codes(&report);
        for expected in ["GS010-PJ-REQ", "GS010-PJ-NAME-REQ", "GS010-PJ-KEYWORDS", "GS010-PJ-AUT-EM-REQ"] {
            assert!(found.contains(&expected), "{expected} should be reported");
        }
        assert_eq!(
            found.iter().filter(|code| code.starts_with("GS010-")).count(),
            unconditional_package_rules().count(),
        );
        // The conditional ones stay quiet: "posts_per_page is not an integer"
        // says nothing about a file that does not exist.
        for conditional in PACKAGE_CONDITIONAL_RULES {
            assert!(!found.contains(conditional), "{conditional} needs a file to check");
        }
    }

    /// Every generated pattern compiles.
    ///
    /// This is not theoretical: the first generated table had 93 of 107
    /// patterns fail, because JavaScript lets a bare `{` stand for itself
    /// and Rust does not — and they failed *silently*, logged and skipped, so
    /// a hundred rules quietly did nothing while the suite stayed green.
    #[test]
    fn every_generated_pattern_compiles() {
        let broken: Vec<&str> = vscan_rules::RULES
            .iter()
            .filter(|rule| rule.regex.is_some_and(|p| regex::Regex::new(p).is_err()))
            .map(|rule| rule.code)
            .collect();
        assert_eq!(broken, Vec::<&str>::new(), "patterns that cannot be compiled");
        // And they are all actually loaded, not merely compilable.
        let with_regex = vscan_rules::RULES.iter().filter(|r| r.regex.is_some()).count();
        assert_eq!(COMPILED.len(), with_regex);
    }

    /// A partial nothing includes is not part of the theme.
    ///
    /// Ghost renders routable templates and whatever they pull in, so that is
    /// the set gscan walks for GS040 and the data-path checks. Scanning every
    /// file instead made Vuuut disagree with gscan in both directions on
    /// a real theme: quiet about a missing `{{ghost_head}}`, and reporting
    /// unknown globals out of files gscan never opened.
    #[test]
    fn an_unreachable_partial_is_not_walked() {
        let mut files = good();
        files.push(("partials/orphan.hbs", "{{@nonsense.thing}}"));
        let report = scan(theme(&files).path());
        assert!(
            !codes(&report).contains(&"GS120-NO-UNKNOWN-GLOBALS"),
            "nothing includes this partial, so Ghost never renders it: {:#?}",
            report.findings
        );

        // Included from a routable template, it is walked.
        let mut included = good();
        included.push(("partials/orphan.hbs", "{{@nonsense.thing}}"));
        for file in included.iter_mut().filter(|(name, _)| *name == "index.hbs") {
            file.1 = "{{> orphan}}";
        }
        assert!(codes(&scan(theme(&included).path())).contains(&"GS120-NO-UNKNOWN-GLOBALS"));
    }

    /// And the same rule decides whether `{{ghost_head}}` counts.
    #[test]
    fn ghost_head_in_an_unreachable_partial_does_not_count() {
        let mut files = good();
        for file in files.iter_mut().filter(|(name, _)| *name == "default.hbs") {
            file.1 = "<head></head><body>{{{body}}}</body>";
        }
        files.push(("partials/head.hbs", "{{ghost_head}}{{ghost_foot}}"));
        // Nothing includes `partials/head.hbs`, so Ghost would emit neither.
        let report = scan(theme(&files).path());
        assert!(codes(&report).contains(&"GS040-GH-REQ"));
        assert!(codes(&report).contains(&"GS040-GF-REQ"));

        for file in files.iter_mut().filter(|(name, _)| *name == "default.hbs") {
            file.1 = "<head>{{> head}}</head><body>{{{body}}}</body>";
        }
        let report = scan(theme(&files).path());
        assert!(!codes(&report).contains(&"GS040-GH-REQ"), "reached through the partial");
        assert!(!codes(&report).contains(&"GS040-GF-REQ"));
    }

    /// Vuuut's names for the two helpers satisfy the same rule.
    #[test]
    fn vuuut_head_and_foot_count_as_the_head_and_foot() {
        let mut files = good();
        for file in files.iter_mut().filter(|(name, _)| *name == "default.hbs") {
            file.1 = "<head>{{vuuut_head}}</head><body>{{{body}}}{{vuuut_foot}}</body>";
        }
        let report = scan(theme(&files).path());
        assert!(!codes(&report).contains(&"GS040-GH-REQ"));
        assert!(!codes(&report).contains(&"GS040-GF-REQ"));
    }

    /// Every rule in the generated table is reachable by some check.
    ///
    /// The table is the full 266-rule spec, and a rule nobody applies is a
    /// rule that silently does nothing. This counts the ones a check can
    /// reach — a regex, the package lists, the Koenig table, or a code-driven
    /// check named here — and refuses to let that number quietly fall.
    #[test]
    fn every_rule_in_the_spec_is_applied_by_some_check() {
        // The checks written out by hand, by the code they report.
        const CODE_DRIVEN: &[&str] = &[
            "GS005-TPL-ERR",
            "GS005-NO-INLINE-DYNAMIC-PARTIAL",
            "GS020-INDEX-REQ",
            "GS020-POST-REQ",
            "GS020-DEF-REC",
            "GS030-ASSET-REQ",
            "GS030-ASSET-SYM",
            "GS040-GH-REQ",
            "GS040-GF-REQ",
            "GS051-CUSTOM-FONTS",
            "GS070-VALID-TRANSLATIONS",
            "GS080-NO-EMPTY-TRANSLATIONS",
            "GS090-NO-INVALID-CONDITIONAL-ARGUMENTS",
            "GS090-NO-LIMIT-ALL-IN-GET-HELPER",
            "GS090-NO-LIMIT-OVER-100-IN-GET-HELPER",
            "GS090-NO-PRODUCT-DATA-HELPER",
            "GS090-NO-PRODUCTS-DATA-HELPER",
            "GS090-NO-PRODUCTS-HELPER",
            "GS090-NO-MEMBER-PRODUCTS-DATA-HELPER",
            "GS090-NO-PRICE-DATA-CURRENCY-GLOBAL",
            "GS090-NO-PRICE-DATA-MONTHLY-YEARLY",
            "GS090-NO-UNKNOWN-CUSTOM-THEME-SETTINGS",
            "GS100-NO-UNUSED-CUSTOM-THEME-SETTING",
            "GS110-NO-MISSING-PAGE-BUILDER-USAGE",
            "GS110-NO-UNKNOWN-PAGE-BUILDER-USAGE",
            "GS120-NO-UNKNOWN-GLOBALS",
            "GS130-NO-RECURSIVE-LAYOUT",
        ];
        // What is knowingly not reached, each for a stated reason. These need
        // a real Handlebars scope — which block a path sits inside — rather
        // than the path itself, which is all the mustache scan sees.
        const NEEDS_SCOPE: &[&str] = &[
            // "{{author}} while rendering a post" is the same text as
            // "{{author}} on an author page", which is legitimate.
            "GS090-NO-AUTHOR-HELPER-IN-POST-CONTEXT",
            // Both depend on being inside a `{{#foreach tiers}}` body.
            "GS090-NO-TIER-BENEFIT-AS-OBJECT",
            "GS090-NO-TIER-PRICE-AS-OBJECT",
            // Needs to know the enclosing context to pick which message.
            "GS090-NO-PRICE-DATA-CURRENCY-CONTEXT",
            // Needs the argument tree of an enclosing conditional.
            "GS090-NO-IMG-URL-IN-CONDITIONALS",
            "GS090-NO-UNKNOWN-CUSTOM-THEME-SELECT-VALUE-IN-MATCH",
            // v6 deletes these three from the package check.
            "GS010-PJ-GHOST-API",
            "GS010-PJ-GHOST-API-V01",
            "GS010-PJ-GHOST-API-V2",
        ];

        let mut unreached = Vec::new();
        for rule in vscan_rules::RULES {
            let reached = rule.regex.is_some()
                || rule.code.starts_with("GS050-")
                || PACKAGE_RULES.contains(&rule.code)
                || PACKAGE_CONDITIONAL_RULES.contains(&rule.code)
                || CODE_DRIVEN.contains(&rule.code);
            if !reached && !NEEDS_SCOPE.contains(&rule.code) {
                unreached.push(rule.code);
            }
        }
        assert_eq!(unreached, Vec::<&str>::new(), "rules in the spec that no check applies");
        assert_eq!(vscan_rules::RULES.len(), 266, "the whole v6 spec");
        // Pinned so dropping a check cannot pass by being added to the
        // exemption list without anybody noticing.
        assert_eq!(NEEDS_SCOPE.len(), 9);
    }

    /// The inline form throws and takes the page down; the block form falls
    /// back to its inner content. That difference is why one is fatal.
    #[test]
    fn an_inline_dynamic_partial_is_fatal_but_the_block_form_is_fine() {
        let mut files = good();
        files.push(("dyn.hbs", "{{> (whichPartial)}}"));
        let report = scan(theme(&files).path());
        assert!(codes(&report).contains(&"GS005-NO-INLINE-DYNAMIC-PARTIAL"));
        assert!(report.is_fatal());

        let mut block = good();
        block.push(("dyn.hbs", "{{#> (whichPartial)}}fallback{{/undefined}}"));
        assert!(!codes(&scan(theme(&block).path())).contains(&"GS005-NO-INLINE-DYNAMIC-PARTIAL"));

        // A named partial is not dynamic and is not this rule's business.
        let mut named = good();
        named.push(("dyn.hbs", "{{> card}}"));
        assert!(!codes(&scan(theme(&named).path())).contains(&"GS005-NO-INLINE-DYNAMIC-PARTIAL"));
    }

    #[test]
    fn deprecated_helpers_are_reported_with_upstreams_wording() {
        let mut files = good();
        files.push(("legacy.hbs", "{{twitter_url}}\n{{author.cover}}\n{{@blog.title}}"));
        let report = scan(theme(&files).path());
        let found = codes(&report);
        for expected in ["GS001-DEPR-TWITTER-URL", "GS001-DEPR-AC", "GS001-DEPR-BLOG"] {
            assert!(found.contains(&expected), "{expected} missing from {found:?}");
        }
        let twitter = report.findings.iter().find(|f| f.code == "GS001-DEPR-TWITTER-URL").unwrap();
        // gscan's own sentence, with its HTML flattened.
        assert_eq!(twitter.rule, r#"Replace {{twitter_url}} with {{social_url type="twitter"}}"#);
        assert_eq!(twitter.failures, vec!["legacy.hbs:1: remove or replace {{twitter_url}}"]);
        assert!(!report.is_fatal(), "a deprecation is a warning or error, never fatal");
    }

    /// The one rule that is legitimate in the very file it would flag.
    #[test]
    fn the_author_block_is_allowed_in_author_hbs() {
        let mut files = good();
        files.push(("author.hbs", "{{#author}}{{name}}{{/author}}"));
        assert!(!codes(&scan(theme(&files).path())).contains(&"GS001-DEPR-AUTHBL"));

        let mut elsewhere = good();
        elsewhere.push(("tag.hbs", "{{#author}}{{name}}{{/author}}"));
        assert!(codes(&scan(theme(&elsewhere).path())).contains(&"GS001-DEPR-AUTHBL"));
    }

    /// A v3 theme is warned about a v3 behaviour change; a current theme,
    /// which never saw the old behaviour, is not.
    #[test]
    fn behaviour_change_warnings_follow_the_declared_api_version() {
        let with_api = |api: &str| {
            let mut files = good();
            let package = format!(
                r#"{{"name":"t","version":"1.0.0","keywords":["ghost-theme"],
                     "author":{{"email":"a@b.com"}},
                     "engines":{{"ghost-api":"{api}"}},
                     "config":{{"posts_per_page":5,"card_assets":true}}}}"#
            );
            files.retain(|(name, _)| *name != "package.json");
            files.push(("feach.hbs", "{{#foreach posts}}{{title}}{{/foreach}}"));
            let dir = theme(&files);
            fs::write(dir.path().join("package.json"), package).unwrap();
            codes(&scan(dir.path())).into_iter().map(String::from).collect::<Vec<_>>()
        };
        assert!(with_api("v3").contains(&"GS080-FEACH-POSTS".to_string()));
        assert!(!with_api("v5").contains(&"GS080-FEACH-POSTS".to_string()));
    }

    #[test]
    fn a_layout_that_inherits_itself_is_fatal() {
        let mut files = good();
        for file in files.iter_mut().filter(|(name, _)| *name == "default.hbs") {
            file.1 = "{{!< default}}<head>{{ghost_head}}</head><body>{{{body}}}{{ghost_foot}}</body>";
        }
        let report = scan(theme(&files).path());
        assert!(codes(&report).contains(&"GS130-NO-RECURSIVE-LAYOUT"));
        // Rendering follows the chain, so a cycle recurses until the process
        // dies. Refusing the theme is the only safe answer.
        assert!(report.is_fatal());
    }

    #[test]
    fn a_symlink_in_a_theme_is_refused() {
        let dir = theme(&good());
        #[cfg(unix)]
        std::os::unix::fs::symlink("/etc/hosts", dir.path().join("leak.hbs")).unwrap();
        let report = scan(dir.path());
        assert!(codes(&report).contains(&"GS030-ASSET-SYM"));
        // A theme is untrusted input and a link is a way out of its directory.
        assert!(report.is_fatal());
    }

    #[test]
    fn a_hand_written_asset_path_is_reported_but_a_remote_one_is_not() {
        let mut files = good();
        files.push((
            "a.hbs",
            concat!(
                "<link href=\"/assets/css/screen.css\">\n",
                "<script src=\"https://cdn.example.com/assets/x.js\"></script>\n",
                "<script src=\"//cdn.example.com/assets/y.js\"></script>\n",
                "<link href=\"{{asset \"css/screen.css\"}}\">",
            ),
        ));
        let report = scan(theme(&files).path());
        let finding = report.findings.iter().find(|f| f.code == "GS030-ASSET-REQ").unwrap();
        // Only the local, un-helped path: the other three are either on
        // somebody else's host or already going through {{asset}}.
        assert_eq!(finding.failures, vec!["a.hbs:1: /assets/css/screen.css"]);
    }

    #[test]
    fn unparseable_translations_are_reported_against_their_file() {
        let mut files = good();
        files.push(("locales/en.json", "{ \"broken\": "));
        files.push(("locales/de.json", r#"{"ok": "yes"}"#));
        let report = scan(theme(&files).path());
        let finding = report.findings.iter().find(|f| f.code == "GS070-VALID-TRANSLATIONS").unwrap();
        assert_eq!(finding.failures, vec!["locales/en.json: unable to parse"]);
        // Translations that silently fail to load are worse than none.
        assert!(finding.fatal);
    }

    #[test]
    fn an_undeclared_custom_setting_and_an_unread_one_are_both_reported() {
        let mut files = good();
        files.retain(|(name, _)| *name != "package.json");
        files.push((
            "package.json",
            r#"{
            "name": "t", "version": "1.0.0", "keywords": ["ghost-theme"],
            "author": {"email": "a@b.com"},
            "config": {"posts_per_page": 5, "card_assets": true,
                       "custom": {"declared_and_used": {"type": "text"},
                                  "declared_not_used": {"type": "text"}}}
        }"#,
        ));
        files.push(("custom.hbs", "{{@custom.declared_and_used}} {{@custom.never_declared}}"));
        let report = scan(theme(&files).path());
        let unknown = report.findings.iter().find(|f| f.code == "GS090-NO-UNKNOWN-CUSTOM-THEME-SETTINGS").unwrap();
        assert_eq!(unknown.failures, vec!["custom.hbs:1: @custom.never_declared"]);
        let unused = report.findings.iter().find(|f| f.code == "GS100-NO-UNUSED-CUSTOM-THEME-SETTING").unwrap();
        assert_eq!(unused.failures.len(), 1);
        assert!(unused.failures[0].contains("declared_not_used"));
    }

    #[test]
    fn an_at_path_that_is_not_a_ghost_global_is_reported() {
        let mut files = good();
        // `@index` and friends look exactly like globals and are allowed;
        // `@nonsense` is not.
        files.push(("g.hbs", "{{#foreach posts}}{{@index}}{{/foreach}} {{@nonsense.thing}}"));
        let report = scan(theme(&files).path());
        let finding = report.findings.iter().find(|f| f.code == "GS120-NO-UNKNOWN-GLOBALS").unwrap();
        assert_eq!(finding.failures, vec!["g.hbs:1: @nonsense.thing is not a known global"]);
    }

    #[test]
    fn the_page_builder_setting_must_be_read_and_only_the_known_one_exists() {
        // The baseline reads it, so it is not reported.
        assert!(!codes(&scan(theme(&good()).path())).contains(&"GS110-NO-MISSING-PAGE-BUILDER-USAGE"));

        let mut files = good();
        for file in files.iter_mut().filter(|(name, _)| *name == "page.hbs") {
            file.1 = "{{title}}{{@page.invented_property}}";
        }
        let report = scan(theme(&files).path());
        let found = codes(&report);
        // The editor's toggle would silently do nothing on this theme.
        assert!(found.contains(&"GS110-NO-MISSING-PAGE-BUILDER-USAGE"));
        assert!(found.contains(&"GS110-NO-UNKNOWN-PAGE-BUILDER-USAGE"));
    }

    /// The two package lists together are exactly the GS010 rules the spec
    /// carries, minus the three `ghost-api` rules v6 deletes.
    ///
    /// Without this, a rule added to the generated table would simply never
    /// run, and nothing would say so.
    #[test]
    fn every_package_rule_is_wired_up() {
        let deleted_in_v6 = ["GS010-PJ-GHOST-API", "GS010-PJ-GHOST-API-V01", "GS010-PJ-GHOST-API-V2"];
        let mut from_spec: Vec<&str> = vscan_rules::RULES
            .iter()
            .map(|rule| rule.code)
            .filter(|code| code.starts_with("GS010-"))
            .filter(|code| !deleted_in_v6.contains(code))
            .collect();
        from_spec.sort();
        let mut wired: Vec<&str> = PACKAGE_RULES.to_vec();
        wired.sort();
        assert_eq!(wired, from_spec, "a GS010 rule is in the spec but no check applies it");
    }

    #[test]
    fn semver_accepts_what_ghost_accepts() {
        assert!(is_semver("1.0.0"));
        assert!(is_semver("0.0.1"));
        assert!(is_semver("10.20.30"));
        assert!(is_semver("1.0.0-beta.1"), "pre-release suffixes are valid semver");
        assert!(!is_semver("1.0"));
        assert!(!is_semver("v1.0.0"));
        assert!(!is_semver("1.0.x"));
        assert!(!is_semver(""));
    }

    #[test]
    fn a_template_that_cannot_compile_is_fatal() {
        let mut files = good();
        files.push(("broken.hbs", "{{#foreach posts}}unclosed"));
        let report = scan(theme(&files).path());
        assert!(codes(&report).contains(&"GS005-TPL-ERR"));
        assert!(report.is_fatal());
        let finding = report.findings.iter().find(|f| f.code == "GS005-TPL-ERR").unwrap();
        assert!(finding.failures[0].starts_with("broken.hbs"), "{:?}", finding.failures);
    }

    #[test]
    fn two_arguments_to_if_are_fatal() {
        // Ghost 6 made this fatal because `{{#if a b}}` silently ignores the
        // second argument, so the condition is not what the author wrote.
        let mut files = good();
        files.push(("bad.hbs", "{{#if statusCode 404}}x{{/if}}"));
        let report = scan(theme(&files).path());
        assert!(codes(&report).contains(&"GS090-NO-INVALID-CONDITIONAL-ARGUMENTS"));
        assert!(report.is_fatal());
    }

    #[test]
    fn one_argument_and_hash_arguments_are_fine() {
        let mut files = good();
        files
            .push(("ok.hbs", "{{#if featured}}x{{/if}}\n{{#unless @member}}y{{/unless}}\n{{#if (match a b)}}z{{/if}}"));
        let report = scan(theme(&files).path());
        assert!(!codes(&report).contains(&"GS090-NO-INVALID-CONDITIONAL-ARGUMENTS"), "{:#?}", report.findings);
    }

    #[test]
    fn a_helper_whose_name_starts_with_if_is_not_an_if() {
        let mut files = good();
        // `#iframely a b` is not `#if`, and must not be reported as one.
        files.push(("ok.hbs", "{{#foreach posts}}{{title}}{{/foreach}}"));
        let report = scan(theme(&files).path());
        assert!(!codes(&report).contains(&"GS090-NO-INVALID-CONDITIONAL-ARGUMENTS"));
        assert_eq!(strip_block("#iframely a b", "if"), None);
        assert_eq!(strip_block("#if featured", "if"), Some("featured"));
    }

    #[test]
    fn get_helper_limits_are_reported_against_the_cap() {
        let mut files = good();
        files.push(("list.hbs", "{{#get \"posts\" limit=\"all\"}}a{{/get}}\n{{#get \"tags\" limit=\"500\"}}b{{/get}}\n{{#get \"posts\" limit=\"5\"}}c{{/get}}"));
        let report = scan(theme(&files).path());
        let all = report.findings.iter().find(|f| f.code == "GS090-NO-LIMIT-ALL-IN-GET-HELPER").unwrap();
        assert_eq!(all.failures, vec!["list.hbs:1"]);
        let over = report.findings.iter().find(|f| f.code == "GS090-NO-LIMIT-OVER-100-IN-GET-HELPER").unwrap();
        assert_eq!(over.failures, vec!["list.hbs:2"], "a limit of 5 is fine");
        // Neither stops the theme working; the cap is applied at render time.
        assert!(!report.is_fatal());
    }

    #[test]
    fn a_missing_ghost_head_or_foot_is_a_warning() {
        let mut files = good();
        // By name, not by index: the baseline gains files over time, and an
        // index silently started pointing at a different one.
        for file in files.iter_mut().filter(|(name, _)| *name == "default.hbs") {
            file.1 = "<head></head><body>{{{body}}}</body>";
        }
        let report = scan(theme(&files).path());
        assert!(codes(&report).contains(&"GS040-GH-REQ"));
        assert!(codes(&report).contains(&"GS040-GF-REQ"));
        assert!(!report.is_fatal(), "a site without them renders, just without Portal or SEO tags");
    }

    #[test]
    fn an_empty_translation_helper_is_reported() {
        let mut files = good();
        files.push(("t.hbs", "{{t}}\n{{t \"Subscribe\"}}"));
        let report = scan(theme(&files).path());
        let finding = report.findings.iter().find(|f| f.code == "GS080-NO-EMPTY-TRANSLATIONS").unwrap();
        assert_eq!(finding.failures, vec!["t.hbs:1"], "the one with a string is fine");
    }

    #[test]
    fn a_theme_that_styles_no_cards_and_opts_out_is_told_about_all_of_them() {
        // Only with an explicit `card_assets: false`. Upstream then reports
        // every GS050 rule the theme neither styles nor hands to Ghost.
        let files = vec![
            ("package.json", r#"{"name":"t","version":"1.0.0","config":{"card_assets":false}}"#),
            ("index.hbs", "x"),
            ("post.hbs", "x"),
            ("default.hbs", "{{ghost_head}}{{ghost_foot}}"),
        ];
        let report = scan(theme(&files).path());
        let gs050 = codes(&report).into_iter().filter(|c| c.starts_with("GS050")).count();
        assert_eq!(gs050, koenig_rules().count());
    }

    #[test]
    fn an_unstyled_koenig_card_is_reported_against_its_own_rule() {
        // An explicit opt-out, so the theme is expected to style them itself.
        let mut files = good();
        files[0] = ("package.json", r#"{"name":"t","version":"1.0.0","config":{"card_assets":false}}"#);
        files.retain(|(n, _)| *n != "assets/screen.css");
        files.push(("assets/screen.css", ".kg-width-wide { width: 100% }"));
        let report = scan(theme(&files).path());
        assert!(!codes(&report).contains(&"GS050-CSS-KGWW"), "this one is styled");
        assert!(codes(&report).contains(&"GS050-CSS-KGWF"), "this one is not");
        assert!(codes(&report).contains(&"GS050-CSS-KGGC"), "and the gallery card is not");
    }

    #[test]
    fn opting_into_ghosts_card_assets_skips_the_cards_it_supplies() {
        // Ghost's own Casper sets `card_assets: true` and gscan reports no
        // GS050 findings for it, because Ghost injects that CSS. Reporting
        // them would fail every official theme.
        let mut files = good();
        files[0] = ("package.json", r#"{"name":"t","version":"1.0.0","config":{"card_assets":true}}"#);
        files.retain(|(n, _)| *n != "assets/screen.css");
        files.push(("assets/screen.css", "body { margin: 0 }"));
        let report = scan(theme(&files).path());
        let gs050: Vec<&str> = codes(&report).into_iter().filter(|c| c.starts_with("GS050")).collect();
        // The two untagged rules still apply: they are layout the theme owns.
        assert_eq!(gs050, vec!["GS050-CSS-KGWF", "GS050-CSS-KGWW"], "{gs050:?}");
    }

    #[test]
    fn an_include_list_covers_only_the_cards_it_names() {
        assert!(CardAssets::All.covers(Some("gallery")));
        assert!(!CardAssets::All.covers(None), "untagged rules are never covered");
        assert!(CardAssets::Include(vec!["gallery".into()]).covers(Some("gallery")));
        assert!(!CardAssets::Include(vec!["gallery".into()]).covers(Some("bookmark")));
        // exclude means "Ghost supplies everything but these"
        assert!(!CardAssets::Exclude(vec!["gallery".into()]).covers(Some("gallery")));
        assert!(CardAssets::Exclude(vec!["gallery".into()]).covers(Some("bookmark")));
        assert!(!CardAssets::None.covers(Some("gallery")));
        // Absent config means Ghost supplies them — the Ghost 6 default.
        assert_eq!(read_card_assets(Path::new("/nonexistent")), CardAssets::All);
    }

    #[test]
    fn card_styles_may_live_in_a_template_as_well_as_a_stylesheet() {
        // gscan searches .hbs too, for themes with an inline <style> block.
        let mut files = good();
        // Drop the stylesheet; the same classes live in a template instead.
        files.retain(|(n, _)| *n != "assets/screen.css");
        files.push(("styles.hbs", "<style>.kg-width-wide{width:100%}.kg-width-full{width:100vw}</style>"));
        let report = scan(theme(&files).path());
        assert!(!codes(&report).iter().any(|c| c.starts_with("GS050")), "{:#?}", report.findings);
    }

    #[test]
    fn a_closing_brace_inside_a_string_does_not_end_the_mustache() {
        // `filter="tags:[{{post.tags}}]"` is one call, not two.
        let found = mustaches(r#"{{#get "posts" filter="tags:[{{post.tags}}]"}}"#);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("filter="));
    }

    #[test]
    fn triple_stash_helpers_are_read_too() {
        assert_eq!(mustaches("{{{ghost_head}}}"), vec!["ghost_head"]);
    }

    #[test]
    fn hash_values_are_read_unquoted() {
        assert_eq!(hash_value(r#"#get "posts" limit="all""#, "limit").as_deref(), Some("all"));
        assert_eq!(hash_value("#get \"posts\" limit=5", "limit").as_deref(), Some("5"));
        assert_eq!(hash_value("#get \"posts\"", "limit"), None);
    }

    #[test]
    fn findings_come_back_worst_first() {
        let dir = theme(&[("package.json", "{}")]);
        let report = scan(dir.path());
        let levels: Vec<Level> = report.findings.iter().map(|f| f.level).collect();
        let mut sorted = levels.clone();
        sorted.sort();
        assert_eq!(levels, sorted, "errors before warnings before recommendations");
    }

    /// Generated from gscan 6.6.1; a drift here is a drift from Ghost.
    ///
    /// These were hand-transcribed tables until this batch, including a
    /// 103-entry copy of the Koenig card list sitting in this file beside the
    /// generated one. The counts are still pinned, because the point of
    /// generating them is that they match the real spec, and a regeneration
    /// against a different gscan should be a visible decision.
    #[test]
    fn the_rule_tables_match_the_gscan_spec_they_were_taken_from() {
        assert_eq!(koenig_rules().count(), 103, "GS050-CSS-* rule count");
        assert_eq!(KNOWN_HELPERS.len(), 69, "v6 knownHelpers count");
        assert!(KNOWN_HELPERS.contains(&"social_accounts"), "added in v6");
        assert!(KNOWN_HELPERS.contains(&"foreach"));
        let by_code = |code: &str| koenig_rules().find(|rule| rule.code == code).expect(code);
        // The two untagged rules apply to every theme; the rest are skipped
        // for a theme using Ghost's card assets.
        assert_eq!(by_code("GS050-CSS-KGWW").level, Level::Error);
        assert_eq!(by_code("GS050-CSS-KGWW").card_asset, None);
        assert_eq!(by_code("GS050-CSS-KGCO").level, Level::Warning);
        assert_eq!(by_code("GS050-CSS-KGAUD").card_asset, Some("audio"));
        assert_eq!(
            koenig_rules().filter(|rule| rule.card_asset.is_none()).count(),
            2,
            "only .kg-width-wide and .kg-width-full are untagged"
        );
    }

    /// A throwaway directory that removes itself.
    mod tempdir {
        use std::path::{Path, PathBuf};
        pub struct Dir(PathBuf);
        impl Dir {
            pub fn new() -> Self {
                // A counter, not the clock: macOS time is in microseconds,
                // so two parallel tests could get the same name and remove
                // each other's files.
                static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
                let base = std::env::temp_dir().join(format!(
                    "vscan-test-{}-{}",
                    std::process::id(),
                    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
                ));
                std::fs::create_dir_all(&base).unwrap();
                Dir(base)
            }
            pub fn path(&self) -> &Path {
                &self.0
            }
        }
        impl Drop for Dir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
    }
}
