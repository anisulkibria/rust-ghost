//! Menus beyond Ghost's primary and secondary: Tools → Navigations & Menus.
//!
//! * **Extra menus** — `navigation_extra`, `[{name, slug, items}]`, the same
//!   for every language. A theme draws one with
//!   `{{navigation type="<slug>"}}` (through its own `navigation` partial)
//!   or walks `@site.menus.[<slug>]`. `items` is stored exactly as the
//!   primary menu is: `{label, url, class?, children?}`.
//! * **Shared language menus** — `navigation_locales_shared`, the language
//!   codes that show the default language's primary and secondary menus
//!   rather than their own. Their own stay stored, so switching back loses
//!   nothing.

use serde_json::Value;

/// How many extra menus a site can have.
pub const MAX_EXTRA: usize = 12;

/// Handles a theme already means something else by.
const RESERVED: &[&str] = &["primary", "secondary", "navigation", "secondary_navigation"];

/// One extra menu as stored.
#[derive(Debug, Clone, PartialEq)]
pub struct ExtraMenu {
    pub name: String,
    pub slug: String,
    pub items: Vec<Value>,
}

/// A setting value, whether stored as JSON or as a JSON string.
fn json(v: Option<&Value>) -> Value {
    match v {
        Some(Value::String(raw)) => serde_json::from_str(raw).unwrap_or(Value::Null),
        Some(v) => v.clone(),
        None => Value::Null,
    }
}

/// `navigation_extra` read back; entries without a valid slug are skipped.
pub fn extra_menus(setting: Option<&Value>) -> Vec<ExtraMenu> {
    json(setting)
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|m| {
            let slug = m.get("slug")?.as_str()?.to_string();
            if !is_slug(&slug) {
                return None;
            }
            Some(ExtraMenu {
                name: m.get("name").and_then(|n| n.as_str()).unwrap_or(&slug).to_string(),
                items: m.get("items").and_then(|i| i.as_array()).cloned().unwrap_or_default(),
                slug,
            })
        })
        .take(MAX_EXTRA)
        .collect()
}

/// The stored form of a list of menus.
pub fn extra_to_value(menus: &[ExtraMenu]) -> Value {
    Value::Array(
        menus
            .iter()
            .map(|m| serde_json::json!({ "name": m.name, "slug": m.slug, "items": m.items }))
            .collect(),
    )
}

/// A handle: lowercase letters, digits and single hyphens, 1–40 long, not
/// one of the names the primary and secondary menus go by.
pub fn is_slug(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 40
        && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !s.starts_with('-')
        && !s.ends_with('-')
        && !s.contains("--")
        && !RESERVED.contains(&s)
}

/// A handle made from a name: "Footer — Company" → `footer-company`.
pub fn slugify(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars().flat_map(|c| c.to_lowercase()) {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
        if out.len() >= 40 {
            break;
        }
    }
    let out = out.trim_end_matches('-').to_string();
    if out.is_empty() || RESERVED.contains(&out.as_str()) {
        format!("menu-{}", if out.is_empty() { "1".into() } else { out })
    } else {
        out
    }
}

/// `navigation_locales_shared` read back.
pub fn shared_locales(setting: Option<&Value>) -> Vec<String> {
    json(setting)
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| c.as_str().map(str::to_string))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugs_are_checked_and_made() {
        assert!(is_slug("footer-links"));
        assert!(!is_slug("primary"));
        assert!(!is_slug("Footer"));
        assert!(!is_slug("a--b"));
        assert_eq!(slugify("Footer — Company"), "footer-company");
        assert_eq!(slugify("Secondary"), "menu-secondary");
        assert_eq!(slugify("—"), "menu-1");
    }

    #[test]
    fn extra_menus_read_from_json_or_a_string() {
        let v = serde_json::json!([{"name": "Footer", "slug": "footer", "items": [{"label": "A", "url": "/a/"}]}, {"slug": "Bad Slug"}]);
        let menus = extra_menus(Some(&v));
        assert_eq!(menus.len(), 1);
        assert_eq!(menus[0].items.len(), 1);
        let s = Value::String(v.to_string());
        assert_eq!(extra_menus(Some(&s)), menus);
        assert_eq!(extra_menus(Some(&extra_to_value(&menus))), menus);
        assert_eq!(shared_locales(Some(&serde_json::json!(["de"]))), vec!["de".to_string()]);
    }
}
