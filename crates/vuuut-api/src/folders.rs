//! Which folders of the web address this site answers in, and moving them.
//!
//! One site can stand inside another website: `example.com` is somebody
//! else's, and passes `/blog`, `/store` and `/events` on to this one. For that
//! the other side has to know every folder this site uses: the blog's, each
//! app's, and the shared ones (the admin, uploads, theme files, the members'
//! API and the widgets'). [`all`] lists them; [`set`] moves the blog and the
//! apps. See `docs/another-website.md`.
use crate::AppState;
use serde_json::{json, Value};
use std::sync::Arc;
use vuuut_routing::routes_yaml::{parse_routes_yaml, to_yaml, RouteSettings, DEFAULT_ROUTES_YAML};
use vuuut_routing::RouterTree;

/// The folders every site needs whatever it shows, after the admin's own.
///
/// Those of the widgets are as narrow as they are: `forms/api` and not
/// `forms`, which the other website may well have a page at.
pub const SHARED: &[&str] = &[
    // The APIs, wherever the admin's own address is.
    "vuuut",
    "content",
    "assets",
    "public",
    "members",
    "private",
    "p",
    "r",
    "webmentions",
    ".ghost",
    "ads/api",
    "calendars",
    "cookies/api",
    "crm/unsubscribe",
    "doc-spaces",
    "forms/api",
    "maps/assets",
    "megamenu/assets",
    "notice-boards",
    "polls/api",
    "polls/assets",
    "popups/api",
    "reviews/api",
    "reviews/assets",
    "search/api",
    "sliders/assets",
    "social/share",
    "support/api",
    "tables",
];

/// Key, name, the setting that switches it on and the one with its folder.
/// The store and the directory have a second address, see [`folders_of`].
const APPS: &[(&str, &str, &str, &str, &str)] = &[
    ("ecom", "Store", "ecom_enabled", "ecom_base_path", "shop"),
    ("events", "Events", "events_enabled", "events_base_path", "events"),
    ("booking", "Booking", "booking_enabled", "booking_base_path", "book"),
    ("lms", "Courses", "lms_enabled", "lms_base_path", "courses"),
    ("forums", "Forums", "forums_enabled", "forums_base_path", "forums"),
    ("community", "Social networking", "community_enabled", "community_base_path", "network"),
    ("jobs", "Jobs", "jobs_enabled", "jobs_base_path", "jobs"),
    ("directory", "Directory", "directory_enabled", "directory_base_path", "directory"),
    ("properties", "Properties", "properties_enabled", "properties_base_path", "properties"),
    ("podcast", "Podcast", "podcast_enabled", "podcast_base_path", "podcast"),
    ("portfolio", "Portfolio", "portfolio_enabled", "portfolio_base_path", "portfolio"),
    ("ims", "Institute", "ims_enabled", "ims_base_path", "institute"),
    ("affiliates", "Affiliates", "affiliates_enabled", "affiliates_base_path", "affiliates"),
];

fn text(state: &AppState, key: &str) -> Option<String> {
    state.settings.get_str(key)
}

/// Every folder an app answers in, its own first.
fn folders_of(state: &AppState, key: &str) -> Vec<String> {
    use vuuut_core as c;
    let get = |k: &str| text(state, k);
    let mut out = match key {
        "ecom" => {
            let p = crate::ecom::paths(state);
            vec![p.base, p.product]
        }
        "directory" => {
            let p = c::directory::Paths::read(get);
            vec![p.base, p.listing]
        }
        "affiliates" => vec![c::affiliates::Paths::read(get).base, "go".into()],
        "events" => vec![c::events::Paths::read(get).base],
        "booking" => vec![c::booking::Paths::read(get).base],
        "lms" => vec![c::lms::Paths::read(get).base],
        "forums" => vec![c::forums::Paths::read(get).base],
        "community" => vec![c::community::Paths::read(get).base],
        "jobs" => vec![c::jobs::Paths::read(get).base],
        "properties" => vec![c::properties::Paths::read(get).base],
        "podcast" => vec![c::podcast::Paths::read(get).base],
        "portfolio" => vec![c::portfolio::Paths::read(get).base],
        "ims" => vec![c::ims::Paths::read(get).base],
        _ => Vec::new(),
    };
    let first = out.first().cloned().unwrap_or_default();
    let mut seen = 0;
    out.retain(|f| {
        seen += 1;
        seen == 1 || !(f.is_empty() || *f == first || f.starts_with(&format!("{first}/")))
    });
    out
}

