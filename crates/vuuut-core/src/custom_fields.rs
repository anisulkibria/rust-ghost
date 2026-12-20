//! Tools → Custom fields: the rules.
//!
//! A site that needs a little more than a title and a body — a recipe's
//! cooking time, a review's score, an event's date — does not need a new
//! content type. It needs a few named values on the posts and pages it
//! already has. That is what this is: **field groups**, each a list of
//! **fields**, shown in the editor for posts, pages or both (optionally only
//! for posts carrying one tag), and stored on the post itself as one JSON
//! object in `posts.custom_fields`.
//!
//! Themes read them as `{{fields.<key>}}` in any post context — the post
//! page, `{{#foreach posts}}`, `{{#get}}` — and the Content API returns them
//! as `fields`. Values are typed by their field: a number is a number, a
//! switch is a boolean, a list is an array of strings, everything else is a
//! string. A key with no value is absent, so `{{#if fields.x}}` is the test
//! a theme writes.
//!
//! This module is pure. It owns what a key may be, what a field definition
//! may say, and what a value from the editor's form becomes — the three
//! places a forged form could otherwise put something a theme would trust.
//! Values for keys that are not (or no longer) defined are kept untouched:
//! deleting a field and adding it back must not lose anybody's writing.

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

/// A field's key: what a theme writes after `fields.`.
pub const MAX_KEY: usize = 40;
pub const MAX_LABEL: usize = 80;
pub const MAX_HELP: usize = 240;
pub const MAX_FIELDS: usize = 40;
pub const MAX_OPTIONS: usize = 50;
pub const MAX_TEXT: usize = 500;
pub const MAX_LONG_TEXT: usize = 10_000;
pub const MAX_LIST_ITEMS: usize = 100;
pub const MAX_LIST_ITEM: usize = 300;

/// The kinds of field there are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum FieldType {
    #[default]
    Text,
    Textarea,
    Number,
    Url,
    Email,
    Date,
    Select,
    Toggle,
    Color,
    Image,
    /// One item per line, stored as an array of strings.
    List,
}

impl FieldType {
    pub const ALL: [FieldType; 11] = [
        FieldType::Text,
        FieldType::Textarea,
        FieldType::Number,
        FieldType::Select,
        FieldType::Toggle,
        FieldType::List,
        FieldType::Date,
        FieldType::Url,
        FieldType::Email,
        FieldType::Image,
        FieldType::Color,
    ];

    pub fn key(self) -> &'static str {
        match self {
            FieldType::Text => "text",
            FieldType::Textarea => "textarea",
            FieldType::Number => "number",
            FieldType::Url => "url",
            FieldType::Email => "email",
            FieldType::Date => "date",
            FieldType::Select => "select",
            FieldType::Toggle => "toggle",
            FieldType::Color => "color",
            FieldType::Image => "image",
            FieldType::List => "list",
        }
    }

    pub fn from_key(key: &str) -> Option<FieldType> {
        FieldType::ALL.into_iter().find(|t| t.key() == key)
    }

    pub fn label(self) -> &'static str {
        match self {
            FieldType::Text => "Text",
            FieldType::Textarea => "Paragraph",
            FieldType::Number => "Number",
            FieldType::Url => "Link",
            FieldType::Email => "Email",
            FieldType::Date => "Date",
            FieldType::Select => "Choice",
            FieldType::Toggle => "Switch",
            FieldType::Color => "Colour",
            FieldType::Image => "Image",
            FieldType::List => "List",
        }
    }

    /// What a theme gets, for the screen's cheat sheet.
    pub fn theme_hint(self) -> &'static str {
        match self {
            FieldType::Number => "a number",
            FieldType::Toggle => "true when on, absent when off",
            FieldType::List => "a list: {{#foreach fields.KEY}}{{this}}{{/foreach}}",
            FieldType::Image => "an image URL: {{img_url fields.KEY size=\"m\"}}",
            FieldType::Date => "a date: {{date fields.KEY format=\"D MMM YYYY\"}}",
            _ => "text",
        }
    }
}

