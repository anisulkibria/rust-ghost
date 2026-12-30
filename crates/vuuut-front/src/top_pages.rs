//! From the address a visitor asks for to an app's own route, and back.
//!
//! The Portfolio, the Institute and Real Estate each have a folder that
//! Settings can move, and general pages that are at the top of the site
//! ([`vuuut_core::top_pages`]). Their routes never change: a request is turned
//! into the internal address before the site's router sees it.
use axum::extract::{Request, State};
use axum::http::{Method, Uri};
use axum::middleware::Next;
use axum::response::{IntoResponse, Redirect, Response};
use vuuut_api::AppState;
use vuuut_routing::tree::RouteMatch;

/// Outside every app's own translation: they all read what it finds.
pub(crate) async fn look(State(state): State<AppState>, mut req: Request, next: Next) -> Response {
    vuuut_api::top_pages::look(&state).await;
    let asked = vuuut_api::top_pages::Asked(req.uri().path().to_string());
    req.extensions_mut().insert(asked);
    next.run(req).await
}

/// `req` as the app whose routes are under `base` (`/portfolio/`) knows it, or
/// where its page has moved to.
pub(crate) async fn translate(
    state: &AppState,
    mut req: Request,
    base: &str,
    internal: impl Fn(&str) -> Option<String>,
    public: impl Fn(&str) -> String,
) -> Result<Request, Box<Response>> {
    let path = req.uri().path().to_string();
    let query = req.uri().query().map(|q| format!("?{q}")).unwrap_or_default();
    let own = path.starts_with(base) || path == base.trim_end_matches('/');
    let Some(route) = internal(&path).or_else(|| own.then(|| path.clone())) else { return Ok(req) };
    let address = public(&route);
    if address != path && matches!(*req.method(), Method::GET | Method::HEAD) {
        let to = format!("{}{query}", vuuut_core::url::base(&address));
        return Err(Box::new(Redirect::permanent(&to).into_response()));
    }
    if route != path && !is_routed(state, &path, req.uri().query()).await {
        if let Ok(uri) = format!("{route}{query}").parse::<Uri>() {
            *req.uri_mut() = uri;
        }
    }
    Ok(req)
}

/// A single address somebody gave a redirect or a route of its own, such as
/// `/services/old-name/`, among those of an app.
async fn is_routed(state: &AppState, path: &str, query: Option<&str>) -> bool {
    state.redirects.read().await.match_path(path, query).is_some()
        || matches!(
            state.router.read().await.match_path(path),
            Some(RouteMatch::Custom { .. } | RouteMatch::Channel { .. } | RouteMatch::CollectionIndex { .. })
        )
}
