//! What visitors see at the site's root: the theme's own homepage, or a page.
//!
//! One setting, reached from three places: Settings → General, the house
//! button on a page's row in the Pages list, and the page builder's settings.
//! A theme's demo can bring a homepage of its own, kept for that theme alone
//! (see `rules::SETTING_THEME_HOMEPAGES`); choosing anything here replaces it.

use super::*;
use vuuut_core::builder as rules;
use vuuut_db::repos::builder as repo;

/// The form field, wherever the choice is offered.
pub(crate) const FIELD: &str = rules::SETTING_HOMEPAGE;

fn active_theme(state: &AppState) -> String {
    state.settings.get_str("active_theme").unwrap_or_default()
}

/// The page chosen as the homepage, published yet or not, and whether it is
/// the active theme's own. Empty is the theme's homepage.
pub(crate) async fn chosen(state: &AppState) -> (String, bool) {
    if let Some(id) = repo::theme_homepage(&state.settings, &active_theme(state)) {
        if vuuut_db::repos::posts::find_by_id(&state.db, &id).await.ok().flatten().is_some() {
            return (id, true);
        }
    }
    (state.settings.get_str(FIELD).unwrap_or_default(), false)
}

/// The setting's row: what it is now, and every page it could be.
pub(crate) async fn setting_row(state: &AppState) -> String {
    let (current, from_theme) = chosen(state).await;
    let pages = sqlx::query_as::<_, (String, Option<String>, Option<String>, String)>(
        "SELECT id, title, slug, status FROM posts WHERE type = 'page' ORDER BY title, id",
    )
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();
    let mut options = vec![(String::new(), "The theme’s own homepage".to_string())];
    let mut waiting = false;
    for (id, title, slug, status) in pages {
        let title = title.filter(|t| !t.trim().is_empty()).unwrap_or_else(|| "Untitled".into());
        let note = if status == "published" { String::new() } else { format!(", {status}") };
        waiting |= id == current && status != "published";
        options.push((id, format!("{title} (/{}/){note}", slug.unwrap_or_default())));
    }
    if !options.iter().any(|(id, _)| *id == current) {
        options.push((current.clone(), "A deleted page (visitors see the theme’s own)".into()));
    }
    let detail = if from_theme {
        let theme = crate::demos::title_case(&active_theme(state));
        format!("From the {theme} demo. It is the homepage while that theme is active. Choose another page, or the theme’s own.")
    } else if current.is_empty() {
        "The active theme’s homepage. Choose a page to show that at the site’s root instead.".to_string()
    } else if waiting {
        "This page takes over once it is published. Until then visitors see the theme’s own homepage.".to_string()
    } else {
        "This page is shown at the site’s root, whichever theme is active.".to_string()
    };
    let options: String = options
        .iter()
        .map(|(id, label)| {
            let on = if *id == current { " selected" } else { "" };
            format!(r#"<option value="{}"{on}>{}</option>"#, esc(id), esc(label))
        })
        .collect();
    format!(
        r#"<div class="row" id="homepage" style="align-items:center"><span class="ic tint-teal">{house}</span>
<div class="body"><span class="title">Homepage</span><span class="detail">{detail}</span>
<label class="field fixed" style="margin:12px 0 0;max-width:420px"><select name="{FIELD}">{options}</select><span>Show at the site’s root</span>{caret}</label></div></div>"#,
        house = svg("house"),
        detail = esc(&detail),
        caret = SELECT_CARET,
    )
}

/// Make `page` the homepage; empty goes back to the theme's own. The same
/// choice again changes nothing, so a form that carries the setting along can
/// be saved without turning a theme's own page into the site's.
pub(crate) async fn save(state: &AppState, page: &str) -> Result<(), &'static str> {
    const FAILED: &str = "Saving failed — check the logs.";
    let (current, from_theme) = chosen(state).await;
    if page == current {
        return Ok(());
    }
    if !page.is_empty() {
        let found = vuuut_db::repos::posts::find_by_id(&state.db, page).await.ok().flatten();
        if !found.is_some_and(|p| p.post_type == "page") {
            return Err("Choose an existing page for the homepage.");
        }
    }
    let mut saved = state.settings.set(&state.db, FIELD, &serde_json::json!(page)).await;
    if saved.is_ok() && from_theme {
        saved = repo::set_theme_homepage(&state.db, &state.settings, &active_theme(state), None).await;
    }
    saved.map_err(|error| {
        tracing::error!("saving the homepage failed: {}", error.message());
        FAILED
    })
}

/// `POST /pages/{id}/homepage/`: the house button in the Pages list. `use=1`
/// makes the page the homepage, anything else gives the theme its own back.
pub(crate) async fn toggle(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = require_role(&state, &headers, Role::Administrator).await {
        return r;
    }
    let on = form.get("use").is_some_and(|v| v == "1");
    let back = |kind: &str, message: &str| crate::tools::tool_flash("/vuuut/pages/", kind, message);
    let page = vuuut_db::repos::posts::find_by_id(&state.db, &id).await.ok().flatten();
    let title = page.as_ref().and_then(|p| p.title.clone()).unwrap_or_else(|| "Untitled".into());
    if on && page.is_some_and(|p| p.status != "published") {
        return back("error", "Publish the page first, then make it the homepage.");
    }
    match save(&state, if on { &id } else { "" }).await {
        Ok(()) if on => back("ok", &format!("“{title}” is the homepage now.")),
        Ok(()) => back("ok", "The theme’s own homepage is back."),
        Err(e) => back("error", e),
    }
}