/// Where a group's fields appear.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Location {
    #[default]
    Post,
    Page,
    Both,
}

impl Location {
    pub const ALL: [Location; 3] = [Location::Post, Location::Page, Location::Both];

    pub fn key(self) -> &'static str {
        match self {
            Location::Post => "post",
            Location::Page => "page",
            Location::Both => "both",
        }
    }

    pub fn from_key(key: &str) -> Option<Location> {
        Location::ALL.into_iter().find(|l| l.key() == key)
    }

    pub fn label(self) -> &'static str {
        match self {
            Location::Post => "Posts",
            Location::Page => "Pages",
            Location::Both => "Posts and pages",
        }
    }

    pub fn covers(self, post_type: &str) -> bool {
        match self {
            Location::Post => post_type == "post",
            Location::Page => post_type == "page",
            Location::Both => post_type == "post" || post_type == "page",
        }
    }
}

/// One field.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct FieldDef {
    pub key: String,
    pub label: String,
    #[serde(rename = "type")]
    pub field_type: FieldType,
    pub help: String,
    pub required: bool,
    /// The choices of a `select`.
    pub options: Vec<String>,
    /// Shown inside an empty input.
    pub placeholder: String,
    /// Shown after the input in the editor ("min", "kcal"). Never stored on
    /// the post: a theme writes its own units.
    pub unit: String,
}

/// A group of fields as stored and as a theme's `custom-fields.json` says it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct GroupDef {
    pub name: String,
    pub description: String,
    pub location: Location,
    /// A tag slug: the group shows only on posts with this tag. Empty: always.
    pub tag: String,
    /// Theme folder names the group is for; empty means every theme. With
    /// any other theme active, the editor hides the group.
    pub themes: Vec<String>,
    pub fields: Vec<FieldDef>,
}

impl GroupDef {
    /// Whether the group is in use while `theme` is the active theme.
    pub fn used_by(&self, theme: &str) -> bool {
        self.themes.is_empty() || self.themes.iter().any(|t| t == theme)
    }
}

/// Whether `name` could be a theme folder: what a theme list may hold.
pub fn valid_theme_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 100
        && !name.starts_with('.')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

/// Whether `key` may name a field: lower-case ASCII, digits and `_`,
/// starting with a letter.
pub fn valid_key(key: &str) -> bool {
    let mut chars = key.chars();
    matches!(chars.next(), Some('a'..='z'))
        && key.len() <= MAX_KEY
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// A key made from a label: "Cook time (min)" → `cook_time_min`.
pub fn key_from_label(label: &str) -> String {
    let mut out = String::new();
    for c in label.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.is_empty() && !out.ends_with('_') {
            out.push('_');
        }
    }
    let out: String = out
        .trim_matches('_')
        .trim_start_matches(|c: char| c.is_ascii_digit() || c == '_')
        .chars()
        .take(MAX_KEY)
        .collect();
    out.trim_end_matches('_').to_string()
}

fn clip(s: &str, n: usize) -> String {
    s.trim().chars().take(n).collect()
}

