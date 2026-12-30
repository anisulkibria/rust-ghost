//! The online store: `/shop/`.
//!
//! Every screen renders inside the active theme as a transient page
//! (`routes::render_virtual_page_with`), so the store wears the site's own
//! header, footer and type with no theme changes. While the store is off in
//! Tools → E-commerce & Online Stores, every address here is the theme's 404.
//!
//! In the order a buyer meets them:
//!
//! * `GET /shop/` — the catalogue: search, sort, collections, pages.
//! * `GET /shop/collections/` and `/shop/collections/{handle}/`.
//! * `GET /shop/products/{handle}/` — gallery, option picker, stock, add to
//!   cart, and schema.org `Product` data.
//! * `POST /shop/cart/add/`, `GET /shop/cart/`, `POST /shop/cart/update/` —
//!   the cart, held server-side under a random token in the `vuuut-cart`
//!   cookie. The cookie holds nothing else.
//! * `GET|POST /shop/checkout/` — contact, address, shipping, payment.
//!   Every price is recomputed from the database on the POST; nothing the
//!   browser sends about money is believed.
//! * `GET /shop/checkout/paid/` — the return from Stripe. The session is
//!   fetched from Stripe and must name this order and be paid before the
//!   order is marked paid.
//! * `GET /shop/orders/{token}/` — the order's status page, reachable only
//!   by its unguessable token. `…/invoice.pdf` is its invoice, once paid,
//!   when Store settings → Invoices & packing slips lets buyers have it.
//! * `GET /shop/dashboard/` — "My products": a signed-in member's orders
//!   (every purchase, shipped or digital) and a Downloads section; signed
//!   out, a form that emails a sign-in link. `/shop/downloads/` and
//!   `/shop/account/` lead here. `GET /shop/downloads/{grant}/
//!   {file}/` streams one file, and only to the signed-in member whose email
//!   the grant names, while the order is paid and the grant within its limit
//!   and date. Files live outside every public route (`content/private/`).
//!
//! Writes are same-origin only; checkout has a per-address budget.

use crate::routes::render_virtual_page_as;
use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
    Form, Router,
};
use serde_json::{json, Value};
use std::collections::HashMap;
use vuuut_api::AppState;
use vuuut_core::ecom::{self as rules, Address, CartLine, PaymentMethod, Settings};
use vuuut_db::repos::ecom as repo;

mod cart;
mod catalogue;
mod orders;
pub(crate) use cart::*;
pub(crate) use catalogue::*;
pub(crate) use orders::*;

const BASE: &str = "/shop/";
static CSS: &str = include_str!("../assets/shop.css");
static JS: &str = include_str!("../assets/shop.js");
/// Fills a theme's cart badge on every page; see [`cart_count`].
static COUNT_JS: &str = include_str!("../assets/cart-count.js");

fn hash(s: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:x}")
}

fn assets_version() -> &'static str {
    static V: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| hash(&format!("{CSS}{JS}{COUNT_JS}")));
    &V
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/shop/", get(index))
        .route("/shop", get(|| async { Redirect::permanent("/shop/") }))
        .route(
            "/shop/assets/{v}/shop.css",
            get(|| async { asset("text/css; charset=utf-8", vuuut_core::dev_asset!(CSS, "../assets/shop.css")) }),
        )
        .route(
            "/shop/assets/{v}/shop.js",
            get(|| async { asset("text/javascript; charset=utf-8", vuuut_core::dev_asset!(JS, "../assets/shop.js")) }),
        )
        .route(
            "/shop/assets/{v}/cart-count.js",
            get(|| async {
                asset("text/javascript; charset=utf-8", vuuut_core::dev_asset!(COUNT_JS, "../assets/cart-count.js"))
            }),
        )
        .route("/shop/collections/", get(collections_index))
        .route("/shop/collections/{handle}/", get(collection))
        .route("/shop/products/{handle}/", get(product))
        .route("/shop/cart/", get(cart_page))
        .route("/shop/cart/count/", get(cart_count))
        .route("/shop/cart/add/", post(cart_add))
        .route("/shop/cart/update/", post(cart_update))
        .route("/shop/checkout/", get(checkout_page).post(checkout_submit))
        .route("/shop/checkout/paid/", get(stripe_return))
        .route("/shop/orders/{token}/", get(order_page))
        .route("/shop/orders/{token}/pay/", post(order_pay))
        .route("/shop/orders/{token}/invoice.pdf", get(order_invoice))
        .route("/shop/dashboard/", get(dashboard))
        .route("/shop/account/", get(to_dashboard))
        .route("/shop/downloads/", get(to_dashboard))
        .route("/shop/downloads/signin/", post(downloads_signin))
        .route("/shop/downloads/{grant}/{file}/", get(download_file))
        .route("/shop/orders/{token}/send-link/", post(order_send_link))
        .route("/shop/policies/{which}/", get(policy))
}

