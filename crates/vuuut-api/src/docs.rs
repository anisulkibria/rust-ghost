//! Apps → Docs & Updates: what a site's spaces hold, kept ready to answer.
//!
//! * [`spaces`] and [`index`] — the spaces, and each one's published pages with
//!   their search entries, read once and again only after content has changed.
//!   The public pages, the site's own search, the sitemap and `llms.txt` all
//!   read these, so none of them can list what another hides.
//! * [`body`] — an article's three stored forms from the editor's document.
//! * [`import`] / [`export`] — a folder of Markdown files into a space and out
//!   of one. An import matches articles by slug, so running it again updates
//!   them and keeps their views and votes.

use crate::AppState;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock};
use tokio::sync::RwLock;
use vuuut_core::docs::{self as rules, ArticleInput, Entry, Import, ImportArticle, Settings, Space};
use vuuut_core::Result;
use vuuut_db::repos::docs::{self as repo, Article, Body, Section};
use vuuut_db::{Db, SettingsCache};

pub fn settings(state: &AppState) -> Settings {
    Settings::read(|k| state.settings.get(k))
}

/// A site's spaces, and each space's index, of one content generation. Kept
/// per site — one process can serve several — keyed on the site's settings
/// cache, which the entry holds on to so its address is never reused.
struct Site {
    generation: u64,
    _settings: Arc<SettingsCache>,
    spaces: Arc<Vec<Space>>,
    indexes: HashMap<String, Arc<Index>>,
}
static SITES: LazyLock<RwLock<HashMap<usize, Site>>> = LazyLock::new(Default::default);

fn site_key(state: &AppState) -> usize {
    Arc::as_ptr(&state.settings) as *const () as usize
}

/// Every space, shown or not.
pub async fn spaces(state: &AppState) -> Arc<Vec<Space>> {
    let (key, generation) = (site_key(state), vuuut_db::content::generation());
    if let Some(s) = SITES.read().await.get(&key) {
        if s.generation == generation {
            return s.spaces.clone();
        }
    }
    let fresh = Arc::new(repo::spaces(&state.db).await);
    SITES.write().await.insert(
        key,
        Site { generation, _settings: state.settings.clone(), spaces: fresh.clone(), indexes: HashMap::new() },
    );
    fresh
}

/// Where the app starts on the site: the first shown space, as last read by
/// [`spaces`]. For code that draws without waiting.
pub fn first_address(state: &AppState) -> Option<String> {
    let sites = SITES.try_read().ok()?;
    sites.get(&site_key(state))?.spaces.iter().find(|s| s.visible).map(|s| s.link(""))
}

/// The spaces a visitor can open at all: none while the app is off.
pub async fn shown(state: &AppState) -> Vec<Space> {
    if !settings(state).enabled {
        return Vec::new();
    }
    spaces(state).await.iter().filter(|s| s.visible).cloned().collect()
}

/// One space's published pages.
#[derive(Debug, Default)]
pub struct Index {
    pub sections: Vec<Section>,
    /// Without their bodies. In reading order: those above the sections, then
    /// section by section. An updates space is newest first.
    pub articles: Vec<Article>,
    pub entries: Vec<Entry>,
}

impl Index {
    pub fn section(&self, id: &str) -> Option<&Section> {
        self.sections.iter().find(|s| s.id == id)
    }
}

pub async fn index(state: &AppState, space: &Space) -> Arc<Index> {
    let (key, generation) = (site_key(state), vuuut_db::content::generation());
    if let Some(s) = SITES.read().await.get(&key) {
        if let Some(found) = s.indexes.get(&space.id).filter(|_| s.generation == generation) {
            return found.clone();
        }
    }
    let fresh = Arc::new(build(&state.db, space).await);
    spaces(state).await;
    if let Some(s) = SITES.write().await.get_mut(&key).filter(|s| s.generation == generation) {
        s.indexes.insert(space.id.clone(), fresh.clone());
    }
    fresh
}

async fn build(db: &Db, space: &Space) -> Index {
    let sections = repo::sections(db, Some(&space.id)).await;
    let mut all = repo::published_full(db, &space.id).await;
    if space.is_updates() {
        all = repo::by_date(all);
    } else {
        let place = |a: &Article| sections.iter().position(|s| s.id == a.section_id).map_or(0, |i| i + 1);
        all.sort_by_key(place);
    }
    let entries = all
        .iter()
        .map(|a| {
            let section = sections.iter().find(|s| s.id == a.section_id).map(|s| s.name.as_str()).unwrap_or("");
            let words = format!("{} {}", a.keywords, a.version);
            let url = space.link(&format!("{}/", a.slug));
            Entry::new(&a.id, &a.title, &a.summary, &words, &a.content_html.0, &a.content_text.0, section, &url)
        })
        .collect();
    for a in &mut all {
        a.content_lexical = Default::default();
        a.content_html = Default::default();
        a.content_text = Default::default();
    }
    Index { sections, articles: all, entries }
}