/// Clean a group a person (or a theme file) wrote. `taken` holds keys other
/// groups already use; a key may live in one group only, so a theme reads
/// one meaning for it. Returns the cleaned group or what is wrong with it.
pub fn clean_group(mut g: GroupDef, taken: &[String]) -> Result<GroupDef, String> {
    g.name = clip(&g.name, MAX_LABEL);
    if g.name.is_empty() {
        return Err("Give the group a name.".into());
    }
    g.description = clip(&g.description, MAX_HELP);
    g.tag = crate::slug::safe_string(g.tag.trim());
    let mut themes: Vec<String> = Vec::new();
    for t in g.themes.iter().map(|t| t.trim().to_string()) {
        if valid_theme_name(&t) && !themes.contains(&t) {
            themes.push(t);
        }
    }
    themes.truncate(50);
    g.themes = themes;
    if g.fields.len() > MAX_FIELDS {
        return Err(format!("A group holds up to {MAX_FIELDS} fields."));
    }
    let mut seen: Vec<String> = Vec::new();
    let mut fields = Vec::new();
    for mut f in g.fields {
        f.label = clip(&f.label, MAX_LABEL);
        f.key = f.key.trim().to_ascii_lowercase();
        if f.label.is_empty() && f.key.is_empty() {
            continue; // the blank row at the end of the form
        }
        if f.key.is_empty() {
            f.key = key_from_label(&f.label);
        }
        if f.label.is_empty() {
            f.label = f.key.replace('_', " ");
        }
        if !valid_key(&f.key) {
            return Err(format!(
                "“{}” cannot be a key: use lower-case letters, digits and _, starting with a letter.",
                f.key
            ));
        }
        if seen.contains(&f.key) {
            return Err(format!("Two fields use the key “{}”.", f.key));
        }
        if taken.contains(&f.key) {
            return Err(format!("Another group already has a field called “{}”.", f.key));
        }
        f.help = clip(&f.help, MAX_HELP);
        f.placeholder = clip(&f.placeholder, MAX_LABEL);
        f.unit = clip(&f.unit, 16);
        let mut options: Vec<String> = Vec::new();
        for o in f.options.iter().map(|o| clip(o, MAX_LABEL)).filter(|o| !o.is_empty()) {
            if !options.contains(&o) {
                options.push(o);
            }
        }
        options.truncate(MAX_OPTIONS);
        f.options = if f.field_type == FieldType::Select { options } else { Vec::new() };
        if f.field_type == FieldType::Select && f.options.is_empty() {
            return Err(format!("Give “{}” at least one choice.", f.label));
        }
        seen.push(f.key.clone());
        fields.push(f);
    }
    if fields.is_empty() {
        return Err("Add at least one field.".into());
    }
    g.fields = fields;
    Ok(g)
}

/// Whether a value counts as filled in.
pub fn is_set(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Bool(_) | Value::Number(_) => true,
        Value::Object(o) => !o.is_empty(),
    }
}

/// One value from the editor's form, as it will be stored. `Ok(None)` is
/// "no value": the key is removed. A switch arrives as present-or-absent.
pub fn read_value(f: &FieldDef, raw: Option<&str>) -> Result<Option<Value>, String> {
    let name = &f.label;
    if f.field_type == FieldType::Toggle {
        // On is `true`; off is no value at all, like any empty field.
        return Ok(matches!(raw.map(str::trim), Some("1" | "on" | "true")).then(|| json!(true)));
    }
    let raw = raw.unwrap_or("").trim();
    if raw.is_empty() {
        return Ok(None);
    }
    let v = match f.field_type {
        FieldType::Text => json!(clip(raw, MAX_TEXT)),
        FieldType::Textarea => json!(raw.chars().take(MAX_LONG_TEXT).collect::<String>().replace("\r\n", "\n")),
        FieldType::Number => {
            let n: f64 = raw.replace(',', ".").parse().map_err(|_| format!("{name} must be a number."))?;
            if !n.is_finite() || n.abs() > 1e15 {
                return Err(format!("{name} is out of range."));
            }
            if n.fract() == 0.0 {
                json!(n as i64)
            } else {
                json!(n)
            }
        }
        FieldType::Url | FieldType::Image => {
            let ok = raw.starts_with("https://")
                || raw.starts_with("http://")
                || (raw.starts_with('/') && !raw.starts_with("//"));
            if !ok || raw.chars().any(|c| c.is_whitespace() || c == '"' || c == '<') {
                return Err(format!("{name} must be a web address (https://…) or a path on this site."));
            }
            json!(clip(raw, 2000))
        }
        FieldType::Email => {
            let ok = raw.len() <= 254
                && raw.split_once('@').is_some_and(|(a, b)| !a.is_empty() && b.contains('.'))
                && !raw.contains(char::is_whitespace);
            if !ok {
                return Err(format!("{name} must be an email address."));
            }
            json!(raw)
        }
        FieldType::Date => {
            chrono::NaiveDate::parse_from_str(raw, "%Y-%m-%d").map_err(|_| format!("{name} must be a date."))?;
            json!(raw)
        }
        FieldType::Select => {
            if !f.options.iter().any(|o| o == raw) {
                return Err(format!("{name} must be one of its choices."));
            }
            json!(raw)
        }
        FieldType::Color => {
            let hex = raw.trim_start_matches('#');
            if !(hex.len() == 6 || hex.len() == 3) || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
                return Err(format!("{name} must be a colour like #c2410c."));
            }
            json!(format!("#{}", hex.to_ascii_lowercase()))
        }
        FieldType::List => {
            let items: Vec<String> =
                raw.lines().map(|l| clip(l, MAX_LIST_ITEM)).filter(|l| !l.is_empty()).take(MAX_LIST_ITEMS).collect();
            if items.is_empty() {
                return Ok(None);
            }
            json!(items)
        }
        FieldType::Toggle => unreachable!(),
    };
    Ok(Some(v))
}

