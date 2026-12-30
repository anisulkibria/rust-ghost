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
//! `courses`, `booking`, `booking-dental`, `booking-legal`, `booking-hvac`, `booking-plumber`, `booking-restaurant`, `ims-university`, `events-university`, `jobs-university`, `ims-school`, `events-school`, `events-city`, `notices-ngo`, `events-ngo`, `events-tours`, `podcast`, `portfolio`, `portfolio-studio`, `interior-studio`, `photo-studio`,
//! `events`, `jobs`, `properties`, `forums`, `community`), and
//! `theme_settings` fills the theme's custom settings where they are empty.
//!
//! `accent_color` (`"#c2540a"`) is the colour the theme was designed with. The
//! demo makes it the site's accent colour (Settings → General), the one place
//! every theme and app takes its colour from; removing the demo puts back the
//! one the site had. A slider the demo draws in the same colour follows the
//! site's accent.
//!
//! `builder_home` names a layout in the theme's `builder/` folder
//! (`"nudge-homepage.json"`). The demo makes a published page called "Home"
//! with it, and that page is the homepage while the theme is active, in
//! place of the theme's `home.hbs`. Removing the demo takes the page away and
//! the theme's own homepage is back.
//!
//! A store theme can also ship the site's furniture — what it reads by
//! handle and cannot work without:
//!
//! * `collections`: store collections, `{handle, title, description, image,
//!   sort, rules: [{field, op, value}], match_all, parent}` (smart: `rules`,
//!   as on the Collections screen; manual: `products`, a list of product
//!   handles; `parent`: the handle of a department listed before it);
//! * `sliders`: Tools → Slider & Carousel, `{name, data}` where `data` is
//!   the slider document; the handle is made from `name`;
//! * `mega_menus`: Tools → Navigations & Menus, `{name, data, primary}`;
//!   `primary: true` puts it in place of the primary navigation when no
//!   mega menu is there yet;
//! * `menus`: extra menus, `{name, slug, items: [{label, url}]}`, which
//!   themes draw with `{{navigation type="slug"}}`;
//! * `maps`: Tools → Maps, `{name, slug, style, height, zoom, show_list,
//!   places: [{title, latitude, longitude, address, description, phone,
//!   url, category}]}` — what `{{map "slug"}}` draws;
//! * `calendars`: Tools → Calendars, `{name, slug, description, tint,
//!   default_view, entries: [{title, kind, in_days, days, start_time,
//!   end_time, location, summary, recur}]}` — dates relative to the install
//!   day, so a demo never shows a stale year;
//! * `reviews`: Tools → Reviews, reviews of the business `{author, role,
//!   company, rating, title, body, source, featured, days_ago}` — added only
//!   when the site has none yet;
//! * `forms`: Tools → Forms, `{name, fields: [{kind, label, required,
//!   placeholder, help, options}], submit_label, success_message}` — what a
//!   theme finds by name with `{{#get "forms" filter="name:'…'"}}`;
//! * `discounts`: E-commerce → Discounts, `{code, kind, value,
//!   min_subtotal_cents, once}`; `kind` is `percent`, `fixed` (in cents) or
//!   `free_shipping`;
//! * `popups`: Settings → Popups, `{name, kind, heading, body, button_label,
//!   button_url, success_message, email, after_seconds, every_days,
//!   surface}`; `email: true` asks for an address;
//! * `docs`: Apps → Docs & Updates, one entry a space, `{folder, kind, path,
//!   name, intro, search_hint, contact_text, contact_label, contact_url}`.
//!   `folder` is a folder beside the export with the pages as Markdown, laid
//!   out as the app's own import and export have them; `days_ago: 6` in a
//!   file's front matter dates the page from the day of the install. A space
//!   that has pages already is left as it is.
//!
//! Each is made only when nothing with that handle exists, and, like field
//! groups and theme settings, they are not dummies: removing the demo leaves
//! them, because the owner has likely edited them by then.
//!
//! Installing goes in through the repos, like every other dummy, never
//! through Universal import: that importer replaces a page with the same
//! slug, and a demo must never overwrite a page somebody wrote. Here an
//! existing post, page, tag, author or product is used as it is (the post and
//! the page every new site starts with become drafts while the demo is
//! installed, if nobody has edited them), and
//! everything new is recorded in the batch so it can be removed again.
//! Imported authors get the same unmatchable password as generated ones.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::{content, repo, repos, Kind, Menu, NO_PASSWORD};
use serde_json::{Map, Value};
use vuuut_core::{Result, VuuutError};

/// Larger files are not read: a demo is a few hundred posts at most.
const MAX_FILE: u64 = 10 * 1024 * 1024;

/// The site fixtures a manifest may carry (see the module docs).
const FIXTURES: &[&str] =
    &["collections", "sliders", "mega_menus", "menus", "maps", "calendars", "reviews", "forms", "discounts", "popups"];