/// `typed` as this app may use it, or `None`.
fn clean(key: &str, typed: &str) -> Option<String> {
    use vuuut_core as c;
    match key {
        "ecom" => c::ecom::clean_path(typed),
        "directory" => c::directory::Paths::new(typed, "").map(|p| p.base),
        "affiliates" => c::affiliates::Paths::new(typed).map(|p| p.base),
        "events" => c::events::Paths::new(typed).map(|p| p.base),
        "booking" => c::booking::Paths::new(typed).map(|p| p.base),
        "lms" => c::lms::Paths::new(typed).map(|p| p.base),
        "forums" => c::forums::Paths::new(typed).map(|p| p.base),
        "community" => c::community::Paths::new(typed).map(|p| p.base),
        "jobs" => c::jobs::Paths::new(typed).map(|p| p.base),
        "properties" => c::properties::Paths::new(typed).map(|p| p.base),
        "podcast" => c::podcast::Paths::new(typed).map(|p| p.base),
        "portfolio" => c::portfolio::Paths::new(typed).map(|p| p.base),
        "ims" => c::ims::Paths::new(typed).map(|p| p.base),
        _ => None,
    }
}

/// The site's menus, whose links to tags, authors and the feed go along when
/// the blog moves.
const MENUS: &[&str] =
    &["navigation", "secondary_navigation", "navigation_extra", "navigation_locales", "secondary_navigation_locales"];

/// Turn every `url` in `menu` that leads to a tag, an author or the feed under
/// the routes `from` into the same under `to`. Links to `/` stay: that is the
/// front page of the whole address, whoever serves it.
fn follow(menu: &mut Value, from: &RouteSettings, to: &RouteSettings) {
    let before = |permalink: String| permalink.split('{').next().unwrap_or_default().to_string();
    let feed = |r: &RouteSettings| match r.folder() {
        f if f.is_empty() => "/rss/".to_string(),
        f => format!("/{f}/rss/"),
    };
    let places = [
        (before(from.taxonomies.tag_permalink()), before(to.taxonomies.tag_permalink())),
        (before(from.taxonomies.author_permalink()), before(to.taxonomies.author_permalink())),
        (feed(from), feed(to)),
    ];
    fn walk(v: &mut Value, places: &[(String, String)]) {
        match v {
            Value::Array(items) => items.iter_mut().for_each(|i| walk(i, places)),
            Value::Object(o) => {
                for (key, v) in o.iter_mut() {
                    match v {
                        Value::String(url) if key == "url" => {
                            let found = places.iter().find(|(old, _)| old.len() > 1 && url.starts_with(old.as_str()));
                            if let Some((old, new)) = found {
                                *url = format!("{new}{}", &url[old.len()..]);
                            }
                        }
                        v => walk(v, places),
                    }
                }
            }
            _ => {}
        }
    }
    walk(menu, &places);
}

async fn routes(state: &AppState) -> Result<RouteSettings, String> {
    let path = state.config.content_path().join("routes.yaml");
    let text = tokio::fs::read_to_string(path).await.unwrap_or_else(|_| DEFAULT_ROUTES_YAML.into());
    parse_routes_yaml(&text).map_err(|e| format!("The site's routes.yaml cannot be read: {}", e.message()))
}