/// Apply the form's values for `fields` onto what the post holds. Keys of
/// other fields are kept as they were. `value_of` answers a key's raw form
/// value. Every bad value is reported, not just the first.
pub fn apply(
    existing: &Value,
    fields: &[&FieldDef],
    value_of: impl Fn(&str) -> Option<String>,
) -> Result<Value, Vec<String>> {
    let mut out: Map<String, Value> = existing.as_object().cloned().unwrap_or_default();
    let mut errors = Vec::new();
    for f in fields {
        match read_value(f, value_of(&f.key).as_deref()) {
            Ok(Some(v)) => {
                out.insert(f.key.clone(), v);
            }
            Ok(None) => {
                out.remove(&f.key);
            }
            Err(e) => errors.push(e),
        }
    }
    if errors.is_empty() {
        Ok(Value::Object(out))
    } else {
        Err(errors)
    }
}

/// Required fields still empty in `values`, by label — asked before a post
/// goes out, never on a draft's autosave.
pub fn missing_required(values: &Value, fields: &[&FieldDef]) -> Vec<String> {
    fields
        .iter()
        .filter(|f| f.required && f.field_type != FieldType::Toggle)
        .filter(|f| !values.get(&f.key).is_some_and(is_set))
        .map(|f| f.label.clone())
        .collect()
}