/// Tool samples a theme file may ask for.
pub(super) const TOOL_KEYS: &[&str] = &[
    "store",
    "directory",
    "courses",
    "courses-languages",
    "booking",
    "podcast",
    "podcast-crime",
    "podcast-network",
    "portfolio",
    "portfolio-studio",
    "booking-dental",
    "booking-legal",
    "booking-hvac",
    "booking-plumber",
    "booking-restaurant",
    "interior-studio",
    "photo-studio",
    "agency-studio",
    "factory",
    "growth-agency",
    "growth-consultant",
    "designer-developer",
    "designer-photographer",
    "product-designer",
    "events",
    "jobs",
    "docs",
    "ims",
    "ims-university",
    "events-university",
    "jobs-university",
    "ims-school",
    "events-school",
    "notices-school",
    "notices-university",
    "notices-office",
    "events-city",
    "notices-ngo",
    "events-ngo",
    "events-tours",
    "properties",
    "forums",
    "community",
    "reviews",
    "reviews-dental",
    "reviews-law",
    "reviews-trades",
    "reviews-studio",
];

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
    /// The site's accent colour with this demo; empty when it brings none.
    pub accent_color: String,
    /// The layout in the theme's `builder/` folder that becomes the page
    /// "Home"; empty when the demo keeps the theme's own homepage.
    pub builder_home: String,
    /// The folder of installed themes it was found in.
    pub themes_dir: PathBuf,
    /// Field groups the theme asks for in `custom-fields.json` (Tools →
    /// Custom fields); added, where missing, before the posts that fill them.
    pub field_groups: usize,
    /// `collections`, `sliders`, `mega_menus` and `menus` from the manifest.
    pub fixtures: Map<String, Value>,
    /// Spaces for Docs & Updates, with the files of each.
    pub docs: Vec<DocsSet>,
    pub posts: usize,
    pub pages: usize,
    pub tags: usize,
    pub products: usize,
}

/// One space of Docs & Updates a theme ships.
#[derive(Clone, Debug, Default)]
pub(crate) struct DocsSet {
    pub space: vuuut_core::docs::Space,
    /// `(path, text)`, as an import reads them.
    pub files: Vec<(String, String)>,
}

impl DocsSet {
    /// Its pages: the files that are not a section's own.
    fn pages(&self) -> usize {
        self.files.iter().filter(|(p, _)| p.rsplit('/').next() != Some("_index.md")).count()
    }
}

/// "28 documentation pages", for the card and for what an install says.
pub(super) fn docs_pages(n: usize) -> String {
    format!("{n} documentation page{}", if n == 1 { "" } else { "s" })
}

impl ThemeDemo {
    /// "16 posts, 1 page, 6 tags and 12 products", for the card.
    pub fn contents(&self) -> String {
        let mut parts = Vec::new();
        let docs: usize = self.docs.iter().map(DocsSet::pages).sum();
        if docs > 0 {
            parts.push(docs_pages(docs));
        }
        for (n, one, many) in [
            (self.posts, "post", "posts"),
            (self.pages, "page", "pages"),
            (self.tags, "tag", "tags"),
            (self.products, "product", "products"),
            (self.field_groups, "field group", "field groups"),
        ] {
            if n > 0 {
                parts.push(format!("{n} {}", if n == 1 { one } else { many }));
            }
        }
        vuuut_core::demos::join_and(&parts)
    }
}

/// Every theme under `themes_dir` with something usable in `demo/`, by
/// folder name.
pub(crate) fn discover(themes_dir: &Path) -> Vec<ThemeDemo> {
    let Ok(entries) = std::fs::read_dir(themes_dir) else { return Vec::new() };
    let mut out: Vec<ThemeDemo> = entries
        .flatten()
        // `path().is_dir()` follows a link: a theme folder linked in from a
        // themes checkout is still a theme.
        .filter(|e| e.path().is_dir())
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
                let Some(doc) = std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok())
                else {
                    continue;
                };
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
                        demo.description =
                            meta.get("description").and_then(Value::as_str).unwrap_or_default().trim().to_string();
                    }
                    for tool in
                        meta.get("tools").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str)
                    {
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
                    if demo.accent_color.is_empty() {
                        let own = meta.get("accent_color").and_then(Value::as_str).unwrap_or_default();
                        demo.accent_color = vuuut_core::sliders::colour(own, "");
                    }
                    if let Some(file) = meta.get("builder_home").and_then(Value::as_str) {
                        let there = crate::builder::theme_layout_path(themes_dir, theme, file);
                        if demo.builder_home.is_empty() && there.is_some_and(|p| p.is_file()) {
                            demo.builder_home = file.to_string();
                            demo.pages += 1;
                        }
                    }
                    for set in meta.get("docs").and_then(Value::as_array).into_iter().flatten() {
                        demo.docs.extend(docs_set(&dir, set));
                    }
                    for key in FIXTURES {
                        if let Some(Value::Array(list)) = meta.get(*key) {
                            let Value::Array(have) =
                                demo.fixtures.entry(key.to_string()).or_insert_with(|| Value::Array(Vec::new()))
                            else {
                                continue;
                            };
                            have.extend(list.iter().cloned());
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
                let mut handles: Vec<&str> = rows
                    .iter()
                    .skip(1)
                    .filter_map(|r| r.get(handle))
                    .map(|h| h.trim())
                    .filter(|h| !h.is_empty())
                    .collect();
                handles.dedup();
                demo.products += handles.len();
                demo.files.push(path.clone());
            }
        }
    }
    if demo.files.is_empty() && demo.tools.is_empty() {
        return None;
    }
    follow_accent(&mut demo);
    Some(demo)
}

/// A slider drawn in the demo's accent colour follows the site's from then on.
fn follow_accent(demo: &mut ThemeDemo) {
    let Some(Value::Array(sliders)) = demo.fixtures.get_mut("sliders") else { return };
    for slider in sliders {
        for key in ["accent", "panel_color"] {
            let colour = slider.pointer_mut(&format!("/data/style/{key}"));
            if let Some(c) = colour.filter(|c| c.as_str().is_some_and(|c| c.eq_ignore_ascii_case(&demo.accent_color))) {
                *c = vuuut_core::sliders::SITE.into();
            }
        }
    }
}