/// Every folder in use now, whoever chose it.
pub(crate) async fn in_use(state: &AppState) -> Vec<String> {
    let on = APPS.iter().filter(|(_, _, enabled, ..)| state.settings.get_bool(enabled));
    let mut out: Vec<String> = on.flat_map(|(key, ..)| folders_of(state, key)).collect();
    out.extend(crate::docs::shown(state).await.into_iter().map(|s| s.path));
    out.extend(vuuut_db::repos::notices::boards(&state.db).await.into_iter().filter(|b| b.visible).map(|b| b.path));
    out.push(state.admin_slug());
    if state.settings.get_bool(vuuut_core::affiliates::SETTING_ENABLED) {
        out.extend(text(state, vuuut_core::affiliates::SETTING_LINK_PREFIX));
    }
    out
}

/// Everything this site answers at.
pub async fn all(state: &AppState) -> Result<Value, String> {
    let on = |key: &str| state.settings.get_bool(key);
    let mut apps: Vec<Value> = APPS
        .iter()
        .map(|(key, name, enabled, ..)| {
            json!({"key": key, "name": name, "on": on(enabled), "folders": folders_of(state, key), "can_move": true})
        })
        .collect();
    // These two have as many addresses as they have spaces and boards, each
    // chosen in the admin.
    let docs: Vec<String> = crate::docs::shown(state).await.into_iter().map(|s| s.path).collect();
    apps.push(
        json!({"key": "docs", "name": "Docs & Updates", "on": !docs.is_empty(), "folders": docs, "can_move": false}),
    );
    let boards: Vec<String> =
        vuuut_db::repos::notices::boards(&state.db).await.into_iter().filter(|b| b.visible).map(|b| b.path).collect();
    apps.push(
        json!({"key": "notices", "name": "Notice board", "on": !boards.is_empty(), "folders": boards, "can_move": false}),
    );
    let admin = state.admin_slug().to_string();
    let mut shared: Vec<&str> = vec![&admin];
    shared.extend(SHARED.iter().filter(|s| **s != admin));
    Ok(json!({ "blog": routes(state).await?.folder(), "apps": apps, "shared": shared }))
}

/// Move the blog (`"blog"`; `""` is the top of the address) and any of the
/// apps (`"apps": {"ecom": "store"}`). All of it or, when one of the folders
/// cannot be used, none. `"pages_on_top"` says whether the apps' general pages
/// (`/about/`, `/contact/`) are at the top of the address; there they are in
/// the way when that is another website's. With `"try": true` nothing is moved: it only says
/// whether it could be.
pub async fn set(state: &AppState, wanted: &Value) -> Result<(), String> {
    let mut writes: Vec<(&str, Value)> = Vec::new();
    let mut taken: Vec<String> = Vec::new();
    let mut take = |folder: &str, what: &str| -> Result<(), String> {
        if taken.iter().any(|t| t == folder) {
            return Err(format!("“{folder}” is chosen twice. {what} needs a folder of its own."));
        }
        taken.push(folder.to_string());
        Ok(())
    };

    let mut moved = None;
    if let Some(blog) = wanted["blog"].as_str() {
        let blog = blog.trim().trim_matches('/');
        let folder = if blog.is_empty() {
            String::new()
        } else {
            vuuut_core::ecom::clean_path(blog).ok_or_else(|| format!("The blog cannot use the folder “{blog}”."))?
        };
        if !folder.is_empty() {
            take(&folder, "The blog")?;
        }
        let now = routes(state).await?;
        if now.folder() != folder {
            let then = now.moved(&folder);
            for key in MENUS {
                if let Some(menu) = state.settings.get(key) {
                    let mut new = menu.clone();
                    follow(&mut new, &now, &then);
                    if new != menu {
                        writes.push((key, new));
                    }
                }
            }
            moved = Some(then);
        }
    }
    for (key, typed) in wanted["apps"].as_object().into_iter().flatten() {
        let typed = typed.as_str().unwrap_or("");
        let Some((_, name, _, setting, usual)) = APPS.iter().find(|a| a.0 == key.as_str()) else {
            return Err(format!("There is no app “{key}” whose folder can be moved."));
        };
        let typed = if typed.trim().trim_matches('/').is_empty() { usual } else { typed };
        let folder = clean(key, typed).ok_or_else(|| format!("{name} cannot use the folder “{typed}”."))?;
        take(&folder, name)?;
        if key == "ecom" {
            // The products follow when they were inside the store.
            let now = crate::ecom::paths(state);
            if let Some(rest) = now.product.strip_prefix(&format!("{}/", now.base)) {
                writes.push(("ecom_product_path", json!(format!("{folder}/{rest}"))));
            }
        }
        writes.push((setting, json!(folder)));
    }

    // A blog that moves into a folder does so because the top is another
    // website's, and one that moves back because it no longer is.
    let on_top =
        wanted["pages_on_top"].as_bool().or_else(|| wanted["blog"].as_str().map(|b| b.trim_matches('/').is_empty()));
    if let Some(on_top) = on_top {
        writes.extend(vuuut_core::top_pages::ALL.iter().map(|app| (app.setting, json!(on_top))));
    }

    if wanted["try"] == true {
        return Ok(());
    }
    // The routes first: they are what can still be refused.
    if let Some(moved) = moved {
        if let Some(warning) = apply_routes(state, &to_yaml(&moved)).await? {
            tracing::warn!("{warning}");
        }
    }
    if !writes.is_empty() {
        state.settings.set_many(&state.db, &writes).await.map_err(|e| e.message().to_string())?;
    }
    crate::webhooks::fire(state, "site.changed", json!({}));
    Ok(())
}

