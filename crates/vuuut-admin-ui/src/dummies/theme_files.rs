//! Theme demo content: dummy content a theme ships in its own folder.
//!
//! Any installed theme with a `demo/` folder is offered on the Dummy content
//! screen. The folder may hold
//!
//! * **Ghost exports** (`*.json`, the `{"db":[{"data":…}]}` file Ghost's
//!   *Export content* writes): tags, authors, posts, pages and the menus;
//! * **Shopify product CSVs** (`*.csv`): store products.
//!
//! One export may carry a `vuuut` object beside `db`, which Ghost ignores:
//!
//! ```json
//! { "vuuut": { "title": "Wellness studio",
//!              "description": "What the demo makes, in a sentence.",
//!              "tools": ["booking"],
//!              "theme_settings": { "visit_phone": "+44 117 496 0123" } },
//!   "db": [ … ] }
//! ```
//!
//! `tools` names tool samples to load with it (`store`, `directory`,
//! `courses`, `booking`, `booking-dental`, `booking-legal`, `podcast`, `portfolio`, `portfolio-studio`,
//! `events`, `jobs`, `properties`, `forums`, `community`), and
//! `theme_settings` fills the theme's custom settings where they are empty.
//!
//! Installing goes in through the repos, like every other dummy, never
//! through Universal import: that importer replaces a page with the same
//! slug, and a demo must never overwrite a page somebody wrote. Here an
//! existing post, page, tag, author or product is used as it is, and
//! everything new is recorded in the batch so it can be removed again.
//! Imported authors get the same unmatchable password as generated ones.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::{content, repo, repos, Kind, Menu, NO_PASSWORD};
use serde_json::{Map, Value};
use vuuut_core::{GhostError, Result};

/// Larger files are not read: a demo is a few hundred posts at most.
const MAX_FILE: u64 = 10 * 1024 * 1024;

/// Tool samples a theme file may ask for.
pub(super) const TOOL_KEYS: &[&str] = &["store", "directory", "courses", "booking", "podcast", "portfolio", "portfolio-studio", "booking-dental", "booking-legal", "interior-studio", "events", "jobs", "properties", "forums", "community"];

/// One theme's demo folder.
#[derive(Clone, Debug, Default)]
pub(crate) struct ThemeDemo {
    /// The theme's folder name.
    pub theme: String,
    pub title: String,
    pub description: String,
    /// Exports and CSVs, sorted by name.
    pub files: Vec<PathBuf>,
    /// Tool samples to load first, in the order given.
    pub tools: Vec<String>,
    /// Names in the header's `tools` this build does not know: reported
    /// when installing rather than dropped without a word.
    pub unknown_tools: Vec<String>,
    pub theme_settings: Map<String, Value>,
    /// The folder of installed themes it was found in.
    pub themes_dir: PathBuf,
    /// Field groups the theme asks for in `custom-fields.json` (Tools →
    /// Custom fields); added, where missing, before the posts that fill them.
    pub field_groups: usize,
    pub posts: usize,
    pub pages: usize,
    pub tags: usize,
    pub products: usize,
}

impl ThemeDemo {
    /// "16 posts, 1 page, 6 tags and 12 products", for the card.
    pub fn contents(&self) -> String {
        let mut parts = Vec::new();
        for (n, one, many) in [(self.posts, "post", "posts"), (self.pages, "page", "pages"), (self.tags, "tag", "tags"), (self.products, "product", "products"), (self.field_groups, "field group", "field groups")] {
            if n > 0 {
                parts.push(format!("{n} {}", if n == 1 { one } else { many }));
            }
        }
        vuuut_core::dummies::join_and(&parts)
    }
}

/// Every theme under `themes_dir` with something usable in `demo/`, by
/// folder name.
pub(crate) fn discover(themes_dir: &Path) -> Vec<ThemeDemo> {
    let Ok(entries) = std::fs::read_dir(themes_dir) else { return Vec::new() };
    let mut out: Vec<ThemeDemo> = entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|e| e.file_name().to_str().map(str::to_string))
        .filter(|name| !name.starts_with('.'))
        .filter_map(|name| read(themes_dir, &name))
        .collect();
    out.sort_by(|a, b| a.theme.cmp(&b.theme));
    out
}

/// One theme's demo, found by name among the installed themes — never by
/// joining a name from a form onto a path.
pub(crate) fn find(themes_dir: &Path, theme: &str) -> Option<ThemeDemo> {
    discover(themes_dir).into_iter().find(|d| d.theme == theme)
}

