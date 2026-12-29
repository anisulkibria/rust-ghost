//! Reading other platforms' exports into the shape the importer already
//! takes: Ghost's `db[0].data` — `posts` and `tags` — so a WordPress, Medium
//! or Substack export goes through exactly the same path as a Ghost one.
//!
//! Everything here is pure: text in, JSON out. Unpacking zips and reading
//! CSV is the caller's (`vuuut-admin-ui`'s importer), which also adds the
//! importing staff member as the author.
//!
//! * **WordPress** — the WXR file from Tools → Export (`.xml`). Posts and
//!   pages, published and drafts; categories and tags both become tags;
//!   the featured image comes from `_thumbnail_id`; classic-editor text gets
//!   its paragraphs back ([`autop`]). Attachments, menus, comments and
//!   anything of another post type are skipped and counted.
//! * **Medium** — `posts/*.html` from "Download your information". Drafts
//!   are the files whose names start `draft_`.
//! * **Substack** — `posts.csv` plus `posts/<id>.html`. Paid-only posts
//!   become paid-members posts.
//!
//! Images stay where they are: an imported post points at the old site's
//! image URLs, which keep working as long as that site is up.

use crate::ids;
use serde_json::{json, Value};
use std::collections::HashMap;

/// One post or page on its way in.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Incoming {
    pub title: String,
    pub slug: String,
    pub html: String,
    /// `post` or `page`.
    pub kind: &'static str,
    pub published: bool,
    /// RFC 3339, or empty for "now".
    pub published_at: String,
    pub excerpt: String,
    pub feature_image: String,
    /// `public`, `members` or `paid`.
    pub visibility: &'static str,
    /// (name, slug) — slug may be empty, and is then made from the name.
    pub tags: Vec<(String, String)>,
}

/// What a conversion produced, and what it left out.
#[derive(Debug, Default)]
pub struct Converted {
    pub posts: Vec<Incoming>,
    /// Items that were read but are not posts or pages (attachments, menu
    /// items, other post types, trashed posts…).
    pub skipped: usize,
    /// The platform, for the report: "WordPress", "Medium", "Substack".
    pub source: &'static str,
}

/// A slug as it is written here. WordPress keeps one in another script
/// percent-encoded, `%e0%a6%9a…`: it is read, and stays in its script, so the
/// address of the post is the one it had.
fn slug_from(theirs: &str, name: &str) -> String {
    let mut slug = crate::slug::for_url(&crate::url::decode_path(theirs));
    if slug.is_empty() {
        slug = crate::slug::for_url(name);
    }
    crate::slug::cut(&slug, crate::slug::LONGEST)
}

impl Converted {
    /// Ghost's `db[0].data`, with fresh ids. Tags are shared by slug.
    pub fn to_ghost_data(&self) -> Value {
        let mut tags: Vec<Value> = Vec::new();
        let mut tag_ids: Vec<(String, String)> = Vec::new();
        let mut posts = Vec::new();
        let mut taken: HashMap<(&str, String), &String> = HashMap::new();
        for p in &self.posts {
            let mut refs = Vec::new();
            for (name, slug) in &p.tags {
                let name = name.trim();
                if name.is_empty() {
                    continue;
                }
                let slug = slug_from(slug, name);
                if slug.is_empty() {
                    continue;
                }
                let id = match tag_ids.iter().find(|(s, _)| *s == slug) {
                    Some((_, id)) => id.clone(),
                    None => {
                        let id = ids::new_id();
                        tags.push(json!({"id": id, "name": name, "slug": slug}));
                        tag_ids.push((slug.clone(), id.clone()));
                        id
                    }
                };
                if !refs.iter().any(|r: &Value| r["id"] == json!(id)) {
                    refs.push(json!({"id": id}));
                }
            }
            let mut slug = slug_from(&p.slug, &p.title);
            // Two that differ over there can come out the same here, and the
            // importer takes one address for one post. The same post read twice
            // stays one.
            let base = slug.clone();
            let mut n = 2;
            while !slug.is_empty() && taken.get(&(p.kind, slug.clone())).is_some_and(|theirs| **theirs != p.slug) {
                slug = format!("{base}-{n}");
                n += 1;
            }
            taken.insert((p.kind, slug.clone()), &p.slug);
            let mut post = json!({
                "id": ids::new_id(),
                "title": if p.title.trim().is_empty() { "(Untitled)" } else { p.title.trim() },
                "html": p.html,
                "type": p.kind,
                "status": if p.published { "published" } else { "draft" },
                "visibility": p.visibility,
                "tags": refs,
            });
            if !slug.is_empty() {
                post["slug"] = json!(slug);
            }
            if !p.published_at.is_empty() {
                post["published_at"] = json!(p.published_at);
                post["created_at"] = json!(p.published_at);
                post["updated_at"] = json!(p.published_at);
            }
            if !p.excerpt.trim().is_empty() {
                post["custom_excerpt"] = json!(p.excerpt.trim().chars().take(300).collect::<String>());
            }
            if !p.feature_image.is_empty() {
                post["feature_image"] = json!(p.feature_image);
            }
            posts.push(post);
        }
        json!({"posts": posts, "tags": tags})
    }
}

/// Text with its tags taken out and the common entities read.
pub fn strip_tags(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut in_tag = false;
    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            _ if !in_tag => out.push(c),
            _ => {}
        }
    }
    decode_entities(&out)
}

