//! Tools → Maintenance & Coming soon: the public half.
//!
//! [`gate`] is a middleware outside the page cache: while a mode is on, every
//! `GET` for a page answers with the chosen design instead, unless the
//! visitor may see the site —
//!
//! * the address is one the tool keeps open, or a system path (the admin,
//!   the members API, assets, feeds, `robots.txt`…);
//! * the visitor's IP is on the tool's list;
//! * the visitor holds the pass cookie: the preview link sets it, and so does
//!   the admin for signed-in staff (`/vuuut/maintenance/pass/`). The admin's
//!   session cookie is scoped to the admin path, so the site itself cannot
//!   see who is staff; the page asks the admin, which can, and reloads.
//!
//! The rules are `vuuut_core::maintenance`. The design is a builder template
//! drawn by [`page_html`], full screen or inside the theme.

use axum::body::Body;
use axum::extract::{ConnectInfo, State};
use axum::http::{header, HeaderMap, HeaderValue, Response, StatusCode};
use axum::response::IntoResponse;
use serde_json::Value;
use vuuut_api::AppState;
use vuuut_core::maintenance::{self as rules, Frame, Mode, Settings};
use vuuut_db::repos;

pub fn settings(state: &AppState) -> Settings {
    Settings::read(|k| state.settings.get_str(k))
}

fn cookie(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .find_map(|c| c.trim().strip_prefix(&format!("{name}=")).map(str::to_string))
}

/// `Set-Cookie` for the pass: the whole site, a week, never readable by
/// scripts.
pub fn pass_cookie(state: &AppState, key: &str) -> String {
    format!(
        "{}={key}; Path={}; HttpOnly; SameSite=Lax; Max-Age=604800{}",
        rules::COOKIE,
        vuuut_core::url::base("/"),
        vuuut_api::admin::cookie_secure(state)
    )
}

/// The query without the preview parameter, for the redirect that drops it.
fn without_param(query: &str) -> String {
    form_urlencoded::parse(query.as_bytes())
        .filter(|(k, _)| k != rules::PARAM)
        .fold(form_urlencoded::Serializer::new(String::new()), |mut s, (k, v)| {
            s.append_pair(&k, &v);
            s
        })
        .finish()
}

