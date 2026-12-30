//! Which general pages of the apps can be at the top of the site.
//!
//! `/contact/` is the Portfolio's contact page unless something else of the
//! site has that address (see [`vuuut_core::top_pages`]). [`look`] finds out
//! and leaves the answer in the settings cache, where every link is made from
//! it. It looks again only after content, a route or a redirect has changed.
use crate::AppState;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock};
use tokio::sync::RwLock;
use vuuut_core::top_pages::ALL;
use vuuut_db::SettingsCache;
use vuuut_routing::tree::RouteMatch;
use vuuut_routing::{redirects::Redirects, RouterTree};

/// What the answer was worked out from. It holds on to all of it, so that no
/// address of one is ever another's.
struct Seen {
    generation: u64,
    _settings: Arc<SettingsCache>,
    router: Arc<RouterTree>,
    redirects: Arc<Redirects>,
}

/// One process can serve several sites.
static SEEN: LazyLock<RwLock<HashMap<usize, Seen>>> = LazyLock::new(Default::default);

/// The address a visitor asked for, on a request that may since have been
/// turned into an app's own route.
#[derive(Debug, Clone)]
pub struct Asked(pub String);

pub fn asked(req: &axum::extract::Request) -> String {
    req.extensions().get::<Asked>().map_or_else(|| req.uri().path().to_string(), |a| a.0.clone())
}

/// Called before every page of the site and the admin.
pub async fn look(state: &AppState) {
    let site = Arc::as_ptr(&state.settings) as *const () as usize;
    let generation = vuuut_db::content::generation();
    let router = state.router.read().await.clone();
    let redirects = state.redirects.read().await.clone();
    if SEEN.read().await.get(&site).is_some_and(|s| {
        s.generation == generation && Arc::ptr_eq(&s.router, &router) && Arc::ptr_eq(&s.redirects, &redirects)
    }) {
        return;
    }
    let taken = taken(state, &router, &redirects).await;
    vuuut_db::repos::settings::note_taken_addresses(&state.db, &taken);
    if state.settings.note_taken_addresses(taken) {
        // Pages that were kept have the links of before.
        vuuut_db::content::touch();
    }
    let seen = Seen { generation, _settings: state.settings.clone(), router, redirects };
    SEEN.write().await.insert(site, seen);
}

async fn taken(state: &AppState, router: &RouterTree, redirects: &Redirects) -> String {
    let pages = || ALL.iter().flat_map(|app| app.list).copied();
    let words: Vec<&str> = pages().map(word).collect();
    let folders = crate::folders::in_use(state).await;
    // When it cannot be asked, a page is better left in its app's folder than
    // put over somebody's own.
    let entries = vuuut_db::repos::posts::slugs_in_use(&state.db, &words, false).await;
    let archives = vuuut_db::repos::posts::slugs_in_use(&state.db, &words, true).await;
    let (Ok(entries), Ok(archives)) = (entries, archives) else {
        return pages().collect::<Vec<_>>().join(" ");
    };
    let has = |list: &[String], word: &str| list.iter().any(|s| s == word);

    let is_taken = |page: &str| {
        let word = word(page);
        if page == word {
            let address = format!("/{word}/");
            return has(&folders, word)
                || redirects.match_path(&address, None).is_some()
                || match router.match_path(&address) {
                    Some(RouteMatch::CollectionEntry { .. } | RouteMatch::StaticPage { .. }) => has(&entries, word),
                    other => other.is_some(),
                };
        }
        // Everything below it: `/services/{slug}/`.
        let below = format!("/{word}/");
        folders.iter().any(|f| format!("{f}/").starts_with(&below[1..]))
            || redirects.match_path(&format!("{below}x/"), None).is_some()
            || match router.match_path(&format!("{below}x/")) {
                None => false,
                // Posts at `/{tag}/{slug}/` are at any address of that shape:
                // it is this one only when there is such a tag.
                Some(_) if router.match_path("/no-such-folder/x/").is_some() => has(&archives, word),
                Some(_) => true,
            }
    };
    pages().filter(|p| is_taken(p)).collect::<Vec<_>>().join(" ")
}

/// `services` of `services/*`.
fn word(page: &str) -> &str {
    page.trim_end_matches("/*")
}