/// Check, write and swap in a routes file, then rebuild the theme against
/// it — a theme's resolvers and template choices come from routes. `Ok`
/// carries a warning when routing changed but the theme could not follow.
pub async fn apply_routes(state: &AppState, text: &str) -> Result<Option<String>, String> {
    let settings = parse_routes_yaml(text).map_err(|e| format!("Not a valid routes file: {}", e.message()))?;
    let tree = RouterTree::build(&settings).map_err(|e| format!("These routes cannot be routed: {}", e.message()))?;
    let path = state.config.content_path().join("routes.yaml");
    tokio::fs::write(&path, text).await.map_err(|e| format!("Could not write routes.yaml: {e}"))?;
    *state.router.write().await = Arc::new(tree);
    let theme = crate::themes::active_theme_name(state);
    Ok(crate::themes::activate(state, &theme)
        .await
        .err()
        .map(|e| format!("Routes are in force, but the theme could not be rebuilt against them: {}", e.message())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_app_takes_its_usual_folder_and_none_takes_a_shared_one() {
        for (key, _, _, _, usual) in APPS {
            assert_eq!(clean(key, usual).as_deref(), Some(*usual), "{key}");
            for shared in ["vuuut", "content", "assets", "public", "members"] {
                assert_eq!(clean(key, shared), None, "{key} at {shared}");
            }
        }
        assert_eq!(clean("ecom", " /Store/ ").as_deref(), Some("store"));
    }

    #[test]
    fn the_menus_follow_the_blog_there_and_back() {
        let home = parse_routes_yaml(DEFAULT_ROUTES_YAML).unwrap();
        let blog = home.moved("blog");
        let menu = json!([
            {"label": "Home", "url": "/"}, {"label": "About", "url": "/about/"}, {"label": "Tagged", "url": "/tagged/"},
            {"label": "More", "url": "#", "children": [
                {"label": "News", "url": "/tag/news/"}, {"label": "Feed", "url": "/rss/"},
                {"label": "Ada", "url": "/author/ada/?a=1"}, {"label": "Out", "url": "https://example.com/tag/x/"}]},
        ]);
        let mut there = menu.clone();
        follow(&mut there, &home, &blog);
        let urls: Vec<&str> =
            there[3]["children"].as_array().unwrap().iter().map(|i| i["url"].as_str().unwrap()).collect();
        assert_eq!(urls, ["/blog/tag/news/", "/blog/rss/", "/blog/author/ada/?a=1", "https://example.com/tag/x/"]);
        assert_eq!((&there[0], &there[1], &there[2]), (&menu[0], &menu[1], &menu[2]));
        follow(&mut there, &blog, &home);
        assert_eq!(there, menu);
    }
}