pub async fn gate(
    State(state): State<AppState>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response<Body> {
    let s = settings(&state);
    let mode = s.effective(chrono::Utc::now());
    let path = req.uri().path().to_string();
    // What was typed under "stays open" is the address as visitors see it.
    let asked = vuuut_api::top_pages::asked(&req);
    if mode == Mode::Off
        || crate::builder_site::system_path(&path)
        // the scripts and styles of tools a kept-open page shows
        || (path.contains("/assets/") && !path.ends_with('/'))
        || path.starts_with("/p/")
        || !matches!(*req.method(), axum::http::Method::GET | axum::http::Method::HEAD)
        || s.path_open(&path)
        || s.path_open(&asked)
    {
        return next.run(req).await;
    }
    let headers = req.headers().clone();
    // The preview link: remember it in a cookie and drop it from the address,
    // so it is not left in the history, in a shared screenshot or in a
    // Referer.
    if let Some(query) = req.uri().query() {
        let given =
            form_urlencoded::parse(query.as_bytes()).find(|(k, _)| k == rules::PARAM).map(|(_, v)| v.into_owned());
        if let Some(given) = given {
            if s.key_matches(&given) {
                let rest = without_param(query);
                let to =
                    vuuut_core::url::base(&if rest.is_empty() { asked.clone() } else { format!("{asked}?{rest}") });
                let mut resp = (StatusCode::SEE_OTHER, [(header::LOCATION, to)]).into_response();
                if let Ok(v) = HeaderValue::from_str(&pass_cookie(&state, &s.preview_key)) {
                    resp.headers_mut().insert(header::SET_COOKIE, v);
                }
                resp.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
                return resp;
            }
        }
    }
    if cookie(&headers, rules::COOKIE).is_some_and(|c| s.key_matches(&c)) {
        let mut resp = next.run(req).await;
        resp.headers_mut().insert("x-vuuut-maintenance", HeaderValue::from_static("pass"));
        resp.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("private, no-store"));
        return resp;
    }
    let peer = req.extensions().get::<ConnectInfo<std::net::SocketAddr>>().map(|c| c.0.ip());
    if !s.allow_ips.is_empty() {
        let ip = vuuut_api::brute::client_ip_for(&state, &headers, peer);
        if s.ip_open(ip.parse().ok()) {
            return next.run(req).await;
        }
    }
    // A request that carries the admin session (tests, or an admin served on
    // the site's own path) is staff too.
    if vuuut_api::admin::session_id_from(&headers).is_some()
        && vuuut_api::admin::current_user(&state, &headers).await.is_some()
    {
        let mut resp = next.run(req).await;
        resp.headers_mut().insert("x-vuuut-maintenance", HeaderValue::from_static("staff-bypass"));
        return resp;
    }
    let body = match page_html(&state, &s, &s.design, &path, &headers, true).await {
        Some(body) => body,
        None => fallback(&state, mode),
    };
    let mut resp = respond(&state, &s, body, &path, &headers).await;
    let h = resp.headers_mut();
    h.insert("x-robots-tag", HeaderValue::from_static("noindex"));
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    h.insert(
        "x-vuuut-maintenance",
        HeaderValue::from_static(if mode == Mode::Maintenance { "maintenance" } else { "coming-soon" }),
    );
    if mode == Mode::Maintenance {
        *resp.status_mut() = StatusCode::SERVICE_UNAVAILABLE;
        if let Ok(v) = HeaderValue::from_str(&(s.retry_hours * 3600).to_string()) {
            resp.headers_mut().insert(header::RETRY_AFTER, v);
        }
    } else {
        *resp.status_mut() = StatusCode::OK;
    }
    resp
}

/// A drawn design as a response: full screen, or inside the active theme.
pub async fn respond(state: &AppState, s: &Settings, body: String, path: &str, headers: &HeaderMap) -> Response<Body> {
    match s.frame {
        Frame::Theme => {
            crate::routes::render_virtual_page_hidden(state, headers, path, &page_title(state, s), body).await
        }
        Frame::Full => document(state, s, &body).await.into_response(),
    }
}

/// The browser tab's title.
pub fn page_title(state: &AppState, s: &Settings) -> String {
    if !s.title.is_empty() {
        return s.title.clone();
    }
    let site = state.settings.get_str("title").unwrap_or_default();
    match s.effective(chrono::Utc::now()) {
        Mode::Maintenance => format!("{site} — back soon"),
        _ => format!("{site} — coming soon"),
    }
}

/// A design drawn and expanded, ready for a page. `None` when `design` is
/// not a maintenance template. `staff_check` adds the script that lets
/// signed-in staff through.
pub async fn page_html(
    state: &AppState,
    s: &Settings,
    design: &str,
    path: &str,
    headers: &HeaderMap,
    staff_check: bool,
) -> Option<String> {
    if design.is_empty() {
        return None;
    }
    let t =
        repos::builder::template(&state.db, design).await.ok().flatten().filter(|t| t.kind == rules::TEMPLATE_KIND)?;
    let html = if t.html.trim().is_empty() {
        // Never saved from the editor: draw it now.
        let layout: Value = serde_json::from_str(&t.data).ok()?;
        draw(state, &layout, &t.id)
    } else {
        t.html
    };
    let member = crate::render::member_context(state, headers).await;
    let mut out = format!(
        "{}{}",
        crate::builder_site::asset_tags(),
        crate::builder_site::expand(state, &html, None, None, &member, path).await
    );
    if staff_check {
        out.push_str(&staff_script(state));
    }
    let _ = s;
    Some(out)
}

