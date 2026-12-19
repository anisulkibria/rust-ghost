//! What the templates reference (GS090/GS100/GS110/GS120), layout inheritance (GS130) and the template checks.

use super::*;

// ---------------------------------------------------------------------------
// GS090 / GS100 / GS110 / GS120 — what the templates reference
// ---------------------------------------------------------------------------

/// The `@`-globals gscan's scope allows, from its `ghostGlobals` and
/// `dataVars`.
///
/// `setting` is on the list and should not be — upstream says so in a comment
/// and keeps it because one published theme still uses it. Kept here for the
/// same reason: dropping it would report a theme Ghost itself accepts.
pub(crate) const KNOWN_GLOBALS: [&str; 16] = [
    // ghostGlobals
    "site", "member", "setting", "config", "labs", "custom", "page",
    // dataVars — block-local in truth, but indistinguishable from a global
    // without tracking which `{{#foreach}}` we are inside.
    "index", "number", "key", "first", "last", "odd", "even", "rowStart", "rowEnd",
];

/// One `@`-prefixed path a template referenced, and where.
pub(crate) struct DataPath {
    /// The segments after the `@`, so `@custom.my_setting` is `[custom, my_setting]`.
    pub(crate) parts: Vec<String>,
    pub(crate) file: String,
    pub(crate) line: usize,
}

/// Every `@…` path in every template, with its position.
///
/// gscan walks a real Handlebars AST for this. Vuuut reads the mustache
/// bodies it already parses, which reaches the same paths for every form a
/// theme actually writes: the path of a statement (`{{@custom.x}}`), an
/// argument to a block (`{{#if @custom.x}}`), a subexpression
/// (`{{#if (match @custom.x "y")}}`) and a hash value (`{{> card x=@custom.y}}`).
pub(crate) fn data_paths(templates: &[&Template]) -> Vec<DataPath> {
    let mut found = Vec::new();
    for template in templates {
        for (index, line) in template.source.lines().enumerate() {
            for body in mustaches(line) {
                for token in body.split(|c: char| c.is_whitespace() || "()\"'=".contains(c)) {
                    let Some(path) = token.strip_prefix('@') else { continue };
                    // `{{@index}}` and `{{@custom.x}}`; `.[0]` indices are
                    // segments too, as upstream's `parts` has them.
                    let parts: Vec<String> = path
                        .trim_end_matches(['.', '}'])
                        .split('.')
                        .filter(|segment| !segment.is_empty())
                        .map(|segment| segment.trim_matches(['[', ']']).to_string())
                        .collect();
                    if parts.is_empty() {
                        continue;
                    }
                    found.push(DataPath { parts, file: template.name.clone(), line: index + 1 });
                }
            }
        }
    }
    found
}

/// Plain (non-`@`) mustache paths, for the helpers that moved rather than the
/// globals that did.
pub(crate) fn plain_paths(templates: &[&Template]) -> Vec<DataPath> {
    let mut found = Vec::new();
    for template in templates {
        for (index, line) in template.source.lines().enumerate() {
            for body in mustaches(line) {
                let trimmed = body.trim().trim_start_matches(['#', '/', '^', '>', '&']).trim();
                let Some(head) = trimmed.split_whitespace().next() else { continue };
                if head.starts_with('@') || head.starts_with('!') {
                    continue;
                }
                let parts: Vec<String> =
                    head.split('.').filter(|s| !s.is_empty()).map(str::to_string).collect();
                if !parts.is_empty() {
                    found.push(DataPath { parts, file: template.name.clone(), line: index + 1 });
                }
            }
        }
    }
    found
}