/// The entities titles come back with from WordPress (`&#8217;`, `&amp;`…).
pub fn decode_entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        let after = &rest[at + 1..];
        let end = after.find(';').filter(|e| *e <= 10);
        let decoded = end.and_then(|e| {
            let name = &after[..e];
            let c = if let Some(num) = name.strip_prefix("#x").or_else(|| name.strip_prefix("#X")) {
                u32::from_str_radix(num, 16).ok().and_then(char::from_u32)
            } else if let Some(num) = name.strip_prefix('#') {
                num.parse::<u32>().ok().and_then(char::from_u32)
            } else {
                match name {
                    "amp" => Some('&'),
                    "lt" => Some('<'),
                    "gt" => Some('>'),
                    "quot" => Some('"'),
                    "apos" => Some('\''),
                    "nbsp" => Some(' '),
                    "hellip" => Some('…'),
                    "mdash" => Some('—'),
                    "ndash" => Some('–'),
                    "rsquo" => Some('’'),
                    "lsquo" => Some('‘'),
                    "rdquo" => Some('”'),
                    "ldquo" => Some('“'),
                    _ => None,
                }
            }?;
            Some((c, e))
        });
        match decoded {
            Some((c, e)) => {
                out.push(c);
                rest = &after[e + 1..];
            }
            None => {
                out.push('&');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

// ---------------------------------------------------------------------------
// RSS and Atom
// ---------------------------------------------------------------------------

/// Read an RSS 2.0 or Atom feed — the route for any platform with a feed and
/// no export API (Medium, Blogger, Tumblr, Micro.blog…). A feed carries what
/// the platform puts in it: often every post, sometimes only the latest few.
pub fn feed(xml: &str, source: &'static str) -> Result<Converted, String> {
    use quick_xml::events::Event;
    use quick_xml::{Reader, XmlVersion};

    let mut reader = Reader::from_str(xml);
    let mut stack: Vec<String> = Vec::new();
    let mut text = String::new();
    let mut entries: Vec<Item> = Vec::new();
    let mut current: Option<Item> = None;
    let mut is_feed = false;
    loop {
        let ev = reader.read_event().map_err(|e| format!("The feed could not be read: {e}"))?;
        match ev {
            Event::Start(ref e) | Event::Empty(ref e) => {
                let empty = matches!(ev, Event::Empty(_));
                let name = e.name().as_ref().to_string();
                if name == "rss" || name == "feed" || name == "rdf:RDF" {
                    is_feed = true;
                }
                let get = |k: &str| {
                    e.attributes()
                        .flatten()
                        .find(|a| a.key.as_ref() == k)
                        .and_then(|a| a.normalized_value(XmlVersion::Implicit1_0).ok().map(|v| v.into_owned()))
                };
                if name == "item" || name == "entry" {
                    current = Some(Item::default());
                } else if let Some(item) = current.as_mut() {
                    // Atom puts the link and category in attributes.
                    if name == "link" {
                        let rel = get("rel").unwrap_or_else(|| "alternate".into());
                        if let (Some(href), "alternate") = (get("href"), rel.as_str()) {
                            item.fields.push(("link".into(), href));
                        }
                    }
                    if name == "category" {
                        if let Some(term) = get("term") {
                            item.cats.push(("tag".into(), String::new(), term));
                        }
                    }
                    if name == "media:thumbnail" || name == "media:content" || name == "enclosure" {
                        let is_image = get("type").map(|t| t.starts_with("image/")).unwrap_or(name != "enclosure");
                        if let (Some(url), true) = (get("url"), is_image) {
                            item.meta.push(("image".into(), url));
                        }
                    }
                }
                if !empty {
                    stack.push(name);
                    text.clear();
                }
            }
            Event::End(ref e) => {
                let name = e.name().as_ref().to_string();
                stack.pop();
                if name == "item" || name == "entry" {
                    if let Some(done) = current.take() {
                        entries.push(done);
                    }
                } else if let Some(item) = current.as_mut() {
                    if name == "category" && !text.trim().is_empty() {
                        item.cats.push(("tag".into(), String::new(), text.trim().to_string()));
                    } else if !item.fields.iter().any(|(n, _)| *n == name) && !text.trim().is_empty() {
                        item.fields.push((name, text.clone()));
                    }
                }
                text.clear();
            }
            Event::Text(t) => text.push_str(&t.xml_content(XmlVersion::Implicit1_0)),
            Event::CData(c) => text.push_str(&c.xml_content(XmlVersion::Implicit1_0)),
            Event::GeneralRef(r) => {
                let c = if r.is_char_ref() {
                    r.resolve_char_ref().ok().flatten()
                } else {
                    match &*r {
                        "lt" => Some('<'),
                        "gt" => Some('>'),
                        "amp" => Some('&'),
                        "quot" => Some('"'),
                        "apos" => Some('\''),
                        _ => None,
                    }
                };
                if let Some(c) = c {
                    text.push(c);
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if !is_feed {
        return Err("That address is not an RSS or Atom feed.".into());
    }
    let mut out = Converted { source, ..Default::default() };
    for item in &entries {
        let html = [item.get("content:encoded"), item.get("content"), item.get("description"), item.get("summary")]
            .into_iter()
            .find(|h| !h.trim().is_empty())
            .unwrap_or("")
            .to_string();
        let title = decode_entities(&strip_tags(item.get("title"))).trim().to_string();
        if title.is_empty() && html.trim().is_empty() {
            out.skipped += 1;
            continue;
        }
        let date = [item.get("pubDate"), item.get("published"), item.get("updated"), item.get("dc:date")]
            .into_iter()
            .find(|d| !d.trim().is_empty())
            .and_then(|d| {
                chrono::DateTime::parse_from_rfc2822(d.trim())
                    .or_else(|_| chrono::DateTime::parse_from_rfc3339(d.trim()))
                    .ok()
            })
            .map(|d| d.to_utc().to_rfc3339())
            .unwrap_or_default();
        let link = item.get("link").trim().to_string();
        let slug = link
            .split(['?', '#'])
            .next()
            .unwrap_or("")
            .trim_end_matches('/')
            .rsplit('/')
            .next()
            .map(|s| s.trim_end_matches(".html").trim_end_matches(".htm"))
            .map(|s| match s.rsplit_once('-') {
                // Medium appends a hex id: my-post-1a2b3c4d5e6f
                Some((head, id)) if id.len() >= 10 && id.chars().all(|c| c.is_ascii_hexdigit()) => head.to_string(),
                _ => s.to_string(),
            })
            .unwrap_or_default();
        let feature_image = item.meta.iter().find(|(k, _)| k == "image").map(|(_, v)| v.clone()).unwrap_or_default();
        out.posts.push(Incoming {
            title,
            slug,
            html,
            kind: "post",
            published: true,
            published_at: date,
            excerpt: String::new(),
            feature_image,
            visibility: "public",
            tags: item.cats.iter().map(|(_, _, name)| (name.clone(), String::new())).collect(),
        });
    }
    if out.posts.is_empty() {
        return Err("That feed has no posts in it.".into());
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// WordPress
// ---------------------------------------------------------------------------

/// Whether `text` looks like a WordPress export (WXR).
pub fn is_wordpress(text: &str) -> bool {
    let head: String = text.chars().take(4000).collect();
    head.contains("<rss") && (head.contains("wordpress.org/export") || head.contains("xmlns:wp="))
}

#[derive(Default)]
struct Item {
    fields: Vec<(String, String)>,
    cats: Vec<(String, String, String)>,
    meta: Vec<(String, String)>,
}

impl Item {
    fn get(&self, k: &str) -> &str {
        self.fields.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str()).unwrap_or("")
    }
}

/// Read a WordPress WXR export.
pub fn wordpress(xml: &str) -> Result<Converted, String> {
    use quick_xml::events::Event;
    use quick_xml::{Reader, XmlVersion};

    if !is_wordpress(xml) {
        return Err("That XML file is not a WordPress export.".into());
    }
    let mut reader = Reader::from_str(xml);
    let mut stack: Vec<String> = Vec::new();
    let mut text = String::new();
    let mut items: Vec<Item> = Vec::new();
    let mut current: Option<Item> = None;
    let mut cat_attr: (String, String) = (String::new(), String::new());
    let mut meta_key = String::new();

    loop {
        let ev = reader.read_event().map_err(|e| format!("The WordPress file could not be read: {e}"))?;
        match ev {
            Event::Start(ref e) => {
                let name = e.name().as_ref().to_string();
                if name == "item" && stack.last().map(String::as_str) == Some("channel") {
                    current = Some(Item::default());
                }
                if name == "category" && current.is_some() {
                    let get = |k: &str| {
                        e.attributes()
                            .flatten()
                            .find(|a| a.key.as_ref() == k)
                            .and_then(|a| a.normalized_value(XmlVersion::Implicit1_0).ok().map(|v| v.into_owned()))
                            .unwrap_or_default()
                    };
                    cat_attr = (get("domain"), get("nicename"));
                }
                stack.push(name);
                text.clear();
            }
            Event::Empty(_) => {}
            Event::End(ref e) => {
                let name = e.name().as_ref().to_string();
                stack.pop();
                if let Some(item) = current.as_mut() {
                    match name.as_str() {
                        "item" => {
                            if let Some(done) = current.take() {
                                items.push(done);
                            }
                        }
                        "category" => {
                            item.cats.push((
                                std::mem::take(&mut cat_attr.0),
                                std::mem::take(&mut cat_attr.1),
                                text.trim().to_string(),
                            ));
                        }
                        "wp:meta_key" => meta_key = text.trim().to_string(),
                        "wp:meta_value" => item.meta.push((std::mem::take(&mut meta_key), text.trim().to_string())),
                        _ => {
                            // Only the item's own fields, not the comment
                            // fields nested in `wp:comment`.
                            let depth_ok = stack.last().map(String::as_str) == Some("item");
                            if depth_ok && !item.fields.iter().any(|(n, _)| *n == name) {
                                item.fields.push((name, text.clone()));
                            }
                        }
                    }
                }
                text.clear();
            }
            Event::Text(t) => text.push_str(&t.xml_content(XmlVersion::Implicit1_0)),
            Event::CData(c) => text.push_str(&c.xml_content(XmlVersion::Implicit1_0)),
            Event::GeneralRef(r) => {
                let c = if r.is_char_ref() {
                    r.resolve_char_ref().ok().flatten()
                } else {
                    match &*r {
                        "lt" => Some('<'),
                        "gt" => Some('>'),
                        "amp" => Some('&'),
                        "quot" => Some('"'),
                        "apos" => Some('\''),
                        _ => None,
                    }
                };
                if let Some(c) = c {
                    text.push(c);
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }

    // attachment id → its URL, for featured images
    let attachments: Vec<(String, String)> = items
        .iter()
        .filter(|i| i.get("wp:post_type") == "attachment")
        .map(|i| (i.get("wp:post_id").trim().to_string(), i.get("wp:attachment_url").trim().to_string()))
        .collect();

    let mut out = Converted { source: "WordPress", ..Default::default() };
    for item in &items {
        let kind = match item.get("wp:post_type") {
            "post" => "post",
            "page" => "page",
            _ => {
                out.skipped += 1;
                continue;
            }
        };
        let status = item.get("wp:status");
        if matches!(status, "trash" | "auto-draft" | "inherit") {
            out.skipped += 1;
            continue;
        }
        let gmt = item.get("wp:post_date_gmt");
        let local = item.get("wp:post_date");
        let date = [gmt, local]
            .iter()
            .find(|d| !d.is_empty() && !d.starts_with("0000"))
            .and_then(|d| chrono::NaiveDateTime::parse_from_str(d.trim(), "%Y-%m-%d %H:%M:%S").ok())
            .map(|d| d.and_utc().to_rfc3339())
            .unwrap_or_default();
        let thumb = item.meta.iter().find(|(k, _)| k == "_thumbnail_id").map(|(_, v)| v.as_str()).unwrap_or("");
        let feature_image = attachments
            .iter()
            .find(|(id, _)| id == thumb && !thumb.is_empty())
            .map(|(_, url)| url.clone())
            .unwrap_or_default();
        let tags = item
            .cats
            .iter()
            .filter(|(domain, _, name)| {
                (domain == "category" || domain == "post_tag") && !name.is_empty() && name != "Uncategorized"
            })
            .map(|(_, slug, name)| (name.clone(), slug.clone()))
            .collect();
        out.posts.push(Incoming {
            title: decode_entities(item.get("title").trim()),
            slug: item.get("wp:post_name").trim().to_string(),
            html: autop(item.get("content:encoded")),
            kind,
            published: status == "publish" || status == "future",
            published_at: date,
            excerpt: strip_tags(item.get("excerpt:encoded")).trim().to_string(),
            feature_image,
            visibility: if status == "private" { "members" } else { "public" },
            tags,
        });
    }
    if out.posts.is_empty() {
        return Err("That WordPress export holds no posts or pages.".into());
    }
    Ok(out)
}

/// WordPress's classic editor stores paragraphs as blank lines, and its
/// block editor as `<!-- wp:… -->` comments around real HTML. Block content
/// is kept as it is (comments removed); classic text gets `<p>` and `<br>`
/// the way WordPress itself would add them when showing it.
pub fn autop(raw: &str) -> String {
    let without_comments = strip_block_comments(raw);
    let text = without_comments.replace("\r\n", "\n");
    if raw.contains("<!-- wp:") || text.trim().is_empty() {
        return text.trim().to_string();
    }
    const BLOCK: &[&str] = &[
        "<p",
        "<div",
        "<h1",
        "<h2",
        "<h3",
        "<h4",
        "<h5",
        "<h6",
        "<ul",
        "<ol",
        "<li",
        "<blockquote",
        "<pre",
        "<table",
        "<figure",
        "<hr",
        "<iframe",
        "<form",
        "<section",
        "<img",
        "[caption",
        "<script",
        "<style",
        "<!--",
    ];
    let mut out = String::new();
    for chunk in text.split("\n\n") {
        let chunk = chunk.trim();
        if chunk.is_empty() {
            continue;
        }
        let lower = chunk.to_ascii_lowercase();
        if BLOCK.iter().any(|b| lower.starts_with(b)) {
            out.push_str(chunk);
        } else {
            out.push_str("<p>");
            out.push_str(&chunk.replace('\n', "<br>\n"));
            out.push_str("</p>");
        }
        out.push('\n');
    }
    out.trim().to_string()
}

fn strip_block_comments(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(at) = rest.find("<!-- ") {
        let after = &rest[at + 5..];
        let is_block = after.starts_with("wp:") || after.starts_with("/wp:");
        match (is_block, after.find("-->")) {
            (true, Some(end)) => {
                out.push_str(&rest[..at]);
                rest = &after[end + 3..];
            }
            _ => {
                out.push_str(&rest[..at + 5]);
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

// ---------------------------------------------------------------------------
// Medium
// ---------------------------------------------------------------------------

/// The text between the first `open` marker's closing `>` and `close`.
fn between<'a>(html: &'a str, open: &str, close: &str) -> Option<&'a str> {
    let at = html.find(open)?;
    let start = at + html[at..].find('>')? + 1;
    let end = start + html[start..].find(close)?;
    Some(&html[start..end])
}

fn attr_in<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let key = format!("{name}=\"");
    let at = tag.find(&key)? + key.len();
    let end = at + tag[at..].find('"')?;
    Some(&tag[at..end])
}

/// One post from Medium's export. `file_name` decides draft or published.
pub fn medium_post(html: &str, file_name: &str) -> Option<Incoming> {
    let title = between(html, r#"class="p-name""#, "</h1>").map(strip_tags).unwrap_or_default();
    let body_start = html.find(r#"data-field="body""#)?;
    let open_end = body_start + html[body_start..].find('>')? + 1;
    let body_end = html[open_end..].find("<footer").map(|e| open_end + e).unwrap_or(html.len());
    let mut body = html[open_end..body_end].trim().to_string();
    if let Some(cut) = body.rfind("</section>") {
        body.truncate(cut);
    }
    // Medium repeats the title as the first heading of the body.
    if let Some(at) = body.find("graf--title") {
        if let Some(h_start) = body[..at].rfind('<') {
            let tag: String = body[h_start + 1..].chars().take_while(|c| c.is_ascii_alphanumeric()).collect();
            let close = format!("</{tag}>");
            if let Some(h_end) = body[h_start..].find(&close) {
                body.replace_range(h_start..h_start + h_end + close.len(), "");
            }
        }
    }
    let published_at = html
        .find(r#"class="dt-published""#)
        .and_then(|at| {
            let tag_start = html[..at].rfind('<')?;
            let tag_end = at + html[at..].find('>')?;
            attr_in(&html[tag_start..tag_end], "datetime").map(str::to_string)
        })
        .unwrap_or_default();
    let canonical = html
        .find(r#"class="p-canonical""#)
        .and_then(|at| {
            let tag_start = html[..at].rfind('<')?;
            let tag_end = at + html[at..].find('>')?;
            attr_in(&html[tag_start..tag_end], "href").map(str::to_string)
        })
        .unwrap_or_default();
    // https://medium.com/@me/my-post-title-1a2b3c4d5e6f → my-post-title
    let slug = canonical
        .rsplit('/')
        .next()
        .map(|s| match s.rsplit_once('-') {
            Some((head, id)) if id.len() >= 8 && id.chars().all(|c| c.is_ascii_hexdigit()) => head.to_string(),
            _ => s.to_string(),
        })
        .unwrap_or_default();
    let excerpt = between(html, r#"data-field="subtitle""#, "</section>").map(strip_tags).unwrap_or_default();
    let feature_image = between(&body, "<figure", "</figure>")
        .and_then(|fig| fig.find("<img").and_then(|at| attr_in(&fig[at..], "src")))
        .unwrap_or("")
        .to_string();
    if title.trim().is_empty() && strip_tags(&body).trim().is_empty() {
        return None;
    }
    let base = file_name.rsplit('/').next().unwrap_or(file_name);
    Some(Incoming {
        title: title.trim().to_string(),
        slug,
        html: body.trim().to_string(),
        kind: "post",
        published: !base.starts_with("draft_"),
        published_at,
        excerpt,
        feature_image,
        visibility: "public",
        tags: Vec::new(),
    })
}

// ---------------------------------------------------------------------------
// Substack
// ---------------------------------------------------------------------------

/// One row of Substack's `posts.csv`, with the HTML file it names.
pub struct SubstackRow<'a> {
    pub post_id: &'a str,
    pub post_date: &'a str,
    pub is_published: &'a str,
    pub kind: &'a str,
    pub audience: &'a str,
    pub title: &'a str,
    pub subtitle: &'a str,
}

/// One post from Substack's export. `post_id` is `12345.my-post-slug`.
pub fn substack_post(row: &SubstackRow<'_>, html: &str) -> Option<Incoming> {
    if row.kind == "thread" {
        return None;
    }
    let slug = row.post_id.split_once('.').map(|(_, s)| s).unwrap_or(row.post_id);
    let date = chrono::DateTime::parse_from_rfc3339(row.post_date.trim())
        .map(|d| d.to_utc().to_rfc3339())
        .or_else(|_| {
            chrono::NaiveDateTime::parse_from_str(row.post_date.trim(), "%Y-%m-%d %H:%M:%S")
                .map(|d| d.and_utc().to_rfc3339())
        })
        .unwrap_or_default();
    Some(Incoming {
        title: row.title.trim().to_string(),
        slug: slug.to_string(),
        html: html.trim().to_string(),
        kind: "post",
        published: row.is_published.trim().eq_ignore_ascii_case("true"),
        published_at: date,
        excerpt: row.subtitle.trim().to_string(),
        feature_image: String::new(),
        visibility: match row.audience.trim() {
            "only_paid" | "founding" => "paid",
            "only_free" => "members",
            _ => "public",
        },
        tags: if row.kind == "podcast" { vec![("Podcast".into(), "podcast".into())] } else { Vec::new() },
    })
}

// ---------------------------------------------------------------------------
// Export for WordPress
// ---------------------------------------------------------------------------

fn cdata(s: &str) -> String {
    format!("<![CDATA[{}]]>", s.replace("]]>", "]]]]><![CDATA[>"))
}

fn xml_text(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// The site a WordPress export describes.
pub struct WxrSite<'a> {
    pub title: &'a str,
    pub description: &'a str,
    pub url: &'a str,
}

/// A WordPress eXtended RSS file (WXR 1.2) from a content export — the
/// `db[0].data` of `vuuut_db::transfer::export` — for WordPress's own
/// Tools → Import → WordPress. Posts and pages with their tags, authors,
/// dates and excerpts; each feature image as an attachment the importer can
/// download. Members-only and paid posts go across as private, so nothing
/// that was behind a paywall here becomes public there.
pub fn wordpress_export(site: &WxrSite<'_>, data: &Value) -> String {
    let base = site.url.trim_end_matches('/');
    let abs = |s: &str| s.replace("__GHOST_URL__", base);
    let rows = |k: &str| data.get(k).and_then(Value::as_array).cloned().unwrap_or_default();
    let str_of = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    let users = rows("users");
    let tags = rows("tags");
    let posts_tags = rows("posts_tags");
    let posts_authors = rows("posts_authors");
    let meta = rows("posts_meta");

    let mut out = String::new();
    out.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\" ?>\n");
    out.push_str("<!-- A WordPress eXtended RSS file. Import it in WordPress under Tools → Import → WordPress. -->\n");
    out.push_str("<rss version=\"2.0\" xmlns:excerpt=\"http://wordpress.org/export/1.2/excerpt/\" xmlns:content=\"http://purl.org/rss/1.0/modules/content/\" xmlns:wfw=\"http://wellformedweb.org/CommentAPI/\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\" xmlns:wp=\"http://wordpress.org/export/1.2/\">\n<channel>\n");
    out.push_str(&format!(
        "<title>{}</title>\n<link>{}</link>\n<description>{}</description>\n",
        xml_text(site.title),
        xml_text(base),
        xml_text(site.description)
    ));
    out.push_str(&format!("<language>en</language>\n<wp:wxr_version>1.2</wp:wxr_version>\n<wp:base_site_url>{0}</wp:base_site_url>\n<wp:base_blog_url>{0}</wp:base_blog_url>\n", xml_text(base)));
    out.push_str("<generator>Vuuut</generator>\n");

    for (i, u) in users.iter().enumerate() {
        out.push_str(&format!(
            "<wp:author><wp:author_id>{}</wp:author_id><wp:author_login>{}</wp:author_login><wp:author_email>{}</wp:author_email><wp:author_display_name>{}</wp:author_display_name><wp:author_first_name></wp:author_first_name><wp:author_last_name></wp:author_last_name></wp:author>\n",
            i + 1,
            cdata(&str_of(u, "slug")),
            cdata(&str_of(u, "email")),
            cdata(&str_of(u, "name")),
        ));
    }
    for (i, t) in tags.iter().enumerate() {
        if str_of(t, "visibility") == "internal" || str_of(t, "name").starts_with('#') {
            continue;
        }
        out.push_str(&format!(
            "<wp:tag><wp:term_id>{}</wp:term_id><wp:tag_slug>{}</wp:tag_slug><wp:tag_name>{}</wp:tag_name><wp:tag_description>{}</wp:tag_description></wp:tag>\n",
            i + 1,
            cdata(&str_of(t, "slug")),
            cdata(&str_of(t, "name")),
            cdata(&str_of(t, "description")),
        ));
    }

    let mut next_id = 1usize;
    let mut items = String::new();
    for p in rows("posts") {
        let id = str_of(&p, "id");
        let kind = if str_of(&p, "type") == "page" { "page" } else { "post" };
        let status = str_of(&p, "status");
        let visibility = str_of(&p, "visibility");
        let wp_status = match status.as_str() {
            "published" | "sent" if visibility != "public" => "private",
            "published" | "sent" => "publish",
            "scheduled" => "future",
            _ => "draft",
        };
        let date = [str_of(&p, "published_at"), str_of(&p, "created_at")]
            .into_iter()
            .find(|d| !d.is_empty())
            .unwrap_or_default();
        let parsed = chrono::NaiveDateTime::parse_from_str(
            &date.replace('T', " ").trim_end_matches('Z').chars().take(19).collect::<String>(),
            "%Y-%m-%d %H:%M:%S",
        )
        .ok();
        let wp_date =
            parsed.map(|d| d.format("%Y-%m-%d %H:%M:%S").to_string()).unwrap_or_else(|| "0000-00-00 00:00:00".into());
        let pub_date = parsed.map(|d| d.and_utc().to_rfc2822()).unwrap_or_default();
        let slug = str_of(&p, "slug");
        let author = posts_authors
            .iter()
            .find(|r| str_of(r, "post_id") == id)
            .and_then(|r| users.iter().find(|u| str_of(u, "id") == str_of(r, "author_id")))
            .map(|u| str_of(u, "slug"))
            .unwrap_or_default();
        let mut cats = String::new();
        for r in posts_tags.iter().filter(|r| str_of(r, "post_id") == id) {
            if let Some(t) = tags.iter().find(|t| str_of(t, "id") == str_of(r, "tag_id")) {
                if str_of(t, "visibility") == "internal" || str_of(t, "name").starts_with('#') {
                    continue;
                }
                cats.push_str(&format!(
                    "<category domain=\"post_tag\" nicename=\"{}\">{}</category>\n",
                    xml_text(&str_of(t, "slug")),
                    cdata(&str_of(t, "name"))
                ));
            }
        }
        let post_id = next_id;
        next_id += 1;
        let mut postmeta = String::new();
        let image = abs(&str_of(&p, "feature_image"));
        if !image.is_empty() {
            let att = next_id;
            next_id += 1;
            let file = image.rsplit('/').next().unwrap_or("image");
            items.push_str(&format!(
                "<item><title>{}</title><wp:post_id>{att}</wp:post_id><wp:post_date>{wp_date}</wp:post_date><wp:post_date_gmt>{wp_date}</wp:post_date_gmt><wp:post_name>{}</wp:post_name><wp:status>inherit</wp:status><wp:post_parent>{post_id}</wp:post_parent><wp:post_type>attachment</wp:post_type><wp:attachment_url>{}</wp:attachment_url></item>\n",
                cdata(file),
                cdata(&format!("{slug}-cover")),
                cdata(&image),
            ));
            postmeta.push_str(&format!(
                "<wp:postmeta><wp:meta_key>{}</wp:meta_key><wp:meta_value>{}</wp:meta_value></wp:postmeta>\n",
                cdata("_thumbnail_id"),
                cdata(&att.to_string())
            ));
        }
        if let Some(m) = meta.iter().find(|m| str_of(m, "post_id") == id) {
            for (k, wp) in [("meta_title", "_yoast_wpseo_title"), ("meta_description", "_yoast_wpseo_metadesc")] {
                let v = str_of(m, k);
                if !v.is_empty() {
                    postmeta.push_str(&format!(
                        "<wp:postmeta><wp:meta_key>{}</wp:meta_key><wp:meta_value>{}</wp:meta_value></wp:postmeta>\n",
                        cdata(wp),
                        cdata(&v)
                    ));
                }
            }
        }
        let link = crate::url::encode_path(&format!("{base}/{slug}/"));
        items.push_str(&format!(
            "<item>\n<title>{title}</title>\n<link>{link}</link>\n<pubDate>{pub_date}</pubDate>\n<dc:creator>{author}</dc:creator>\n<guid isPermaLink=\"false\">{guid}</guid>\n<description></description>\n<content:encoded>{html}</content:encoded>\n<excerpt:encoded>{excerpt}</excerpt:encoded>\n<wp:post_id>{post_id}</wp:post_id>\n<wp:post_date>{wp_date}</wp:post_date>\n<wp:post_date_gmt>{wp_date}</wp:post_date_gmt>\n<wp:comment_status>open</wp:comment_status>\n<wp:ping_status>closed</wp:ping_status>\n<wp:post_name>{slug_c}</wp:post_name>\n<wp:status>{wp_status}</wp:status>\n<wp:post_parent>0</wp:post_parent>\n<wp:menu_order>0</wp:menu_order>\n<wp:post_type>{kind}</wp:post_type>\n<wp:post_password></wp:post_password>\n<wp:is_sticky>{sticky}</wp:is_sticky>\n{cats}{postmeta}</item>\n",
            title = cdata(&str_of(&p, "title")),
            link = xml_text(&link),
            author = cdata(&author),
            guid = xml_text(&format!("{base}/?p={id}")),
            html = cdata(&abs(&str_of(&p, "html"))),
            excerpt = cdata(&str_of(&p, "custom_excerpt")),
            slug_c = cdata(&slug),
            sticky = if p.get("featured").is_some_and(|f| f == &json!(true) || f == &json!(1)) { 1 } else { 0 },
        ));
    }
    out.push_str(&items);
    out.push_str("</channel>\n</rss>\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_in_another_script_stays_the_same() {
        let post = |slug: &str, title: &str| Incoming {
            slug: slug.into(),
            title: title.into(),
            kind: "post",
            ..Default::default()
        };
        let bangla = "%e0%a6%9a%e0%a7%8b%e0%a6%b0%e0%a6%be%e0%a6%87-%e0%a6%b8%e0%a7%82%e0%a6%a4%e0%a7%8d%e0%a6%b0";
        let read = |posts: Vec<Incoming>| -> Vec<String> {
            let data = Converted { posts, ..Default::default() }.to_ghost_data();
            data["posts"].as_array().unwrap().iter().map(|p| p["slug"].as_str().unwrap().to_string()).collect()
        };
        let slugs = read(vec![
            post(bangla, "x"),
            post(bangla, "x"),
            post(&bangla.to_uppercase().replace('-', "--"), "y"),
            post("plain-one", "z"),
            post("", "One & two"),
            post("", "আজকের খবর"),
        ]);
        assert_eq!(slugs[0], "চোরাই-সূত্র");
        assert_eq!(crate::url::encode_path(&slugs[0]), bangla, "the old address still works");
        assert_eq!(slugs[1], slugs[0], "the same post read twice is one post");
        assert_eq!(slugs[2], format!("{}-2", slugs[0]), "two posts are two");
        assert_eq!(slugs[3..], ["plain-one", "one-two", "আজকের-খবর"]);
        let long = &read(vec![post(&"%e0%a6%95".repeat(400), "x")])[0];
        assert_eq!(long.chars().count(), crate::slug::LONGEST);
    }

    const WXR: &str = r#"<?xml version="1.0" encoding="UTF-8" ?>
<rss version="2.0" xmlns:excerpt="http://wordpress.org/export/1.2/excerpt/" xmlns:content="http://purl.org/rss/1.0/modules/content/" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:wp="http://wordpress.org/export/1.2/">
<channel>
<title>Old blog</title>
<wp:category><wp:category_nicename>news</wp:category_nicename><wp:cat_name><![CDATA[News]]></wp:cat_name></wp:category>
<item>
<title>Hello &amp; welcome</title>
<content:encoded><![CDATA[First line
second line

Another paragraph]]></content:encoded>
<excerpt:encoded><![CDATA[<b>Short</b>]]></excerpt:encoded>
<wp:post_id>10</wp:post_id>
<wp:post_date_gmt><![CDATA[2021-03-04 05:06:07]]></wp:post_date_gmt>
<wp:post_name><![CDATA[hello-welcome]]></wp:post_name>
<wp:status><![CDATA[publish]]></wp:status>
<wp:post_type><![CDATA[post]]></wp:post_type>
<category domain="category" nicename="news"><![CDATA[News]]></category>
<category domain="post_tag" nicename="rust"><![CDATA[Rust]]></category>
<wp:postmeta><wp:meta_key><![CDATA[_thumbnail_id]]></wp:meta_key><wp:meta_value><![CDATA[11]]></wp:meta_value></wp:postmeta>
<wp:comment><wp:comment_content><![CDATA[nice]]></wp:comment_content><title>not mine</title></wp:comment>
</item>
<item>
<title>Cover</title>
<wp:post_id>11</wp:post_id>
<wp:post_type><![CDATA[attachment]]></wp:post_type>
<wp:status><![CDATA[inherit]]></wp:status>
<wp:attachment_url><![CDATA[https://old.example/cover.jpg]]></wp:attachment_url>
</item>
<item>
<title>About</title>
<content:encoded><![CDATA[<!-- wp:paragraph --><p>Me.</p><!-- /wp:paragraph -->]]></content:encoded>
<wp:post_id>12</wp:post_id>
<wp:post_name>about</wp:post_name>
<wp:status>draft</wp:status>
<wp:post_type>page</wp:post_type>
</item>
<item><title>Gone</title><wp:post_type>post</wp:post_type><wp:status>trash</wp:status></item>
</channel></rss>"#;

    #[test]
    fn a_wordpress_export_becomes_posts_pages_and_tags() {
        let c = wordpress(WXR).unwrap();
        assert_eq!(c.posts.len(), 2);
        assert_eq!(c.skipped, 2, "the attachment and the trashed post");
        let p = &c.posts[0];
        assert_eq!(p.title, "Hello & welcome");
        assert_eq!(p.slug, "hello-welcome");
        assert!(p.published);
        assert_eq!(p.html, "<p>First line<br>\nsecond line</p>\n<p>Another paragraph</p>");
        assert_eq!(p.excerpt, "Short");
        assert_eq!(p.feature_image, "https://old.example/cover.jpg");
        assert_eq!(p.published_at, "2021-03-04T05:06:07+00:00");
        assert_eq!(p.tags, vec![("News".into(), "news".into()), ("Rust".into(), "rust".into())]);
        let page = &c.posts[1];
        assert_eq!((page.kind, page.published), ("page", false));
        assert_eq!(page.html, "<p>Me.</p>");

        let data = c.to_ghost_data();
        assert_eq!(data["tags"].as_array().unwrap().len(), 2);
        assert_eq!(data["posts"][0]["status"], "published");
        assert_eq!(data["posts"][0]["tags"].as_array().unwrap().len(), 2);
        assert_eq!(data["posts"][1]["type"], "page");
    }

    #[test]
    fn something_else_is_not_mistaken_for_wordpress() {
        assert!(wordpress("<rss><channel></channel></rss>").is_err());
        assert!(!is_wordpress("{\"db\":[]}"));
    }

    #[test]
    fn a_medium_post_loses_its_repeated_title() {
        let html = r#"<html><body><article><header><h1 class="p-name">My story</h1></header>
<section data-field="subtitle" class="p-summary">A subtitle</section>
<section data-field="body" class="e-content"><section class="section"><div><h3 class="graf graf--h3 graf--title">My story</h3><p class="graf">Words.</p></div></section>
</section><footer><p><a href="https://medium.com/@me/my-story-1a2b3c4d5e6f" class="p-canonical">Canonical</a>
<time class="dt-published" datetime="2020-05-06T07:08:09.000Z">May 6</time></p></footer></article></body></html>"#;
        let p = medium_post(html, "posts/2020-05-06_My-story-1a2b3c4d5e6f.html").unwrap();
        assert_eq!(p.title, "My story");
        assert_eq!(p.slug, "my-story");
        assert!(p.published);
        assert!(!p.html.contains("graf--title") && p.html.contains("Words."), "{}", p.html);
        assert_eq!(p.excerpt, "A subtitle");
        assert_eq!(p.published_at, "2020-05-06T07:08:09.000Z");
        assert!(!medium_post(html, "posts/draft_x.html").unwrap().published);
    }

    #[test]
    fn rss_and_atom_feeds_become_posts() {
        let rss = r#"<?xml version="1.0"?><rss version="2.0" xmlns:content="http://purl.org/rss/1.0/modules/content/"><channel><title>x</title>
<item><title>One &amp; two</title><link>https://medium.com/@me/one-two-1a2b3c4d5e6f?source=rss</link><pubDate>Tue, 02 Mar 2021 10:00:00 GMT</pubDate>
<category>Rust</category><description>short</description><content:encoded><![CDATA[<p>Full</p>]]></content:encoded></item></channel></rss>"#;
        let c = feed(rss, "Medium").unwrap();
        assert_eq!(c.posts.len(), 1);
        let p = &c.posts[0];
        assert_eq!((p.title.as_str(), p.slug.as_str(), p.html.as_str()), ("One & two", "one-two", "<p>Full</p>"));
        assert_eq!(p.published_at, "2021-03-02T10:00:00+00:00");
        assert_eq!(p.tags, vec![("Rust".into(), String::new())]);

        let atom = r#"<feed xmlns="http://www.w3.org/2005/Atom"><entry><title type="html">Hi</title>
<link rel="alternate" href="https://x.blogspot.com/2020/01/hi-there.html"/><published>2020-01-01T00:00:00Z</published>
<category term="News"/><content type="html">&lt;p&gt;Body&lt;/p&gt;</content></entry></feed>"#;
        let c = feed(atom, "Blogger").unwrap();
        assert_eq!(c.posts[0].slug, "hi-there");
        assert_eq!(c.posts[0].html, "<p>Body</p>");
        assert!(feed("<html></html>", "x").is_err());
    }

    #[test]
    fn a_wordpress_export_reads_back_in() {
        let data = json!({
            "users": [{"id": "u1", "slug": "ann", "name": "Ann", "email": "a@x.test"}],
            "tags": [{"id": "t1", "slug": "news", "name": "News"}, {"id": "t2", "slug": "hash-x", "name": "#x", "visibility": "internal"}],
            "posts_tags": [{"post_id": "p1", "tag_id": "t1"}, {"post_id": "p1", "tag_id": "t2"}],
            "posts_authors": [{"post_id": "p1", "author_id": "u1"}],
            "posts": [
                {"id": "p1", "type": "post", "status": "published", "visibility": "public", "title": "A]]>B", "slug": "a-b",
                 "html": "<p><img src=\"__GHOST_URL__/content/images/x.jpg\"></p>", "published_at": "2024-02-03 04:05:06",
                 "feature_image": "__GHOST_URL__/content/images/cover.jpg"},
                {"id": "p2", "type": "page", "status": "published", "visibility": "paid", "title": "Paid page", "slug": "paid", "html": ""}
            ]
        });
        let xml = wordpress_export(&WxrSite { title: "Site", description: "", url: "https://me.test/" }, &data);
        assert!(xml.contains("https://me.test/content/images/x.jpg"), "absolute urls");
        assert!(!xml.contains("#x"), "internal tags stay home");
        let back = wordpress(&xml).unwrap();
        assert_eq!(back.posts.len(), 2);
        assert_eq!(back.posts[0].title, "A]]>B");
        assert_eq!(back.posts[0].feature_image, "https://me.test/content/images/cover.jpg");
        assert_eq!(back.posts[0].tags, vec![("News".into(), "news".into())]);
        assert_eq!(back.posts[0].published_at, "2024-02-03T04:05:06+00:00");
        assert_eq!(back.posts[1].visibility, "members", "paid goes across as private");
    }

    #[test]
    fn entities_decode() {
        assert_eq!(decode_entities("It&#8217;s &amp; &#x2014; &bogus; &"), "It’s & — &bogus; &");
    }

    #[test]
    fn substack_audiences_map_to_visibility() {
        let row = SubstackRow {
            post_id: "123.paid-one",
            post_date: "2022-01-02T03:04:05.000Z",
            is_published: "true",
            kind: "newsletter",
            audience: "only_paid",
            title: "Paid one",
            subtitle: "",
        };
        let p = substack_post(&row, "<p>Hi</p>").unwrap();
        assert_eq!((p.slug.as_str(), p.visibility, p.published), ("paid-one", "paid", true));
        assert!(substack_post(&SubstackRow { kind: "thread", ..row }, "").is_none());
    }
}
