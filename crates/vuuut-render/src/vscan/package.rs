//! `package.json` checks (GS010).

use super::*;

// ---------------------------------------------------------------------------
// GS010 — package.json
// ---------------------------------------------------------------------------

/// The GS010 rules a v6 check applies.
///
/// Upstream builds this by merging v1 through v6 and then deleting three
/// `ghost-api` rules by name, because in v6 declaring an API version is itself
/// what gets reported — `GS010-PJ-GHOST-API-PRESENT` — rather than omitting
/// one. That list is spelled out here for the same reason it is spelled out
/// there: it is the check's own logic, not data about a rule.
pub(crate) const PACKAGE_RULES: &[&str] = &[
    "GS010-PJ-REQ",
    "GS010-PJ-PARSE",
    "GS010-PJ-NAME-REQ",
    "GS010-PJ-NAME-LC",
    "GS010-PJ-NAME-HY",
    "GS010-PJ-VERSION-REQ",
    "GS010-PJ-VERSION-SEM",
    "GS010-PJ-AUT-EM-REQ",
    "GS010-PJ-AUT-EM-VAL",
    "GS010-PJ-CONF-PPP",
    "GS010-PJ-KEYWORDS",
    "GS010-PJ-GHOST-API-PRESENT",
    "GS010-PJ-GHOST-CARD-ASSETS-NOT-PRESENT",
    "GS010-PJ-CUST-THEME-TOTAL-SETTINGS",
    "GS010-PJ-CUST-THEME-SETTINGS-CASE",
    "GS010-PJ-CUST-THEME-SETTINGS-TYPE",
    "GS010-PJ-CUST-THEME-SETTINGS-GROUP",
    "GS010-PJ-CUST-THEME-SETTINGS-SELECT-OPTIONS",
    "GS010-PJ-CUST-THEME-SETTINGS-SELECT-DEFAULT",
    "GS010-PJ-CUST-THEME-SETTINGS-BOOLEAN-DEFAULT",
    "GS010-PJ-CUST-THEME-SETTINGS-COLOR-DEFAULT",
    "GS010-PJ-CUST-THEME-SETTINGS-IMAGE-DEFAULT",
    "GS010-PJ-CUST-THEME-SETTINGS-DESCRIPTION-LENGTH",
    // The conditional ones are part of the set, as upstream's `_.extend`
    // puts them there; what differs is where they are left out, below.
    "GS010-PJ-CONF-PPP-INT",
    "GS010-PJ-CUST-THEME-SETTINGS-VISIBILITY-SYNTAX",
    "GS010-PJ-CUST-THEME-SETTINGS-VISIBILITY-VALUE",
];

/// Rules that only make sense once the thing they refine exists.
///
/// Upstream calls these conditional and omits them from the blanket failure
/// when there is no `package.json` at all: "posts_per_page is not an integer"
/// says nothing about a file that is missing, where `GS010-PJ-CONF-PPP`
/// already says the useful thing.
pub(crate) const PACKAGE_CONDITIONAL_RULES: &[&str] = &[
    "GS010-PJ-CONF-PPP-INT",
    "GS010-PJ-CUST-THEME-SETTINGS-VISIBILITY-SYNTAX",
    "GS010-PJ-CUST-THEME-SETTINGS-VISIBILITY-VALUE",
];

/// The rules reported when there is no usable `package.json` to check.
pub(crate) fn unconditional_package_rules() -> impl Iterator<Item = &'static &'static str> {
    PACKAGE_RULES.iter().filter(|code| !PACKAGE_CONDITIONAL_RULES.contains(code))
}

pub(crate) fn check_package_json(theme_dir: &Path, report: &mut Report) {
    let path = theme_dir.join("package.json");
    let Ok(raw) = std::fs::read_to_string(&path) else {
        // No package.json fails every non-conditional rule, as upstream:
        // none of them can be satisfied, and reporting only "it is missing"
        // would understate what the theme has to add.
        for code in unconditional_package_rules() {
            add_rule(report, code, vec!["package.json".into()]);
        }
        return;
    };
    let parsed: serde_json::Value = match serde_json::from_str(&raw) {
        Ok(value) => value,
        Err(error) => {
            // Unparseable is treated the same way, except that the parse
            // failure replaces "it is missing" and carries the reason.
            for code in unconditional_package_rules().filter(|c| ***c != *"GS010-PJ-REQ") {
                let failures = if **code == *"GS010-PJ-PARSE" {
                    vec![format!("package.json: {error}")]
                } else {
                    vec!["package.json".into()]
                };
                add_rule(report, code, failures);
            }
            return;
        }
    };
    check_package_fields(&parsed, report);
}