/// The checks that are "which paths does this theme mention".
///
/// Four of gscan's checks are the same question asked four ways, so they share
/// one walk: the tiers-era `GS090` renames, the unused-setting report
/// (`GS100`), the page-builder settings (`GS110`) and unknown globals
/// (`GS120`).
pub(crate) fn check_references(
    templates: &[Template],
    reachable: &HashSet<String>,
    package: Option<&serde_json::Value>,
    report: &mut Report,
) {
    // Only what Ghost can actually render: an orphan partial is not part of
    // the theme as far as these four checks are concerned.
    let visited: Vec<&Template> =
        templates.iter().filter(|t| reachable.contains(&t.name)).collect();
    let data = data_paths(&visited);
    let plain = plain_paths(&visited);
    let at = |path: &DataPath| format!("{}:{}", path.file, path.line);

    // --- GS090: the paths that were renamed when products became tiers ----
    let mut renamed: HashMap<&str, Vec<String>> = HashMap::new();
    for path in &data {
        let head = path.parts[0].as_str();
        let second = path.parts.get(1).map(String::as_str);
        let code = match (head, second) {
            ("product", _) => Some("GS090-NO-PRODUCT-DATA-HELPER"),
            ("products", _) => Some("GS090-NO-PRODUCTS-DATA-HELPER"),
            ("member", Some("products")) => Some("GS090-NO-MEMBER-PRODUCTS-DATA-HELPER"),
            ("price", Some("currency")) => Some("GS090-NO-PRICE-DATA-CURRENCY-GLOBAL"),
            ("price", Some("monthly" | "yearly")) => Some("GS090-NO-PRICE-DATA-MONTHLY-YEARLY"),
            _ => None,
        };
        if let Some(code) = code {
            renamed.entry(code).or_default().push(at(path));
        }
    }
    for path in &plain {
        if path.parts[0] == "products" {
            renamed.entry("GS090-NO-PRODUCTS-HELPER").or_default().push(at(path));
        }
    }
    for (code, failures) in renamed {
        add_rule(report, code, failures);
    }

    // --- GS090/GS100: the theme's own declared settings -------------------
    let declared: Vec<String> = package
        .and_then(|p| p.get("config"))
        .and_then(|c| c.get("custom"))
        .and_then(serde_json::Value::as_object)
        .map(|custom| custom.keys().cloned().collect())
        .unwrap_or_default();

    let used: HashSet<&str> = data
        .iter()
        .filter(|path| path.parts[0] == "custom")
        .filter_map(|path| path.parts.get(1).map(String::as_str))
        .collect();

    // A `{{@custom.x}}` the theme never declared renders empty, with nothing
    // in the admin to set it.
    let unknown: Vec<String> = data
        .iter()
        .filter(|path| path.parts[0] == "custom")
        .filter(|path| {
            path.parts.get(1).is_some_and(|name| !declared.contains(name))
        })
        .map(|path| format!("{}: @custom.{}", at(path), path.parts.get(1).cloned().unwrap_or_default()))
        .collect();
    add_rule(report, "GS090-NO-UNKNOWN-CUSTOM-THEME-SETTINGS", unknown);

    // And the reverse: a declared setting no template reads is a control in
    // the admin that changes nothing, which is worse than no control.
    //
    // Only reported for a theme that declares settings at all, as upstream —
    // its `isEnabled` is `!!theme.customSettings`.
    if !declared.is_empty() {
        let unused: Vec<String> = declared
            .iter()
            .filter(|name| !used.contains(name.as_str()))
            .map(|name| format!("package.json: config.custom.{name} is declared but never referenced from a template"))
            .collect();
        add_rule(report, "GS100-NO-UNUSED-CUSTOM-THEME-SETTING", unused);
    }

    // --- GS110: the page-builder settings ---------------------------------
    let page_properties: HashSet<&str> = data
        .iter()
        .filter(|path| path.parts[0] == "page")
        .filter_map(|path| path.parts.get(1).map(String::as_str))
        .collect();

    // Not supporting `{{@page.show_title_and_feature_image}}` means the
    // editor's per-post toggle silently does nothing on this theme.
    let missing: Vec<String> = vscan_rules::PAGE_BUILDER_PROPERTIES
        .iter()
        .filter(|property| !page_properties.contains(**property))
        .map(|property| format!("{}: {{{{@page.{property}}}}} is not used", page_template_ref(templates)))
        .collect();
    add_rule(report, "GS110-NO-MISSING-PAGE-BUILDER-USAGE", missing);

    let unknown_page: Vec<String> = data
        .iter()
        .filter(|path| path.parts[0] == "page")
        .filter(|path| {
            path.parts.len() > 2
                || path
                    .parts
                    .get(1)
                    .is_some_and(|name| !vscan_rules::PAGE_BUILDER_PROPERTIES.contains(&name.as_str()))
        })
        .map(|path| format!("{}: @{}", at(path), path.parts.join(".")))
        .collect();
    add_rule(report, "GS110-NO-UNKNOWN-PAGE-BUILDER-USAGE", unknown_page);

    // --- GS120: globals that are not globals ------------------------------
    let unknown_globals: Vec<String> = data
        .iter()
        .filter(|path| !KNOWN_GLOBALS.contains(&path.parts[0].as_str()))
        .map(|path| format!("{}: @{} is not a known global", at(path), path.parts.join(".")))
        .collect();
    add_rule(report, "GS120-NO-UNKNOWN-GLOBALS", unknown_globals);
}