fn read(themes_dir: &Path, theme: &str) -> Option<ThemeDemo> {
    let dir = themes_dir.join(theme).join("demo");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .ok()?
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .filter(|e| e.metadata().is_ok_and(|m| m.len() <= MAX_FILE))
        .map(|e| e.path())
        .filter(|p| matches!(p.extension().and_then(|x| x.to_str()), Some("json" | "csv")))
        .collect();
    files.sort();
    let mut demo = ThemeDemo {
        theme: theme.to_string(),
        themes_dir: themes_dir.to_path_buf(),
        field_groups: crate::fields::theme_groups(themes_dir, theme).len(),
        ..Default::default()
    };
    for path in &files {
        match path.extension().and_then(|x| x.to_str()) {
            Some("json") => {
                let Some(doc) = std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) else { continue };
                let Some(data) = doc.pointer("/db/0/data") else { continue };
                for post in data["posts"].as_array().into_iter().flatten() {
                    if post["type"].as_str() == Some("page") {
                        demo.pages += 1;
                    } else {
                        demo.posts += 1;
                    }
                }
                demo.tags += data["tags"].as_array().map_or(0, Vec::len);
                if let Some(meta) = doc.get("vuuut").and_then(Value::as_object) {
                    if demo.title.is_empty() {
                        demo.title = meta.get("title").and_then(Value::as_str).unwrap_or_default().trim().to_string();
                        demo.description = meta.get("description").and_then(Value::as_str).unwrap_or_default().trim().to_string();
                    }
                    for tool in meta.get("tools").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
                        let list = if TOOL_KEYS.contains(&tool) { &mut demo.tools } else { &mut demo.unknown_tools };
                        if !list.iter().any(|t| t == tool) {
                            list.push(tool.to_string());
                        }
                    }
                    if let Some(Value::Object(s)) = meta.get("theme_settings") {
                        for (k, v) in s {
                            demo.theme_settings.entry(k.clone()).or_insert_with(|| v.clone());
                        }
                    }
                }
                demo.files.push(path.clone());
            }
            _ => {
                let Ok(text) = std::fs::read_to_string(path) else { continue };
                let rows = vuuut_core::shopify_csv::parse_rows(&text);
                let Some(head) = rows.first() else { continue };
                let Some(handle) = head.iter().position(|h| h.trim().eq_ignore_ascii_case("handle")) else { continue };
                let mut handles: Vec<&str> = rows.iter().skip(1).filter_map(|r| r.get(handle)).map(|h| h.trim()).filter(|h| !h.is_empty()).collect();
                handles.dedup();
                demo.products += handles.len();
                demo.files.push(path.clone());
            }
        }
    }
    if demo.files.is_empty() && demo.tools.is_empty() {
        return None;
    }
    Some(demo)
}

/// Install `demo`'s files into `batch`, adding its menu links to `menu`.
/// Tool samples are the caller's: they belong to the plan.
pub(super) async fn install(
    db: &vuuut_db::Db,
    settings: &vuuut_db::SettingsCache,
    batch: &str,
    user_id: &str,
    demo: &ThemeDemo,
    images: bool,
    menu: &mut Vec<(Menu, String, String)>,
) -> Result<Vec<(Kind, i64)>> {
    let mut made: HashMap<Kind, i64> = HashMap::new();
    // The fields first, so the posts' values have definitions to be read by.
    // Field groups are not dummies: like theme settings, they stay.
    if demo.field_groups > 0 {
        crate::fields::add_theme_groups(db, &demo.themes_dir, &demo.theme).await?;
    }
    let defs: Vec<vuuut_core::custom_fields::FieldDef> =
        repos::custom_fields::groups(db).await.into_iter().flat_map(|g| g.def.fields).collect();
    for path in &demo.files {
        let text = std::fs::read_to_string(path).map_err(|e| GhostError::Internal(format!("{}: {e}", path.display())))?;
        if path.extension().and_then(|x| x.to_str()) == Some("csv") {
            *made.entry(Kind::Products).or_default() += products(db, settings, batch, &text, images).await?;
            continue;
        }
        let doc: Value = serde_json::from_str(&text).map_err(|e| GhostError::BadRequest(format!("{} is not JSON: {e}", path.display())))?;
        let Some(data) = doc.pointer("/db/0/data") else { continue };
        for (kind, n) in export(db, batch, user_id, data, images, &defs, menu).await? {
            *made.entry(kind).or_default() += n;
        }
    }
    fill_theme_settings(db, settings, &demo.theme, &demo.theme_settings).await?;
    let mut out: Vec<(Kind, i64)> = made.into_iter().collect();
    out.sort_by_key(|(k, _)| *k);
    Ok(out)
}