/// One entry of the manifest's `docs`. `None` when it names no folder here,
/// no address a space may have, or no pages.
fn docs_set(demo: &Path, set: &Value) -> Option<DocsSet> {
    use vuuut_core::docs as rules;
    let folder = text(set, "folder");
    // A name, never a path out of the demo folder.
    if folder.is_empty() || !folder.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
        return None;
    }
    let mut files = Vec::new();
    markdown_files(&demo.join(&folder), "", &mut files);
    files.sort();
    let form = |key: &str| match key {
        "visible" => "1".to_string(),
        "sort_order" => rules::first_space(&text(set, "kind")).sort_order.to_string(),
        key => text(set, key),
    };
    let set = DocsSet { space: rules::space_from_form(form).ok()?, files };
    (set.pages() > 0).then_some(set)
}

/// The Markdown files in `dir` and the folders in it, as `(path, text)`.
fn markdown_files(dir: &Path, prefix: &str, out: &mut Vec<(String, String)>) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let (Ok(kind), Some(name)) = (e.file_type(), e.file_name().to_str().map(str::to_string)) else { continue };
        let path = format!("{prefix}{name}");
        if kind.is_dir() && prefix.matches('/').count() < 3 {
            markdown_files(&e.path(), &format!("{path}/"), out);
        } else if kind.is_file()
            && name.ends_with(".md")
            && out.len() < vuuut_core::docs::MAX_IMPORT_FILES
            && e.metadata().is_ok_and(|m| m.len() <= MAX_FILE)
        {
            if let Ok(text) = std::fs::read_to_string(e.path()) {
                out.push((path, text));
            }
        }
    }
}

/// `days_ago: 6` in front matter → the `published` and `updated` days an
/// import reads.
fn dated(text: &str, today: chrono::NaiveDate) -> String {
    let Some((head, body)) = text.strip_prefix("---\n").and_then(|r| r.split_once("\n---\n")) else {
        return text.to_string();
    };
    let head: Vec<String> = head
        .lines()
        .map(|l| match l.strip_prefix("days_ago:").and_then(|n| n.trim().parse::<i64>().ok()) {
            Some(n) => {
                let day = today - chrono::Duration::days(n.clamp(0, 3650));
                format!("published: \"{day}\"\nupdated: \"{day}\"")
            }
            None => l.to_string(),
        })
        .collect();
    format!("---\n{}\n---\n{body}", head.join("\n"))
}

/// The theme's spaces of Docs & Updates and their pages; returns how many
/// pages were made. The caller records the new rows.
async fn docs(db: &vuuut_db::Db, settings: &vuuut_db::SettingsCache, sets: &[DocsSet]) -> Result<usize> {
    use repos::docs as repo;
    use vuuut_core::docs as rules;
    let today = chrono::Utc::now().date_naive();
    let mut made = 0;
    for set in sets {
        let mut space = set.space.clone();
        if let Some(there) = repo::spaces(db).await.into_iter().find(|s| s.path == space.path) {
            let empty = there.kind == space.kind
                && repo::articles(db, Some(&there.id)).await.is_empty()
                && repo::sections(db, Some(&there.id)).await.is_empty();
            if !empty {
                continue;
            }
            // The one the app made when it was first opened, never touched:
            // the theme's takes its place, and leaves with the demo.
            if (rules::Space { id: String::new(), ..there.clone() }) == rules::first_space(&there.kind) {
                repo::delete_space(db, &there.id).await?;
            } else {
                space = there;
            }
        }
        let files: Vec<(String, String)> = set.files.iter().map(|(p, t)| (p.clone(), dated(t, today))).collect();
        let import =
            rules::read_import(&files, |slug| space.link(&format!("{slug}/"))).map_err(VuuutError::BadRequest)?;
        if space.id.is_empty() {
            space.id = repo::save_space(db, &space).await?;
        }
        made += vuuut_api::docs::import(db, &space, &import, false).await?.added;
    }
    if made > 0 && !rules::Settings::read(|k| settings.get(k)).enabled {
        settings.set(db, rules::SETTING_ENABLED, &serde_json::json!(true)).await?;
    }
    Ok(made)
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
    menu: &mut Vec<(Menu, String, String, serde_json::Value)>,
) -> Result<(Vec<(Kind, i64)>, usize)> {
    let mut made: HashMap<Kind, i64> = HashMap::new();
    // The fields first, so the posts' values have definitions to be read by.
    // Field groups, and below the collections, sliders, mega menus, maps,
    // calendars and reviews, live in tool tables: every new row is recorded
    // so removing the demo removes them. (The theme's custom settings, the
    // accent colour and menus are recorded by `generate`, which compares
    // every setting.)
    if demo.field_groups > 0 {
        let before = repo::tool_rows_before(db).await?;
        crate::fields::add_theme_groups(db, &demo.themes_dir, &demo.theme).await?;
        repo::record_tool_rows(db, batch, &before).await?;
    }
    let defs: Vec<vuuut_core::custom_fields::FieldDef> =
        repos::custom_fields::groups(db).await.into_iter().flat_map(|g| g.def.fields).collect();
    for path in &demo.files {
        let text =
            std::fs::read_to_string(path).map_err(|e| VuuutError::Internal(format!("{}: {e}", path.display())))?;
        if path.extension().and_then(|x| x.to_str()) == Some("csv") {
            *made.entry(Kind::Products).or_default() += products(db, settings, batch, &text, images).await?;
            continue;
        }
        let doc: Value = serde_json::from_str(&text)
            .map_err(|e| VuuutError::BadRequest(format!("{} is not JSON: {e}", path.display())))?;
        let Some(data) = doc.pointer("/db/0/data") else { continue };
        for (kind, n) in export(db, batch, user_id, data, images, &defs, menu).await? {
            *made.entry(kind).or_default() += n;
        }
    }
    fill_theme_settings(db, settings, &demo.theme, &demo.theme_settings).await?;
    if !demo.accent_color.is_empty() {
        settings.set(db, "accent_color", &serde_json::json!(demo.accent_color)).await?;
    }
    if builder_home(db, settings, batch, user_id, demo).await? {
        *made.entry(Kind::Pages).or_default() += 1;
    }
    let before = repo::tool_rows_before(db).await?;
    fixtures(db, settings, &demo.fixtures, images).await?;
    let pages = docs(db, settings, &demo.docs).await?;
    repo::record_tool_rows(db, batch, &before).await?;
    let mut out: Vec<(Kind, i64)> = made.into_iter().collect();
    out.sort_by_key(|(k, _)| *k);
    Ok((out, pages))
}