/// Which template GS110 points at: `page.hbs`, else the first `page-*.hbs`,
/// else `page.hbs` as the name of the file the theme ought to have.
pub(crate) fn page_template_ref(templates: &[Template]) -> String {
    if templates.iter().any(|t| t.name == "page.hbs") {
        return "page.hbs".into();
    }
    templates
        .iter()
        .find(|t| {
            t.name.starts_with("page-") && t.name.ends_with(".hbs") && !t.name.contains('/')
        })
        .map(|t| t.name.clone())
        .unwrap_or_else(|| "page.hbs".into())
}

// ---------------------------------------------------------------------------
// GS130 — layout inheritance
// ---------------------------------------------------------------------------

/// A template must not inherit a layout that leads back to itself.
///
/// Fatal, and for a concrete reason rather than tidiness: rendering follows
/// the chain, so a cycle recurses until the process dies. Catching it at
/// upload is the difference between a refused theme and a site that falls
/// over on its first request.
pub(crate) fn check_layout_recursion(templates: &[Template], report: &mut Report) {
    static LAYOUT: Lazy<regex::Regex> =
        Lazy::new(|| regex::Regex::new(r"\{\{!<\s*([^}\s]+)\s*\}\}").expect("valid pattern"));

    let layout_of: HashMap<&str, String> = templates
        .iter()
        .filter_map(|template| {
            let found = LAYOUT.captures(&template.source)?;
            Some((template.name.as_str(), format!("{}.hbs", found.get(1)?.as_str())))
        })
        .collect();

    let mut failures = Vec::new();
    for template in templates {
        let mut seen = HashSet::new();
        let mut at = template.name.as_str();
        // Walk the chain from this template. Revisiting any file means a
        // cycle, and the template that started the walk is the one reported.
        while let Some(next) = layout_of.get(at) {
            if !seen.insert(at.to_string()) {
                failures.push(template.name.clone());
                break;
            }
            match templates.iter().find(|t| &t.name == next) {
                Some(found) => at = found.name.as_str(),
                None => break,
            }
        }
    }
    failures.sort();
    failures.dedup();
    add_rule(report, "GS130-NO-RECURSIVE-LAYOUT", failures);
}



// ---------------------------------------------------------------------------
// templates
// ---------------------------------------------------------------------------

pub(crate) struct Template {
    /// Path relative to the theme root, for the failure reference.
    pub(crate) name: String,
    pub(crate) source: String,
}

/// The `.hbs` files, from the list already read.
///
/// This used to walk the directory a second time and read every file again.
/// One walk is both faster and the only version that cannot disagree with
/// itself about what the theme contains.
pub(crate) fn templates_from(files: &[ThemeFile]) -> Vec<Template> {
    files
        .iter()
        .filter(|file| file.extension == ".hbs")
        .map(|file| Template { name: file.name.clone(), source: file.content.clone() })
        .collect()
}