fn text(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or_default().trim().to_string()
}

/// One Ghost export's tags, authors, posts, pages and menus.
async fn export(
    db: &vuuut_db::Db,
    batch: &str,
    user_id: &str,
    data: &Value,
    images: bool,
    defs: &[vuuut_core::custom_fields::FieldDef],
    menu: &mut Vec<(Menu, String, String)>,
) -> Result<Vec<(Kind, i64)>> {
    let rows = |key: &str| data[key].as_array().cloned().unwrap_or_default();
    let image = |v: &Value, key: &str| Some(text(v, key)).filter(|s| images && !s.is_empty());

    // Tags: one that already exists with the same visibility is used.
    let mut tag_ids: HashMap<String, String> = HashMap::new();
    let mut tags = 0;
    for t in rows("tags") {
        let (name, id) = (text(&t, "name"), text(&t, "id"));
        if name.is_empty() {
            continue;
        }
        let slug = Some(text(&t, "slug")).filter(|s| !s.is_empty()).unwrap_or_else(|| vuuut_core::slug::safe_string(&name));
        let visibility = if text(&t, "visibility") == "internal" || name.starts_with('#') { "internal" } else { "public" };
        if let Some(existing) = repos::tags::find_by_slug(db, &slug).await? {
            if existing.visibility == visibility {
                tag_ids.insert(id, existing.id);
            }
            continue;
        }
        let new = repos::tags::NewTag {
            name,
            slug: Some(slug),
            description: Some(text(&t, "description")).filter(|s| !s.is_empty()),
            feature_image: image(&t, "feature_image"),
            visibility: visibility.into(),
            accent_color: Some(text(&t, "accent_color")).filter(|s| !s.is_empty()),
            ..Default::default()
        };
        let created = repos::tags::insert(db, &new).await?;
        repo::record(db, batch, Kind::Tags, &created.id).await?;
        tag_ids.insert(id, created.id);
        tags += 1;
    }

    // Authors: an address already on the site is that person; anyone else
    // becomes an Author who cannot sign in.
    let mut author_ids: HashMap<String, String> = HashMap::new();
    let mut users = 0;
    for u in rows("users") {
        let (name, email, id) = (text(&u, "name"), text(&u, "email").to_ascii_lowercase(), text(&u, "id"));
        if name.is_empty() || !email.contains('@') {
            continue;
        }
        if let Some(existing) = repos::users::find_by_email(db, &email).await? {
            author_ids.insert(id, existing.id);
            continue;
        }
        let user = match repos::users::insert_staff(db, &name, &email, NO_PASSWORD, "Author").await {
            Ok(user) => user,
            Err(e) => {
                tracing::warn!("theme demo: author {email} skipped: {e}");
                continue;
            }
        };
        repo::set_user_profile(db, &user.id, &text(&u, "bio"), &text(&u, "location")).await?;
        if let Some(picture) = image(&u, "profile_image") {
            repo::set_user_image(db, &user.id, &picture).await?;
        }
        repo::record(db, batch, Kind::Users, &user.id).await?;
        author_ids.insert(id, user.id);
        users += 1;
    }

    let mut links = rows("posts_tags");
    links.sort_by_key(|l| l["sort_order"].as_i64().unwrap_or(0));
    let mut bylines = rows("posts_authors");
    bylines.sort_by_key(|l| l["sort_order"].as_i64().unwrap_or(0));
    let captions: HashMap<String, String> = rows("posts_meta")
        .iter()
        .filter_map(|m| Some((text(m, "post_id"), Some(text(m, "feature_image_caption")).filter(|c| !c.is_empty())?)))
        .collect();

    // Posts and pages. An address that is taken keeps what is there.
    let (mut posts, mut pages) = (0, 0);
    for p in rows("posts") {
        let (title, id) = (text(&p, "title"), text(&p, "id"));
        let post_type = if text(&p, "type") == "page" { "page" } else { "post" };
        let slug = Some(text(&p, "slug")).filter(|s| !s.is_empty()).unwrap_or_else(|| vuuut_core::slug::safe_string(&title));
        if title.is_empty() || repos::posts::find_by_slug(db, &slug, post_type, false).await?.is_some() {
            continue;
        }
        let lexical = Some(text(&p, "lexical"))
            .filter(|l| !l.is_empty())
            .or_else(|| vuuut_render::lexical::wrap_existing(None, Some(&text(&p, "html"))))
            .unwrap_or_else(|| vuuut_core::dummies::document(Vec::new()));
        let mut authors: Vec<String> = bylines.iter().filter(|l| text(l, "post_id") == id).filter_map(|l| author_ids.get(&text(l, "author_id")).cloned()).collect();
        authors.dedup();
        let author = authors.first().cloned().unwrap_or_else(|| user_id.to_string());
        let mut tags: Vec<String> = Vec::new();
        for t in links.iter().filter(|l| text(l, "post_id") == id).filter_map(|l| tag_ids.get(&text(l, "tag_id"))) {
            if !tags.contains(t) {
                tags.push(t.clone());
            }
        }
        let published = chrono::DateTime::parse_from_rfc3339(&text(&p, "published_at"))
            .map(|d| d.with_timezone(&chrono::Utc))
            .or_else(|_| chrono::NaiveDateTime::parse_from_str(&text(&p, "published_at"), "%Y-%m-%d %H:%M:%S").map(|d| d.and_utc()))
            .unwrap_or_else(|_| chrono::Utc::now());
        let featured = p["featured"].as_bool().unwrap_or(false) || p["featured"].as_i64().unwrap_or(0) != 0;
        let publish = text(&p, "status") != "draft";
        let mut new = content(&title, Some(&slug), &text(&p, "custom_excerpt"), &lexical, post_type, publish, Some(published), featured, image(&p, "feature_image").as_deref(), &author, tags);
        if authors.len() > 1 {
            new.author_ids = authors;
        }
        if matches!(text(&p, "visibility").as_str(), "members" | "paid") {
            new.visibility = text(&p, "visibility");
        }
        new.custom_template = Some(text(&p, "custom_template")).filter(|t| !t.is_empty());
        new.feature_image_caption = captions.get(&id).cloned().filter(|_| new.feature_image.is_some());
        new.custom_fields = field_values(&p["fields"], defs);
        let created = repos::posts::insert(db, &new, &author).await?;
        repo::record(db, batch, if post_type == "page" { Kind::Pages } else { Kind::Posts }, &created.id).await?;
        if post_type == "page" {
            pages += 1;
        } else {
            posts += 1;
        }
    }

    // Menus: the export's links, appended to the site's own by the caller.
    for s in rows("settings") {
        let which = match text(&s, "key").as_str() {
            "navigation" => Menu::Primary,
            "secondary_navigation" => Menu::Secondary,
            _ => continue,
        };
        let links: Vec<Value> = match &s["value"] {
            Value::String(raw) => serde_json::from_str(raw).unwrap_or_default(),
            Value::Array(a) => a.clone(),
            _ => Vec::new(),
        };
        for l in links {
            let (label, url) = (text(&l, "label"), text(&l, "url"));
            if !label.is_empty() && !url.is_empty() {
                menu.push((which, label, url));
            }
        }
    }
    Ok(vec![(Kind::Tags, tags), (Kind::Users, users), (Kind::Posts, posts), (Kind::Pages, pages)])
}

