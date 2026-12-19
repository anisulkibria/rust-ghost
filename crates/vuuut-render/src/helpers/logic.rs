//! `{{#is}}`, `{{#has}}`, `{{#match}}` and the comparisons behind them.

use super::*;

// ---------------------------------------------------------------------------
// is / has / match
// ---------------------------------------------------------------------------

pub struct Is;
impl HelperDef for Is {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let ctx_list = root_get(rc, ctx, "context");
        let current: Vec<&str> = ctx_list
            .as_array()
            .map(|a| a.iter().filter_map(|c| c.as_str()).collect())
            .unwrap_or_default();

        // `{{#is "index, paged"}}` — one string holding a comma-separated list
        let mut matched = false;
        for p in h.params() {
            let Some(expr) = p.value().as_str() else {
                tracing::warn!("invalid or no attribute given to is helper");
                continue;
            };
            if expr.split(',').map(str::trim).any(|c| current.contains(&c)) {
                matched = true;
                break;
            }
        }
        if matched {
            if let Some(t) = h.template() {
                t.render(r, ctx, rc, out)?;
            }
        } else if let Some(t) = h.inverse() {
            t.render(r, ctx, rc, out)?;
        }
        Ok(())
    }
}

pub struct Has;
impl HelperDef for Has {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let this = current_value(rc, ctx);
        // Ghost only reads these attributes; anything else is ignored
        const VALID_ATTRS: &[&str] =
            &["tag", "author", "slug", "visibility", "id", "number", "index", "any", "all"];

        let attrs: Vec<(&str, String)> = h
            .hash()
            .iter()
            .filter(|(k, _)| VALID_ATTRS.contains(&k.to_string().as_str()))
            .filter_map(|(k, v)| v.value().as_str().map(|s| (*k, s.to_string())))
            .collect();

        if attrs.is_empty() {
            tracing::warn!("invalid or no attribute given to has helper");
            return Ok(());
        }

        // any one attribute matching is enough
        let matched = attrs.iter().any(|(key, expr)| match *key {
            "tag" => resource_list_matches(&this, "tags", expr, false),
            "author" => resource_list_matches(&this, "authors", expr, true),
            "number" => block_local(rc, "number").is_some_and(|n| integer_matches(expr, n)),
            "index" => block_local(rc, "index").is_some_and(|n| integer_matches(expr, n)),
            "visibility" => string_matches_ci(expr, this.get("visibility")),
            "slug" => string_matches_ci(expr, this.get("slug")),
            "id" => string_matches_ci(expr, this.get("id")),
            "any" => property_list(expr, &this, rc, ctx).iter().any(|p| *p),
            "all" => {
                let checks = property_list(expr, &this, rc, ctx);
                !checks.is_empty() && checks.iter().all(|p| *p)
            }
            _ => false,
        });

        if matched {
            if let Some(t) = h.template() {
                t.render(r, ctx, rc, out)?;
            }
        } else if let Some(t) = h.inverse() {
            t.render(r, ctx, rc, out)?;
        }
        Ok(())
    }
}

/// `tag="a, b"` / `author="count:>2"`. Tags are matched by name as an
/// anchored case-insensitive pattern; authors by lower-cased name.
pub(crate) fn resource_list_matches(this: &Value, field: &str, expr: &str, authors: bool) -> bool {
    let items = this.get(field).and_then(|f| f.as_array());
    if expr.contains("count:") {
        let Some(items) = items else { return false };
        return count_matches(expr, items.len() as i64);
    }
    let names: Vec<String> = items
        .map(|a| {
            a.iter()
                .filter_map(|t| t.get("name").and_then(|n| n.as_str()))
                .map(|n| n.to_lowercase())
                .collect()
        })
        .unwrap_or_default();
    let _ = authors;
    expr.split(',')
        .map(|v| v.trim().to_lowercase())
        .any(|wanted| names.iter().any(|n| *n == wanted))
}

/// `count:3`, `count:>3`, `count:<3`.
pub(crate) fn count_matches(expr: &str, actual: i64) -> bool {
    let Some(rest) = expr.split("count:").nth(1) else { return false };
    let rest = rest.trim();
    if let Some(n) = rest.strip_prefix('>') {
        n.trim().parse::<i64>().map(|n| n < actual).unwrap_or(false)
    } else if let Some(n) = rest.strip_prefix('<') {
        n.trim().parse::<i64>().map(|n| n > actual).unwrap_or(false)
    } else {
        rest.parse::<i64>().map(|n| n == actual).unwrap_or(false)
    }
}

/// `number="nth:3"` is "every third", not "the third"; a plain list is an
/// exact match on any of its values.
pub(crate) fn integer_matches(expr: &str, value: i64) -> bool {
    if let Some(nth) = expr.strip_prefix("nth:") {
        return match nth.trim().parse::<i64>() {
            Ok(n) if n != 0 => value % n == 0,
            _ => false,
        };
    }
    expr.split(',').filter_map(|v| v.trim().parse::<i64>().ok()).any(|v| v == value)
}

pub(crate) fn string_matches_ci(expr: &str, actual: Option<&Value>) -> bool {
    let Some(actual) = actual.and_then(|v| v.as_str()).filter(|s| !s.is_empty()) else {
        return false;
    };
    !expr.is_empty() && expr.eq_ignore_ascii_case(actual)
}