/// A layout drawn with the site's builder settings.
pub fn draw(state: &AppState, layout: &Value, scope: &str) -> String {
    let bs = vuuut_core::builder::Settings::read(|k| state.settings.get_str(k));
    let layout = vuuut_core::builder::normalise(layout).unwrap_or_else(|_| vuuut_core::builder::blank());
    vuuut_core::builder::render_with(
        &layout,
        &vuuut_core::builder::Ctx { settings: &bs, scope, editing: false, templates: &Default::default() },
    )
}

/// When no design is chosen yet, the premade one for the mode — so turning a
/// mode on always closes the site.
pub fn fallback(state: &AppState, mode: Mode) -> String {
    let key = if mode == Mode::Maintenance { "greenhouse" } else { "aurora" };
    let Some(p) = rules::premade(key) else { return String::new() };
    let mut layout: Value = serde_json::from_str(p.json).unwrap_or(Value::Null);
    let s = settings(state);
    if !s.ends_at.is_empty() {
        rules::set_countdowns(&mut layout, &s.ends_at);
    }
    format!("{}{}{}", crate::builder_site::asset_tags(), draw(state, &layout, "mx"), staff_script(state))
}

/// Asks the admin whether this visitor is signed-in staff; if so the admin
/// has just set the pass cookie, and the page reloads into the real site.
/// Once per tab, so a pass that does not take cannot loop.
fn staff_script(state: &AppState) -> String {
    let url = format!("{}/maintenance/pass/", state.admin_path());
    format!(
        r#"<script>(function(){{try{{if(sessionStorage.getItem('vuuut-mx-pass'))return;}}catch(e){{return;}}fetch({url},{{credentials:'same-origin',cache:'no-store'}}).then(function(r){{if(r.status===204){{sessionStorage.setItem('vuuut-mx-pass','1');location.reload();}}}}).catch(function(){{}});}})();</script>"#,
        url = serde_json::to_string(&url).unwrap_or_default().replace('<', "\\u003c"),
    )
}

/// The whole document for a full-screen page.
pub async fn document(state: &AppState, s: &Settings, body: &str) -> axum::response::Html<String> {
    let site = vuuut_render::context::build_site_for_page(
        &state.settings,
        &state.site_url(),
        &state.admin_url(),
        None,
        &Value::Null,
    );
    let key = state.frontend_key().await.unwrap_or_default();
    let members = vuuut_render::helpers::members_helper(&site, state.site_url().trim_end_matches('/'), &key);
    let get = |k: &str| state.settings.get_str(k).unwrap_or_default();
    let icon = match get("icon") {
        i if i.is_empty() => String::new(),
        i => format!(r#"<link rel="icon" href="{}">"#, vuuut_core::builder::esc(&vuuut_core::url::base(&i))),
    };
    let description = get("description");
    let lang = match get("locale") {
        l if l.is_empty() => "en".to_string(),
        l => l.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').take(20).collect(),
    };
    axum::response::Html(format!(
        r#"<!doctype html>
<html lang="{lang}"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title><meta name="robots" content="noindex">{desc}{icon}
<style>html,body{{margin:0;padding:0}}body{{min-height:100vh;-webkit-font-smoothing:antialiased;text-rendering:optimizeLegibility}}body>.vb-page{{min-height:100vh}}</style>
{members}</head><body class="vuuut-maintenance">{body}</body></html>"#,
        title = vuuut_core::builder::esc(&page_title(state, s)),
        desc = if description.is_empty() {
            String::new()
        } else {
            format!(r#"<meta name="description" content="{}">"#, vuuut_core::builder::esc(&description))
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_preview_parameter_is_dropped_and_the_rest_kept() {
        assert_eq!(without_param("site-preview=abc"), "");
        assert_eq!(without_param("a=1&site-preview=abc&b=two+words"), "a=1&b=two+words");
    }

    #[test]
    fn the_pass_cookie_is_read_among_others() {
        let mut h = HeaderMap::new();
        h.insert(header::COOKIE, "x=1; vuuut-maintenance-pass=k3y; y=2".parse().unwrap());
        assert_eq!(cookie(&h, rules::COOKIE).as_deref(), Some("k3y"));
        assert_eq!(cookie(&h, "nope"), None);
    }
}
