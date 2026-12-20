//! Team & People (Tools → Team & People): one profile per person, shown by
//! every app that has people.
//!
//! Five apps each had their own list — Booking's staff, Real Estate's
//! agents, the podcast's hosts and guests, the portfolio's team, the
//! Institute's staff. The profile (name, title, photo, bio, contact, links)
//! now lives here once. An app keeps a row of its own for what only it needs
//! (Booking's hours and services, an agent's licence, a teacher's
//! department), linked by `person_id`, and a copy of the profile columns that
//! every save of the person refreshes, so the pages and themes that read the
//! app's own table keep working unchanged.

use serde_json::{json, Value};
use std::collections::HashMap;

/// The apps that have people: key, the app's name, what it calls one, and
/// the admin address of its list.
pub const APPS: &[(&str, &str, &str, &str)] = &[
    ("booking", "Booking & Appointment", "Staff", "/vuuut/booking/staff/"),
    ("properties", "Real Estate & Property", "Agent", "/vuuut/properties/agents/"),
    ("podcast", "Podcast", "Host or guest", "/vuuut/podcast/people/"),
    ("portfolio", "Portfolio", "Team", "/vuuut/portfolio/team/"),
    ("ims", "Institute Management", "Staff", "/vuuut/ims/staff/"),
];

pub fn is_app(key: &str) -> bool {
    APPS.iter().any(|(k, ..)| *k == key)
}

pub fn app_label(key: &str) -> &'static str {
    APPS.iter().find(|(k, ..)| *k == key).map(|(_, l, ..)| *l).unwrap_or("")
}

/// What the app calls one of its people ("Agent", "Host or guest").
pub fn app_role(key: &str) -> &'static str {
    APPS.iter().find(|(k, ..)| *k == key).map(|(_, _, r, _)| *r).unwrap_or("")
}

pub const STATUSES: &[(&str, &str)] = &[("active", "Shown"), ("hidden", "Hidden — kept, not shown")];

pub const MAX_NAME: usize = 120;
pub const MAX_TITLE: usize = 120;
pub const MAX_BIO: usize = 5000;
pub const MAX_LINKS: usize = 10;

fn clip(s: &str, max: usize) -> String {
    s.trim().chars().take(max).collect()
}

/// One line: no control characters, no line breaks.
fn line(s: &str, max: usize) -> String {
    clip(&s.chars().map(|c| if c.is_control() { ' ' } else { c }).collect::<String>(), max)
}

/// Text: line breaks kept (as `\n`), other control characters dropped.
fn text(s: &str, max: usize) -> String {
    let s = s.replace("\r\n", "\n").replace('\r', "\n");
    clip(&s.chars().filter(|c| *c == '\n' || !c.is_control()).collect::<String>(), max)
}

/// A photo: an address on this site (`/content/images/…`) or http(s).
pub fn clean_photo(v: &str) -> String {
    crate::reviews::clean_photo(v)
}

/// An http(s) address, `Some("")` for blank, `None` for anything else.
pub fn clean_url(raw: &str) -> Option<String> {
    let v = raw.trim();
    if v.is_empty() {
        return Some(String::new());
    }
    let lower = v.to_ascii_lowercase();
    let ok = (lower.starts_with("https://") || lower.starts_with("http://"))
        && v.len() <= 500
        && !v.chars().any(|c| c.is_whitespace() || matches!(c, '"' | '<' | '>' | '\\'));
    ok.then(|| v.to_string())
}

pub fn clean_email(v: &str) -> String {
    let v = v.trim().to_lowercase();
    let ok = v.len() <= 190
        && v.split_once('@')
            .is_some_and(|(a, b)| !a.is_empty() && b.contains('.') && !b.starts_with('.') && !b.ends_with('.'))
        && !v.contains([' ', '<', '>', '"']);
    if ok {
        v
    } else {
        String::new()
    }
}

fn clean_phone(v: &str) -> String {
    line(v, 40)
        .chars()
        .filter(|c| c.is_ascii_digit() || " +-().#ext".contains(*c))
        .collect::<String>()
        .trim()
        .to_string()
}

/// `jane-doe` from "Jane Doe".
pub fn slugify(raw: &str) -> String {
    crate::directory::slugify(raw)
}

/// What the person editor posts, cleaned.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PersonInput {
    pub name: String,
    pub slug: String,
    pub title: String,
    pub bio: String,
    pub photo: String,
    pub email: String,
    pub phone: String,
    pub website: String,
    /// One https:// address per item.
    pub links: Vec<String>,
    pub status: String,
    pub sort_order: i64,
}

impl PersonInput {
    pub fn from_form(form: &HashMap<String, String>) -> Result<PersonInput, String> {
        let get = |k: &str| form.get(k).map(String::as_str).unwrap_or("");
        let name = line(get("name"), MAX_NAME);
        if name.is_empty() {
            return Err("Give the person a name.".into());
        }
        let email_raw = get("email").trim();
        let email = clean_email(email_raw);
        if !email_raw.is_empty() && email.is_empty() {
            return Err(format!("“{}” is not an email address.", line(email_raw, 60)));
        }
        let website = clean_url(get("website")).ok_or("The website must be an https:// address.")?;
        let mut links = Vec::new();
        for l in get("links").lines().map(str::trim).filter(|l| !l.is_empty()).take(MAX_LINKS) {
            links.push(
                clean_url(l)
                    .filter(|u| !u.is_empty())
                    .ok_or_else(|| format!("“{}” is not an https:// link.", line(l, 40)))?,
            );
        }
        let photo_raw = get("photo").trim();
        let photo = clean_photo(photo_raw);
        if !photo_raw.is_empty() && photo.is_empty() {
            return Err("The photo must be an image on this site or an https:// address.".into());
        }
        let status = match get("status") {
            "hidden" => "hidden",
            _ => "active",
        };
        Ok(PersonInput {
            slug: slugify(if get("slug").trim().is_empty() { &name } else { get("slug") }),
            name,
            title: line(get("title"), MAX_TITLE),
            bio: text(get("bio"), MAX_BIO),
            photo,
            email,
            phone: clean_phone(get("phone")),
            website,
            links,
            status: status.into(),
            sort_order: get("sort_order").trim().parse::<i64>().unwrap_or(0).clamp(-9999, 9999),
        })
    }
}