/// Report a `package.json` rule against the file itself.
pub(crate) fn pj(report: &mut Report, code: &str) {
    add_rule(report, code, vec!["package.json".into()]);
}

pub(crate) fn check_package_fields(package: &serde_json::Value, report: &mut Report) {
    let string = |key: &str| package.get(key).and_then(serde_json::Value::as_str);
    let config = package.get("config");

    match string("name") {
        None => pj(report, "GS010-PJ-NAME-REQ"),
        Some(name) => {
            // The name becomes a directory and a URL segment, so uppercase
            // and spaces are refused rather than quietly normalised.
            if name != name.to_lowercase() {
                pj(report, "GS010-PJ-NAME-LC");
            }
            if !is_hyphenated(name) {
                pj(report, "GS010-PJ-NAME-HY");
            }
        }
    }

    match string("version") {
        None => pj(report, "GS010-PJ-VERSION-REQ"),
        Some(version) => {
            if !is_semver(version) {
                pj(report, "GS010-PJ-VERSION-SEM");
            }
        }
    }

    // `posts_per_page` drives pagination, so it has to be a positive whole
    // number. Upstream reports exactly one of the two: absent, or present and
    // wrong.
    match config.and_then(|c| c.get("posts_per_page")) {
        None | Some(serde_json::Value::Null) => pj(report, "GS010-PJ-CONF-PPP"),
        Some(value) => {
            if !value.as_i64().is_some_and(|n| n >= 1) {
                pj(report, "GS010-PJ-CONF-PPP-INT");
            }
        }
    }

    match package.get("author").and_then(|a| a.get("email")).and_then(serde_json::Value::as_str) {
        None => pj(report, "GS010-PJ-AUT-EM-REQ"),
        Some(email) => {
            if !looks_like_email(email) {
                pj(report, "GS010-PJ-AUT-EM-VAL");
            }
        }
    }

    // Ghost's directory finds themes by this keyword.
    let marked = package
        .get("keywords")
        .and_then(serde_json::Value::as_array)
        .is_some_and(|words| words.iter().any(|w| w.as_str() == Some("ghost-theme")));
    if !marked {
        pj(report, "GS010-PJ-KEYWORDS");
    }

    // In v6 the finding is that an API version is declared at all: the
    // versioned API is gone, so pinning one no longer does anything.
    if package.get("engines").and_then(|e| e.get("ghost-api")).is_some() {
        pj(report, "GS010-PJ-GHOST-API-PRESENT");
    }

    // `card_assets` decides whether Ghost injects its card CSS or the theme
    // supplies it. Saying nothing leaves it ambiguous — and it is the same
    // setting GS050 keys off, which is why a theme is asked to state it.
    let card_assets = config.and_then(|c| c.get("card_assets"));
    let states_card_assets = match card_assets {
        Some(serde_json::Value::Bool(_)) => true,
        Some(serde_json::Value::Array(items)) => !items.is_empty(),
        Some(serde_json::Value::Object(map)) => !map.is_empty(),
        Some(serde_json::Value::String(s)) => !s.is_empty(),
        _ => false,
    };
    if !states_card_assets {
        pj(report, "GS010-PJ-GHOST-CARD-ASSETS-NOT-PRESENT");
    }

    if let Some(custom) = config.and_then(|c| c.get("custom")).and_then(serde_json::Value::as_object) {
        check_custom_settings(custom, report);
    }
}

