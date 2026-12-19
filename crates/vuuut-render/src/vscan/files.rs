//! Checks over the theme's files: the regex rule catalogue (GS001/GS060/GS080), assets (GS030), translations (GS070), custom fonts (GS051), required templates (GS020) and Koenig card styles (GS050).

use super::*;

// ---------------------------------------------------------------------------
// GS001 / GS060 / GS080 — the regex-driven catalogue
// ---------------------------------------------------------------------------

/// The rules this pass owns, and one DFA that answers "which of these appear
/// in this text" in a single scan.
///
/// The obvious loop — every rule against every file — was measured at 33–47 ms
/// per theme, and the themes screen scans every installed theme on each
/// render, so ten themes meant nearly half a second of regex. A `RegexSet`
/// compiles all 160-odd patterns into one automaton and reports which matched
/// after one pass over the text; only those few then get an individual search
/// for the line number. Same answers, one scan instead of 160.
pub(crate) struct RuleSet {
    pub(crate) set: regex::RegexSet,
    pub(crate) rules: Vec<&'static Rule>,
}

pub(crate) static CATALOGUE: Lazy<RuleSet> = Lazy::new(|| {
    let rules: Vec<&Rule> = vscan_rules::RULES
        .iter()
        // GS050 is the Koenig stylesheet check, which has its own pass: it
        // searches one concatenated haystack and honours `card_assets`.
        .filter(|rule| !rule.code.starts_with("GS050-"))
        .filter(|rule| rule.regex.is_some() && COMPILED.contains_key(rule.code))
        .collect();
    let set = regex::RegexSet::new(rules.iter().map(|rule| rule.regex.expect("filtered")))
        .expect("every pattern compiled individually above");
    RuleSet { set, rules }
});

/// Apply every table rule that is a pattern over a file's text.
///
/// This is gscan's `001-deprecations`, `060-js-api-usage` and
/// `080-helper-usage` in one pass, because all three are the same operation:
/// a regex, a set of extensions, and a message.
pub(crate) fn check_rules(files: &[ThemeFile], package: Option<&serde_json::Value>, report: &mut Report) {
    let api = target_api(package);
    let catalogue = &*CATALOGUE;
    let mut failures: HashMap<&'static str, Vec<String>> = HashMap::new();

    for file in files {
        // Nothing in this catalogue looks at any other kind of file, so the
        // DFA is not run over images or fonts.
        if !matches!(file.extension.as_str(), ".hbs" | ".css" | ".js") {
            continue;
        }
        for index in catalogue.set.matches(&file.content) {
            let rule = catalogue.rules[index];
            if !rule_covers(rule, file) {
                continue;
            }
            // A behaviour-change warning aimed at v3 themes says nothing
            // useful to a v5 theme, which never saw the old behaviour.
            if rule.valid_in_api.is_some_and(|allowed| !allowed.contains(&api.as_str())) {
                continue;
            }
            let pattern = &COMPILED[rule.code];
            let into = failures.entry(rule.code).or_default();
            if rule.css {
                // Upstream reports each matched declaration in a stylesheet,
                // not just the file, because one stylesheet can carry many.
                for found in pattern.find_iter(&file.content) {
                    into.push(format!("{}: {}", file.name, found.as_str().trim()));
                }
            } else if let Some(line) = first_matching_line(pattern, &file.content) {
                into.push(match rule.helper {
                    Some(helper) => format!("{}:{line}: remove or replace {helper}", file.name),
                    None => format!("{}:{line}", file.name),
                });
            }
        }
    }

    // Reported in the catalogue's order rather than the order files happened
    // to be read, so two scans of one theme give the same report.
    for rule in &catalogue.rules {
        if let Some(found) = failures.remove(rule.code) {
            add_rule(report, rule.code, found);
        }
    }
}

/// Whether a rule looks at this file at all.
pub(crate) fn rule_covers(rule: &Rule, file: &ThemeFile) -> bool {
    // The one rule that is legitimate in the very template it would flag:
    // `{{author.<x>}}` is a deprecation everywhere except `author.hbs`, where
    // the author *is* the context.
    if rule.not_valid_in.is_some_and(|only| only == file.name) {
        return false;
    }
    if rule.css {
        return file.extension == ".css";
    }
    match rule.code {
        // The removed v0.1 JS API could be called from either.
        "GS060-JS-GUA" => matches!(file.extension.as_str(), ".js" | ".hbs"),
        _ => file.extension == ".hbs",
    }
}

/// The 1-based line of the first match, so a finding points somewhere.
///
/// Upstream reports the file alone. A line is strictly more use to whoever has
/// to fix it, and costs one scan of text already in memory.
pub(crate) fn first_matching_line(pattern: &regex::Regex, content: &str) -> Option<usize> {
    let found = pattern.find(content)?;
    Some(content[..found.start()].lines().count().max(1))
}