pub fn initials(name: &str) -> String {
    name.split_whitespace().filter_map(|w| w.chars().next()).take(2).collect::<String>().to_uppercase()
}

/// A link's label: the site it points at ("LinkedIn", "github.com").
pub fn link_label(url: &str) -> String {
    let host = url
        .split("://")
        .nth(1)
        .unwrap_or(url)
        .split('/')
        .next()
        .unwrap_or("")
        .trim_start_matches("www.")
        .to_lowercase();
    let known = [
        ("linkedin.com", "LinkedIn"),
        ("x.com", "X"),
        ("twitter.com", "X"),
        ("instagram.com", "Instagram"),
        ("facebook.com", "Facebook"),
        ("github.com", "GitHub"),
        ("youtube.com", "YouTube"),
        ("tiktok.com", "TikTok"),
        ("bsky.app", "Bluesky"),
        ("mastodon.social", "Mastodon"),
        ("dribbble.com", "Dribbble"),
        ("behance.net", "Behance"),
        ("threads.net", "Threads"),
    ];
    known
        .iter()
        .find(|(h, _)| host == *h || host.ends_with(&format!(".{h}")))
        .map(|(_, l)| l.to_string())
        .unwrap_or(host)
}

/// One person, as themes see them (`{{#get "people"}}`).
#[derive(Debug, Clone, Default)]
pub struct View {
    pub id: String,
    pub slug: String,
    pub name: String,
    pub title: String,
    pub bio: String,
    pub photo: String,
    pub email: String,
    pub phone: String,
    pub website: String,
    pub links: Vec<String>,
    /// The apps this person is in: `booking`, `ims`…
    pub apps: Vec<String>,
}

/// Email and phone are left out: Booking promises its staff theirs stay off
/// the site, and a theme should not be able to undo that. Apps that publish
/// contact details (an agent's page) still do, through their own resources.
pub fn person_json(v: &View) -> Value {
    let bio_html: String = v
        .bio
        .split("\n\n")
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .map(|p| format!("<p>{}</p>", crate::sliders::esc(p).replace('\n', "<br>")))
        .collect();
    json!({
        "id": v.id,
        "slug": v.slug,
        "name": v.name,
        "initials": initials(&v.name),
        "title": v.title,
        "bio": v.bio,
        "bio_html": bio_html,
        "photo": if v.photo.is_empty() { Value::Null } else { json!(v.photo) },
        "website": if v.website.is_empty() { Value::Null } else { json!(v.website) },
        "links": v.links.iter().map(|u| json!({ "url": u, "label": link_label(u) })).collect::<Vec<_>>(),
        "apps": v.apps,
        "app_labels": v.apps.iter().map(|a| app_label(a)).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn form(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    #[test]
    fn input_is_cleaned() {
        let p = PersonInput::from_form(&form(&[
            ("name", "  Dr Ana\u{7} Marsh "),
            ("email", "ANA@Example.com"),
            ("links", "https://linkedin.com/in/ana\n\nhttps://x.com/ana"),
            ("phone", "+1 (503) 555-0148<b>"),
            ("status", "weird"),
        ]))
        .unwrap();
        assert_eq!(p.name, "Dr Ana  Marsh");
        assert_eq!(p.slug, "dr-ana-marsh");
        assert_eq!(p.email, "ana@example.com");
        assert_eq!(p.links.len(), 2);
        assert_eq!(p.phone, "+1 (503) 555-0148");
        assert_eq!(p.status, "active");
    }

    #[test]
    fn bad_input_is_refused() {
        assert!(PersonInput::from_form(&form(&[("name", " ")])).is_err());
        assert!(PersonInput::from_form(&form(&[("name", "A"), ("email", "nope")])).is_err());
        assert!(PersonInput::from_form(&form(&[("name", "A"), ("links", "javascript:alert(1)")])).is_err());
        assert!(PersonInput::from_form(&form(&[("name", "A"), ("photo", "javascript:x")])).is_err());
        assert!(PersonInput::from_form(&form(&[("name", "A"), ("website", "ftp://x")])).is_err());
    }

    #[test]
    fn links_are_labelled() {
        assert_eq!(link_label("https://www.linkedin.com/in/x"), "LinkedIn");
        assert_eq!(link_label("https://uk.linkedin.com/in/x"), "LinkedIn");
        assert_eq!(link_label("https://example.org/me"), "example.org");
    }

    #[test]
    fn json_escapes_the_bio() {
        let j = person_json(&View { name: "Jo Lee".into(), bio: "One <b>\n\nTwo".into(), ..Default::default() });
        assert_eq!(j["initials"], "JL");
        assert_eq!(j["bio_html"], "<p>One &lt;b&gt;</p><p>Two</p>");
        assert!(j["photo"].is_null());
    }
}
