use axum::{
    body::{self, Body},
    extract::Request,
    http::{header, uri::PathAndQuery, StatusCode, Uri},
    middleware::Next,
    response::{IntoResponse, Redirect, Response},
};
use vuuut_api::AppState;
use vuuut_core::{admin_address as settings, url};

/// The admin is mounted at `/vuuut`. A custom address is rewritten onto it;
/// `/ghost/api/…` stays as an alias of `/vuuut/api/…` for Ghost-compatible
/// clients, and every other `/ghost/…` address is gone (404).
pub async fn route(state: &AppState, mut request: Request, next: Next) -> Response {
    let current = format!("/{}", state.admin_slug());
    let query = request.uri().query().map(|query| format!("?{query}")).unwrap_or_default();
    let mut path = request.uri().path().to_string();

    if let Some(tail) = settings::suffix(&path, "/ghost") {
        if !tail.starts_with("/api/") {
            return gone();
        }
        path = format!("{INTERNAL}{tail}");
        if !set_path(&mut request, &format!("{path}{query}")) {
            return StatusCode::BAD_REQUEST.into_response();
        }
    }

    if let Some(tail) = settings::suffix(&path, &current) {
        if tail.is_empty() {
            return temporary(&url::base(&format!("{current}/{query}")));
        }
        if current == INTERNAL {
            return next.run(request).await;
        }
        if !set_path(&mut request, &format!("{INTERNAL}{tail}{query}")) {
            return StatusCode::BAD_REQUEST.into_response();
        }
        let response = next.run(request).await;
        // Saving the address can change the route used by this very response.
        return public_response(response, state).await;
    }

    if public_content(&path) {
        // Themes and the Portal and Search scripts call the public content
        // API here whatever the admin address is.
        return next.run(request).await;
    }
    if let Some(tail) = settings::suffix(&path, INTERNAL) {
        let redirect =
            state.settings.get(settings::REDIRECT_KEY).is_none() || state.settings.get_bool(settings::REDIRECT_KEY);
        if redirect {
            let tail = if tail.is_empty() { "/" } else { tail };
            return temporary(&url::base(&format!("{current}{tail}{query}")));
        }
        return gone();
    }
    next.run(request).await
}

const INTERNAL: &str = "/vuuut";

fn set_path(request: &mut Request, path: &str) -> bool {
    let mut parts = request.uri().clone().into_parts();
    let Ok(path) = path.parse::<PathAndQuery>() else { return false };
    parts.path_and_query = Some(path);
    let Ok(uri) = Uri::from_parts(parts) else { return false };
    *request.uri_mut() = uri;
    true
}

fn gone() -> Response {
    let mut response = StatusCode::NOT_FOUND.into_response();
    response.headers_mut().insert(header::CACHE_CONTROL, "no-store".parse().unwrap());
    response
}

fn temporary(target: &str) -> Response {
    let mut response = Redirect::temporary(target).into_response();
    response.headers_mut().insert(header::CACHE_CONTROL, "no-store".parse().unwrap());
    response
}

fn public_content(path: &str) -> bool {
    let Some(rest) = path.strip_prefix("/vuuut/api/") else { return false };
    let mut segments = rest.split('/');
    match segments.next() {
        Some("content") => true,
        Some("v2" | "v3" | "v4" | "v5" | "v6") => segments.next() == Some("content"),
        _ => false,
    }
}

async fn public_response(mut response: Response, state: &AppState) -> Response {
    let target = state.admin_path();
    let subdir = url::subdir();
    let internal = format!("{subdir}{INTERNAL}");
    for name in [header::LOCATION, header::CONTENT_LOCATION] {
        let location = response.headers().get(&name).and_then(|v| v.to_str().ok());
        let replacement = location
            .and_then(|location| settings::suffix(location, &internal).or_else(|| settings::suffix(location, INTERNAL)))
            .and_then(|tail| format!("{target}{tail}").parse().ok());
        if let Some(value) = replacement {
            response.headers_mut().insert(name, value);
        }
    }

    let rewrite = response.headers().get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).is_some_and(|kind| {
        kind.starts_with("text/html") || kind.starts_with("text/css") || kind.contains("javascript")
    });
    if !rewrite || response.headers().contains_key(header::CONTENT_ENCODING) {
        return response;
    }
    let (mut parts, data) = response.into_parts();
    let Ok(bytes) = body::to_bytes(data, usize::MAX).await else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    let Ok(text) = std::str::from_utf8(&bytes) else {
        return Response::from_parts(parts, Body::from(bytes));
    };
    let public_segment = url::strip(&target);
    let Some(rewritten) = rewrite_text(text, subdir, public_segment) else {
        return Response::from_parts(parts, Body::from(bytes));
    };
    parts.headers.remove(header::CONTENT_LENGTH);
    parts.headers.remove(header::ETAG);
    Response::from_parts(parts, Body::from(rewritten))
}

/// Admin markup and scripts use root-relative URL literals. Match at both
/// boundaries so links to other domains and asset names stay intact.
fn rewrite_text(text: &str, subdir: &str, target: &str) -> Option<String> {
    let mut output = None::<String>;
    let mut copied = 0;
    for (index, _) in text.match_indices(INTERNAL) {
        let before = &text[..index];
        let based = !subdir.is_empty() && before.ends_with(subdir);
        let start = if based { index - subdir.len() } else { index };
        let end = index + INTERNAL.len();
        let left = text[..start].chars().next_back();
        let right = text[end..].chars().next();
        let left_ok = left.is_none_or(|ch| matches!(ch, '"' | '\'' | '`' | '(' | '=' | ' '));
        let right_ok = right.is_none_or(|ch| matches!(ch, '/' | '?' | '#' | '"' | '\'' | '`' | ')' | ' '));
        if left_ok && right_ok {
            let output = output.get_or_insert_with(|| String::with_capacity(text.len()));
            output.push_str(&text[copied..start]);
            if based {
                output.push_str(subdir);
            }
            output.push_str(target);
            copied = end;
        }
    }
    output.map(|mut output| {
        output.push_str(&text[copied..]);
        output
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changes_admin_links_without_rewriting_external_links_or_names() {
        let text = r#"<a href="/blog/vuuut/posts/">Posts</a><script>fetch('/vuuut/api/admin/');</script><a href="https://example.test/vuuut/">Other</a><img src="/vuuut-logo.png">"#;
        let output = rewrite_text(text, "/blog", "/staff").unwrap();
        assert!(output.contains(r#"href="/blog/staff/posts/""#));
        assert!(output.contains("fetch('/staff/api/admin/')"));
        assert!(output.contains("https://example.test/vuuut/"));
        assert!(output.contains(r#"src="/vuuut-logo.png""#));
    }

    #[test]
    fn public_api_compatibility_only_covers_content() {
        assert!(public_content("/vuuut/api/content/posts/"));
        assert!(public_content("/vuuut/api/v5/content/posts/"));
        assert!(!public_content("/vuuut/api/admin/"));
        assert!(!public_content("/vuuut/api/content-edit/"));
    }
}