/// A post's `fields` from the file, kept only where a field of that key is
/// defined and the value passes its checks — exactly what the editor would
/// have accepted. `None` when nothing survives.
fn field_values(raw: &Value, defs: &[vuuut_core::custom_fields::FieldDef]) -> Option<String> {
    use vuuut_core::custom_fields::{form_value, read_value};
    let given = raw.as_object()?;
    let mut out = Map::new();
    for f in defs {
        let Some(v) = given.get(&f.key) else { continue };
        if let Ok(Some(clean)) = read_value(f, Some(&form_value(Some(v)))) {
            out.insert(f.key.clone(), clean);
        }
    }
    (!out.is_empty()).then(|| Value::Object(out).to_string())
}

/// A Shopify CSV's products. A handle already in the store is left alone.
async fn products(db: &vuuut_db::Db, settings: &vuuut_db::SettingsCache, batch: &str, text: &str, images: bool) -> Result<i64> {
    let currency = vuuut_core::ecom::Settings::read(|k| settings.get_str(k)).currency;
    let parsed = vuuut_core::shopify_csv::parse(text, &currency).map_err(GhostError::BadRequest)?;
    let mut n = 0;
    for p in parsed.products {
        if repos::ecom::product_by_handle(db, &p.handle).await?.is_some() {
            continue;
        }
        let pictures = if images { p.images.clone() } else { Vec::new() };
        let input = repos::ecom::ProductInput {
            handle: p.handle.clone(),
            title: p.title.clone(),
            status: if p.status == "archived" { "draft".into() } else { p.status.clone() },
            description_lexical: vuuut_render::lexical::wrap_existing(Some(""), Some(&p.body_html)).unwrap_or_default(),
            description_html: p.body_html.clone(),
            vendor: p.vendor.clone(),
            product_type: p.product_type.clone(),
            featured: p.tags.iter().any(|t| t.eq_ignore_ascii_case("featured")),
            tags: p.tags.clone(),
            images: pictures.clone(),
            options: p.options.clone(),
            seo_title: p.seo_title.clone(),
            seo_description: p.seo_description.clone(),
            requires_shipping: p.requires_shipping,
            taxable: p.taxable,
            ..Default::default()
        };
        let variants: Vec<repos::ecom::VariantInput> = p
            .variants
            .iter()
            .map(|v| repos::ecom::VariantInput {
                values: v.values.clone(),
                sku: v.sku.clone(),
                barcode: v.barcode.clone(),
                price_cents: v.price_cents,
                compare_at_cents: v.compare_at_cents,
                cost_cents: v.cost_cents,
                track_inventory: v.track,
                inventory: v.inventory,
                allow_backorder: v.backorder,
                weight_grams: v.grams,
                image: if pictures.contains(&v.image) { v.image.clone() } else { String::new() },
                ..Default::default()
            })
            .collect();
        let id = repos::ecom::save_product(db, None, &input, &variants, &[]).await?;
        repo::record(db, batch, Kind::Products, &id).await?;
        n += 1;
    }
    Ok(n)
}