// ---------------------------------------------------------------------------
// bodies
// ---------------------------------------------------------------------------

/// An article's stored forms from the editor's document.
pub fn body(lexical: &str) -> Body {
    let html = vuuut_render::lexical::to_html(lexical);
    if html.trim().is_empty() {
        return Body::default();
    }
    let text = vuuut_render::markdown::html_to_plaintext(&html);
    Body { lexical: lexical.to_string(), html, text }
}

/// The same from Markdown, kept as written in one Markdown card.
pub fn body_from_markdown(markdown: &str) -> Body {
    vuuut_render::lexical::wrap_existing(Some(markdown), None).map(|l| body(&l)).unwrap_or_default()
}

/// The Markdown of an article that is one Markdown card.
fn source(a: &Article) -> Option<String> {
    let doc: serde_json::Value = serde_json::from_str(&a.content_lexical.0).ok()?;
    let children = doc.pointer("/root/children")?.as_array()?;
    match children.as_slice() {
        [card] if card["type"] == "markdown" => card["markdown"].as_str().map(str::to_string),
        _ => None,
    }
}

/// An article as plain Markdown to read: its source, or the words of a page
/// made in the editor.
pub fn readable(a: &Article) -> String {
    source(a).unwrap_or_else(|| a.content_text.0.clone())
}

// ---------------------------------------------------------------------------
// in and out
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Imported {
    pub added: usize,
    pub updated: usize,
    pub unchanged: usize,
    pub removed: usize,
    pub sections: usize,
}

/// Bring an import into a space. With `prune`, articles that are not in it are
/// deleted, and the sections left empty with them.
pub async fn import(db: &Db, space: &Space, from: &Import, prune: bool) -> Result<Imported> {
    let mut done = Imported { sections: from.sections.len(), ..Default::default() };
    let there = repo::sections(db, Some(&space.id)).await;
    let mut section_ids: HashMap<&str, String> = HashMap::new();
    let mut order: Vec<String> = Vec::new();
    for s in &from.sections {
        let known = there.iter().find(|x| x.slug == s.slug);
        let wanted = Section {
            id: known.map(|k| k.id.clone()).unwrap_or_default(),
            board_id: space.id.clone(),
            name: s.name.clone(),
            slug: s.slug.clone(),
            // A folder that says nothing about itself keeps what was written.
            description: if s.description.is_empty() {
                known.map(|k| k.description.clone()).unwrap_or_default()
            } else {
                s.description.clone()
            },
            sort_order: 0,
        };
        let id = repo::save_section(db, &wanted).await?;
        order.push(id.clone());
        section_ids.insert(&s.slug, id);
    }
    order.extend(there.iter().filter(|s| !from.sections.iter().any(|f| f.slug == s.slug)).map(|s| s.id.clone()));

    let before = repo::articles_full(db, &space.id).await;
    let mut placed: Vec<(String, Vec<String>)> = Vec::new();
    let mut put = |section: &str, id: String| match placed.iter_mut().find(|p| p.0 == section) {
        Some(p) => p.1.push(id),
        None => placed.push((section.to_string(), vec![id])),
    };
    for a in &from.articles {
        let body = body_from_markdown(&a.markdown);
        let input = ArticleInput {
            title: a.title.clone(),
            slug: a.slug.clone(),
            summary: a.summary.clone(),
            keywords: a.keywords.clone(),
            section_id: section_ids.get(a.section.as_str()).cloned().unwrap_or_default(),
            published: !a.draft,
            featured: a.featured,
            version: a.version.clone(),
            labels: a.labels.clone(),
            published_at: a.published_at.clone(),
            seo_title: a.seo_title.clone(),
            seo_description: a.seo_description.clone(),
        };
        let known = before.iter().find(|x| x.slug == a.slug);
        let same = known.is_some_and(|k| {
            k.content_html.0 == body.html
                && k.title == a.title
                && k.summary == a.summary
                && k.keywords == a.keywords
                && k.section_id == input.section_id
                && k.is_published() == input.published
                && (k.featured != 0) == a.featured
                && (k.version == a.version && k.labels == a.labels)
                && (a.published_at.is_empty() || k.published_at == a.published_at)
                && (k.seo_title == a.seo_title && k.seo_description == a.seo_description)
                && (a.updated_at.is_empty() || k.updated_at == a.updated_at)
        });
        let id = match known {
            Some(k) if same => {
                done.unchanged += 1;
                k.id.clone()
            }
            _ => {
                let id = repo::save(db, known.map(|k| k.id.as_str()), &space.id, &input, &body).await?;
                if !a.updated_at.is_empty() {
                    repo::set_updated(db, &id, &a.updated_at).await?;
                }
                match known {
                    Some(_) => done.updated += 1,
                    None => done.added += 1,
                }
                id
            }
        };
        put(&input.section_id, id);
    }
    for old in before.iter().filter(|x| !from.articles.iter().any(|a| a.slug == x.slug)) {
        if prune {
            repo::delete(db, &old.id).await?;
            done.removed += 1;
        } else {
            put(&old.section_id, old.id.clone());
        }
    }
    repo::arrange(db, &space.id, &order, &placed).await?;
    if prune {
        let left = repo::articles(db, Some(&space.id)).await;
        for s in there.iter().filter(|s| !from.sections.iter().any(|f| f.slug == s.slug)) {
            if !left.iter().any(|a| a.section_id == s.id) {
                repo::delete_section(db, &s.id).await?;
            }
        }
    }
    Ok(done)
}

