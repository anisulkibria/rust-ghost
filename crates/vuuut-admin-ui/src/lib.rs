//! Built-in server-rendered admin UI (setup wizard, login, posts editor,
//! tags, settings, integrations). Forms post to themselves and call the
//! repos directly.
use axum::extract::{Form, Multipart, Path, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::Router;
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use vuuut_db::repos;

use vuuut_api::AppState;

pub mod analytics;
pub mod announcements;
pub mod automations;
mod click;
pub mod comments;
pub mod dashboard;
pub mod forms;
// Tools → Custom fields: field groups on posts and pages; values live on the post.
pub mod fields;
pub mod history;
pub mod languages;
pub mod memberships;
pub mod newsletters;
pub mod posts;
mod preview;
pub mod rest;
pub mod schedule;
pub mod security;
pub mod seo;
pub mod social;

// The crate's public surface, unchanged by the split: every one of these was
// an item of this file before the modules above were carved out of it.
use analytics::*;
pub use auth::index;
pub use roles::{Actor, Role};
pub use saving::{retry_email, send_newsletter_for_test};
pub use settings::email::SECRET_SETTINGS;
use social::*;
mod app_nav;
mod apps;
mod apps_hub;
use apps::*;
mod assets;
use assets::*;
mod auth;
use auth::*;
mod design;
use design::*;
mod editor;
use editor::*;
mod integrations;
use integrations::*;
mod media;
use media::*;
mod members;
use members::*;
mod charts;
use charts::*;
pub mod menus;
use menus::navigation::*;
mod roles;
use roles::*;
// Tools → Search and Filtering: how the public site's search works. Not the
// staff palette, which is `search` and answers at `/omnisearch/`.
pub mod site_search;
// Tools → Advertisement. The public half is `vuuut_api::ads`;
// the rules are `vuuut_core::ads`.
pub mod ads;
// Tools → Workflow Management. Rules in `vuuut_core::workflows`.
pub mod workflows;
// Tools → Social → Social media: accounts on other platforms, shares to them,
// share buttons. The other half of Social is `social` (the fediverse).
pub mod social_media;
// Tools → Caching. Runtime half `vuuut_api::caching`.
pub mod caching;
// Tools → Directory & Classified Listings. The public directory is
// `vuuut_front::directory`; the rules are `vuuut_core::directory`.
pub mod affiliates;
pub mod booking;
pub mod community;
pub mod directory;
pub mod docs;
pub mod events;
mod flash;
pub mod forums;
mod homepage;
pub mod ims;
pub mod jobs;
pub mod lms;
// Tools → Live Chat & Customer Support: the inbox, canned replies, articles.
pub mod podcast;
pub mod portfolio;
pub mod properties;
pub mod support;
mod top_pages;
// Tools → Dummy content: demonstration content, generated and removed.
// Rules and catalogue in `vuuut_core::demos`; the record in
// `vuuut_db::repos::demos`.
pub mod demo_site;
pub mod demos;
// Tools → E-commerce & Online Stores. The storefront is `vuuut_front::shop`;
// the rules are `vuuut_core::ecom`.
pub mod ecom;
mod payments;
// Tools → Page Builder & Visual Editor. Rules and renderer in
// `vuuut_core::builder`; the public swap in `vuuut_front::routes`.
pub mod builder;
// What is inside each tool, for the Tools hub's search box and the palette.
mod tool_finder;
// Cookie consent & privacy compliance: the overview, the cookie declaration,
// the consent log and Settings → Cookies. The visitor-facing half is
// `vuuut_api::cookies`; the rules are `vuuut_core::cookies`.
pub mod cookies;
pub mod crm;
// Permissions: the Owner's role × resource matrix, the middleware that
// enforces it, and the catalogue of what can be granted. See `permissions.rs`
// for why enforcement is one layer rather than 147 edited handlers.
pub mod permissions;
// Popups & lead generation: the admin screens. The visitor-facing half is
// `vuuut_api::popups`; the rules are `vuuut_core::popups`.
pub mod calendars;
pub mod enquiries;
pub mod maps;
pub mod moderation;
pub mod notices;
pub mod people;
/// Pick-or-create fields for what a Tool owns (calendars…), in app editors.
pub(crate) mod pick;
pub mod polls;
pub mod popups;
pub mod reviews;
pub(crate) mod when;
// Tools → Slider & Carousel. The rules and renderer are `vuuut_core::sliders`;
// the runtime and the placeholder swap are `vuuut_front::sliders`.
pub mod sliders;
// Tools → Tables. The rules and renderer are `vuuut_core::tables`; the
// runtime, the visitor CSV and the placeholder swap are `vuuut_front::tables`.
pub mod tables;
// Tools → Maintenance & Coming soon. Rules: `vuuut_core::maintenance`; the
// gate and the closed page: `vuuut_front::maintenance`.
pub mod maintenance;
// The admin-wide search behind the rail's box. Its own module because it
// reads from every other one — see `search.rs` for what it indexes and who
// is allowed to see each part.
mod saving;
mod search;
use saving::*;
mod settings;
use settings::*;
mod shell;
use shell::*;
mod staff;
use staff::*;
mod tags;
use tags::*;
mod theme_catalog;
pub use theme_catalog::theme_catalog_json;
mod themes;
use themes::*;
pub(crate) mod tools;
use tools::*;

/// Upload ceiling for theme zips and content imports. Ghost's own limit is
/// also in this range; it exists to bound memory, since multipart bodies are
/// buffered before being written out.
const MAX_UPLOAD_BYTES: usize = 100 * 1024 * 1024;
/// Redirects and routes files are a few kilobytes; a megabyte is already
/// generous and keeps a mistaken upload of something else from being read.
const ONE_MB_BYTES: usize = 1024 * 1024;
/// Body limit for the media library's own upload routes: the largest of the
/// three family ceilings, since one post may carry files of any family and
/// the body is read before anything knows which. The family's real limit is
/// then applied per file by `vuuut_api::images::store`.
const MAX_MEDIA_BYTES: usize = 200 * 1024 * 1024;
/// Body limit for uploading a backup taken elsewhere: it holds the whole
/// media library and every theme, not one file.
/// Tools → E-commerce: one downloadable product file, plus multipart overhead.
const ECOM_FILE_BYTES: usize = 2 * 1024 * 1024 * 1024 + 1024 * 1024;
/// The product form, which carries any number of those files (each still
/// capped at 2 GB while it streams).
const ECOM_FORM_BYTES: usize = 8 * 1024 * 1024 * 1024;
const MAX_BACKUP_BYTES: usize = 2 * 1024 * 1024 * 1024;

tokio::task_local! {
    static ADMIN_SETTINGS: Arc<vuuut_db::SettingsCache>;
}

async fn with_admin_settings(
    State(state): State<AppState>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    // The admin shows the addresses of the apps' pages.
    vuuut_api::top_pages::look(&state).await;
    ADMIN_SETTINGS.scope(state.settings, next.run(req)).await
}

/// Put the Security module's response headers on every admin response.
///
/// One middleware rather than a helper each screen remembers to call: a
/// security header that is only on the pages somebody thought about is not a
/// security header. The set itself, and the argument for each member of it,
/// is [`vuuut_core::security::response_headers`] — this only decides *where*
/// it is applied, which is everything under `/vuuut/`.
///
/// Three things worth knowing about the placement:
///
/// * It runs **outside** `apply_base_path`, so it is the last thing to touch
///   the response and a screen cannot accidentally be served without it.
/// * It **does not overwrite** a header a handler set deliberately. Nothing
///   under `/vuuut/` currently sets one of these — the SVG route that serves
///   `Content-Security-Policy: sandbox` is on the public router, not this one
///   — but a handler that does will have a reason, and a blanket middleware
///   silently replacing a stronger policy with a weaker one is a downgrade
///   dressed as hardening.
/// * `cache-control: no-store` is in the set, and the one thing in the admin
///   that genuinely wants to be cached is the versioned editor runtime under
///   `/vuuut/assets/`, which sets its own `immutable` and is therefore left
///   alone by the same rule.
async fn with_security_headers(
    State(state): State<AppState>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    let headers = vuuut_api::security_settings::response_headers(&state, vuuut_core::security::Surface::Admin);
    let mut resp = next.run(req).await;
    for (name, value) in headers {
        let Ok(name) = header::HeaderName::from_bytes(name.as_bytes()) else { continue };
        // A value built from a setting, so it is parsed rather than trusted —
        // `vuuut_core::security` reduces every one of these to a value it
        // offered, but a header value that would not parse must never panic
        // a request.
        let Ok(value) = value.parse::<header::HeaderValue>() else { continue };
        if !resp.headers().contains_key(&name) {
            resp.headers_mut().insert(name, value);
        }
    }
    resp
}

fn admin_site_name() -> String {
    ADMIN_SETTINGS.try_with(|settings| settings.site_name()).unwrap_or_else(|_| vuuut_core::DEFAULT_SITE_TITLE.into())
}

/// The platform's own mark: the italic `v` on a tile with a north-east arrow,
/// as the Click dashboard draws it, so the three products share one glyph.
const BRAND_GLYPH: &str = "v<span>↗</span>";

/// What the rail's brand link shows. A logo already carries the publication's
/// name in it, so setting one next to the site name read as the same title
/// twice: the logo stands alone, as large as the rail allows. With no logo the
/// platform's tile leads the name (or, failing that, the title), and a site
/// that has set neither shows the tile with the platform's own name.
fn admin_brand_mark() -> String {
    let (logo, name) = ADMIN_SETTINGS
        .try_with(|settings| {
            let pick = |key: &str| {
                settings.get_str(key).map(|value| value.trim().to_string()).filter(|value| !value.is_empty())
            };
            (pick("logo"), pick("name").or_else(|| pick("title")))
        })
        .unwrap_or((None, None));
    if let Some(url) = logo {
        // The name goes in `alt` so the link still announces the publication
        // when the image is missing or images are off.
        return format!(
            r#"<span class="brand-logo"><img src="{}" alt="{}"></span>"#,
            esc(&vuuut_core::url::base_asset(&url)),
            esc(name.as_deref().unwrap_or("")),
        );
    }
    // The Click dashboard's lockup — tile, "vuuut", and a tracked-out caption
    // beneath — with the publication's name as the caption, so the rail says
    // which site this is without a second title.
    format!(
        r#"<span class="brand-mark" aria-hidden="true">{glyph}</span><span class="brand-name"><b>vuuut</b>{tag}</span>"#,
        glyph = BRAND_GLYPH,
        tag = name.map(|n| format!(r#"<span class="tag">{}</span>"#, esc(&n))).unwrap_or_default(),
    )
}

tokio::task_local! {
    /// The admin path being served (without `/vuuut`), for the rail.
    pub(crate) static REQUEST_PATH: String;
}

async fn remember_path(req: axum::extract::Request, next: axum::middleware::Next) -> Response {
    let path = req.uri().path().to_string();
    REQUEST_PATH.scope(path, next.run(req)).await
}

/// Whether the request being served belongs to one of the Apps.
pub(crate) fn on_app_page() -> bool {
    REQUEST_PATH
        .try_with(|path| match crate::permissions::resource_for_path(path) {
            Some(crate::permissions::Resource::One(crate::permissions::Family::Tool, key)) => {
                crate::tools::is_app(&key)
            }
            _ => path.starts_with("/apps/"),
        })
        .unwrap_or(false)
}

pub fn admin_ui_router(state: AppState) -> Router<AppState> {
    Router::new()
        .route("/", get(index))
        .route("/setup/", get(setup_page).post(setup_submit))
        .route("/signin/", get(login_page).post(login_submit))
        .route("/forgot-password/", get(forgot_password_page))
        // Static ahead of nothing in particular, but kept together: the code
        // screen a login lands on when email 2FA is required.
        .route("/signin/verify/", get(verify_page).post(verify_submit))
        .route("/signin/resend/", post(verify_resend))
        .route("/signout/", get(signout_page).post(logout))
        .route("/appearance/", post(appearance_save))
        // The admin home: where `/vuuut/` and every sign-in land. Open to
        // every signed-in role, with its sections gated inside.
        .route("/dashboard/", get(dashboard::dashboard_page))
        // The rail's search box. Returns an HTML fragment for the modal, open
        // to every signed-in role with each source gated inside.
        .route("/omnisearch/", get(search::search_results))
        // Permissions: Owner only. Not catalogued as a grantable resource —
        // the screen that decides access cannot be one of the things access
        // is decided about.
        .route(
            "/permissions/",
            get(permissions::permissions_page).post(permissions::permissions_save),
        )
        .route("/permissions", get(|| async { Redirect::permanent("/vuuut/permissions/") }))
        .route("/permissions/roles/new/", get(permissions::role_new_page).post(permissions::role_create))
        .route("/permissions/roles/{slug}/", post(permissions::role_details))
        .route("/permissions/roles/{slug}/delete/", post(permissions::role_delete))
        .route("/permissions/users/", get(permissions::users_page))
        .route("/permissions/users/{id}/", get(permissions::user_page).post(permissions::user_save))
        .route("/permissions/compare/", get(permissions::compare_page))
        .route("/permissions/activity/", get(permissions::activity_page))
        .route("/permissions/backup/", get(permissions::backup_page))
        .route("/permissions/export.json", get(permissions::export_json))
        .route("/permissions/import/", post(permissions::import_json))
        .route("/analytics/", get(analytics_page))
        .route("/analytics/click/", get(click::page).post(click::action))
        .route("/modules/", get(|| async { Redirect::permanent("/vuuut/tools/") }))
        // Tools → Directory & Classified Listings. Literals before `{id}`.
        // Tools → Page Builder & Visual Editor. Literals before `{id}`.
        .route("/builder/", get(builder::builder_page))
        .route("/builder/new/", post(builder::builder_new))
        .route("/builder/open/", get(builder::builder_open))
        .route("/builder/theme/", get(builder::theme_page))
        .route("/builder/theme-layout/", post(builder::builder_theme_layout))
        .route("/builder/import/", post(builder::builder_import).layer(axum::extract::DefaultBodyLimit::max(vuuut_core::builder::vbuilder::MAX_IMPORT_BODY)))
        .route("/builder/{id}/export/", get(builder::builder_export))
        .route("/builder/templates/", get(builder::templates_page))
        .route("/builder/templates/new/", post(builder::template_new))
        .route("/builder/templates/{id}/edit/", get(builder::template_editor))
        .route("/builder/templates/{id}/save/", post(builder::template_save).layer(axum::extract::DefaultBodyLimit::max(vuuut_core::builder::spec::MAX_LAYOUT_BODY)))
        .route("/builder/templates/{id}/catalogue/", get(builder::template_catalogue))
        .route("/builder/templates/{id}/import/", post(builder::template_upload).layer(axum::extract::DefaultBodyLimit::max(vuuut_core::builder::vbuilder::MAX_IMPORT_BODY)))
        .route("/builder/templates/{id}/interchange/", post(builder::template_interchange).layer(axum::extract::DefaultBodyLimit::max(vuuut_core::builder::vbuilder::MAX_INTERCHANGE_BODY)))
        .route("/builder/templates/{id}/render/", post(builder::template_render).layer(axum::extract::DefaultBodyLimit::max(vuuut_core::builder::spec::MAX_LAYOUT_BODY)))
        .route("/builder/templates/{id}/active/", post(builder::template_active))
        .route("/builder/templates/{id}/rename/", post(builder::template_rename))
        .route("/builder/templates/{id}/delete/", post(builder::template_delete))
        .route("/builder/settings/", get(builder::settings_page).post(builder::settings_save))
        .route("/builder/{id}/active/", post(builder::builder_active))
        .route("/builder/{id}/delete/", post(builder::builder_delete))
        // Tools → E-commerce & Online Stores (static segments before {id}).
        .route("/ecom/", get(ecom::ecom_home))
        .route("/ecom/analytics/", get(ecom::ecom_analytics))
        .route("/ecom/products/", get(ecom::products_page))
        .route("/ecom/products/export.csv", get(ecom::products_export))
        .route("/ecom/products/bulk/", post(ecom::products_bulk))
        .route("/ecom/products/import/", get(ecom::products_import_page).post(ecom::products_import).layer(axum::extract::DefaultBodyLimit::max(26 * 1024 * 1024)))
        .route("/ecom/products/new/", get(ecom::product_new).post(ecom::product_create).layer(axum::extract::DefaultBodyLimit::max(ECOM_FORM_BYTES)))
        .route("/ecom/products/{id}/", get(ecom::product_edit).post(ecom::product_save).layer(axum::extract::DefaultBodyLimit::max(ECOM_FORM_BYTES)))
        .route("/ecom/products/{id}/delete/", post(ecom::product_delete))
        .route("/ecom/products/{id}/duplicate/", post(ecom::product_duplicate))
        .route("/ecom/products/{id}/files/", post(ecom::product_file_upload).layer(axum::extract::DefaultBodyLimit::max(ECOM_FILE_BYTES)))
        .route("/ecom/products/{id}/files/{fid}/", get(ecom::product_file_download))
        .route("/ecom/products/{id}/files/{fid}/delete/", post(ecom::product_file_delete))
        .route("/ecom/collections/", get(ecom::collections_page))
        .route("/ecom/collections/new/", get(ecom::collection_new).post(ecom::collection_create))
        .route("/ecom/collections/{id}/", get(ecom::collection_edit).post(ecom::collection_save))
        .route("/ecom/collections/{id}/products/", post(ecom::collection_products))
        .route("/ecom/collections/{id}/delete/", post(ecom::collection_delete))
        .route("/ecom/inventory/", get(ecom::inventory_page))
        .route("/ecom/inventory/{id}/", post(ecom::inventory_set))
        .route("/ecom/orders/", get(ecom::orders_page))
        .route("/ecom/orders/export.csv", get(ecom::orders_export))
        .route("/ecom/orders/abandoned/", get(ecom::abandoned_page))
        .route("/ecom/orders/new/", get(ecom::order_new).post(ecom::order_create))
        .route("/ecom/orders/{id}/", get(ecom::order_page))
        .route("/ecom/orders/{id}/print/", get(ecom::order_print))
        .route("/ecom/orders/documents.pdf", get(ecom::orders_documents))
        .route("/ecom/orders/{id}/{file}", get(ecom::order_document))
        .route("/ecom/orders/{id}/paid/", post(ecom::order_paid))
        .route("/ecom/orders/{id}/fulfil/", post(ecom::order_fulfil))
        .route("/ecom/orders/{id}/unfulfil/", post(ecom::order_unfulfil))
        .route("/ecom/orders/{id}/refund/", post(ecom::order_refund))
        .route("/ecom/orders/{id}/cancel/", post(ecom::order_cancel))
        .route("/ecom/orders/{id}/archive/", post(ecom::order_archive))
        .route("/ecom/orders/{id}/note/", post(ecom::order_note))
        .route("/ecom/orders/{id}/comment/", post(ecom::order_comment))
        .route("/ecom/orders/{id}/contact/", post(ecom::order_contact))
        .route("/ecom/orders/{id}/resend/", post(ecom::order_resend))
        .route("/ecom/orders/{id}/delete/", post(ecom::order_delete))
        .route("/ecom/orders/{id}/downloads/", post(ecom::order_downloads))
        .route("/ecom/customers/", get(ecom::customers_page))
        .route("/ecom/customers/export.csv", get(ecom::customers_export))
        .route("/ecom/customers/new/", get(ecom::customer_new).post(ecom::customer_create))
        .route("/ecom/customers/{id}/", get(ecom::customer_page).post(ecom::customer_save))
        .route("/ecom/customers/{id}/delete/", post(ecom::customer_delete))
        .route("/ecom/discounts/", get(ecom::discounts_page).post(ecom::discount_create))
        .route("/ecom/discounts/{id}/", post(ecom::discount_save))
        .route("/ecom/discounts/{id}/delete/", post(ecom::discount_delete))
        .route("/ecom/settings/", get(ecom::ecom_settings_page).post(ecom::ecom_settings_save))
        .route("/ecom/settings/documents/", get(ecom::documents_page).post(ecom::documents_save))
        .route("/ecom/settings/documents/preview.pdf", get(ecom::documents_preview))
        .route("/ecom/settings/shipping/", post(ecom::shipping_create))
        .route("/ecom/settings/shipping/{id}/", post(ecom::shipping_save))
        .route("/ecom/settings/shipping/{id}/delete/", post(ecom::shipping_delete))
        .route("/ecom", get(|| async { Redirect::permanent("/vuuut/ecom/") }))
        // Tools → Booking & Appointment. Literals before `{id}`.
        // Tools → Portfolio
        .route("/portfolio/", get(portfolio::portfolio_page))
        .route("/portfolio", get(|| async { Redirect::permanent("/vuuut/portfolio/") }))
        .route("/portfolio/sample/", post(portfolio::sample_load))
        .route("/portfolio/projects/", get(portfolio::projects_page))
        .route("/portfolio/projects/new/", get(portfolio::project_new).post(portfolio::project_create).layer(axum::extract::DefaultBodyLimit::max(ECOM_FORM_BYTES)))
        .route("/portfolio/projects/{id}/", get(portfolio::project_edit).post(portfolio::project_save).layer(axum::extract::DefaultBodyLimit::max(ECOM_FORM_BYTES)))
        .route("/portfolio/projects/{id}/delete/", post(portfolio::project_delete))
        .route("/portfolio/projects/{id}/duplicate/", post(portfolio::project_duplicate))
        .route("/portfolio/projects/{id}/password/clear/", post(portfolio::project_clear_password))
        .route("/portfolio/services/", get(portfolio::services_page))
        .route("/portfolio/services/new/", get(portfolio::service_new).post(portfolio::service_create))
        .route("/portfolio/services/{id}/", get(portfolio::service_edit).post(portfolio::service_save))
        .route("/portfolio/services/{id}/delete/", post(portfolio::service_delete))
        .route("/portfolio/disciplines/", get(portfolio::disciplines_page).post(portfolio::discipline_create))
        .route("/portfolio/disciplines/{id}/", post(portfolio::discipline_save))
        .route("/portfolio/disciplines/{id}/delete/", post(portfolio::discipline_delete))
        .route("/portfolio/clients/", get(portfolio::clients_page).post(portfolio::client_create))
        .route("/portfolio/clients/{id}/", post(portfolio::client_save))
        .route("/portfolio/clients/{id}/delete/", post(portfolio::client_delete))
        .route("/portfolio/team/", get(portfolio::team_page))
        .route("/portfolio/team/new/", get(portfolio::team_member_new).post(portfolio::team_member_create))
        .route("/portfolio/team/{id}/", get(portfolio::team_member_edit).post(portfolio::team_member_save))
        .route("/portfolio/team/{id}/delete/", post(portfolio::team_member_delete))
        .route("/portfolio/resume/", get(portfolio::resume_page))
        .route("/portfolio/resume/entries/", post(portfolio::entry_create))
        .route("/portfolio/resume/entries/{id}/", post(portfolio::entry_save))
        .route("/portfolio/resume/entries/{id}/delete/", post(portfolio::entry_delete))
        .route("/portfolio/resume/skills/", post(portfolio::skill_create))
        .route("/portfolio/resume/skills/{id}/delete/", post(portfolio::skill_delete))
        .route("/portfolio/enquiries/", get(enquiries::from_portfolio))
        .route("/portfolio/enquiries/export.csv", get(portfolio::enquiries_csv))
        .route("/portfolio/enquiries/{id}/", get(portfolio::enquiry_page).post(portfolio::enquiry_save))
        .route("/portfolio/enquiries/{id}/delete/", post(portfolio::enquiry_delete))
        .route("/portfolio/settings/", get(portfolio::portfolio_settings_page).post(portfolio::portfolio_settings_save))
        // Tools → Podcast
        .route("/podcast/", get(podcast::podcast_page))
        .route("/podcast", get(|| async { Redirect::permanent("/vuuut/podcast/") }))
        .route("/podcast/sample/", post(podcast::sample_load))
        .route("/podcast/analytics/", get(podcast::analytics_page))
        .route("/podcast/episodes/", get(podcast::episodes_page))
        .route("/podcast/episodes/new/", get(podcast::episode_new).post(podcast::episode_create).layer(axum::extract::DefaultBodyLimit::max(ECOM_FORM_BYTES)))
        .route("/podcast/episodes/{id}/", get(podcast::episode_edit).post(podcast::episode_save).layer(axum::extract::DefaultBodyLimit::max(ECOM_FORM_BYTES)))
        .route("/podcast/episodes/{id}/status/", post(podcast::episode_status))
        .route("/podcast/episodes/{id}/delete/", post(podcast::episode_delete))
        .route("/podcast/shows/", get(podcast::shows_page))
        .route("/podcast/shows/import/", post(podcast::show_import))
        .route("/podcast/shows/new/", get(podcast::show_new).post(podcast::show_create))
        .route("/podcast/shows/{id}/", get(podcast::show_edit).post(podcast::show_save))
        .route("/podcast/shows/{id}/delete/", post(podcast::show_delete))
        .route("/podcast/people/", get(podcast::people_page))
        .route("/podcast/people/new/", get(podcast::person_new).post(podcast::person_create))
        .route("/podcast/people/{id}/", get(podcast::person_edit).post(podcast::person_save))
        .route("/podcast/people/{id}/delete/", post(podcast::person_delete))
        .route("/podcast/sponsors/", get(podcast::sponsors_page).post(podcast::sponsor_create))
        .route("/podcast/sponsors/{id}/", post(podcast::sponsor_save))
        .route("/podcast/sponsors/{id}/delete/", post(podcast::sponsor_delete))
        .route("/podcast/requests/", get(enquiries::from_podcast))
        .route("/podcast/requests/{id}/", post(podcast::request_save))
        .route("/podcast/requests/{id}/delete/", post(podcast::request_delete))
        .route("/podcast/settings/", get(podcast::podcast_settings_page).post(podcast::podcast_settings_save))
        .route("/podcast/settings/rotate/", post(podcast::rotate_secret))
        // Tools → CRM & Automations (static segments before {id})
        .route("/crm/", get(crm::crm_overview))
        .route("/crm", get(|| async { Redirect::permanent("/vuuut/crm/") }))
        .route("/crm/sync/", post(crm::crm_sync))
        .route("/crm/sample/", post(crm::crm_sample))
        .route("/crm/settings/", get(crm::crm_settings).post(crm::crm_settings_save))
        .route("/crm/contacts/", get(crm::contacts_page))
        .route("/crm/contacts/new/", get(crm::contact_new).post(crm::contact_create))
        .route("/crm/contacts/bulk/", post(crm::contacts_bulk))
        .route("/crm/contacts/export.csv", get(crm::contacts_export))
        .route("/crm/contacts/import/", get(crm::contacts_import_page).post(crm::contacts_import).layer(axum::extract::DefaultBodyLimit::max(4 * 1024 * 1024)))
        .route("/crm/contacts/{id}/", get(crm::contact_page).post(crm::contact_save))
        .route("/crm/contacts/{id}/stage/", post(crm::contact_stage))
        .route("/crm/contacts/{id}/activities/", post(crm::contact_activity))
        .route("/crm/contacts/{id}/activities/{aid}/delete/", post(crm::contact_activity_delete))
        .route("/crm/contacts/{id}/enroll/", post(crm::contact_enroll))
        .route("/crm/contacts/{id}/email/", post(crm::contact_email))
        .route("/crm/contacts/{id}/unsubscribe/", post(crm::contact_unsubscribe))
        .route("/crm/contacts/{id}/delete/", post(crm::contact_delete))
        .route("/crm/companies/", get(crm::companies_page))
        .route("/crm/companies/new/", get(crm::company_new).post(crm::company_create))
        .route("/crm/companies/from-domains/", post(crm::companies_from_domains))
        .route("/crm/companies/{id}/", get(crm::company_page).post(crm::company_save))
        .route("/crm/companies/{id}/delete/", post(crm::company_delete))
        .route("/crm/deals/", get(crm::deals_page))
        .route("/crm/deals/new/", get(crm::deal_new).post(crm::deal_create))
        .route("/crm/deals/{id}/", get(crm::deal_page).post(crm::deal_save))
        .route("/crm/deals/{id}/move/", post(crm::deal_move))
        .route("/crm/deals/{id}/close/", post(crm::deal_close))
        .route("/crm/deals/{id}/reopen/", post(crm::deal_reopen))
        .route("/crm/deals/{id}/activities/", post(crm::deal_activity))
        .route("/crm/deals/{id}/delete/", post(crm::deal_delete))
        .route("/crm/tasks/", get(crm::tasks_page))
        .route("/crm/tasks/new/", post(crm::task_create))
        .route("/crm/tasks/{id}/done/", post(crm::task_done))
        .route("/crm/segments/", get(crm::segments_page))
        .route("/crm/segments/new/", get(crm::segment_new).post(crm::segment_create))
        .route("/crm/segments/{id}/", get(crm::segment_page).post(crm::segment_save))
        .route("/crm/segments/{id}/delete/", post(crm::segment_delete))
        .route("/crm/journeys/", get(crm::journeys_page))
        // Member email sequences (Ghost automations) live beside journeys.
        .route("/crm/automations/", get(crm::automations_hub))
        .route("/crm/automations/new/", post(automations::automation_create))
        .route("/crm/automations/{id}/", get(automations::automation_page).post(automations::automation_save))
        .route("/crm/automations/{id}/status/", post(automations::automation_set_status))
        .route("/crm/automations/{id}/delete/", post(automations::automation_delete))
        .route("/crm/automations/{id}/actions/add/", post(automations::action_add))
        .route("/crm/automations/{id}/actions/{action_id}/delete/", post(automations::action_delete))
        .route("/crm/automations/{id}/actions/{action_id}/move/", post(automations::action_move))
        .route("/crm/automations/{id}/actions/{action_id}/test/", post(automations::action_test))
        .route("/crm/journeys/new/", get(crm::journey_new).post(crm::journey_create))
        .route("/crm/journeys/templates/{key}/", post(crm::journey_template))
        .route("/crm/journeys/{id}/", get(crm::journey_page).post(crm::journey_save))
        .route("/crm/journeys/{id}/status/", post(crm::journey_status))
        .route("/crm/journeys/{id}/enroll/", post(crm::journey_enroll))
        .route("/crm/journeys/{id}/delete/", post(crm::journey_delete))
        // Tools → Real Estate & Property. Static segments before {id}.
        .route("/properties/", get(properties::properties_page))
        .route("/properties", get(|| async { Redirect::permanent("/vuuut/properties/") }))
        .route("/properties/sample/", post(properties::sample_load))
        .route("/properties/listings/", get(properties::listings_page))
        .route("/properties/listings/export.csv", get(properties::export_csv))
        .route("/properties/listings/new/", get(properties::listing_new).post(properties::listing_create))
        .route("/properties/listings/{id}/", get(properties::listing_edit).post(properties::listing_save))
        .route("/properties/listings/{id}/delete/", post(properties::listing_delete))
        .route("/properties/listings/{id}/duplicate/", post(properties::listing_duplicate))
        .route("/properties/enquiries/", get(enquiries::from_properties))
        .route("/properties/enquiries/export.csv", get(properties::enquiries_csv))
        .route("/properties/enquiries/{id}/", get(properties::enquiry_page).post(properties::enquiry_save))
        .route("/properties/enquiries/{id}/delete/", post(properties::enquiry_delete))
        .route("/properties/agents/", get(properties::agents_page))
        .route("/properties/agents/new/", get(properties::agent_new).post(properties::agent_create))
        .route("/properties/agents/{id}/", get(properties::agent_edit).post(properties::agent_save))
        .route("/properties/agents/{id}/delete/", post(properties::agent_delete))
        .route("/properties/types/", get(properties::types_page).post(properties::type_create))
        .route("/properties/types/{id}/", post(properties::type_save))
        .route("/properties/types/{id}/delete/", post(properties::type_delete))
        .route("/properties/idx/", get(properties::idx_page))
        .route("/properties/idx/settings/", post(properties::idx_settings_save))
        .route("/properties/idx/new/", get(properties::feed_new).post(properties::feed_create))
        .route("/properties/idx/{id}/", get(properties::feed_edit).post(properties::feed_save))
        .route("/properties/idx/{id}/sync/", post(properties::feed_sync))
        .route("/properties/idx/{id}/test/", post(properties::feed_test))
        .route("/properties/idx/{id}/delete/", post(properties::feed_delete))
        .route("/properties/settings/", get(properties::property_settings_page).post(properties::property_settings_save))
        // Tools → Affiliate Marketing. Static segments before {id}.
        .route("/affiliates/", get(affiliates::affiliates_page))
        .route("/affiliates", get(|| async { Redirect::permanent("/vuuut/affiliates/") }))
        .route("/affiliates/sample/", post(affiliates::sample_load))
        .route("/affiliates/list/", get(affiliates::people_page))
        .route("/affiliates/list/new/", get(affiliates::person_new).post(affiliates::person_create))
        .route("/affiliates/list/{id}/", get(affiliates::person_edit).post(affiliates::person_save))
        .route("/affiliates/list/{id}/status/", post(affiliates::person_status))
        .route("/affiliates/list/{id}/delete/", post(affiliates::person_delete))
        .route("/affiliates/referrals/", get(affiliates::referrals_page))
        .route("/affiliates/referrals/export.csv", get(affiliates::referrals_csv))
        .route("/affiliates/referrals/new/", post(affiliates::referral_create))
        .route("/affiliates/referrals/{id}/status/", post(affiliates::referral_status))
        .route("/affiliates/referrals/{id}/delete/", post(affiliates::referral_delete))
        .route("/affiliates/payouts/", get(affiliates::payouts_page))
        .route("/affiliates/payouts/owed.csv", get(affiliates::owed_csv))
        .route("/affiliates/payouts/pay/", post(affiliates::payout_create))
        .route("/affiliates/payouts/{id}/export.csv", get(affiliates::payout_csv))
        .route("/affiliates/payouts/{id}/delete/", post(affiliates::payout_delete))
        .route("/affiliates/visits/", get(affiliates::visits_page))
        .route("/affiliates/creatives/", get(affiliates::creatives_page).post(affiliates::creative_create))
        .route("/affiliates/creatives/{id}/", post(affiliates::creative_save))
        .route("/affiliates/creatives/{id}/delete/", post(affiliates::creative_delete))
        .route("/affiliates/links/", get(affiliates::links_page))
        .route("/affiliates/links/new/", get(affiliates::link_new).post(affiliates::link_create))
        .route("/affiliates/links/{id}/", get(affiliates::link_edit).post(affiliates::link_save))
        .route("/affiliates/links/{id}/delete/", post(affiliates::link_delete))
        .route("/affiliates/settings/", get(affiliates::aff_settings_page).post(affiliates::aff_settings_save))
        // Tools → Live Chat & Customer Support. Static segments before {id}.
        .route("/support/", get(support::support_page))
        .route("/support", get(|| async { Redirect::permanent("/vuuut/support/") }))
        .route("/support/sample/", post(support::sample_load))
        .route("/support/presence/", post(support::presence))
        .route("/support/inbox/", get(support::inbox_page))
        .route("/support/inbox/live.json", get(support::live))
        .route("/support/inbox/{id}/", get(support::conversation_page))
        .route("/support/inbox/{id}/reply/", post(support::reply))
        .route("/support/inbox/{id}/status/", post(support::set_status))
        .route("/support/inbox/{id}/assign/", post(support::assign))
        .route("/support/inbox/{id}/labels/", post(support::set_labels))
        .route("/support/inbox/{id}/visitor/", post(support::set_visitor))
        .route("/support/inbox/{id}/block/", post(support::block))
        .route("/support/inbox/{id}/typing/", post(support::agent_typing))
        .route("/support/inbox/{id}/delete/", post(support::delete))
        .route("/support/canned/", get(support::canned_page).post(support::canned_create))
        .route("/support/canned/{id}/", post(support::canned_save))
        .route("/support/canned/{id}/delete/", post(support::canned_delete))
        .route("/support/articles/", get(support::articles_page))
        .route("/support/articles/new/", get(support::article_new).post(support::article_create))
        .route("/support/articles/{id}/", get(support::article_edit).post(support::article_save))
        .route("/support/articles/{id}/delete/", post(support::article_delete))
        .route("/support/settings/", get(support::sp_settings_page).post(support::sp_settings_save))
        // Tools → Job Boards & Recruitment. Static segments before {id}.
        // Apps → Docs & Updates. `{kind}` is documentation, helpdesk or
        // updates; the static screens win over it.
        .route("/docs/", get(docs::docs_page))
        .route("/docs/sample/", post(docs::sample_load))
        .route("/docs/feedback/", get(docs::feedback_page))
        .route("/docs/feedback/{id}/", post(docs::feedback_save))
        .route("/docs/searches/", get(docs::searches_page))
        .route("/docs/searches/clear/", post(docs::searches_clear))
        .route("/docs/spaces/", get(docs::spaces_page).post(docs::space_save))
        .route("/docs/spaces/{id}/delete/", post(docs::space_delete))
        .route("/docs/spaces/import/", get(docs::import_page).post(docs::import_save).layer(axum::extract::DefaultBodyLimit::max(docs::IMPORT_BYTES)))
        .route("/docs/spaces/import/export.zip", get(docs::export_zip))
        .route("/docs/settings/", get(docs::docs_settings_page).post(docs::docs_settings_save))
        .route("/docs/{kind}/", get(docs::articles_page))
        .route("/docs/{kind}/order/", post(docs::articles_order))
        .route("/docs/{kind}/bulk/", post(docs::articles_bulk))
        .route("/docs/{kind}/sections/", post(docs::section_save))
        .route("/docs/{kind}/sections/{id}/delete/", post(docs::section_delete))
        .route("/docs/{kind}/new/", get(docs::article_new).post(docs::article_create).layer(axum::extract::DefaultBodyLimit::max(docs::FORM_BYTES)))
        .route("/docs/{kind}/{id}/", get(docs::article_edit).post(docs::article_save).layer(axum::extract::DefaultBodyLimit::max(docs::FORM_BYTES)))
        .route("/docs/{kind}/{id}/delete/", post(docs::article_delete))
        .route("/jobs/", get(jobs::jobs_page))
        .route("/jobs", get(|| async { Redirect::permanent("/vuuut/jobs/") }))
        .route("/jobs/sample/", post(jobs::sample_load))
        .route("/jobs/listings/", get(jobs::listings_page))
        .route("/jobs/listings/export.csv", get(jobs::export_csv))
        .route("/jobs/listings/new/", get(jobs::listing_new).post(jobs::listing_create))
        .route("/jobs/listings/{id}/", get(jobs::listing_edit).post(jobs::listing_save))
        .route("/jobs/listings/{id}/state/", post(jobs::job_state))
        .route("/jobs/listings/{id}/delete/", post(jobs::listing_delete))
        .route("/jobs/listings/{id}/duplicate/", post(jobs::listing_duplicate))
        .route("/jobs/applications/", get(jobs::applications_page))
        .route("/jobs/applications/export.csv", get(jobs::applications_csv))
        .route("/jobs/applications/{id}/", get(jobs::application_page).post(jobs::application_save))
        .route("/jobs/applications/{id}/stage/", post(jobs::application_stage))
        .route("/jobs/applications/{id}/resume/", get(jobs::application_resume))
        .route("/jobs/applications/{id}/delete/", post(jobs::application_delete))
        .route("/jobs/companies/", get(jobs::companies_page))
        .route("/jobs/companies/new/", get(jobs::company_new).post(jobs::company_create))
        .route("/jobs/companies/{id}/", get(jobs::company_edit).post(jobs::company_save))
        .route("/jobs/companies/{id}/delete/", post(jobs::company_delete))
        .route("/jobs/categories/", get(jobs::categories_page).post(jobs::category_create))
        .route("/jobs/categories/{id}/", post(jobs::category_save))
        .route("/jobs/categories/{id}/delete/", post(jobs::category_delete))
        .route("/jobs/alerts/", get(jobs::alerts_page))
        .route("/jobs/alerts/send/", post(jobs::alerts_send))
        .route("/jobs/alerts/{id}/delete/", post(jobs::alert_delete))
        .route("/jobs/settings/", get(jobs::job_settings_page).post(jobs::job_settings_save))
        // Apps → Institute Management System. Static segments before {id}.
        .route("/ims/", get(ims::ims_page))
        .route("/ims", get(|| async { Redirect::permanent("/vuuut/ims/") }))
        .route("/ims/sample/", post(ims::sample_load))
        .route("/ims/admissions/", get(ims::admissions_page))
        .route("/ims/admissions/export.csv", get(ims::applications_csv))
        .route("/ims/admissions/{id}/", get(ims::application_page).post(ims::application_save))
        .route("/ims/admissions/{id}/enrol/", post(ims::application_enrol))
        .route("/ims/admissions/{id}/delete/", post(ims::application_delete))
        .route("/ims/students/", get(ims::students_page))
        .route("/ims/students/export.csv", get(ims::students_csv))
        .route("/ims/students/bulk/", post(ims::students_bulk))
        .route("/ims/students/id-cards/", get(ims::id_cards).post(ims::id_cards_post))
        .route("/ims/students/new/", get(ims::student_new).post(ims::student_create))
        .route("/ims/students/{id}/", get(ims::student_page))
        .route("/ims/students/{id}/edit/", get(ims::student_edit).post(ims::student_save))
        .route("/ims/students/{id}/portal/", post(ims::student_portal))
        .route("/ims/students/{id}/delete/", post(ims::student_delete))
        .route("/ims/students/{id}/report/{exam}/", get(ims::report_card))
        .route("/ims/staff/", get(ims::ims_staff_page))
        .route("/ims/staff/export.csv", get(ims::staff_csv))
        .route("/ims/staff/new/", get(ims::staff_new).post(ims::staff_create))
        .route("/ims/staff/{id}/", get(ims::staff_page_one).post(ims::staff_save))
        .route("/ims/staff/{id}/delete/", post(ims::ims_staff_delete))
        .route("/ims/academics/", get(ims::academics_page))
        .route("/ims/academics/sessions/", post(ims::session_save))
        .route("/ims/academics/sessions/{id}/delete/", post(ims::session_delete))
        .route("/ims/academics/sections/", post(ims::section_save))
        .route("/ims/academics/sections/{id}/delete/", post(ims::section_delete))
        .route("/ims/academics/subjects/", post(ims::subject_save))
        .route("/ims/academics/subjects/{id}/delete/", post(ims::subject_delete))
        .route("/ims/academics/departments/new/", get(ims::department_new).post(ims::department_create))
        .route("/ims/academics/departments/{id}/", get(ims::department_page).post(ims::department_save))
        .route("/ims/academics/departments/{id}/delete/", post(ims::department_delete))
        .route("/ims/academics/programs/new/", get(ims::program_new).post(ims::program_create))
        .route("/ims/academics/programs/{id}/", get(ims::program_page).post(ims::program_save))
        .route("/ims/academics/programs/{id}/delete/", post(ims::program_delete))
        .route("/ims/academics/programs/{id}/enrol/", post(ims::program_enrol))
        .route("/ims/timetable/", get(ims::timetable_page))
        .route("/ims/timetable/print/", get(ims::timetable_print))
        .route("/ims/timetable/add/", post(ims::period_add))
        .route("/ims/timetable/{id}/delete/", post(ims::period_delete))
        .route("/ims/attendance/", get(ims::attendance_page).post(ims::attendance_save))
        .route("/ims/attendance/sheet/", get(ims::attendance_sheet))
        .route("/ims/exams/", get(ims::exams_page).post(ims::exam_save))
        .route("/ims/exams/{id}/", get(ims::exam_page))
        .route("/ims/exams/{id}/marks/", post(ims::marks_save))
        .route("/ims/exams/{id}/publish/", post(ims::exam_publish))
        .route("/ims/exams/{id}/delete/", post(ims::exam_delete))
        .route("/ims/exams/{id}/results.csv", get(ims::results_csv))
        .route("/ims/fees/", get(ims::fees_page))
        .route("/ims/fees/payments/", get(ims::payments_page))
        .route("/ims/fees/payments/{id}/receipt/", get(ims::receipt))
        .route("/ims/fees/payments/{id}/delete/", post(ims::payment_delete))
        .route("/ims/fees/plans/", get(ims::plans_page).post(ims::plan_save))
        .route("/ims/fees/plans/{id}/delete/", post(ims::plan_delete))
        .route("/ims/fees/invoices/", get(ims::fees_page))
        .route("/ims/fees/invoices/export.csv", get(ims::invoices_csv))
        .route("/ims/fees/invoices/new/", get(ims::invoice_new).post(ims::invoice_create))
        .route("/ims/fees/invoices/bulk/", get(ims::invoice_bulk_page).post(ims::invoice_bulk))
        .route("/ims/fees/invoices/{id}/", get(ims::invoice_page))
        .route("/ims/fees/invoices/{id}/pay/", post(ims::invoice_pay))
        .route("/ims/fees/invoices/{id}/void/", post(ims::invoice_void))
        .route("/ims/fees/invoices/{id}/delete/", post(ims::invoice_delete))
        .route("/ims/fees/invoices/{id}/print/", get(ims::invoice_print))
        // The academic calendar is in Tools → Calendars (0079); this opens it.
        // IMS notices moved to Tools → Notice board (migration 0078)
        .route("/ims/notices/", get(|| async { axum::response::Redirect::permanent("/vuuut/notices/") }))
        .route("/ims/settings/", get(ims::ims_settings_page).post(ims::ims_settings_save))
        // Tools → Forums & Discussion Boards. Static segments before {id}.
        .route("/forums/", get(forums::forums_page))
        .route("/forums", get(|| async { Redirect::permanent("/vuuut/forums/") }))
        .route("/forums/sample/", post(forums::forums_sample_load))
        .route("/forums/boards/", get(forums::boards_page))
        .route("/forums/boards/order/", post(forums::boards_order))
        .route("/forums/boards/new/", get(forums::board_new).post(forums::board_create))
        .route("/forums/boards/{id}/", get(forums::board_edit).post(forums::board_save))
        .route("/forums/boards/{id}/delete/", post(forums::board_delete))
        .route("/forums/topics/", get(forums::topics_page))
        .route("/forums/topics/{id}/", post(forums::topic_action))
        .route("/forums/queue/", get(forums::queue_page))
        .route("/forums/posts/{id}/", post(forums::post_action))
        .route("/forums/members/", get(forums::members_page))
        .route("/forums/members/{id}/", post(forums::member_action))
        .route("/forums/settings/", get(forums::forums_settings_page).post(forums::forums_settings_save))
        // Tools → Social Networking. Static segments before {id}.
        .route("/networks/", get(community::communities_page))
        .route("/networks", get(|| async { Redirect::permanent("/vuuut/networks/") }))
        // The tool's old address, kept for bookmarks.
        .route("/communities", get(|| async { Redirect::permanent("/vuuut/networks/") }))
        .route("/communities/", get(|| async { Redirect::permanent("/vuuut/networks/") }))
        .route(
            "/communities/{*rest}",
            get(|axum::extract::Path(rest): axum::extract::Path<String>, uri: axum::http::Uri| async move {
                let query = uri.query().map(|q| format!("?{q}")).unwrap_or_default();
                Redirect::permanent(&format!("/vuuut/networks/{}{query}", rest.trim_start_matches('/')))
            }),
        )
        .route("/networks/sample/", post(community::community_sample_load))
        .route("/networks/activity/", get(community::activity_page))
        .route("/networks/activity/{id}/", post(community::post_action))
        .route("/networks/members/", get(community::members_page))
        .route("/networks/members/{id}/", post(community::member_action))
        .route("/networks/groups/", get(community::groups_page))
        .route("/networks/groups/new/", get(community::group_new).post(community::group_create))
        .route("/networks/groups/{id}/", get(community::group_edit).post(community::group_save))
        .route("/networks/groups/{id}/delete/", post(community::group_delete))
        .route("/networks/settings/", get(community::community_settings_page).post(community::community_settings_save))
        // Tools → Event Management. Static segments before {id}.
        .route("/events/", get(events::events_page))
        .route("/events", get(|| async { Redirect::permanent("/vuuut/events/") }))
        .route("/events/export.csv", get(events::export_csv))
        .route("/events/sample/", post(events::events_sample_load))
        .route("/events/all/", get(events::all_events_page))
        .route("/events/new/", get(events::event_new).post(events::event_create).layer(axum::extract::DefaultBodyLimit::max(ECOM_FORM_BYTES)))
        .route("/events/registrations/", get(events::registrations_page))
        .route("/events/registrations/{id}/", get(events::registration_detail).post(events::registration_save))
        .route("/events/registrations/{id}/action/", post(events::registration_action))
        .route("/events/registrations/{id}/delete/", post(events::registration_delete))
        // Calendars & Schedules holds the events' calendars since 0084.
        .route("/events/calendars/", get(events::calendars_page))
        .route("/events/venues/", get(events::venues_page).post(events::venue_create))
        .route("/events/venues/{id}/", post(events::venue_save))
        .route("/events/venues/{id}/delete/", post(events::venue_delete))
        .route("/events/settings/", get(events::events_settings_page).post(events::events_settings_save))
        .route("/events/{id}/", get(events::event_edit).post(events::event_save).layer(axum::extract::DefaultBodyLimit::max(ECOM_FORM_BYTES)))
        .route("/events/{id}/attendees/", get(events::event_attendees).post(events::attendee_add))
        .route("/events/{id}/attendees.csv", get(events::attendees_csv))
        .route("/events/{id}/checkin/", post(events::event_checkin))
        .route("/events/{id}/message/", post(events::event_message))
        .route("/events/{id}/duplicate/", post(events::event_duplicate))
        .route("/events/{id}/status/", post(events::event_status))
        .route("/events/{id}/session/cancel/", post(events::event_session_cancel))
        .route("/events/{id}/delete/", post(events::event_delete))
        .route("/booking/", get(booking::booking_page))
        .route("/booking", get(|| async { Redirect::permanent("/vuuut/booking/") }))
        .route("/booking/export.csv", get(booking::export_csv))
        .route("/booking/sample/", post(booking::sample_load))
        .route("/booking/bookings/", get(booking::bookings_page))
        .route("/booking/bookings/new/", get(booking::booking_new).post(booking::booking_create))
        .route("/booking/bookings/{id}/", get(booking::booking_detail).post(booking::booking_save))
        .route("/booking/bookings/{id}/action/", post(booking::booking_action))
        .route("/booking/bookings/{id}/move/", post(booking::booking_move))
        .route("/booking/bookings/{id}/note/", post(booking::booking_note))
        .route("/booking/bookings/{id}/delete/", post(booking::booking_delete))
        .route("/booking/services/", get(booking::services_page))
        .route("/booking/services/new/", get(booking::service_new).post(booking::service_create).layer(axum::extract::DefaultBodyLimit::max(ECOM_FORM_BYTES)))
        .route("/booking/services/{id}/", get(booking::service_edit).post(booking::service_save).layer(axum::extract::DefaultBodyLimit::max(ECOM_FORM_BYTES)))
        .route("/booking/services/{id}/delete/", post(booking::service_delete))
        .route("/booking/staff/", get(booking::team_page))
        .route("/booking/staff/new/", get(booking::team_new).post(booking::team_create))
        .route("/booking/staff/{id}/", get(booking::team_edit).post(booking::team_save))
        .route("/booking/staff/{id}/delete/", post(booking::team_delete))
        .route("/booking/time-off/", get(booking::time_off_page).post(booking::time_off_add))
        .route("/booking/time-off/{id}/delete/", post(booking::time_off_delete))
        .route("/booking/customers/", get(booking::customers_page))
        .route("/booking/categories/", post(booking::category_create))
        .route("/booking/categories/{id}/", post(booking::category_save))
        .route("/booking/categories/{id}/delete/", post(booking::category_delete))
        .route("/booking/settings/", get(booking::booking_settings_page).post(booking::booking_settings_save))
        // Tools → LMS & Online Courses. Literals before `{id}`.
        .route("/lms/", get(lms::lms_page))
        .route("/lms", get(|| async { Redirect::permanent("/vuuut/lms/") }))
        .route("/lms/export.csv", get(lms::export_csv))
        .route("/lms/sample/", post(lms::sample_load))
        .route("/lms/courses/", get(lms::courses_page))
        .route("/lms/courses/new/", get(lms::course_new).post(lms::course_create).layer(axum::extract::DefaultBodyLimit::max(ECOM_FORM_BYTES)))
        .route("/lms/courses/{id}/", get(lms::course_edit).post(lms::course_save).layer(axum::extract::DefaultBodyLimit::max(ECOM_FORM_BYTES)))
        .route("/lms/courses/{id}/delete/", post(lms::course_delete))
        .route("/lms/courses/{id}/duplicate/", post(lms::course_duplicate))
        .route("/lms/courses/{id}/product/", post(lms::course_make_product))
        .route("/lms/courses/{id}/sections/", post(lms::section_add))
        .route("/lms/courses/{id}/sections/{sid}/delete/", post(lms::section_delete))
        .route("/lms/courses/{id}/lessons/", post(lms::lesson_add))
        .route("/lms/lessons/{id}/", get(lms::lesson_edit).post(lms::lesson_save).layer(axum::extract::DefaultBodyLimit::max(ECOM_FORM_BYTES)))
        .route("/lms/lessons/{id}/delete/", post(lms::lesson_delete))
        .route("/lms/students/", get(lms::students_page))
        .route("/lms/students/enrol/", post(lms::student_enrol))
        .route("/lms/students/enrolments/{id}/", post(lms::enrolment_action))
        .route("/lms/students/{id}/", get(lms::student_page))
        .route("/lms/grading/", get(lms::grading_page))
        .route("/lms/grading/{id}/", post(lms::grade_save))
        // Course reviews moved to Tools → Reviews (0079).
        .route("/lms/categories/", get(lms::categories_page).post(lms::category_create))
        .route("/lms/categories/{id}/", post(lms::category_save))
        .route("/lms/categories/{id}/delete/", post(lms::category_delete))
        .route("/lms/settings/", get(lms::lms_settings_page).post(lms::lms_settings_save))
        .route("/directories/", get(directory::directories_page))
        .route("/directories/export.csv", get(directory::export_csv))
        .route("/directories/listings/", get(directory::listings_page))
        .route("/directories/listings/new/", get(directory::listing_new).post(directory::listing_create))
        .route("/directories/listings/{id}/", get(directory::listing_edit).post(directory::listing_save))
        .route("/directories/listings/{id}/status/", post(directory::listing_status))
        .route("/directories/listings/{id}/delete/", post(directory::listing_delete))
        .route("/directories/categories/", get(directory::categories_page).post(directory::category_create))
        .route("/directories/categories/{id}/", post(directory::category_save))
        .route("/directories/categories/{id}/delete/", post(directory::category_delete))
        .route("/directories/settings/", get(directory::dir_settings_page).post(directory::dir_settings_save))
        // Tools → Caching.
        // Tools → Dummy content.
        // Tools → Custom fields. Static segments before {id}.
        .route("/fields/", get(fields::fields_page))
        .route("/fields/new/", get(fields::group_new).post(fields::group_create))
        .route("/fields/theme/", post(fields::theme_add))
        .route("/fields/orphans/delete/", post(fields::orphans_delete))
        .route("/fields/{id}/", get(fields::group_edit).post(fields::group_update))
        .route("/fields/{id}/delete/", post(fields::group_delete))
        .route("/fields/{id}/move/", post(fields::group_move))
        .route("/demos/", get(demos::demos_page))
        .route("/demos", get(|| async { Redirect::permanent("/vuuut/demos/") }))
        .route("/demos/full/", post(demos::generate_full))
        .route("/demos/custom/", post(demos::generate_custom))
        .route("/demos/tool/", post(demos::generate_tool))
        .route("/demos/theme/", post(demos::install_theme))
        .route("/demos/remove/", post(demos::remove))
        // The screen's old address ("Dummy content", until 2026-12-04).
        .route("/dummies/", get(|| async { Redirect::permanent("/vuuut/demos/") }))
        .route("/dummies", get(|| async { Redirect::permanent("/vuuut/demos/") }))
        .route("/caching/", get(caching::caching_page))
        .route("/caching/purge/", post(caching::purge_all))
        .route("/caching/stats/reset/", post(caching::reset_stats))
        .route("/caching/pages/", get(caching::pages_page))
        .route("/caching/pages/purge/", post(caching::purge_page))
        .route("/caching/settings/", get(caching::cp_settings_page).post(caching::cp_settings_save))
        .route("/caching/cdn/disconnect/", post(caching::cdn_disconnect))
        // Social → Social media. Literals before `{id}`.
        .route("/sharing/media/", get(social_media::accounts_page))
        .route("/sharing/media/accounts/", post(social_media::account_create))
        .route("/sharing/media/compose/", get(social_media::compose_page).post(social_media::compose_send))
        .route("/sharing/media/history/", get(social_media::history_page))
        .route("/sharing/media/settings/", get(social_media::sm_settings_page).post(social_media::sm_settings_save))
        .route("/sharing/media/accounts/{id}/", get(social_media::account_page).post(social_media::account_save))
        .route("/sharing/media/accounts/{id}/test/", post(social_media::account_test))
        .route("/sharing/media/accounts/{id}/auto/", post(social_media::account_auto))
        .route("/sharing/media/accounts/{id}/delete/", post(social_media::account_delete))
        .route("/sharing/media/shares/{id}/retry/", post(social_media::share_retry))
        .route("/sharing/media/shares/{id}/cancel/", post(social_media::share_cancel))
        .route("/sharing/", get(social_page))
        .route("/sharing/thread/", get(social_thread_page))
        .route("/sharing/account/", get(social_account_page))
        .route("/sharing/notes/", post(social_note_create))
        .route("/sharing/notes/delete/", post(social_note_delete))
        .route("/sharing/follow/", post(social_follow))
        .route("/sharing/interact/", post(social_interact))
        .route("/sharing/block/", post(social_block))
        .route("/sharing/enabled/", post(social_set_enabled))
        .route("/sharing/read/", post(social_mark_read))
        // Machine payments was a tool card before it became a section of
        // Settings → Payments on 2026-12-10; the old path keeps any bookmark
        // working. `payments::page` renders the section at #machine.
        .route("/machine-payments/", get(|| async { Redirect::permanent("/vuuut/payments/#machine") }))
        .route("/memberships/settings/checkout/", get(checkout_design_page))
        .route("/members/", get(members_page).post(member_create))
        .route("/members/bulk/", post(members_bulk))
        .route("/members/export/", get(members_export))
        .route("/members/import/", post(members_import).layer(axum::extract::DefaultBodyLimit::max(MAX_UPLOAD_BYTES)))
        .route("/members/import/run/", post(members_import_run))
        // Static `new` ahead of `{id}`, as the posts list's `bulk` is, so the
        // new-member page is never read as a member whose id is "new".
        .route("/members/new/", get(member_new_page).post(member_create))
        .route("/members/{id}/", get(member_edit_page).post(member_edit_save))
        .route("/members/{id}/delete/", post(member_delete))
        .route("/members/{id}/commenting/disable/", post(comments::member_commenting_disable))
        .route("/members/{id}/commenting/enable/", post(comments::member_commenting_enable))
        // memberships: the funnel, its gaps, and the tier and offer
        // inventories. The members list above is this module's Members tab
        // and deliberately keeps its own URL — see the module docs. Nothing
        // here is addressed by id and nothing here writes.
        .route("/memberships/", get(memberships::memberships_page))
        .route("/memberships/tiers/", get(memberships::tiers_page))
        .route("/memberships/offers/", get(memberships::offers_page))
        // newsletters: the sending programme, and every edition that went
        // out. `retry` is a static segment under `editions` and nothing here
        // is addressed by id — the one id the module takes comes back in a
        // posted body rather than in a path.
        .route("/newsletters/", get(newsletters::newsletters_page))
        .route("/newsletters/editions/", get(newsletters::editions_page))
        .route("/newsletters/editions/retry/", post(newsletters::edition_retry))
        // Comment moderation. Ghost puts this at /vuuut/#/comments, so the
        // path a report notification deep-links to is the same one here.
        .route("/comments/", get(comments::comments_page))
        .route("/comments/settings/", get(comments::settings_page).post(comments::settings_save))
        .route("/comments/{id}/", get(comments::comment_page))
        .route("/comments/{id}/hide/", post(comments::comment_hide))
        .route("/comments/{id}/show/", post(comments::comment_show))
        .route("/comments/{id}/delete/", post(comments::comment_delete))
        // Forms: the builder and the responses. `new` and `responses` are
        // static segments and must precede `{id}`, as must `export` under
        // `responses`.
        .route("/forms/", get(forms::forms_page))
        .route("/forms/new/", post(forms::form_create))
        .route("/forms/responses/", get(forms::responses_page))
        .route("/forms/responses/export/", get(forms::responses_export))
        .route("/forms/responses/{id}/", get(forms::response_page))
        .route("/forms/responses/{id}/status/", post(forms::response_status))
        .route("/forms/responses/{id}/delete/", post(forms::response_delete))
        .route("/forms/{id}/", get(forms::form_page).post(forms::form_save))
        .route("/forms/{id}/delete/", post(forms::form_delete))
        .route("/forms/settings/", get(forms::settings_page).post(forms::settings_save))
        // security: the posture report, the live sessions and lockouts, and
        // the switches behind them. Static segments only — nothing here is
        // addressed by id, because the two things that are (a session, a
        // lockout key) are posted in a body rather than named in a path.
        .route("/security/", get(security::security_page))
        .route("/security/sessions/", get(security::sessions_page))
        .route("/security/sessions/revoke/", post(security::session_revoke))
        .route("/security/sessions/revoke-all/", post(security::sessions_revoke_all))
        .route("/security/lockouts/clear/", post(security::lockout_clear))
        .route("/security/lockouts/clear-all/", post(security::lockouts_clear_all))
        .route("/security/firewall/", get(security::firewall_page))
        .route("/security/firewall/add/", post(security::firewall_add))
        .route("/security/firewall/delete/", post(security::firewall_delete))
        .route("/security/firewall/clear/", post(security::firewall_clear))
        .route("/security/firewall/toggle/", post(security::firewall_toggle))
        .route("/security/settings/", get(security::settings_page).post(security::settings_save))
        // seo: the report, and the switches behind it. Static `content`
        // before any `{id}` this module might grow.
        .route("/seo/", get(seo::seo_page))
        .route("/seo/content/", get(seo::content_page))
        .route("/seo/settings/", get(seo::settings_page).post(seo::settings_save))
        .route("/languages/", get(languages::languages_page))
        .route("/languages/settings/", get(languages::settings_page).post(languages::settings_save))
        // Media: the file library. No `{id}` anywhere in it — a stored path
        // has slashes and dots in it, so a file is named by a `path=`
        // parameter that `vuuut_core::media::parse_location` checks, rather
        // than by a path segment that would have to be a wildcard capture.
        // The upload and replace routes carry the largest of the three family
        // ceilings; `store` then enforces the real one for the family a file
        // is filed under.
        .route("/media/", get(media::library_page))
        .route(
            "/media/upload/",
            post(media::upload).layer(axum::extract::DefaultBodyLimit::max(MAX_MEDIA_BYTES)),
        )
        .route("/media/delete/", post(media::bulk_delete))
        // Image optimisation and the Media tool’s settings.
        .route("/media/optimize/", post(media::images::optimize_library))
        .route("/media/svg-clean/", post(media::images::clean_svgs))
        .route("/media/settings/", get(media::images::images_settings_page).post(media::images::images_settings_save))
        .route("/media/pick/", get(media::pick_json))
        .route("/media/item/", get(media::item_page))
        .route("/media/item/save/", post(media::item_save))
        .route("/media/item/rename/", post(media::item_rename))
        .route(
            "/media/item/replace/",
            post(media::item_replace).layer(axum::extract::DefaultBodyLimit::max(MAX_MEDIA_BYTES)),
        )
        .route("/media/item/delete/", post(media::item_delete))
        // An image's private original, which the public site never serves.
        .route("/media/item/original/", get(media::images::original_page))
        // Automations moved into CRM & Automations; old addresses still work.
        .route("/automations/", get(automations::automations_page))
        .route("/automations", get(|| async { Redirect::permanent("/vuuut/crm/automations/") }))
        .route("/automations/new/", post(automations::automation_create))
        .route("/automations/{id}/", get(|Path(id): Path<String>| async move { Redirect::permanent(&format!("/vuuut/crm/automations/{id}/")) }).post(automations::automation_save))
        .route("/automations/{id}/status/", post(automations::automation_set_status))
        .route("/automations/{id}/delete/", post(automations::automation_delete))
        .route("/automations/{id}/actions/add/", post(automations::action_add))
        .route("/automations/{id}/actions/{action_id}/delete/", post(automations::action_delete))
        .route("/automations/{id}/actions/{action_id}/move/", post(automations::action_move))
        .route("/automations/{id}/actions/{action_id}/test/", post(automations::action_test))
        .route("/posts/", get(posts::posts_list))
        .route("/posts/new/", get(editor_new).post(editor_create))
        // Static `bulk` ahead of `{id}`, the same arrangement every other
        // fixed segment in these lists relies on.
        .route("/posts/bulk/", post(posts_bulk))
        .route("/posts/{id}/", get(editor_page).post(editor_save))
        .route("/posts/{id}/preview/", post(preview::render))
        // The visual editor: under /posts/ so the right to edit the post is
        // what opens it, not a grant on the Page Builder tool.
        .route("/posts/{id}/builder/", get(builder::editor_page))
        .route("/posts/{id}/builder/save/", post(builder::editor_save).layer(axum::extract::DefaultBodyLimit::max(vuuut_core::builder::spec::MAX_LAYOUT_BODY)))
        .route("/posts/{id}/builder/active/", post(builder::editor_active))
        .route("/posts/{id}/builder/catalogue/", get(builder::editor_catalogue))
        .route("/posts/{id}/builder/import/", post(builder::editor_upload).layer(axum::extract::DefaultBodyLimit::max(vuuut_core::builder::vbuilder::MAX_IMPORT_BODY)))
        .route("/posts/{id}/builder/interchange/", post(builder::editor_interchange).layer(axum::extract::DefaultBodyLimit::max(vuuut_core::builder::vbuilder::MAX_INTERCHANGE_BODY)))
        .route("/posts/{id}/builder/render/", post(builder::editor_render).layer(axum::extract::DefaultBodyLimit::max(vuuut_core::builder::spec::MAX_LAYOUT_BODY)))
        .route("/posts/{id}/builder/revisions/", get(builder::editor_revisions))
        .route("/posts/{id}/builder/revisions/{rid}/", get(builder::editor_revision))
        .route("/posts/{id}/builder/templates/", post(builder::editor_template_save))
        .route("/posts/{id}/preview/test/", post(preview::send_test))
        .route("/posts/{id}/delete/", post(post_delete))
        .route("/posts/{id}/analytics/", get(post_analytics_page))
        // Post history and Page history, reached from the editor's own panel.
        .route("/posts/{id}/history/", get(history::history_page))
        .route("/posts/{id}/history/{revision}/restore/", post(history::restore))
        // multilingual: linking an entry to its translations, from the
        // editor's Language panel.
        .route("/posts/{id}/translations/link/", post(languages::link))
        .route("/posts/{id}/translations/unlink/", post(languages::unlink))
        .route("/posts/{id}/translations/new/", post(languages::create))
        .route("/posts/{id}/translations/search/", get(languages::search))
        .route("/pages/", get(posts::pages_list))
        .route("/pages/new/", get(page_new).post(page_create))
        .route("/pages/bulk/", post(pages_bulk))
        .route("/pages/{id}/", get(editor_page).post(editor_save))
        .route("/pages/{id}/preview/", post(preview::render))
        .route("/pages/{id}/preview/test/", post(preview::send_test))
        .route("/pages/{id}/delete/", post(page_delete))
        .route("/pages/{id}/homepage/", post(homepage::toggle))
        .route("/pages/{id}/history/", get(history::history_page))
        .route("/pages/{id}/history/{revision}/restore/", post(history::restore))
        .route("/pages/{id}/translations/link/", post(languages::link))
        .route("/pages/{id}/translations/unlink/", post(languages::unlink))
        .route("/pages/{id}/translations/new/", post(languages::create))
        .route("/pages/{id}/translations/search/", get(languages::search))
        .route("/tags/", get(tags_list).post(tag_create))
        .route("/tags/bulk/", post(tags_bulk))
        .route("/tags/new/", get(tag_new_page).post(tag_new_save))
        .route("/tags/{id}/", get(tag_edit_page).post(tag_edit_save))
        .route("/tags/{id}/delete/", post(tag_delete))
        .route("/themes/", get(themes_page))
        // Axum caps request bodies at 2 MB by default, which silently fails
        // any real theme — Casper alone is bigger. Raised per-route rather
        // than globally so an oversized body can only arrive where one is
        // actually expected.
        .route("/themes/upload/", post(theme_upload).layer(axum::extract::DefaultBodyLimit::max(MAX_UPLOAD_BYTES)))
        // Static ahead of `{name}`, so "official" is never read as a theme name.
        .route("/themes/official/{slug}/install/", post(theme_install_official))
        .route("/themes/official/{slug}/thumbnail.png", get(theme_official_thumbnail))
        .route("/themes/{name}/edit/", get(theme_edit_page).post(theme_file_save))
        .route("/themes/{name}/edit/new/", post(theme_file_new))
        .route("/themes/{name}/edit/delete/", post(theme_file_delete))
        .route("/themes/{name}/screenshot/", get(theme_screenshot))
        .route("/themes/{name}/activate/", post(theme_activate))
        .route("/themes/{name}/delete/", post(theme_delete))
        // Tools: the site-building screens, each at a top-level URL. Their
        // old homes (mostly under Settings) redirect, so bookmarks still land.
        .route("/tools/", get(tools_page))
        .route("/apps/", get(tools::apps_page))
        // Each App's homepage "Show in sidebar" switch, under the app's own
        // address so the middleware judges it as a write to that app.
        .route("/booking/sidebar/", post(tools::app_sidebar_save))
        .route("/booking/active/", post(apps_hub::app_active_save))
        .route("/directories/sidebar/", post(tools::app_sidebar_save))
        .route("/directories/active/", post(apps_hub::app_active_save))
        .route("/docs/sidebar/", post(tools::app_sidebar_save))
        .route("/docs/active/", post(apps_hub::app_active_save))
        .route("/ecom/sidebar/", post(tools::app_sidebar_save))
        .route("/ecom/active/", post(apps_hub::app_active_save))
        .route("/events/sidebar/", post(tools::app_sidebar_save))
        .route("/events/active/", post(apps_hub::app_active_save))
        .route("/forums/sidebar/", post(tools::app_sidebar_save))
        .route("/forums/active/", post(apps_hub::app_active_save))
        .route("/ims/sidebar/", post(tools::app_sidebar_save))
        .route("/ims/active/", post(apps_hub::app_active_save))
        .route("/jobs/sidebar/", post(tools::app_sidebar_save))
        .route("/jobs/active/", post(apps_hub::app_active_save))
        .route("/lms/sidebar/", post(tools::app_sidebar_save))
        .route("/lms/active/", post(apps_hub::app_active_save))
        .route("/podcast/sidebar/", post(tools::app_sidebar_save))
        .route("/podcast/active/", post(apps_hub::app_active_save))
        .route("/portfolio/sidebar/", post(tools::app_sidebar_save))
        .route("/portfolio/active/", post(apps_hub::app_active_save))
        .route("/properties/sidebar/", post(tools::app_sidebar_save))
        .route("/properties/active/", post(apps_hub::app_active_save))
        .route("/networks/sidebar/", post(tools::app_sidebar_save))
        .route("/networks/active/", post(apps_hub::app_active_save))
        // Popups & lead generation. Static segments before `{id}`, so
        // `/popups/new/` and `/popups/leads/` are never read as an id.
        .route("/popups/settings/", get(popups::popups_settings_page).post(popups::popups_settings_save))
        .route("/popups/", get(popups::popups_page))
        .route("/popups/new/", get(popups::popup_new_page).post(popups::popup_create))
        .route("/popups/leads/", get(popups::leads_page))
        .route("/popups/leads.csv", get(popups::leads_csv))
        .route("/popups/{id}/", get(popups::popup_edit_page).post(popups::popup_save))
        .route("/popups/{id}/delete/", post(popups::popup_delete))
        .route("/popups/{id}/leads/", get(popups::popup_leads_page))
        .route("/popups/{id}/leads.csv", get(popups::popup_leads_csv))
        // Tools → Notice board. `/notices/new/`, `categories/`, `boards/` and
        // `sample/` before `{id}`; the editor posts multipart with its files.
        .route("/notices/", get(notices::notices_page))
        .route("/notices/new/", get(notices::notice_new).post(notices::notice_create).layer(axum::extract::DefaultBodyLimit::max(vuuut_core::notices::MAX_FORM_BYTES)))
        .route("/notices/categories/", get(notices::categories_page).post(notices::category_save))
        .route("/notices/categories/{id}/delete/", post(notices::category_delete))
        .route("/notices/boards/", get(notices::boards_page).post(notices::board_save))
        .route("/notices/boards/{id}/delete/", post(notices::board_delete))
        .route("/notices/sample/", post(notices::sample_load))
        .route("/notices/{id}/", get(notices::notice_edit).post(notices::notice_save).layer(axum::extract::DefaultBodyLimit::max(vuuut_core::notices::MAX_FORM_BYTES)))
        .route("/notices/{id}/duplicate/", post(notices::notice_duplicate))
        .route("/notices/{id}/delete/", post(notices::notice_delete))
        // Tools → Reviews, Calendars, Maps (0079). The apps' own copies —
        // LMS course reviews, podcast reviews, portfolio testimonials, the
        // IMS calendar, the map embeds — moved into these.
        // Team & People (0080): one profile per person for Booking staff,
        // agents, podcast hosts and guests, the portfolio team and IMS staff.
        // Moderation & Reports (0081): forum, network and comment reports.
        // Enquiries: Real Estate, Portfolio and Podcast inboxes in one.
        .merge(app_nav::enquiry_routes("/enquiries"))
        .merge(app_nav::moderation_routes("/moderation"))
        .route("/people/", get(people::people_page))
        .route("/people/new/", get(people::person_new).post(people::person_create))
        .route("/people/{id}/", get(people::person_edit).post(people::person_save))
        .route("/people/{id}/delete/", post(people::person_delete))
        .merge(app_nav::review_routes("/reviews"))
        .route("/calendars/", get(calendars::calendars_page))
        // One calendar of everything dated; the apps' Calendar screens are it.
        .route("/calendars/all/", get(calendars::all::all_page))
        .merge(app_nav::calendar_routes("/calendars"))
        // The calendar, enquiries, reviews and reports again, inside each app
        // that has any.
        .merge(app_nav::mounted_routes())
        .route("/maps/", get(maps::maps_page))
        .route("/maps/new/", post(maps::map_create))
        .route("/maps/settings/", get(maps::defaults_page).post(maps::defaults_save))
        .route("/maps/{id}/", get(maps::map_page))
        .route("/maps/{id}/preview/", get(maps::map_preview))
        .route("/maps/{id}/settings/", get(maps::map_settings).post(maps::map_settings_save))
        .route("/maps/{id}/duplicate/", post(maps::map_duplicate))
        .route("/maps/{id}/delete/", post(maps::map_delete))
        .route("/maps/{id}/places/", post(maps::place_save))
        .route("/maps/{id}/items/{app}/{item}/", post(maps::item_save))
        .route("/maps/{id}/places/{place}/delete/", post(maps::place_delete))
        .route("/maps/{id}/places/{place}/move/", post(maps::place_move))
        .route("/polls/", get(polls::polls_page))
        .route("/polls/new/", get(polls::poll_new_page).post(polls::poll_create))
        .route("/polls/{id}/", get(polls::poll_edit_page).post(polls::poll_save))
        .route("/polls/{id}/preview/", post(polls::poll_preview))
        .route("/polls/{id}/results/", get(polls::poll_results))
        .route("/polls/{id}/export.csv", get(polls::poll_export))
        .route("/polls/{id}/reset/", post(polls::poll_reset))
        .route("/polls/{id}/duplicate/", post(polls::poll_duplicate))
        .route("/polls/{id}/delete/", post(polls::poll_delete))
        .route("/polls/{id}/votes/{vote}/delete/", post(polls::vote_delete))
        // Tools → Tables. `/tables/new/` before `{id}`.
        .route("/tables/", get(tables::tables_page))
        .route("/tables/new/", get(tables::table_new_page).post(tables::table_create))
        .route("/tables/new/import/", post(tables::table_create_from_file).layer(axum::extract::DefaultBodyLimit::max(tables::MAX_IMPORT_BYTES + 64 * 1024)))
        .route("/tables/{id}/", get(tables::table_edit_page).post(tables::table_save).layer(axum::extract::DefaultBodyLimit::max(tables::MAX_SAVE_BODY)))
        .route("/tables/{id}/preview/", post(tables::table_preview).layer(axum::extract::DefaultBodyLimit::max(tables::MAX_SAVE_BODY)))
        .route("/tables/{id}/import/", post(tables::table_import).layer(axum::extract::DefaultBodyLimit::max(tables::MAX_IMPORT_BYTES + 256 * 1024)))
        .route("/tables/{id}/duplicate/", post(tables::table_duplicate))
        .route("/tables/{id}/delete/", post(tables::table_delete))
        .route("/tables/{id}/{file}", get(tables::table_export))
        // Tools → Maintenance & Coming soon. Literals before `{id}`/`{key}`.
        .route("/maintenance/", get(maintenance::maintenance_page).post(maintenance::maintenance_save))
        .route("/maintenance/mode/", post(maintenance::maintenance_mode))
        .route("/maintenance/key/", post(maintenance::maintenance_key))
        .route("/maintenance/pass/", get(maintenance::maintenance_pass))
        .route("/maintenance/premade/{key}/use/", post(maintenance::premade_use))
        .route("/maintenance/premade/{key}/preview/", get(maintenance::premade_preview))
        .route("/maintenance/designs/{id}/choose/", post(maintenance::design_choose))
        .route("/maintenance/designs/{id}/duplicate/", post(maintenance::design_duplicate))
        .route("/maintenance/designs/{id}/delete/", post(maintenance::design_delete))
        .route("/maintenance/designs/{id}/preview/", get(maintenance::design_preview))
        .route("/maintenance/canvas/{id}/", get(maintenance::design_canvas))
        // Tools → Slider & Carousel. `/sliders/new/` before `{id}`.
        .route("/sliders/", get(sliders::sliders_page))
        .route("/sliders/new/", get(sliders::slider_new_page).post(sliders::slider_create))
        .route("/sliders/{id}/", get(sliders::slider_edit_page).post(sliders::slider_save))
        .route("/sliders/{id}/preview/", post(sliders::slider_preview))
        .route("/sliders/{id}/duplicate/", post(sliders::slider_duplicate))
        .route("/sliders/{id}/delete/", post(sliders::slider_delete))
        // Tools → Workflow Management. Literals before `{id}`.
        .route("/workflows/", get(workflows::board_page))
        .route("/workflows/calendar/", get(workflows::calendar_page))
        .route("/workflows/ideas/", post(workflows::create_idea))
        .route("/workflows/settings/", get(workflows::wf_settings_page).post(workflows::wf_settings_save))
        .route("/workflows/items/{id}/", get(workflows::wf_item_page).post(workflows::wf_item_save))
        .route("/workflows/items/{id}/move/", post(workflows::move_item))
        .route("/workflows/items/{id}/check/", post(workflows::wf_item_check))
        .route("/workflows/items/{id}/notes/", post(workflows::wf_note_add))
        .route("/workflows/items/{id}/notes/{note}/delete/", post(workflows::wf_note_delete))
        // Tools → Advertisement. Every literal segment is
        // routed before `{id}`, so `/ads/new/` is never read as an ad id.
        .route("/ads/", get(ads::ads_page))
        .route("/ads/list/", get(ads::list_page))
        .route("/ads/new/", get(ads::new_page).post(ads::create))
        .route("/ads/report.csv", get(ads::report_csv))
        .route("/ads/settings/", get(ads::ads_settings_page).post(ads::ads_settings_save))
        .route("/ads/settings/switch/", post(ads::ads_settings_switch))
        .route("/ads/advertisers/", get(ads::advertisers_page).post(ads::advertiser_create))
        .route("/ads/advertisers/{id}/", get(ads::advertiser_page).post(ads::advertiser_save))
        .route("/ads/advertisers/{id}/delete/", post(ads::advertiser_delete))
        .route("/ads/advertisers/{id}/report.csv", get(ads::advertiser_csv))
        .route("/ads/{id}/", get(ads::edit_page).post(ads::save))
        .route("/ads/{id}/duplicate/", post(ads::duplicate))
        .route("/ads/{id}/delete/", post(ads::delete))
        // Tools → Search and Filtering (the public site's search).
        .route("/search/", get(site_search::search_page).post(site_search::search_save))
        .route("/search/try/", get(site_search::try_page))
        .route("/search/insights/", get(site_search::insights_page))
        .route("/search/insights/clear/", post(site_search::insights_clear))
        // Cookie consent & privacy compliance. All static segments; the one
        // `{id}` route is below the literals it could otherwise swallow.
        .route("/cookies/settings/", get(cookies::cookies_settings_page).post(cookies::cookies_settings_save))
        .route("/cookies/", get(cookies::cookies_page))
        .route("/cookies/switch/", post(cookies::cookies_switch))
        .route("/cookies/renew/", post(cookies::cookies_renew))
        .route("/cookies/declarations/", get(cookies::declarations_page).post(cookies::declaration_create))
        .route("/cookies/declarations/import/", post(cookies::declaration_import))
        .route("/cookies/declarations/{id}/delete/", post(cookies::declaration_delete))
        .route("/cookies/log/", get(cookies::log_page))
        .route("/cookies/log.csv", get(cookies::log_csv))
        .route("/cookies/log/purge/", post(cookies::log_purge))
        .route("/customizations/", get(design_page).post(design_save))
        .route("/customizations/preview/", post(design_preview))
        .route("/customizations/reset/", post(design_reset))
        .route("/design/", get(|| async { Redirect::permanent("/vuuut/customizations/") }))
        .route("/navigations/", get(navigation_page).post(navigation_save))
        // Tools → Navigations & Menus → Mega menus (static segments first)
        .route("/navigations/extra/", get(menus::extra::page).post(menus::extra::save))
        .route("/navigations/mega/", get(menus::mega::list_page))
        .route("/navigations/mega/new/", get(menus::mega::new_page).post(menus::mega::create))
        .route("/navigations/mega/primary/", post(menus::mega::set_primary))
        .route("/navigations/mega/{id}/", get(menus::mega::edit_page).post(menus::mega::save))
        .route("/navigations/mega/{id}/preview/", post(menus::mega::preview))
        .route("/navigations/mega/{id}/duplicate/", post(menus::mega::duplicate))
        .route("/navigations/mega/{id}/delete/", post(menus::mega::delete))
        .route("/navigation/", get(|| async { Redirect::permanent("/vuuut/navigations/") }))
        .route("/code-injection/", get(code_injection_page).post(code_injection_save))
        .route("/settings/code-injection/", get(|| async { Redirect::permanent("/vuuut/code-injection/") }))
        // Tools → Announcement: a list of bars, each with its own window.
        // `/announcement/new/` is matched before `{id}`.
        .route("/announcement/", get(announcements::list_page))
        .route("/announcement/new/", get(announcements::new_page).post(announcements::create))
        .route("/announcement/{id}/", get(announcements::edit_page).post(announcements::save))
        .route("/announcement/{id}/{action}/", post(announcements::act))
        .route("/settings/site/", get(|| async { Redirect::permanent("/vuuut/announcement/") }))
        // Redirects are the second tab of Routes & Redirects since 2026-12;
        // the old addresses still answer.
        .route("/routes/redirects/", get(redirects_page).post(redirects_save))
        .route("/routes/redirects/download/", get(redirects_download))
        .route("/routes/redirects/upload/", post(redirects_upload).layer(axum::extract::DefaultBodyLimit::max(ONE_MB_BYTES)))
        .route("/redirects/", get(|axum::extract::RawQuery(q): axum::extract::RawQuery| async move {
            Redirect::permanent(&match q { Some(q) if !q.is_empty() => format!("/vuuut/routes/redirects/?{q}"), _ => "/vuuut/routes/redirects/".to_string() })
        }).post(redirects_save))
        .route("/redirects", get(|| async { Redirect::permanent("/vuuut/routes/redirects/") }))
        .route("/redirects/download/", get(redirects_download))
        .route("/redirects/upload/", post(redirects_upload).layer(axum::extract::DefaultBodyLimit::max(ONE_MB_BYTES)))
        .route("/routes/", get(routes_page).post(routes_save))
        .route("/routes/download/", get(routes_download))
        .route("/routes/upload/", post(routes_upload).layer(axum::extract::DefaultBodyLimit::max(ONE_MB_BYTES)))
        .route("/settings/advanced/", get(|| async { Redirect::permanent("/vuuut/tools/") }))
        .route("/settings/staff/", get(|| async { Redirect::permanent("/vuuut/staffs/") }))
        .route(
            "/settings/staff/{slug}/",
            get(|Path(slug): Path<String>| async move { Redirect::permanent(&format!("/vuuut/staffs/{slug}/")) }),
        )
        .route("/settings/", get(settings_page))
        // The core settings pages moved up a level on 2026-12-10
        // (/vuuut/general/ → /vuuut/general/); old links and old
        // form posts are forwarded with their query string (308 keeps POST).
        .route("/settings/general/", axum::routing::any(settings::moved))
        .route("/settings/general/{*tail}", axum::routing::any(settings::moved))
        .route("/settings/features/", axum::routing::any(settings::moved))
        .route("/settings/features/{*tail}", axum::routing::any(settings::moved))
        .route("/settings/payments/", axum::routing::any(settings::moved))
        .route("/settings/payments/{*tail}", axum::routing::any(settings::moved))
        .route("/settings/emails/", axum::routing::any(settings::moved))
        .route("/settings/emails/{*tail}", axum::routing::any(settings::moved))
        .route("/settings/danger/", axum::routing::any(settings::moved))
        .route("/settings/danger/{*tail}", axum::routing::any(settings::moved))
        .route("/settings/about/", axum::routing::any(settings::moved))
        .route("/settings/about/{*tail}", axum::routing::any(settings::moved))
        .route("/general/", get(general_page).post(general_save))
        .route("/general/admin-address/", post(admin_address_save))
        // Meta data is a section of General; Social accounts moved on to
        // Sharing → Social media → Settings on 2026-12-10.
        // The old paths stay as redirects: they are what an existing bookmark,
        // or a link from elsewhere in this admin, still points at.
        .route("/settings/metadata/", get(|| async { Redirect::to("/vuuut/general/") }))
        .route("/settings/social/", get(|| async { Redirect::to(crate::SOCIAL_ACCOUNTS_PATH) }))
        .route("/analytics/settings/", get(analytics_settings_page).post(analytics_settings_save))
        .route("/features/", get(features_page).post(features_save))
        .route("/memberships/settings/", get(membership_page).post(membership_save))
        .route("/settings/machine-payments/", get(|| async { Redirect::permanent("/vuuut/payments/#machine") }))
        .route("/payments/", get(payments::page))
        .route("/payments/currency/", post(payments::save_currency))
        .route("/payments/store/", post(payments::save_store))
        .route("/payments/tips/", post(payments::save_tips))
        .route("/payments/polar/", post(payments::save_polar))
        .route("/payments/gumroad/", post(payments::save_gumroad))
        .route("/payments/{provider}/switch/", post(payments::switch_provider))
        .route("/payments/products/", post(payments::save_product))
        .route("/payments/stripe/connect/", post(payments::stripe_connect))
        .route("/payments/stripe/oauth/start/", post(payments::stripe_oauth_start))
        .route("/payments/stripe/oauth/finish/", post(payments::stripe_oauth_finish))
        .route("/payments/stripe/disconnect/", post(payments::stripe_disconnect))
        .route("/payments/stripe/webhook/", post(payments::stripe_set_webhook_secret))
        .route("/payments/stripe/webhook/deactivate/", post(payments::stripe_deactivate_webhook))
        .route("/memberships/settings/stripe/{*tail}", axum::routing::any(payments::legacy))
        .route("/memberships/settings/tiers/{id}/", get(tier_edit_page).post(tier_edit_save))
        .route("/memberships/settings/tiers/new/", post(tier_create))
        .route("/memberships/settings/fields/new/", post(metafield_new))
        .route("/memberships/settings/fields/{id}/", post(metafield_save))
        .route("/memberships/settings/fields/{id}/delete/", post(metafield_delete))
        .route("/memberships/settings/fields/{id}/move/", post(metafield_move))
        .route("/settings/email/", get(|| async { Redirect::permanent("/vuuut/emails/") }))
        .route("/emails/", get(email_page).post(email_save))
        .route("/emails/test/", post(email_test))
        .route("/newsletters/settings/", get(newsletters_settings_page).post(newsletters_settings_save))
        // The static segment is matched ahead of `{id}`, the same way the
        // tier routes above rely on.
        .route("/newsletters/settings/new/", post(newsletter_create))
        .route("/newsletters/settings/{id}/", get(newsletter_edit_page).post(newsletter_edit_save))
        .route("/newsletters/settings/{id}/preview/", get(newsletter_preview))
        // Growth & Social Sharing became Sharing at /vuuut/sharing/ on
        // 2026-12-10; every old /vuuut/social/ address (and form post) follows.
        .route("/social/", axum::routing::any(social_moved))
        .route("/social", axum::routing::any(social_moved))
        .route("/social/{*rest}", axum::routing::any(social_moved))
        // Growth used to be a settings group; it is a Tool now.
        .route("/settings/growth/", get(|| async { Redirect::permanent("/vuuut/sharing/recommendations/") }))
        // Growth is part of Sharing (/social/) since 2026-12,
        // and offers live in Memberships; the old addresses still answer.
        .route("/growth/", get(growth_page).post(growth_save))
        .route("/growth", get(|| async { Redirect::permanent("/vuuut/sharing/recommendations/") }))
        .route("/growth/explore/", post(growth_explore_save))
        .route("/growth/recommendations/new/", post(recommendation_new))
        .route("/growth/recommendations/{id}/", post(recommendation_save))
        .route("/growth/recommendations/{id}/delete/", post(recommendation_delete))
        .route("/growth/offers/new/", post(offer_new))
        .route("/growth/offers/{id}/", get(|Path(id): Path<String>| async move { Redirect::permanent(&format!("/vuuut/memberships/offers/{id}/")) }).post(offer_save))
        .route("/growth/offers/{id}/status/", post(offer_set_status))
        .route("/sharing/recommendations/", get(recommendations_page).post(growth_save))
        .route("/sharing/recommendations/new/", post(recommendation_new))
        .route("/sharing/recommendations/{id}/", post(recommendation_save))
        .route("/sharing/recommendations/{id}/delete/", post(recommendation_delete))
        .route("/sharing/signup-forms/", get(signup_forms_page))
        .route("/sharing/explore/", get(explore_page))
        .route("/memberships/offers/new/", post(offer_new))
        .route("/memberships/offers/{id}/", get(offer_edit_page).post(offer_save))
        .route("/memberships/offers/{id}/status/", post(offer_set_status))
        .route("/history/", get(history_page))
        .route("/history/export.csv", get(history_export))
        .route("/history/settings/", get(history_settings_page).post(history_settings_save))
        .route("/settings/history/", get(|| async { Redirect::permanent("/vuuut/history/") }))
        .route("/danger/", get(danger_page))
        .route("/danger/content/", post(danger_delete_content))
        .route("/danger/site/", post(danger_delete_site))
        .route("/danger/auth/", post(danger_reset_auth))
        .route("/danger/gifts/", post(danger_reset_gifts))
        .route("/danger/files/", post(danger_delete_files))
        .route("/danger/members/", post(danger_delete_members))
        .route("/danger/staff/", post(danger_delete_staff))
        .route("/about/", get(about_page))
        // Backup & Migration: one tool since 2026-12. Migrations and the
        // old Settings → Migration tools URLs land on its Import tab.
        .route("/migrations/", get(|| async { Redirect::permanent("/vuuut/backups/import/") }))
        .route(
            "/migrations/import/",
            post(migration_import).layer(axum::extract::DefaultBodyLimit::max(MAX_UPLOAD_BYTES)),
        )
        .route("/settings/migration/", get(|| async { Redirect::permanent("/vuuut/backups/import/") }))
        .route(
            "/settings/migration/import/",
            post(migration_import).layer(axum::extract::DefaultBodyLimit::max(MAX_UPLOAD_BYTES)),
        )
        .route("/settings/backups/", get(|| async { Redirect::permanent("/vuuut/backups/") }))
        .route("/backups/", get(backups_page))
        .route("/backups/schedule/", post(backups_schedule_save))
        .route("/backups/create/", post(backups_create))
        .route("/backups/restore/", post(backups_restore))
        .route("/backups/delete/", post(backups_delete))
        .route("/backups/download/{name}", get(backups_download))
        // a backup carries every image and theme, so it is allowed to be big
        .route("/backups/upload/", post(backups_upload).layer(axum::extract::DefaultBodyLimit::max(MAX_BACKUP_BYTES)))
        .route("/backups/migrate/", get(backups_migrate_page).post(backups_migrate_start))
        .route("/backups/migrate/status/", get(backups_migrate_status))
        .route("/backups/migrate/dismiss/", post(backups_migrate_dismiss))
        .route(
            "/backups/import/",
            get(backups_import_page).post(migration_import).layer(axum::extract::DefaultBodyLimit::max(MAX_UPLOAD_BYTES)),
        )
        .route("/backups/exports/", get(backups_exports_page))
        .route("/backups/export/wordpress/", get(migration_export_wordpress))
        .route("/backups/export/", get(migration_export_all))
        .route("/backups/export/content/", get(migration_export_content))
        .route("/backups/export/ghost/", get(migration_export_for_ghost))
        .route("/backups/export/analytics/", get(migration_export_analytics))
        .route("/backups/export/themes/", get(migration_export_themes))
        .route("/settings/migration/export/", get(migration_export_all))
        .route("/settings/migration/export/content/", get(migration_export_content))
        .route("/settings/migration/export/analytics/", get(migration_export_analytics))
        .route("/settings/migration/export/themes/", get(migration_export_themes))
        .route(
            "/settings/advanced/redirects/",
            get(redirects_download).post(redirects_upload).layer(axum::extract::DefaultBodyLimit::max(ONE_MB_BYTES)),
        )
        .route(
            "/settings/advanced/routes/",
            get(routes_download).post(routes_upload).layer(axum::extract::DefaultBodyLimit::max(ONE_MB_BYTES)),
        )
        .route("/staffs/", get(staff_page))
        .route("/staffs/security/", post(staff_security_save))
        .route("/staffs/invite/", post(staff_invite))
        .route("/staffs/invite/{id}/resend/", post(staff_invite_resend))
        .route("/staffs/invite/{id}/revoke/", post(staff_invite_revoke))
        .route("/staffs/{slug}/", get(profile_page).post(profile_save))
        .route("/staffs/{slug}/social/", post(profile_social_save))
        .route("/staffs/{slug}/notifications/", post(profile_notifications))
        .route("/staffs/{slug}/password/", post(profile_password))
        .route("/staffs/{slug}/role/", post(staff_set_role))
        .route("/staffs/{slug}/status/", post(staff_set_status))
        .route("/staffs/{slug}/delete/", post(staff_delete))
        // redeeming an invitation is the one staff route a signed-out person
        // must reach
        .route("/invite/{token}/", get(invite_accept_page).post(invite_accept_submit))
        .route("/integrations/", get(integrations_page).post(integration_create))
        // the built-in apps. Static segments, so they cannot be shadowed by a
        // custom integration's id — which is why those live under /custom/.
        .route("/integrations/zapier/", get(zapier_page))
        .route("/integrations/slack/", get(slack_page).post(slack_save))
        .route("/integrations/slack/test/", post(slack_test))
        .route("/integrations/unsplash/", get(unsplash_page).post(unsplash_save))
        .route("/integrations/firstpromoter/", get(firstpromoter_page).post(firstpromoter_save))
        .route("/integrations/pintura/", get(pintura_page).post(pintura_save))
        .route("/integrations/transistor/", get(transistor_page).post(transistor_save))
        .route(
            "/integrations/custom/{id}/",
            get(custom_integration_page).post(custom_integration_save),
        )
        .route(
            "/integrations/custom/{id}/webhooks/new/",
            post(webhook_new),
        )
        .route(
            "/integrations/custom/{id}/webhooks/{wid}/delete/",
            post(webhook_delete),
        )
        .route(
            "/integrations/custom/{id}/delete/",
            post(custom_integration_delete),
        )
        // bookmarks and in-page links from before Integrations became a
        // settings page of its own still resolve, wherever they pointed
        .route("/settings/integrations/", get(|| async { Redirect::permanent("/vuuut/integrations/") }))
        .route(
            "/settings/integrations/{*rest}",
            get(|Path(rest): Path<String>| async move {
                Redirect::permanent(&format!("/vuuut/integrations/{rest}"))
            }),
        )
        .route(
            "/settings/advanced/integrations/",
            get(|| async { Redirect::permanent("/vuuut/integrations/") }),
        )
        .route(
            "/settings/advanced/integrations/{*rest}",
            get(|Path(rest): Path<String>| async move {
                Redirect::permanent(&format!("/vuuut/integrations/{rest}"))
            }),
        )
        // the editor's vendored runtime (React + Koenig), served from the
        // binary and cached hard behind the version in the path
        .route("/assets/{version}/{file}", get(admin_asset))
        .merge(legacy_tool_settings_routes())
        // A tool's page posting an app's form comes back to itself.
        .layer(axum::middleware::from_fn(flash::return_to))
        // Innermost: ?ok= / ?error= messages are signed on the way out and
        // dropped on the way in unless the admin itself wrote them.
        .layer(axum::middleware::from_fn_with_state(state.clone(), flash::guard))
        // Works out an app's own navigation before its screen is drawn.
        .layer(axum::middleware::from_fn_with_state(state.clone(), app_nav::scope))
        // An app the site's hosting plan does not include.
        .layer(axum::middleware::from_fn_with_state(state.clone(), apps_hub::in_plan))
        // The rail lights Apps or Tools from the address, so remember it for
        // the length of the request (see `shell::rail`).
        .layer(axum::middleware::from_fn(remember_path))
        .layer(axum::middleware::from_fn(apply_base_path))
        .layer(axum::middleware::from_fn_with_state(state.clone(), with_security_headers))
        .layer(axum::middleware::from_fn_with_state(state.clone(), with_admin_settings))
        // Permissions, inside the settings layer so the matrix is read from a
        // warm `SettingsCache`, and outside every handler so a role that may
        // not reach a screen is refused before the handler that would have
        // trusted it runs.
        .layer(axum::middleware::from_fn_with_state(state.clone(), permissions::enforce))
        // An address the firewall refuses is refused before the session cookie
        // is read, so a barred address is barred whether or not it holds a
        // valid login.
        .layer(axum::middleware::from_fn_with_state(
            state,
            vuuut_api::firewall::admin_guard,
        ))
        // Outermost: nothing below may take an API key for a signed-in person.
        .layer(axum::middleware::from_fn(people_only))
}

/// `PUT /emails/{id}/retry`, for merging into the Admin API.
///
/// It belongs with the rest of the emails family in `vuuut-api`, but retrying
/// means rendering and sending the newsletter again, which lives here. The
/// binary has both crates in scope and merges this into the same `/admin`
/// nest, so the route sits at `/vuuut/api/admin/emails/{id}/retry` and under
/// the versioned prefixes alongside its siblings.
pub fn email_retry_router() -> Router<AppState> {
    Router::new()
        .route("/emails/{id}/retry", axum::routing::put(email_retry))
        .route("/emails/{id}/retry/", axum::routing::put(email_retry))
}

async fn email_retry(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    if let Err(response) = vuuut_api::permissions::require(&state, &headers, vuuut_api::permissions::Role::Editor).await
    {
        return response;
    }
    match retry_email(&state, &id).await {
        Ok(sent) => axum::Json(serde_json::json!({"emails":[{"id":id,"retried_count":sent}]})).into_response(),
        Err(message) => (
            StatusCode::UNPROCESSABLE_ENTITY,
            axum::Json(serde_json::json!({"errors":[{"message":message,"errorType":"ValidationError"}]})),
        )
            .into_response(),
    }
}

/// The admin landing route, bound outside the `/vuuut` nest.
///
/// See [`index`] for why it is needed. It carries the same base-path layer as
/// the rest of the admin UI, so its redirect to signin or setup is rewritten
/// like any other.
pub fn admin_root_router() -> Router<AppState> {
    Router::new()
        .route("/vuuut/", get(index))
        .layer(axum::middleware::from_fn(apply_base_path))
        .layer(axum::middleware::from_fn(people_only))
}

/// The admin's screens are for people who are signed in, not for API keys.
///
/// These handlers also back the REST routes under `/vuuut/api/admin`, so the
/// session reader they share accepts an Admin API key. Under `/api` a key is
/// held to its permission matrix (`vuuut_api::integration_permissions`); a
/// screen has no such matrix, and a key that names no staff member acts as
/// the owner. Without this, a key refused `DELETE /db` could still post the
/// form on the Danger zone page, invite itself an administrator, or mint more
/// keys. Dropping the header, rather than refusing the request, also keeps the
/// admin working behind a proxy that asks for HTTP basic auth.
async fn people_only(mut req: axum::extract::Request, next: axum::middleware::Next) -> Response {
    req.headers_mut().remove(header::AUTHORIZATION);
    next.run(req).await
}

/// Put the install's base path onto the admin UI's own links and redirects.
///
/// Every path in this module is written in site terms (`/vuuut/posts/`,
/// `href="/"`), and this is the single place they are turned into URLs a
/// browser can follow. Doing it here rather than at ~200 call sites keeps the
/// markup readable and makes it impossible to add a screen that forgets.
///
/// Only two things are touched: a root-relative `Location` header, and the
/// URL-bearing attributes of an HTML body. Scoping the body rewrite to
/// attribute values is what makes it safe to run over pages that embed user
/// content — a post title or a code-injection field holding `href="/x"` is
/// HTML-escaped by the time it lands in the page, so it does not match and is
/// left exactly as it was. Non-HTML responses (CSV exports, the editor's JS
/// bundles, JSON) are passed straight through.
///
/// A no-op for an install at a domain root.
async fn apply_base_path(req: axum::extract::Request, next: axum::middleware::Next) -> Response {
    use axum::body::Body;

    let mut resp = next.run(req).await;
    if !vuuut_core::url::has_subdir() {
        return resp;
    }

    if let Some(location) = resp.headers().get(header::LOCATION).and_then(|v| v.to_str().ok()) {
        if let Ok(value) = vuuut_core::url::base(vuuut_core::url::strip(location)).parse() {
            resp.headers_mut().insert(header::LOCATION, value);
        }
    }

    let is_html = resp
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|ct| ct.starts_with("text/html"));
    if !is_html {
        return resp;
    }

    let (mut parts, body) = resp.into_parts();
    // admin pages are rendered into a String before they are sent, so they are
    // already whole in memory — collecting here buffers nothing that was not
    // buffered anyway
    let Ok(bytes) = axum::body::to_bytes(body, usize::MAX).await else {
        return (StatusCode::INTERNAL_SERVER_ERROR, "admin render failed").into_response();
    };
    let Ok(html) = std::str::from_utf8(&bytes) else {
        return Response::from_parts(parts, Body::from(bytes));
    };
    let rewritten = vuuut_core::url::rebase_html(html);
    // the length changed, so a stale Content-Length would truncate the page
    parts.headers.remove(header::CONTENT_LENGTH);
    Response::from_parts(parts, Body::from(rewritten))
}

#[cfg(test)]
mod tests;

/// `/vuuut/social/…` → `/vuuut/sharing/…`, query string kept; a 308 so a
/// form posted from an old page still arrives as a POST.
async fn social_moved(axum::extract::OriginalUri(uri): axum::extract::OriginalUri) -> Redirect {
    let path = uri.path().trim_start_matches("/vuuut");
    let rest = path.strip_prefix("/social").unwrap_or("/");
    let rest = if rest.is_empty() { "/" } else { rest };
    let query = uri.query().map(|q| format!("?{q}")).unwrap_or_default();
    Redirect::permanent(&format!("/vuuut/sharing{rest}{query}"))
}