fn asset(ct: &'static str, body: std::borrow::Cow<'static, str>) -> Response {
    ([(header::CONTENT_TYPE, ct), (header::CACHE_CONTROL, vuuut_core::dev_assets::cache_control())], body)
        .into_response()
}

fn settings(state: &AppState) -> Settings {
    vuuut_api::ecom::settings(state)
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

/// A store link as visitors see it: the internal `/shop/…` route mapped to
/// the store's configured address, under the install's base path.
fn link(path: &str) -> String {
    vuuut_core::url::base(&public(path))
}

tokio::task_local! {
    /// The store's addresses for the request being answered, set by
    /// [`addresses`] around the whole of it.
    static PATHS: rules::Paths;
}

/// An internal `/shop/…` path as visitors see it, for this request.
fn public(path: &str) -> String {
    PATHS.try_with(|p| p.public_path(path)).unwrap_or_else(|_| path.to_string())
}

fn money(c: i64, s: &Settings) -> String {
    esc(&rules::format_money(c, &s.currency))
}

async fn not_found(state: &AppState, path: &str, headers: HeaderMap) -> Response {
    crate::render::error_page(state, StatusCode::NOT_FOUND, path, headers).await
}

fn head_assets() -> String {
    let v = assets_version();
    format!(
        r#"<link rel="stylesheet" href="{css}"><script src="{js}" defer></script>"#,
        css = link(&format!("/shop/assets/{v}/shop.css")),
        js = link(&format!("/shop/assets/{v}/shop.js")),
    )
}

fn cookie(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|c| c.trim().split_once('='))
        .find(|(k, _)| *k == name)
        .map(|(_, v)| v.trim().to_string())
}

async fn current_cart(state: &AppState, headers: &HeaderMap) -> Option<repo::Cart> {
    let token = cookie(headers, rules::CART_COOKIE)?;
    repo::find_cart(&state.db, &token).await
}

fn cart_cookie(state: &AppState, token: &str) -> HeaderValue {
    let secure = if state.site_url().starts_with("https://") { "; Secure" } else { "" };
    let path = {
        let p = vuuut_core::url::subdir();
        if p.is_empty() {
            "/".to_string()
        } else {
            format!("{p}/")
        }
    };
    HeaderValue::from_str(&format!(
        "{}={token}; Path={path}; Max-Age=5184000; HttpOnly; SameSite=Lax{secure}",
        rules::CART_COOKIE
    ))
    .unwrap_or(HeaderValue::from_static(""))
}

fn same_origin(state: &AppState, headers: &HeaderMap) -> bool {
    vuuut_api::forms::same_origin(headers, &state.site_url())
}