/// The page "Home": the theme's homepage as a page of the builder, live at
/// once and the homepage while this theme is active. Says whether it was
/// made; one that is there already, this demo's or the owner's own choice for
/// this theme, is left as it is. (`generate` compares every setting, so the
/// homepage goes back to what it was when the demo is removed.)
async fn builder_home(
    db: &vuuut_db::Db,
    settings: &vuuut_db::SettingsCache,
    batch: &str,
    user_id: &str,
    demo: &ThemeDemo,
) -> Result<bool> {
    use vuuut_core::builder as rules;
    if demo.builder_home.is_empty() {
        return Ok(false);
    }
    if let Some(id) = repos::builder::theme_homepage(settings, &demo.theme) {
        if repos::posts::find_by_id(db, &id).await?.is_some() {
            return Ok(false);
        }
    }
    let import = match crate::builder::theme_layout(&demo.themes_dir, &demo.theme, &demo.builder_home).await {
        Ok(import) => import,
        // The theme's own homepage is still there to show.
        Err(e) => {
            tracing::warn!("theme demo: the {} homepage layout was not used: {e}", demo.theme);
            return Ok(false);
        }
    };
    if !rules::Settings::read(|k| settings.get_str(k)).enabled {
        settings.set(db, rules::SETTING_ENABLED, &serde_json::json!(true)).await?;
    }
    // Like a page made in the builder: no text of its own.
    let new = repos::posts::NewPost {
        title: "Home".into(),
        slug: Some("home".into()),
        post_type: "page".into(),
        status: "published".into(),
        visibility: "public".into(),
        published_at: Some(vuuut_core::dates::now_db()),
        show_title_and_feature_image: Some(false),
        author_ids: vec![user_id.to_string()],
        ..Default::default()
    };
    let page = repos::posts::insert(db, &new, user_id).await?;
    repo::record(db, batch, Kind::Pages, &page.id).await?;
    crate::builder::save_live_layout(db, settings, &page.id, &import.layout, user_id).await?;
    repos::builder::set_theme_homepage(db, settings, &demo.theme, Some(&page.id)).await?;
    Ok(true)
}

/// A theme's documentation alone, as an app sample, recorded in `batch`.
pub(super) async fn install_docs(
    db: &vuuut_db::Db,
    settings: &vuuut_db::SettingsCache,
    batch: &str,
    demo: &ThemeDemo,
) -> Result<usize> {
    let before = repo::tool_rows_before(db).await?;
    let made = docs(db, settings, &demo.docs).await?;
    repo::record_tool_rows(db, batch, &before).await?;
    Ok(made)
}

/// Themes whose demo ships documentation, by folder name.
pub(super) fn docs_sets(themes_dir: &Path) -> Vec<String> {
    discover(themes_dir).into_iter().filter(|d| !d.docs.is_empty()).map(|d| d.theme).collect()
}

/// A theme's store content alone, as an app sample: its product CSVs and the
/// collections and discount codes in its manifest, recorded in `batch`. No posts, pages, menus
/// or theme settings: those stay with the theme's own demo. `None` when the
/// theme ships no products.
pub(super) async fn install_store(
    db: &vuuut_db::Db,
    settings: &vuuut_db::SettingsCache,
    batch: &str,
    demo: &ThemeDemo,
    images: bool,
) -> Result<Option<i64>> {
    let csvs: Vec<&PathBuf> =
        demo.files.iter().filter(|p| p.extension().and_then(|x| x.to_str()) == Some("csv")).collect();
    if csvs.is_empty() {
        return Ok(None);
    }
    let mut n = 0;
    for path in csvs {
        let text =
            std::fs::read_to_string(path).map_err(|e| VuuutError::Internal(format!("{}: {e}", path.display())))?;
        n += products(db, settings, batch, &text, images).await?;
    }
    let mut only: Map<String, Value> = Map::new();
    for key in ["collections", "discounts"] {
        if let Some(c) = demo.fixtures.get(key) {
            only.insert(key.into(), c.clone());
        }
    }
    let before = repo::tool_rows_before(db).await?;
    fixtures(db, settings, &only, images).await?;
    repo::record_tool_rows(db, batch, &before).await?;
    Ok(Some(n))
}