// ---------------------------------------------------------------------------
// GS030 — assets
// ---------------------------------------------------------------------------

/// Local assets must go through `{{asset}}`, and symlinks are refused.
///
/// The `{{asset}}` rule is one of the two whose upstream regex uses a negative
/// lookahead — "an `/assets/` path that is *not* already absolute" — so the
/// absolute case is excluded here instead. The reason for the rule is cache
/// busting: `{{asset}}` appends the theme's hash, and a hand-written path is
/// served stale after an update.
pub(crate) fn check_assets(files: &[ThemeFile], theme_dir: &Path, report: &mut Report) {
    static ASSET_PATH: Lazy<regex::Regex> = Lazy::new(|| {
        regex::Regex::new(r#"(?:src|href)=['"]([^'"]*?/assets/[^'"]*?)['"]"#).expect("valid pattern")
    });
    let mut unhelped = Vec::new();
    for file in files.iter().filter(|f| f.extension == ".hbs") {
        for found in ASSET_PATH.captures_iter(&file.content) {
            let path = found.get(1).map_or("", |m| m.as_str());
            // Someone else's CDN is not this theme's asset to version.
            if path.starts_with("http://") || path.starts_with("https://") || path.starts_with("//") {
                continue;
            }
            let line = file.content[..found.get(0).expect("whole match").start()].lines().count().max(1);
            unhelped.push(format!("{}:{line}: {path}", file.name));
        }
    }
    add_rule(report, "GS030-ASSET-REQ", unhelped);

    // Upstream refuses symlinks outright, and fatally: a theme is untrusted
    // input, and a link is a way to read a file outside the theme directory.
    let mut links: Vec<String> = files.iter().filter(|f| f.symlink).map(|f| f.name.clone()).collect();
    // Directory symlinks are not in the file list — `collect_files` does not
    // descend them — so they are looked for separately rather than silently
    // allowed.
    links.extend(symlinked_dirs(theme_dir));
    links.sort();
    links.dedup();
    add_rule(report, "GS030-ASSET-SYM", links);
}

pub(crate) fn symlinked_dirs(theme_dir: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let mut stack = vec![theme_dir.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') || name == "node_modules" {
                continue;
            }
            let is_link = entry.file_type().is_ok_and(|kind| kind.is_symlink());
            if is_link && path.is_dir() {
                found.push(
                    path.strip_prefix(theme_dir)
                        .map(|p| p.to_string_lossy().replace('\\', "/"))
                        .unwrap_or(name),
                );
            } else if path.is_dir() && !is_link {
                stack.push(path);
            }
        }
    }
    found
}

// ---------------------------------------------------------------------------
// GS070 — translations
// ---------------------------------------------------------------------------

/// Every `locales/*.json` has to parse, or its translations silently vanish.
pub(crate) fn check_translations(files: &[ThemeFile], report: &mut Report) {
    let failures = files
        .iter()
        .filter(|file| {
            file.extension == ".json" && (file.name.starts_with("locales/") || file.name.contains("/locales/"))
        })
        .filter(|file| serde_json::from_str::<serde_json::Value>(&file.content).is_err())
        .map(|file| format!("{}: unable to parse", file.name))
        .collect();
    add_rule(report, "GS070-VALID-TRANSLATIONS", failures);
}

// ---------------------------------------------------------------------------
// GS051 — custom fonts
// ---------------------------------------------------------------------------

/// The inverse of every other rule: this one fires when something is *absent*.
///
/// A theme supports Ghost 6's font settings by consuming both
/// `--gh-font-heading` and `--gh-font-body`; one without the other is a theme
/// where changing the font in the admin half works. Upstream expresses "both
/// present" as two conjunctive lookaheads, which Rust's `regex` does not do,
/// so it is two `contains` calls.
pub(crate) fn check_custom_fonts(files: &[ThemeFile], report: &mut Report) {
    let supports = files
        .iter()
        .filter(|file| matches!(file.extension.as_str(), ".css" | ".hbs"))
        .any(|file| {
            file.content.contains("--gh-font-heading") && file.content.contains("--gh-font-body")
        });
    if !supports {
        add_rule(report, "GS051-CUSTOM-FONTS", vec!["styles".into()]);
    }
}


// ---------------------------------------------------------------------------
// GS020 — required templates
// ---------------------------------------------------------------------------