/// A stored value as the editor's input shows it.
pub fn form_value(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(items)) => items.iter().filter_map(Value::as_str).collect::<Vec<_>>().join("\n"),
        Some(other) => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn field(key: &str, t: FieldType) -> FieldDef {
        FieldDef { key: key.into(), label: key.into(), field_type: t, ..Default::default() }
    }

    #[test]
    fn keys_are_safe_identifiers() {
        assert!(valid_key("cook_time"));
        assert!(valid_key("a1"));
        for bad in ["", "1a", "_a", "Cook", "a-b", "a.b", "a b", "__proto__", &"a".repeat(41)] {
            assert!(!valid_key(bad), "{bad}");
        }
        assert_eq!(key_from_label("Cook time (min)"), "cook_time_min");
        assert_eq!(key_from_label("2 Servings!"), "servings");
        assert_eq!(key_from_label("Café"), "caf");
    }

    #[test]
    fn groups_are_cleaned_and_clashes_refused() {
        let g = GroupDef {
            name: " Recipe ".into(),
            fields: vec![
                FieldDef { label: "Cook time".into(), field_type: FieldType::Number, ..Default::default() },
                FieldDef::default(),
                FieldDef {
                    label: "Course".into(),
                    field_type: FieldType::Select,
                    options: vec!["Main".into(), "Main".into(), " ".into(), "Dessert".into()],
                    ..Default::default()
                },
            ],
            tag: "Recipes!".into(),
            ..Default::default()
        };
        let clean = clean_group(g.clone(), &[]).unwrap();
        assert_eq!(clean.name, "Recipe");
        assert_eq!(clean.tag, "recipes");
        assert_eq!(clean.fields.len(), 2);
        assert_eq!(clean.fields[0].key, "cook_time");
        assert_eq!(clean.fields[1].options, vec!["Main", "Dessert"]);
        assert!(clean_group(g, &["course".into()]).unwrap_err().contains("Another group"));
        let empty_select = GroupDef {
            name: "x".into(),
            fields: vec![FieldDef { label: "Pick".into(), field_type: FieldType::Select, ..Default::default() }],
            ..Default::default()
        };
        assert!(clean_group(empty_select, &[]).is_err());
        let bad_key = GroupDef {
            name: "x".into(),
            fields: vec![FieldDef { key: "Bad Key".into(), label: "B".into(), ..Default::default() }],
            ..Default::default()
        };
        assert!(clean_group(bad_key, &[]).is_err());
    }

    #[test]
    fn values_are_typed_and_checked() {
        assert_eq!(read_value(&field("n", FieldType::Number), Some("45")).unwrap(), Some(json!(45)));
        assert_eq!(read_value(&field("n", FieldType::Number), Some("2,5")).unwrap(), Some(json!(2.5)));
        assert!(read_value(&field("n", FieldType::Number), Some("lots")).is_err());
        assert_eq!(read_value(&field("t", FieldType::Toggle), None).unwrap(), None);
        assert_eq!(read_value(&field("t", FieldType::Toggle), Some("1")).unwrap(), Some(json!(true)));
        assert_eq!(read_value(&field("l", FieldType::List), Some("a\r\n\n b \n")).unwrap(), Some(json!(["a", "b"])));
        assert!(read_value(&field("u", FieldType::Url), Some("javascript:alert(1)")).is_err());
        assert!(read_value(&field("u", FieldType::Image), Some("//evil.test/x.png")).is_err());
        assert!(read_value(&field("u", FieldType::Url), Some("/about/")).unwrap().is_some());
        assert_eq!(read_value(&field("c", FieldType::Color), Some("#C2410C")).unwrap(), Some(json!("#c2410c")));
        assert!(read_value(&field("c", FieldType::Color), Some("red; x")).is_err());
        assert!(read_value(&field("d", FieldType::Date), Some("2026-02-30")).is_err());
        let select = FieldDef { options: vec!["Easy".into()], ..field("s", FieldType::Select) };
        assert!(read_value(&select, Some("Hard")).is_err());
        assert_eq!(read_value(&field("x", FieldType::Text), Some("   ")).unwrap(), None);
    }

    #[test]
    fn applying_keeps_other_keys_and_reports_every_error() {
        let a = field("a", FieldType::Number);
        let b = field("b", FieldType::Text);
        let existing = json!({"a": 1, "b": "old", "gone": "kept"});
        let out = apply(&existing, &[&a, &b], |k| (k == "a").then(|| "7".to_string())).unwrap();
        assert_eq!(out, json!({"a": 7, "gone": "kept"}));
        let errs = apply(&existing, &[&a, &field("c", FieldType::Email)], |_| Some("nope".into())).unwrap_err();
        assert_eq!(errs.len(), 2);
    }

    #[test]
    fn required_fields_are_named_when_empty() {
        let mut a = field("a", FieldType::Text);
        a.required = true;
        a.label = "Servings".into();
        assert_eq!(missing_required(&json!({}), &[&a]), vec!["Servings"]);
        assert!(missing_required(&json!({"a": "4"}), &[&a]).is_empty());
    }

    #[test]
    fn theme_lists_are_cleaned_and_empty_means_every_theme() {
        let g = GroupDef {
            name: "x".into(),
            themes: vec!["sorrel".into(), "../etc".into(), "sorrel".into(), " atrium ".into()],
            fields: vec![FieldDef { label: "A".into(), ..Default::default() }],
            ..Default::default()
        };
        let clean = clean_group(g, &[]).unwrap();
        assert_eq!(clean.themes, vec!["sorrel", "atrium"]);
        assert!(clean.used_by("atrium") && !clean.used_by("casper"));
        assert!(GroupDef::default().used_by("anything"));
    }

    #[test]
    fn locations_cover_their_post_types() {
        assert!(Location::Post.covers("post") && !Location::Post.covers("page"));
        assert!(Location::Both.covers("page"));
        assert_eq!(Location::from_key("page"), Some(Location::Page));
        assert_eq!(FieldType::from_key("list"), Some(FieldType::List));
    }
}