/// A space as the files an import reads: `(path, text)`.
pub async fn export(db: &Db, space: &Space) -> Vec<(String, String)> {
    let sections = repo::sections(db, Some(&space.id)).await;
    let all = repo::articles_full(db, &space.id).await;
    let mut out = Vec::new();
    let mut write = |dir: &str, section: &str, section_id: &str| {
        for (n, a) in all.iter().filter(|a| a.section_id == section_id).enumerate() {
            let file = rules::export_file(&ImportArticle {
                section: section.into(),
                slug: a.slug.clone(),
                title: a.title.clone(),
                summary: a.summary.clone(),
                keywords: a.keywords.clone(),
                draft: !a.is_published(),
                featured: a.featured != 0,
                version: a.version.clone(),
                labels: a.labels.clone(),
                published_at: a.published_at.clone(),
                seo_title: a.seo_title.clone(),
                seo_description: a.seo_description.clone(),
                updated_at: a.updated_at.clone(),
                // Markdown carries HTML as it is, so a page made of cards
                // comes back looking the same.
                markdown: source(a).unwrap_or_else(|| a.content_html.0.clone()),
            });
            out.push((format!("{dir}{:03}-{}.md", (n + 1) * 10, a.slug), file));
        }
    };
    write("", "", "");
    for (n, s) in sections.iter().enumerate() {
        write(&format!("{:02}-{}/", (n + 1) * 10, s.slug), &s.slug, &s.id);
    }
    for (n, s) in sections.iter().enumerate() {
        out.push((format!("{:02}-{}/_index.md", (n + 1) * 10, s.slug), rules::export_section(&s.name, &s.description)));
    }
    out
}

// ---------------------------------------------------------------------------
// mail
// ---------------------------------------------------------------------------

/// Tell the address in the settings that a reader wrote something. A reader's
/// own address goes in the body, never in a header.
pub fn notify(state: &AppState, space: &Space, a: &Article, f: &repo::Feedback) {
    let to = settings(state).notify_email;
    if !vuuut_core::directory::is_email(&to) {
        return;
    }
    let title = state.settings.get_str("title").unwrap_or_default();
    let cfg = vuuut_mail::MailConfig::from_settings(&state.settings, &title, &state.site_url());
    let page = vuuut_core::url::absolute(&state.site_url(), &space.link(&format!("{}/", a.slug)));
    let said = if f.helpful != 0 { "helpful" } else { "not helpful" };
    let from = if f.email.is_empty() { "They left no address.".into() } else { format!("Their address: {}", f.email) };
    let text = format!("A reader found “{}” {said} and wrote:\n\n{}\n\n{from}\n{page}\n", a.title, f.comment);
    let esc = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;");
    let html = format!(
        r#"<p>A reader found <a href="{}">{}</a> {said} and wrote:</p><blockquote style="white-space:pre-wrap">{}</blockquote><p>{}</p>"#,
        esc(&page),
        esc(&a.title),
        esc(&f.comment),
        esc(&from),
    );
    let subject = format!("Feedback on “{}”", a.title);
    tokio::spawn(async move {
        let msg = vuuut_mail::Message { to, subject, html, text };
        if let Err(e) = vuuut_mail::send(&cfg, &msg).await {
            tracing::warn!("docs: the feedback email failed: {}", e.message());
        }
    });
}