/// A page of the store inside the theme. The store draws its own heading,
/// so the theme's title and feature image are off; `image` still becomes
/// the page's social image.
async fn page(
    state: &AppState,
    headers: &HeaderMap,
    path: &str,
    title: &str,
    excerpt: &str,
    body: String,
    image: Option<String>,
) -> Response {
    let s = settings(state);
    let count: i64 = current_cart(state, headers).await.map(|c| c.lines().iter().map(|l| l.qty).sum()).unwrap_or(0);
    let site_title = state.settings.get_str("title").unwrap_or_default();
    let html = format!(
        r#"{assets}<div class="vs">
<nav class="vs-bar" aria-label="Store">
<a class="vs-brand" href="{home}">{store}</a>
<a href="{colls}">Collections</a>
<a href="{dls}">My products</a>
<form class="vs-find" method="get" action="{home}" role="search"><input type="search" name="q" placeholder="Search products" aria-label="Search products" maxlength="100"></form>
<a class="vs-cart-link" href="{cart}" aria-label="Cart, {count} items"><svg viewBox="0 0 24 24" width="20" height="20" fill="currentColor" aria-hidden="true"><path d="M7 18c-1.1 0-2 .9-2 2s.9 2 2 2 2-.9 2-2-.9-2-2-2zM1 2v2h2l3.6 7.59-1.35 2.45c-.16.28-.25.61-.25.96 0 1.1.9 2 2 2h12v-2H7.42c-.14 0-.25-.11-.25-.25l.03-.12.9-1.63h7.45c.75 0 1.41-.41 1.75-1.03l3.58-6.49A1 1 0 0 0 20 4H5.21l-.94-2H1zm16 16c-1.1 0-2 .9-2 2s.9 2 2 2 2-.9 2-2-.9-2-2-2z"/></svg><span class="vs-cart-word">Cart</span>{badge}</a>
</nav>
{body}
</div>"#,
        assets = head_assets(),
        home = link(BASE),
        store = esc(s.name(&site_title)),
        colls = link("/shop/collections/"),
        dls = link("/shop/dashboard/"),
        cart = link("/shop/cart/"),
        count = count,
        badge = if count > 0 { format!(r#"<span class="vs-badge">{count}</span>"#) } else { String::new() },
    );
    // The page's own URL (canonical, sharing) is its public address.
    let public_url = public(path);
    // `shop` with this visitor's count, so the theme's cart badge is right
    // in the page itself (these pages are private, never shared from cache)
    let mut data = serde_json::Map::new();
    data.insert("shop".into(), shop_json(state, &s, count));
    let res =
        render_virtual_page_as(state, headers, &public_url, title, excerpt, html, image, false, &[], data, &[]).await;
    keep_private(res, count, path)
}

/// A page that shows a cart is somebody's; it must not be shared.
fn keep_private(mut res: Response, count: i64, path: &str) -> Response {
    if count > 0
        || path.starts_with("/shop/cart")
        || path.starts_with("/shop/checkout")
        || path.starts_with("/shop/orders")
        || path.starts_with("/shop/account")
        || path.starts_with("/shop/downloads")
        || path.starts_with("/shop/dashboard")
    {
        res.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("private, no-store"));
    }
    res
}

/// `{"count": n}`: the items in this visitor's cart, for the badge in a
/// theme's header. Pages are cached for everyone, so their own count can be
/// stale; `cart-count.js` asks here. Never cached, and nothing while the
/// store is off.
async fn cart_count(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let count: i64 = if settings(&state).enabled {
        current_cart(&state, &headers).await.map(|c| c.lines().iter().map(|l| l.qty).sum()).unwrap_or(0)
    } else {
        0
    };
    (
        [(header::CONTENT_TYPE, "application/json"), (header::CACHE_CONTROL, "private, no-store")],
        json!({ "count": count }).to_string(),
    )
        .into_response()
}

// ---------------------------------------------------------------------------
// the store's public addresses
// ---------------------------------------------------------------------------

/// Outermost on the public site: translate the store's configured public
/// addresses to its internal `/shop/…` routes before anything routes, and
/// send old `/shop/…` addresses to the new ones with a 301, so links that
/// were shared before a change keep working. A no-op with the defaults.
pub(crate) async fn addresses(
    State(state): State<AppState>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    let s = settings(&state);
    let paths = rules::Paths::from_settings(&s);
    PATHS.scope(paths.clone(), route(paths, req, next)).await
}

async fn route(paths: rules::Paths, mut req: axum::extract::Request, next: axum::middleware::Next) -> Response {
    if paths.is_default() {
        return next.run(req).await;
    }
    let path = req.uri().path().to_string();
    let query = req.uri().query().map(|q| format!("?{q}")).unwrap_or_default();
    let read_only = matches!(*req.method(), axum::http::Method::GET | axum::http::Method::HEAD);
    // The collections word was changed: its old addresses move for good.
    if let Some(target) = read_only.then(|| paths.renamed_collections(&path)).flatten() {
        return Redirect::permanent(&format!("{}{query}", vuuut_core::url::base(&target))).into_response();
    }
    if let Some(internal) = paths.internal_path(&path) {
        // A policy, asked for in the store's folder.
        let top = internal.strip_prefix("/shop/").and_then(|page| paths.top.address(page));
        if let Some(target) = top.filter(|t| read_only && *t != path) {
            return Redirect::permanent(&format!("{}{query}", vuuut_core::url::base(&target))).into_response();
        }
        // `/themes/asahi` → `/themes/asahi/` in one hop, rather than via the
        // internal address.
        let last = path.rsplit('/').next().unwrap_or("");
        if read_only && !path.ends_with('/') && !last.contains('.') {
            return Redirect::permanent(&format!("{}{query}", vuuut_core::url::base(&format!("{path}/"))))
                .into_response();
        }
        if internal != path {
            if let Ok(uri) = format!("{internal}{query}").parse::<axum::http::Uri>() {
                *req.uri_mut() = uri;
            }
        }
        return next.run(req).await;
    }
    if read_only && (path == "/shop" || path.starts_with("/shop/")) {
        let target = paths.public_path(&path);
        if target != path {
            return Redirect::permanent(&format!("{}{query}", vuuut_core::url::base(&target))).into_response();
        }
    }
    next.run(req).await
}