/// The templates a check that walks the theme actually reaches.
///
/// gscan does not scan every `.hbs` for these: it starts at the templates
/// Ghost can route to — everything outside `partials/` — and follows
/// `{{> name}}` references from there, recursively. A partial nothing
/// includes is never visited.
///
/// This is not a detail. A theme whose pages are `.html` with a couple of
/// stray `.hbs` partials reaches *nothing*, so gscan reports its
/// `{{ghost_head}}` as missing even though the text is right there in
/// `partials/ghost_head.hbs` — because Ghost would never render that file.
/// Scanning every file instead made Vuuut disagree with gscan in both
/// directions at once: it stayed quiet about the missing `{{ghost_head}}`,
/// and it reported unknown globals out of partials gscan never looked at.
pub(crate) fn reachable_templates(templates: &[Template]) -> HashSet<String> {
    static PARTIAL: Lazy<regex::Regex> = Lazy::new(|| {
        // `{{> name}}`, `{{#> name}}`, and the `{{> "name"}}` quoted form.
        regex::Regex::new(r#"\{\{#?>\s*['"]?([^}\s'"()]+)"#).expect("valid pattern")
    });

    let mut reached: HashSet<String> = HashSet::new();
    let mut queue: Vec<&Template> =
        templates.iter().filter(|t| !t.name.starts_with("partials/")).collect();
    for entry in &queue {
        reached.insert(entry.name.clone());
    }
    while let Some(template) = queue.pop() {
        for found in PARTIAL.captures_iter(&template.source) {
            let Some(name) = found.get(1) else { continue };
            let target = format!("partials/{}.hbs", name.as_str());
            if !reached.insert(target.clone()) {
                continue;
            }
            if let Some(next) = templates.iter().find(|t| t.name == target) {
                queue.push(next);
            }
        }
    }
    reached
}

pub(crate) fn check_templates(templates: &[Template], reachable: &HashSet<String>, report: &mut Report) {
    let mut compile_failures = Vec::new();
    let mut bad_conditionals = Vec::new();
    let mut limit_all = Vec::new();
    let mut limit_over = Vec::new();
    let mut empty_translations = Vec::new();
    let mut inline_dynamic_partials = Vec::new();
    let mut has_head = false;
    let mut has_foot = false;

    for template in templates {
        // GS005 — the template has to compile at all. Through the same
        // preprocessing the renderer applies, or constructs Vuuut
        // rewrites before parsing would be reported as syntax errors.
        let mut hb = handlebars::Handlebars::new();
        let prepared = crate::preprocess::prepare(&template.source);
        if let Err(e) = hb.register_template_string("scan", &prepared) {
            compile_failures.push(format!("{}: {}", template.name, first_line(&e.to_string())));
        }
        // GS040 asks whether *Ghost* will emit these, so an unreachable
        // partial mentioning `{{ghost_head}}` does not count: nothing
        // includes it, so nothing renders it.
        let visited = reachable.contains(&template.name);
        // `{{vuuut_head}}` is the same helper under Vuuut's name.
        if visited && (template.source.contains("ghost_head") || template.source.contains("vuuut_head")) {
            has_head = true;
        }
        if visited && (template.source.contains("ghost_foot") || template.source.contains("vuuut_foot")) {
            has_foot = true;
        }
        for (index, line) in template.source.lines().enumerate() {
            let at = || format!("{}:{}", template.name, index + 1);
            for body in mustaches(line) {
                let trimmed = body.trim();
                // The GS090 rules walk the same reachable set as GS040;
                // GS005 and GS080 below walk every file, as upstream does.
                if visited {
                    if let Some(rest) = strip_block(trimmed, "if").or_else(|| strip_block(trimmed, "unless")) {
                        if argument_count(rest) > 1 {
                            bad_conditionals.push(at());
                        }
                    }
                }
                if visited && strip_block(trimmed, "get").is_some() {
                    if let Some(limit) = hash_value(trimmed, "limit") {
                        if limit.eq_ignore_ascii_case("all") {
                            limit_all.push(at());
                        } else if limit.parse::<i64>().is_ok_and(|n| n > 100) {
                            limit_over.push(at());
                        }
                    }
                }
                // GS005-NO-INLINE-DYNAMIC-PARTIAL: `{{> (whichPartial)}}`.
                //
                // Fatal, and the distinction is the whole point: the inline
                // form throws and takes the page down when the computed
                // partial does not exist, while the block form
                // `{{#> (whichPartial)}}fallback{{/undefined}}` renders its
                // inner content instead. So `#>` is fine and `>` is not.
                if let Some(target) = trimmed.strip_prefix('>') {
                    if target.trim_start().starts_with('(') {
                        inline_dynamic_partials.push(at());
                    }
                }
                // GS080-NO-EMPTY-TRANSLATIONS: `{{t}}` with nothing in it.
                let is_t = trimmed == "t"
                    || (trimmed.starts_with("t ") && argument_count(trimmed[2..].trim()) == 0);
                if is_t {
                    empty_translations.push(at());
                }
            }
        }
    }

    add_rule(report, "GS005-TPL-ERR", compile_failures);
    add_rule(report, "GS090-NO-INVALID-CONDITIONAL-ARGUMENTS", bad_conditionals);
    add_rule(report, "GS090-NO-LIMIT-ALL-IN-GET-HELPER", limit_all);
    add_rule(report, "GS090-NO-LIMIT-OVER-100-IN-GET-HELPER", limit_over);
    add_rule(report, "GS080-NO-EMPTY-TRANSLATIONS", empty_translations);
    add_rule(report, "GS005-NO-INLINE-DYNAMIC-PARTIAL", inline_dynamic_partials);
    // Reported whether or not the theme has templates, as upstream: a
    // directory with no templates is missing these helpers as surely as one
    // with templates that forgot them, and GS020's separate findings about
    // the missing files do not say anything about `{{ghost_head}}`.
    if !has_head {
        add_rule(report, "GS040-GH-REQ", vec!["default.hbs".into()]);
    }
    if !has_foot {
        add_rule(report, "GS040-GF-REQ", vec!["default.hbs".into()]);
    }
}

pub(crate) fn first_line(text: &str) -> String {
    text.lines().next().unwrap_or(text).trim().to_string()
}

/// Every `{{…}}` body on a line, without the braces.
///
/// Quote-aware, because a `}}` inside a string argument does not close the
/// mustache — `filter="tags:[{{post.tags}}]"` is one call, not two.
pub(crate) fn mustaches(line: &str) -> Vec<String> {
    let chars: Vec<char> = line.chars().collect();
    let mut found = Vec::new();
    let mut i = 0;
    while i + 1 < chars.len() {
        if chars[i] != '{' || chars[i + 1] != '{' {
            i += 1;
            continue;
        }
        let mut j = i + 2;
        while j < chars.len() && chars[j] == '{' {
            j += 1;
        }
        let start = j;
        let mut quote: Option<char> = None;
        let mut end = None;
        while j < chars.len() {
            let c = chars[j];
            match quote {
                Some(q) if c == q => quote = None,
                Some(_) => {}
                None if c == '"' || c == '\'' => quote = Some(c),
                None if c == '}' && j + 1 < chars.len() && chars[j + 1] == '}' => {
                    end = Some(j);
                    break;
                }
                None => {}
            }
            j += 1;
        }
        match end {
            Some(stop) => {
                let body: String = chars[start..stop].iter().collect();
                found.push(body.trim_end_matches('}').to_string());
                i = stop + 2;
            }
            None => break,
        }
    }
    found
}

/// `{{#if foo}}` → `Some("foo")`, for the named block helper only.
pub(crate) fn strip_block<'a>(body: &'a str, helper: &str) -> Option<&'a str> {
    let rest = body.strip_prefix('#')?.trim_start().strip_prefix(helper)?;
    // `#iframe` must not match `#if`.
    if rest.starts_with(|c: char| c.is_alphanumeric() || c == '_' || c == '-') {
        return None;
    }
    Some(rest.trim())
}