/// Fill the theme's custom settings where they are empty. Not recorded:
/// harmless, and the owner may have kept them.
async fn fill_theme_settings(db: &vuuut_db::Db, settings: &vuuut_db::SettingsCache, theme: &str, fields: &Map<String, Value>) -> Result<()> {
    if fields.is_empty() {
        return Ok(());
    }
    let mut all = match settings.get("custom_theme_settings") {
        Some(Value::Object(m)) => m,
        _ => Map::new(),
    };
    let mut mine = all.get(theme).and_then(|v| v.as_object().cloned()).unwrap_or_default();
    let mut changed = false;
    for (key, value) in fields {
        if mine.get(key).is_none_or(|v| v.is_null() || v.as_str() == Some("")) {
            mine.insert(key.clone(), value.clone());
            changed = true;
        }
    }
    if changed {
        all.insert(theme.to_string(), Value::Object(mine));
        settings.set(db, "custom_theme_settings", &Value::Object(all)).await?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bundled() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/themes")
    }

    #[test]
    fn bundled_theme_demos_are_discovered_with_their_manifests() {
        let all = discover(&bundled());
        let atrium = all.iter().find(|d| d.theme == "atrium").expect("atrium ships a demo");
        assert_eq!(atrium.title, "Wellness studio");
        assert_eq!(atrium.tools, vec!["booking"]);
        assert_eq!(atrium.theme_settings["visit_phone"], "+44 117 496 0123");
        let plinth = all.iter().find(|d| d.theme == "plinth").expect("plinth ships a demo");
        assert!(plinth.products > 0, "the product CSV is counted");
        assert!(plinth.files.iter().any(|f| f.extension().is_some_and(|x| x == "csv")));
        assert!(find(&bundled(), "../atrium").is_none());
        assert!(find(&bundled(), "no-such-theme").is_none());
        let porchlight = all.iter().find(|d| d.theme == "porchlight").expect("porchlight ships a demo");
        assert_eq!(porchlight.tools, vec!["community"]);
        // Every bundled demo names only tools this build can load.
        for demo in &all {
            assert!(demo.unknown_tools.is_empty(), "{} asks for unknown tools {:?}", demo.theme, demo.unknown_tools);
        }
    }

    #[test]
    fn a_tool_this_build_does_not_know_is_kept_to_report_not_dropped() {
        let dir = std::env::temp_dir().join(format!("vuuut-demo-unknown-{}", std::process::id()));
        let demo_dir = dir.join("future").join("demo");
        std::fs::create_dir_all(&demo_dir).unwrap();
        std::fs::write(
            demo_dir.join("future.json"),
            r#"{"vuuut":{"title":"Future","tools":["community","hovercraft","hovercraft"]},"db":[{"data":{"posts":[],"tags":[]}}]}"#,
        )
        .unwrap();
        let demo = find(&dir, "future").expect("found");
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!(demo.tools, vec!["community"]);
        assert_eq!(demo.unknown_tools, vec!["hovercraft"]);
    }

    #[test]
    fn contents_reads_as_a_sentence() {
        let d = ThemeDemo { posts: 15, pages: 1, tags: 6, ..Default::default() };
        assert_eq!(d.contents(), "15 posts, 1 page and 6 tags");
    }
}