/// `any="a, b"` / `all="a, @site.logo"` — each entry is a property that must
/// be present and non-empty, on the current scope or (with `@`) on the root.
pub(crate) fn property_list(expr: &str, this: &Value, rc: &RenderContext<'_, '_>, ctx: &Context) -> Vec<bool> {
    expr.split(',')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .map(|prop| {
            let value = match prop.strip_prefix('@') {
                // only site/config/labs are reachable this way in Ghost.
                // Preprocessing has already rewritten `@site` to `@root.site`
                // inside the tag, so strip that back off before re-rooting.
                Some(path) => root_get(rc, ctx, path.strip_prefix("root.").unwrap_or(path)),
                None => walk_path(this, prop),
            };
            !is_empty_value(&value)
        })
        .collect()
}

/// lodash `_.get` over a dotted path.
pub(crate) fn walk_path(v: &Value, path: &str) -> Value {
    let mut cur = v;
    for seg in path.split('.').filter(|s| !s.is_empty()) {
        cur = match cur.get(seg) {
            Some(next) => next,
            None => return Value::Null,
        };
    }
    cur.clone()
}

/// lodash `_.isEmpty` as `{{#has any=…}}` relies on it: numbers and booleans
/// are always "empty" to lodash, strings/arrays/objects only when they have
/// no entries.
pub(crate) fn is_empty_value(v: &Value) -> bool {
    match v {
        Value::Null => true,
        Value::Bool(_) | Value::Number(_) => true,
        Value::String(s) => s.is_empty(),
        Value::Array(a) => a.is_empty(),
        Value::Object(m) => m.is_empty(),
    }
}

/// Read a loop variable (`@index`, `@number`) from the innermost block.
pub(crate) fn block_local(rc: &RenderContext<'_, '_>, name: &str) -> Option<i64> {
    rc.block().and_then(|b| b.get_local_var(name)).and_then(|v| v.as_i64())
}

pub(crate) fn value_to_plain(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        _ => String::new(),
    }
}

/// `{{#match a b}}` (equality), `{{#match a "op" b}}` (explicit operator) or
/// `{{#match a}}` (truthiness, like `{{#if}}`). Also usable inline, where it
/// renders "true"/"false".
pub struct Match;

impl Match {
    fn evaluate(h: &Helper<'_>) -> Option<bool> {
        let params = h.params();
        Some(match params.len() {
            0 => {
                tracing::warn!("invalid or no attribute given to match helper");
                return None;
            }
            1 => is_truthy(params[0].value(), hash_flag(h, "includeZero")),
            2 => compare(params[0].value(), "=", params[1].value()),
            3 => compare(
                params[0].value(),
                params[1].value().as_str().unwrap_or("="),
                params[2].value(),
            ),
            _ => {
                tracing::warn!("invalid or no attribute given to match helper");
                return None;
            }
        })
    }
}

impl HelperDef for Match {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let Some(matched) = Self::evaluate(h) else {
            return Ok(());
        };
        // inline use renders the outcome itself
        if h.template().is_none() && h.inverse().is_none() {
            return write_out(rc, out, if matched { "true" } else { "false" }, false);
        }
        if matched {
            if let Some(t) = h.template() {
                t.render(r, ctx, rc, out)?;
            }
        } else if let Some(t) = h.inverse() {
            t.render(r, ctx, rc, out)?;
        }
        Ok(())
    }
}

/// `{{#if}}`-style truthiness: null/false/""/0/[] are falsey, with 0 opt-in
/// via `includeZero`.
pub(crate) fn is_truthy(v: &Value, include_zero: bool) -> bool {
    match v {
        Value::Null | Value::Bool(false) => false,
        Value::Bool(true) => true,
        Value::String(s) => !s.is_empty(),
        Value::Number(n) => include_zero || n.as_f64().is_some_and(|f| f != 0.0),
        Value::Array(a) => !a.is_empty(),
        Value::Object(_) => true,
    }
}

/// The operators `{{#match}}` understands. Comparisons are type-aware:
/// numbers compare numerically, everything else as JS would.
pub(crate) fn compare(a: &Value, op: &str, b: &Value) -> bool {
    let ord = json_cmp(a, b);
    match op {
        "!=" => !json_eq(a, b),
        "<" => ord == Some(std::cmp::Ordering::Less),
        ">" => ord == Some(std::cmp::Ordering::Greater),
        "<=" => matches!(ord, Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal)),
        ">=" => matches!(ord, Some(std::cmp::Ordering::Greater | std::cmp::Ordering::Equal)),
        "~" => match (a.as_str(), b.as_str()) {
            (Some(x), Some(y)) => x.contains(y),
            _ => false,
        },
        "~^" => match (a.as_str(), b.as_str()) {
            (Some(x), Some(y)) => x.starts_with(y),
            _ => false,
        },
        "~$" => match (a.as_str(), b.as_str()) {
            (Some(x), Some(y)) => x.ends_with(y),
            _ => false,
        },
        _ => json_eq(a, b),
    }
}

/// JavaScript's `===`, which is case- and type-sensitive.
pub(crate) fn json_eq(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        _ => a == b,
    }
}

/// `None` when the values are not orderable against each other, which is
/// how JS relational operators behave with NaN.
pub(crate) fn json_cmp(a: &Value, b: &Value) -> Option<std::cmp::Ordering> {
    if let (Some(x), Some(y)) = (a.as_f64(), b.as_f64()) {
        return x.partial_cmp(&y);
    }
    match (a, b) {
        (Value::String(x), Value::String(y)) => Some(x.cmp(y)),
        _ => None,
    }
}