/// Positional arguments in a helper call, ignoring `key=value` hash pairs.
pub(crate) fn argument_count(args: &str) -> usize {
    split_args(args)
        .iter()
        .filter(|a| a.starts_with('(') || !a.contains('='))
        .count()
}

/// Split on whitespace, keeping quoted strings and `(subexpressions)` whole.
pub(crate) fn split_args(args: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut depth = 0usize;
    for c in args.chars() {
        match quote {
            Some(q) => {
                current.push(c);
                if c == q {
                    quote = None;
                }
            }
            None => match c {
                '"' | '\'' => {
                    quote = Some(c);
                    current.push(c);
                }
                '(' => {
                    depth += 1;
                    current.push(c);
                }
                ')' => {
                    depth = depth.saturating_sub(1);
                    current.push(c);
                }
                c if c.is_whitespace() && depth == 0 => {
                    if !current.is_empty() {
                        out.push(std::mem::take(&mut current));
                    }
                }
                c => current.push(c),
            },
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

/// The value of a `key=value` hash argument, unquoted.
pub(crate) fn hash_value(body: &str, key: &str) -> Option<String> {
    let prefix = format!("{key}=");
    split_args(body)
        .into_iter()
        .find_map(|arg| arg.strip_prefix(&prefix).map(|v| v.trim_matches(['"', '\'']).to_string()))
}