/// Themes whose demo ships store products, as `(theme, title)`.
pub(super) fn store_sets(themes_dir: &Path) -> Vec<(String, String)> {
    discover(themes_dir)
        .into_iter()
        .filter(|d| d.files.iter().any(|p| p.extension().and_then(|x| x.to_str()) == Some("csv")))
        .map(|d| {
            let name = d.theme.clone();
            (name, d.title.clone())
        })
        .collect()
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
    menu: &mut Vec<(Menu, String, String, serde_json::Value)>,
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
        let slug = Some(text(&t, "slug")).filter(|s| !s.is_empty()).unwrap_or_else(|| vuuut_core::slug::for_url(&name));
        let visibility =
            if text(&t, "visibility") == "internal" || name.starts_with('#') { "internal" } else { "public" };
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
        let slug =
            Some(text(&p, "slug")).filter(|s| !s.is_empty()).unwrap_or_else(|| vuuut_core::slug::for_url(&title));
        if title.is_empty() {
            continue;
        }
        // …except the About page of a new site, which the demo's replaces.
        if let Some(there) = repos::posts::find_by_slug(db, &slug, post_type, false).await? {
            if !repo::set_starter_aside(db, batch, &there.id, true).await? {
                continue;
            }
        }
        let lexical = Some(text(&p, "lexical"))
            .filter(|l| !l.is_empty())
            .or_else(|| vuuut_render::lexical::wrap_existing(None, Some(&text(&p, "html"))))
            .unwrap_or_else(|| vuuut_core::demos::document(Vec::new()));
        let mut authors: Vec<String> = bylines
            .iter()
            .filter(|l| text(l, "post_id") == id)
            .filter_map(|l| author_ids.get(&text(l, "author_id")).cloned())
            .collect();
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
            .or_else(|_| {
                chrono::NaiveDateTime::parse_from_str(&text(&p, "published_at"), "%Y-%m-%d %H:%M:%S")
                    .map(|d| d.and_utc())
            })
            .unwrap_or_else(|_| chrono::Utc::now());
        let featured = p["featured"].as_bool().unwrap_or(false) || p["featured"].as_i64().unwrap_or(0) != 0;
        let publish = text(&p, "status") != "draft";
        let mut new = content(
            &title,
            Some(&slug),
            &text(&p, "custom_excerpt"),
            &lexical,
            post_type,
            publish,
            Some(published),
            featured,
            image(&p, "feature_image").as_deref(),
            &author,
            tags,
        );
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

    // Membership tiers and their benefits: a theme's pricing reads them.
    // A tier whose name or slug the site already has is left alone.
    let benefit_names: HashMap<String, String> =
        rows("benefits").iter().map(|b| (text(b, "id"), text(b, "name"))).collect();
    let mut links = rows("products_benefits");
    links.sort_by_key(|l| l["sort_order"].as_i64().unwrap_or(0));
    let now = vuuut_core::dates::now_db();
    for t in rows("products") {
        let name = text(&t, "name");
        if name.is_empty() || text(&t, "type") == "free" {
            continue;
        }
        let slug = Some(text(&t, "slug")).filter(|s| !s.is_empty()).unwrap_or_else(|| vuuut_core::slug::for_url(&name));
        let taken: Option<String> = sqlx::query_scalar("SELECT id FROM products WHERE slug = ? OR name = ? LIMIT 1")
            .bind(&slug)
            .bind(&name)
            .fetch_optional(db)
            .await
            .map_err(|e| VuuutError::Db(e.to_string()))?;
        if taken.is_some() {
            continue;
        }
        let id = vuuut_core::ids::new_id();
        let price = |k: &str| t[k].as_i64().filter(|p| *p >= 0);
        sqlx::query(
            "INSERT INTO products (id, name, slug, active, visibility, trial_days, description, type, currency, monthly_price, yearly_price, created_at, updated_at) \
             VALUES (?, ?, ?, 1, 'public', ?, ?, 'paid', ?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(&name)
        .bind(&slug)
        .bind(t["trial_days"].as_i64().unwrap_or(0))
        .bind(Some(text(&t, "description")).filter(|d| !d.is_empty()))
        .bind(Some(text(&t, "currency")).filter(|c| !c.is_empty()).unwrap_or_else(|| "usd".into()).to_ascii_lowercase())
        .bind(price("monthly_price"))
        .bind(price("yearly_price"))
        .bind(&now)
        .bind(&now)
        .execute(db)
        .await
        .map_err(|e| VuuutError::Db(e.to_string()))?;
        repo::record_row(db, batch, "products", &id).await?;
        let old_id = text(&t, "id");
        for (n, l) in links.iter().filter(|l| text(l, "product_id") == old_id).enumerate() {
            let Some(bname) = benefit_names.get(&text(l, "benefit_id")).filter(|b| !b.is_empty()) else { continue };
            let existing: Option<String> = sqlx::query_scalar("SELECT id FROM benefits WHERE name = ? LIMIT 1")
                .bind(bname)
                .fetch_optional(db)
                .await
                .map_err(|e| VuuutError::Db(e.to_string()))?;
            let bid = match existing {
                Some(b) => b,
                None => {
                    let bid = vuuut_core::ids::new_id();
                    let bslug = format!("{}-{}", vuuut_core::slug::safe_string(bname), &bid[..6]);
                    sqlx::query("INSERT INTO benefits (id, name, slug, created_at, updated_at) VALUES (?, ?, ?, ?, ?)")
                        .bind(&bid)
                        .bind(bname)
                        .bind(&bslug)
                        .bind(&now)
                        .bind(&now)
                        .execute(db)
                        .await
                        .map_err(|e| VuuutError::Db(e.to_string()))?;
                    repo::record_row(db, batch, "benefits", &bid).await?;
                    bid
                }
            };
            let lid = vuuut_core::ids::new_id();
            sqlx::query("INSERT INTO products_benefits (id, product_id, benefit_id, sort_order) VALUES (?, ?, ?, ?)")
                .bind(&lid)
                .bind(&id)
                .bind(&bid)
                .bind(n as i64)
                .execute(db)
                .await
                .map_err(|e| VuuutError::Db(e.to_string()))?;
            repo::record_row(db, batch, "products_benefits", &lid).await?;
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
                menu.push((
                    which,
                    label,
                    url,
                    l.get("children")
                        .filter(|c| c.as_array().is_some_and(|a| !a.is_empty()))
                        .cloned()
                        .unwrap_or(Value::Null),
                ));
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
async fn products(
    db: &vuuut_db::Db,
    settings: &vuuut_db::SettingsCache,
    batch: &str,
    text: &str,
    images: bool,
) -> Result<i64> {
    let currency = vuuut_core::ecom::Settings::read(|k| settings.get_str(k)).currency;
    let parsed = vuuut_core::shopify_csv::parse(text, &currency).map_err(VuuutError::BadRequest)?;
    let mut made = Vec::new();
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
            excerpt: p.excerpt.clone().unwrap_or_default(),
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
        made.push(id);
    }
    repos::ecom::published_together(db, &made).await?;
    let n = made.len() as i64;
    // A theme that ships products shows them through `{{#get "products"}}`,
    // which is empty while the store is off; open it, as the portfolio and
    // other tool samples switch their tool on.
    if n > 0 && !vuuut_core::ecom::Settings::read(|k| settings.get_str(k)).enabled {
        settings.set_many(db, &[("ecom_enabled", serde_json::json!(true))]).await?;
    }
    Ok(n)
}

fn list<'a>(fixtures: &'a Map<String, Value>, key: &str) -> impl Iterator<Item = &'a Value> {
    fixtures.get(key).and_then(Value::as_array).into_iter().flatten()
}

/// The manifest's collections, sliders, mega menus and extra menus, each
/// only where its handle is free. The caller records the new rows.
async fn fixtures(
    db: &vuuut_db::Db,
    settings: &vuuut_db::SettingsCache,
    fixtures: &Map<String, Value>,
    images: bool,
) -> Result<()> {
    use vuuut_core::ecom as rules;
    let currency = rules::Settings::read(|k| settings.get_str(k)).currency;
    for c in list(fixtures, "collections") {
        let handle = rules::handleize(&text(c, "handle"));
        if handle.is_empty() || repos::ecom::collection_by_handle(db, &handle).await.is_some() {
            continue;
        }
        let triples: Vec<(String, String, String)> = c["rules"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|r| (text(r, "field"), text(r, "op"), text(r, "value")))
            .collect();
        let smart_rules = rules::build_rules(&triples, &currency);
        let manual: Vec<String> =
            c["products"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect();
        let input = repos::ecom::CollectionInput {
            handle: handle.clone(),
            title: Some(text(c, "title")).filter(|t| !t.is_empty()).unwrap_or_else(|| handle.clone()),
            description: text(c, "description"),
            image: if images { text(c, "image") } else { String::new() },
            kind: if smart_rules.is_empty() { "manual".into() } else { "smart".into() },
            rules: smart_rules,
            match_all: c["match_all"].as_bool().unwrap_or(false),
            sort: rules::sort_key(&text(c, "sort")).to_string(),
            published: c["published"].as_bool().unwrap_or(true),
            seo_title: text(c, "seo_title"),
            seo_description: text(c, "seo_description"),
            // by handle; the department comes earlier in the list
            parent_id: match rules::handleize(&text(c, "parent")) {
                h if h.is_empty() => String::new(),
                h => repos::ecom::collection_by_handle(db, &h)
                    .await
                    .filter(|p| p.parent_id.is_empty())
                    .map(|p| p.id)
                    .unwrap_or_default(),
            },
        };
        let id = repos::ecom::save_collection(db, None, &input).await?;
        if !manual.is_empty() {
            let mut ids = Vec::new();
            for h in &manual {
                if let Some(p) = repos::ecom::product_by_handle(db, h).await? {
                    ids.push(p.id);
                }
            }
            repos::ecom::set_manual_ids(db, &id, &ids).await?;
        }
    }
    for s in list(fixtures, "sliders") {
        let name = text(s, "name");
        let handle = vuuut_core::sliders::slugify(&name);
        if name.is_empty() || repos::sliders::find_by_handle(db, &handle).await?.is_some() {
            continue;
        }
        let mut data: vuuut_core::sliders::Slider = serde_json::from_value(s["data"].clone()).unwrap_or_default();
        if !images {
            data.slides.iter_mut().for_each(|slide| slide.image.clear());
        }
        repos::sliders::insert(db, &name, "active", &data).await?;
    }
    for m in list(fixtures, "mega_menus") {
        let name = text(m, "name");
        let handle = vuuut_core::menus::mega::slugify(&name);
        if name.is_empty() || repos::menus::find_by_handle(db, &handle).await?.is_some() {
            continue;
        }
        let data: vuuut_core::menus::mega::MegaMenu = serde_json::from_value(m["data"].clone()).unwrap_or_default();
        let id = repos::menus::insert(db, &name, &data).await?;
        let primary_free = settings.get_str("mega_menu_primary").is_none_or(|h| h.trim().is_empty());
        if m["primary"].as_bool() == Some(true) && primary_free {
            let saved = repos::menus::find(db, &id).await?.map(|r| r.slug).unwrap_or(handle);
            settings.set(db, "mega_menu_primary", &Value::String(saved)).await?;
        }
    }
    for m in list(fixtures, "maps") {
        let name = text(m, "name");
        let handle = vuuut_core::directory::slugify(
            &Some(text(m, "slug")).filter(|h| !h.is_empty()).unwrap_or_else(|| name.clone()),
        );
        if name.is_empty() || repos::maps::find_by_handle(db, &handle).await?.is_some() {
            continue;
        }
        let num = |k: &str, d: i64| m[k].as_i64().unwrap_or(d).to_string();
        let form: HashMap<String, String> = [
            ("name", name.clone()),
            ("slug", handle),
            ("style", text(m, "style")),
            ("height", num("height", 420)),
            ("zoom", num("zoom", 0)),
            ("source", "places".to_string()),
            ("show_list", if m["show_list"].as_bool().unwrap_or(false) { "1".into() } else { String::new() }),
            ("search", if m["search"].as_bool().unwrap_or(false) { "1".into() } else { String::new() }),
            ("pin_tint", text(m, "pin")),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect();
        let Ok(input) = vuuut_core::maps::MapInput::from_form(&form) else { continue };
        let id = repos::maps::create(db, &input).await?;
        for p in m["places"].as_array().into_iter().flatten() {
            let pf: HashMap<String, String> =
                ["title", "latitude", "longitude", "address", "description", "phone", "url", "category", "tint"]
                    .iter()
                    .map(|k| {
                        (
                            k.to_string(),
                            match &p[*k] {
                                Value::Number(n) => n.to_string(),
                                v => v.as_str().unwrap_or("").to_string(),
                            },
                        )
                    })
                    .collect();
            if let Ok(place) = vuuut_core::maps::PlaceInput::from_form(&pf) {
                repos::maps::save_place(db, None, &id, &place).await?;
            }
        }
    }
    for c in list(fixtures, "calendars") {
        let name = text(c, "name");
        let handle = vuuut_core::directory::slugify(
            &Some(text(c, "slug")).filter(|h| !h.is_empty()).unwrap_or_else(|| name.clone()),
        );
        if name.is_empty() || repos::calendars::find_by_handle(db, &handle).await?.is_some() {
            continue;
        }
        let form: HashMap<String, String> = [
            ("name", name.clone()),
            ("slug", handle),
            ("description", text(c, "description")),
            ("tint", text(c, "tint")),
            ("default_view", text(c, "default_view")),
            ("public", "1".to_string()),
            ("week_start", if c["week_start"].as_i64() == Some(0) { "0".into() } else { "1".into() }),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect();
        let Ok(input) = vuuut_core::calendars::CalendarInput::from_form(&form) else { continue };
        let id = repos::calendars::create(db, &input).await?;
        let today = chrono::Utc::now().date_naive();
        for e in c["entries"].as_array().into_iter().flatten() {
            let start = today + chrono::Duration::days(e["in_days"].as_i64().unwrap_or(0));
            let days = e["days"].as_i64().unwrap_or(1).max(1);
            let mut ef: HashMap<String, String> =
                ["title", "kind", "start_time", "end_time", "location", "summary", "url", "recur"]
                    .iter()
                    .map(|k| (k.to_string(), text(e, k)))
                    .collect();
            ef.insert("starts_on".into(), start.format("%Y-%m-%d").to_string());
            if days > 1 {
                ef.insert("ends_on".into(), (start + chrono::Duration::days(days - 1)).format("%Y-%m-%d").to_string());
            }
            if let Ok(entry) = vuuut_core::calendars::EntryInput::from_form(&ef) {
                repos::calendars::save_entry(db, None, &id, &entry).await?;
            }
        }
    }
    let site_reviews =
        repos::reviews::count(db, &repos::reviews::Filter { subject: Some("site".into()), ..Default::default() }).await;
    if site_reviews == 0 {
        let today = chrono::Utc::now().date_naive();
        for (n, r) in list(fixtures, "reviews").enumerate() {
            let mut rf: HashMap<String, String> = ["author", "role", "company", "title", "body", "source", "photo"]
                .iter()
                .map(|k| (k.to_string(), text(r, k)))
                .collect();
            rf.insert("subject".into(), "site".into());
            rf.insert("status".into(), "published".into());
            rf.insert("rating".into(), r["rating"].as_i64().unwrap_or(5).to_string());
            rf.insert(
                "featured".into(),
                if r["featured"].as_bool().unwrap_or(n < 3) { "1".into() } else { String::new() },
            );
            rf.insert("sort_order".into(), n.to_string());
            let ago = r["days_ago"].as_i64().unwrap_or(6 + 13 * n as i64);
            rf.insert("written_on".into(), (today - chrono::Duration::days(ago)).format("%Y-%m-%d").to_string());
            if !images {
                rf.remove("photo");
            }
            if let Ok(input) = vuuut_core::reviews::ReviewInput::from_form(&rf) {
                repos::reviews::insert(db, &input).await?;
            }
        }
    }
    let wanted: Vec<&Value> = list(fixtures, "forms").collect();
    let mut taken: Vec<String> = match wanted.is_empty() {
        true => Vec::new(),
        false => repos::forms::list(db).await?.into_iter().map(|f| f.name).collect(),
    };
    for f in wanted {
        let name = text(f, "name");
        if name.is_empty() || taken.contains(&name) {
            continue;
        }
        let Ok(fields) = vuuut_core::forms::normalize_fields(&f["fields"].to_string()) else { continue };
        repos::forms::create(
            db,
            &repos::forms::FormInput {
                name: &name,
                status: "active",
                fields: &fields,
                submit_label: &text(f, "submit_label"),
                success_message: &text(f, "success_message"),
                notify_emails: "",
                success_action: "message",
                success_url: "",
                success_link_label: "",
            },
        )
        .await?;
        taken.push(name);
    }
    for d in list(fixtures, "discounts") {
        let code = rules::normalise_code(&text(d, "code"));
        if code.is_empty() || repos::ecom::discount_by_code(db, &code).await.is_some() {
            continue;
        }
        let kind = rules::DiscountKind::from_key(&text(d, "kind"));
        let value = d["value"].as_i64().unwrap_or(0).max(0);
        repos::ecom::save_discount(
            db,
            None,
            &repos::ecom::DiscountInput {
                code,
                kind: kind.key().into(),
                value: if kind == rules::DiscountKind::Percent { value.min(100) } else { value },
                min_subtotal_cents: d["min_subtotal_cents"].as_i64().unwrap_or(0).max(0),
                usage_limit: 0,
                once_per_customer: d["once"].as_bool().unwrap_or(false),
                active: true,
                starts_at: None,
                ends_at: None,
            },
        )
        .await?;
    }
    let wanted: Vec<&Value> = list(fixtures, "popups").collect();
    let mut taken: Vec<String> = match wanted.is_empty() {
        true => Vec::new(),
        false => repos::popups::list(db).await?.into_iter().map(|p| p.name).collect(),
    };
    for p in wanted {
        use vuuut_core::popups as pop;
        let name = pop::clean(&text(p, "name"), pop::MAX_NAME);
        if name.is_empty() || taken.contains(&name) {
            continue;
        }
        let url = text(p, "button_url");
        let trigger = pop::Trigger::Delay;
        let frequency = pop::Frequency::Days;
        repos::popups::insert(
            db,
            &repos::popups::PopupInput {
                name: name.clone(),
                status: "live".into(),
                kind: pop::Kind::from_name(&text(p, "kind")).name().into(),
                heading: pop::clean(&text(p, "heading"), pop::MAX_HEADING),
                body: pop::clean(&text(p, "body"), pop::MAX_BODY),
                button_label: pop::clean(&text(p, "button_label"), pop::MAX_LABEL),
                button_url: if url.starts_with('/') && !url.starts_with("//") { url } else { String::new() },
                success_message: pop::clean(&text(p, "success_message"), 200),
                capture_email: p["email"].as_bool().unwrap_or(false) as i64,
                capture_name: 0,
                trigger_kind: trigger.name().into(),
                trigger_value: trigger.clamp(p["after_seconds"].as_i64().unwrap_or(10)),
                frequency: frequency.name().into(),
                frequency_days: frequency.clamp_days(p["every_days"].as_i64().unwrap_or(30)),
                audience: pop::Audience::LoggedOut.name().into(),
                surface: pop::Surface::from_name(&text(p, "surface")).name().into(),
                targeting: pop::Targeting::Everywhere.name().into(),
                paths: String::new(),
                starts_at: None,
                ends_at: None,
            },
        )
        .await?;
        taken.push(name);
    }
    let mut extra = vuuut_core::menus::nav::extra_menus(settings.get("navigation_extra").as_ref());
    let before = extra.len();
    for m in list(fixtures, "menus") {
        let slug = text(m, "slug");
        if !vuuut_core::menus::nav::is_slug(&slug)
            || extra.iter().any(|e| e.slug == slug)
            || extra.len() >= vuuut_core::menus::nav::MAX_EXTRA
        {
            continue;
        }
        let items: Vec<Value> = m["items"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|i| !text(i, "label").is_empty() && !text(i, "url").is_empty())
            .map(|i| serde_json::json!({ "label": text(i, "label"), "url": text(i, "url") }))
            .collect();
        extra.push(vuuut_core::menus::nav::ExtraMenu {
            name: Some(text(m, "name")).filter(|n| !n.is_empty()).unwrap_or_else(|| slug.clone()),
            slug,
            items,
        });
    }
    if extra.len() > before {
        settings.set(db, "navigation_extra", &vuuut_core::menus::nav::extra_to_value(&extra)).await?;
    }
    Ok(())
}

/// Fill the theme's custom settings where they are empty. Recorded by
/// `generate`'s settings comparison and emptied again on removal.
async fn fill_theme_settings(
    db: &vuuut_db::Db,
    settings: &vuuut_db::SettingsCache,
    theme: &str,
    fields: &Map<String, Value>,
) -> Result<()> {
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
        let wayletter = all.iter().find(|d| d.theme == "wayletter").expect("wayletter ships a demo");
        assert_eq!(wayletter.title, "Newsletter");
        assert!(wayletter.tools.is_empty());
        assert!(wayletter.posts > 0);
        assert_eq!(wayletter.accent_color, "#ff5a30");
        assert!(find(&bundled(), "../wayletter").is_none());
        assert!(find(&bundled(), "no-such-theme").is_none());
        // Every bundled demo names only tools this build can load.
        for demo in &all {
            assert!(demo.unknown_tools.is_empty(), "{} asks for unknown tools {:?}", demo.theme, demo.unknown_tools);
        }
    }

    #[test]
    fn a_demo_manifest_brings_tools_theme_settings_and_a_product_csv() {
        let dir = std::env::temp_dir().join(format!("vuuut-demo-manifest-{}", std::process::id()));
        let demo_dir = dir.join("studio").join("demo");
        std::fs::create_dir_all(&demo_dir).unwrap();
        std::fs::write(
            demo_dir.join("studio-demo.json"),
            r##"{"vuuut":{"title":"Wellness studio","accent_color":"#3A5CCC","tools":["booking"],"theme_settings":{"visit_phone":"+44 117 496 0123"},"sliders":[{"name":"Hero","data":{"style":{"accent":"#3a5ccc","panel_color":"#0b0f19"}}}]},"db":[{"data":{"posts":[],"tags":[]}}]}"##,
        )
        .unwrap();
        std::fs::write(
            demo_dir.join("studio-products.csv"),
            "Handle,Title,Variant Price,Status\noil,Massage oil,18.00,active\n",
        )
        .unwrap();
        let demo = find(&dir, "studio").expect("found");
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!(demo.title, "Wellness studio");
        assert_eq!(demo.tools, vec!["booking"]);
        assert_eq!(demo.theme_settings["visit_phone"], "+44 117 496 0123");
        assert_eq!(demo.accent_color, "#3a5ccc");
        let style = &demo.fixtures["sliders"][0]["data"]["style"];
        assert_eq!((&style["accent"], &style["panel_color"]), (&"site".into(), &"#0b0f19".into()));
        assert!(demo.products > 0, "the product CSV is counted");
        assert!(demo.files.iter().any(|f| f.extension().is_some_and(|x| x == "csv")));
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