/// The `config.custom` block: Ghost's theme settings, as declared.
///
/// Each of these is a setting that would otherwise reach the admin's theme
/// settings screen malformed — an unknown type renders no control, a select
/// whose default is not among its options opens with nothing chosen.
pub(crate) fn check_custom_settings(
    custom: &serde_json::Map<String, serde_json::Value>,
    report: &mut Report,
) {
    const TYPES: [&str; 5] = ["select", "boolean", "color", "image", "text"];
    const GROUPS: [&str; 2] = ["post", "homepage"];

    if custom.len() > 20 {
        pj(report, "GS010-PJ-CUST-THEME-TOTAL-SETTINGS");
    }
    if custom.keys().any(|key| !is_snake_case(key)) {
        pj(report, "GS010-PJ-CUST-THEME-SETTINGS-CASE");
    }
    if custom
        .values()
        .any(|entry| !entry.get("type").and_then(serde_json::Value::as_str).is_some_and(|t| TYPES.contains(&t)))
    {
        pj(report, "GS010-PJ-CUST-THEME-SETTINGS-TYPE");
    }
    // `group` is optional, so only a stated one is checked.
    if custom.values().any(|entry| {
        entry.get("group").is_some_and(|g| !g.as_str().is_some_and(|g| GROUPS.contains(&g)))
    }) {
        pj(report, "GS010-PJ-CUST-THEME-SETTINGS-GROUP");
    }

    for entry in custom.values() {
        let default = entry.get("default");
        match entry.get("type").and_then(serde_json::Value::as_str) {
            Some("select") => match entry.get("options").and_then(serde_json::Value::as_array) {
                // One option is not a choice, so upstream wants at least two.
                Some(options) if options.len() >= 2 => {
                    if !options.iter().any(|option| Some(option) == default) {
                        pj(report, "GS010-PJ-CUST-THEME-SETTINGS-SELECT-DEFAULT");
                    }
                }
                _ => pj(report, "GS010-PJ-CUST-THEME-SETTINGS-SELECT-OPTIONS"),
            },
            Some("boolean") => {
                if !matches!(default, Some(serde_json::Value::Bool(_))) {
                    pj(report, "GS010-PJ-CUST-THEME-SETTINGS-BOOLEAN-DEFAULT");
                }
            }
            Some("color") => {
                if !default.and_then(serde_json::Value::as_str).is_some_and(is_hex_colour) {
                    pj(report, "GS010-PJ-CUST-THEME-SETTINGS-COLOR-DEFAULT");
                }
            }
            // An image has nowhere to default to: the theme does not ship the
            // file, so any value here points at something that is not there.
            Some("image") => {
                if default.is_some_and(|d| !d.is_null()) {
                    pj(report, "GS010-PJ-CUST-THEME-SETTINGS-IMAGE-DEFAULT");
                }
            }
            _ => {}
        }

        if entry
            .get("description")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|d| d.chars().count() > 100)
        {
            pj(report, "GS010-PJ-CUST-THEME-SETTINGS-DESCRIPTION-LENGTH");
        }

        // `visibility` is an NQL filter deciding when a setting is shown, and
        // it may only mention other custom settings. A typo here hides a
        // control with no sign of why.
        if let Some(visibility) = entry.get("visibility").and_then(serde_json::Value::as_str) {
            if vuuut_nql::parse(visibility).is_err() {
                pj(report, "GS010-PJ-CUST-THEME-SETTINGS-VISIBILITY-SYNTAX");
            }
            let unknown = referenced_keys(visibility)
                .into_iter()
                .any(|key| !custom.contains_key(&key));
            if unknown {
                pj(report, "GS010-PJ-CUST-THEME-SETTINGS-VISIBILITY-VALUE");
            }
        }
    }
}

/// The setting names an NQL visibility filter mentions — the `key:` parts.
pub(crate) fn referenced_keys(visibility: &str) -> Vec<String> {
    static KEY: Lazy<regex::Regex> =
        Lazy::new(|| regex::Regex::new(r"[a-zA-Z_][a-zA-Z0-9_.]+:").expect("valid pattern"));
    KEY.find_iter(visibility)
        .map(|found| found.as_str().trim_end_matches(':').to_string())
        .collect()
}

/// `major.minor.patch`, each numeric, with an optional pre-release suffix.
pub(crate) fn is_semver(version: &str) -> bool {
    let core = version.split(['-', '+']).next().unwrap_or("");
    let parts: Vec<&str> = core.split('.').collect();
    parts.len() == 3
        && parts.iter().all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
}

/// Upstream's `^([a-z0-9]+-)*[a-z0-9]+$`, case-insensitively — so the
/// lowercase rule and the hyphenation rule stay separate findings.
pub(crate) fn is_hyphenated(name: &str) -> bool {
    !name.is_empty()
        && name.split('-').all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_alphanumeric()))
}

pub(crate) fn is_snake_case(key: &str) -> bool {
    let mut chars = key.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        && key.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

pub(crate) fn is_hex_colour(value: &str) -> bool {
    value.len() == 7
        && value.starts_with('#')
        && value[1..].chars().all(|c| c.is_ascii_hexdigit())
}

/// Enough of an address check to catch the mistakes this rule is for — a
/// missing `@`, a bare domain, a trailing comma — without pretending to
/// implement the spec.
pub(crate) fn looks_like_email(value: &str) -> bool {
    let Some((local, domain)) = value.split_once('@') else { return false };
    !local.is_empty()
        && !value.contains(char::is_whitespace)
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && domain.split('.').all(|part| !part.is_empty())
}