pub(crate) fn check_structure(theme_dir: &Path, report: &mut Report) {
    // Both are fatal upstream: Ghost cannot serve a site without them.
    for (code, file) in [("GS020-INDEX-REQ", "index.hbs"), ("GS020-POST-REQ", "post.hbs")] {
        if !theme_dir.join(file).exists() {
            add_rule(report, code, vec![file.to_string()]);
        }
    }
    if !theme_dir.join("default.hbs").exists() {
        add_rule(report, "GS020-DEF-REC", vec!["default.hbs".into()]);
    }
}


// ---------------------------------------------------------------------------
// GS050 — Koenig card styles
// ---------------------------------------------------------------------------

/// The GS050 Koenig card rules, from the generated table.
pub(crate) fn koenig_rules() -> impl Iterator<Item = &'static Rule> {
    vscan_rules::RULES.iter().filter(|rule| rule.code.starts_with("GS050-"))
}

pub(crate) fn check_koenig_css(theme_dir: &Path, report: &mut Report) {
    // A theme that opts into Ghost's card assets is not expected to style the
    // cards itself — Ghost injects that CSS. Upstream skips every tagged rule
    // in that case, which is why Ghost's own Casper reports none of these.
    let card_assets = read_card_assets(theme_dir);

    // gscan searches `.css` **and** `.hbs`: a theme may carry its card styles
    // in an inline <style> block, and that counts.
    let mut haystack = String::new();
    let mut stack = vec![theme_dir.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') || name == "node_modules" {
                continue;
            }
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            if matches!(path.extension().and_then(|e| e.to_str()), Some("css") | Some("hbs")) {
                if let Ok(text) = std::fs::read_to_string(&path) {
                    haystack.push_str(&text);
                    haystack.push('\n');
                }
            }
        }
    }
    // The class list, its levels and its `cardAsset` tags all come from the
    // generated table now. They used to be a second, hand-transcribed copy of
    // the same 103 rules living in this file — the exact duplication the
    // generator exists to remove.
    for rule in koenig_rules() {
        let Some(class) = rule.class_name else { continue };
        if card_assets.covers(rule.card_asset) {
            continue;
        }
        // Upstream's rule regexes are plain `/\.kg-foo/g` searches with no
        // word boundary, so a longer class containing this one satisfies it.
        // Matched the same way deliberately: a theme gscan passes must pass
        // here, and being stricter than Ghost would report faults that are
        // not faults.
        if haystack.contains(class) {
            continue;
        }
        add_rule(report, rule.code, vec!["styles".into()]);
    }
}

/// A theme's `config.card_assets`, which decides whose job the card CSS is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CardAssets {
    /// No opt-in: the theme styles every card itself.
    None,
    /// `true` — Ghost supplies every card's CSS.
    All,
    /// `{"include": [...]}` — Ghost supplies these.
    Include(Vec<String>),
    /// `{"exclude": [...]}` — Ghost supplies everything but these.
    Exclude(Vec<String>),
}

impl CardAssets {
    /// Is this card's CSS Ghost's responsibility rather than the theme's?
    pub(crate) fn covers(&self, card: Option<&str>) -> bool {
        // The two untagged rules are never covered: width-wide and width-full
        // are layout the theme owns whatever Ghost injects.
        let Some(card) = card else { return false };
        match self {
            CardAssets::None => false,
            CardAssets::All => true,
            CardAssets::Include(list) => list.iter().any(|c| c == card),
            // Include takes priority upstream; exclude means "all but these".
            CardAssets::Exclude(list) => !list.iter().any(|c| c == card),
        }
    }
}

pub(crate) fn read_card_assets(theme_dir: &Path) -> CardAssets {
    // Ghost 6's default theme config is `{posts_per_page: 5, card_assets: true}`
    // and a theme's own `config` merges *over* it (gscan's
    // `utils/package-json.js`). So card assets are on unless the theme turns
    // them off — which is why a theme that says nothing about them, like
    // Flux, reports no GS050 findings in Ghost. Defaulting the other way
    // reported a hundred faults against every theme that had none.
    let Ok(raw) = std::fs::read_to_string(theme_dir.join("package.json")) else {
        return CardAssets::All;
    };
    let Ok(pkg) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return CardAssets::All;
    };
    let Some(value) = pkg.pointer("/config/card_assets") else { return CardAssets::All };
    if value == &serde_json::Value::Bool(false) {
        // An explicit opt-out: the theme styles every card itself.
        return CardAssets::None;
    }
    if value == &serde_json::Value::Bool(true) {
        return CardAssets::All;
    }
    let list = |key: &str| -> Option<Vec<String>> {
        let items = value.get(key)?.as_array()?;
        Some(items.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
    };
    // Upstream gives `include` priority over `exclude`.
    if let Some(include) = list("include") {
        return CardAssets::Include(include);
    }
    if let Some(exclude) = list("exclude") {
        return CardAssets::Exclude(exclude);
    }
    CardAssets::None
}
