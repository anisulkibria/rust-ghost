//! The admin's own assets, served from the binary: the stylesheet and the vendored editor runtime.

use super::*;

// ---------------------------------------------------------------------------
// editor assets
// ---------------------------------------------------------------------------

/// Koenig's version, used to bust caches. The bundle under `assets/` is
/// immutable for a given build, so the URL carries the version and the
/// response can then be cached for as long as the browser likes. The bridge
/// script changes with this admin rather than with Koenig, so the number
/// moves for either: a browser holding a stale bridge would keep a broken
/// editor (and a word count that never counts) until its cache expired.
macro_rules! veditor_version {
    () => {
        "1.8.55"
    };
}
pub(crate) const KOENIG_VERSION: &str = veditor_version!();

/// Where the editor's scripts live, version-stamped.
///
/// Built from [`KOENIG_VERSION`] rather than repeating the number: the two
/// were separate literals and had drifted, so bumping the version no longer
/// changed any URL and a browser kept serving the stale bridge from cache —
/// which is the one thing the version exists to prevent.
pub(crate) const ASSETS: &str = concat!("/vuuut/assets/", veditor_version!());

pub(crate) const ECOM_EDITOR_JS: &str = include_str!("../assets/ecom-editor.js");
pub(crate) const PUBLISHING_WORKFLOWS_JS: &str = include_str!("../assets/publishing-workflows.js");
pub(crate) const BUILDER_EDITOR_CSS: &str = concat!(
    include_str!("../assets/unsplash-picker.css"),
    include_str!("../assets/media-picker.css"),
    include_str!("../assets/builder-editor.css")
);

pub(crate) fn pintura_asset_tags(config: &serde_json::Value) -> String {
    match (config["jsUrl"].as_str(), config["cssUrl"].as_str()) {
        (Some(js), Some(css)) => {
            format!(r#"<link rel="stylesheet" href="{}"><script src="{}" defer></script>"#, esc(css), esc(js))
        }
        _ => String::new(),
    }
}

/// The admin's own assets: its stylesheet, and the vendored editor runtime.
/// Serving these from the binary keeps the admin a single self-contained
/// process — no CDN, and no network at all once the page is open.
pub(crate) async fn admin_asset(Path((version, file)): Path<(String, String)>) -> Response {
    if version != KOENIG_VERSION {
        return (StatusCode::NOT_FOUND, "not found").into_response();
    }
    let immutable = (header::CACHE_CONTROL, "public, max-age=31536000, immutable");
    match file.as_str() {
        "noto-sans-bengali-v33.woff2" => {
            let font = include_bytes!("../assets/noto-sans-bengali-v33.woff2");
            return ([(header::CONTENT_TYPE, "font/woff2"), immutable], font.as_slice()).into_response();
        }
        // The families the font picker offers (Settings → General).
        "google-fonts.txt" => {
            let list = vuuut_core::fonts::GOOGLE;
            return ([(header::CONTENT_TYPE, "text/plain; charset=utf-8"), immutable], list).into_response();
        }
        "noto-sans-bengali-OFL.txt" => {
            let license = include_str!("../assets/noto-sans-bengali-OFL.txt");
            return ([(header::CONTENT_TYPE, "text/plain; charset=utf-8")], license).into_response();
        }
        // The Markdown card's toolbar icons and spell checker. Upstream fetches
        // these from maxcdn and jsDelivr; the bundle now asks for them here,
        // beside itself (see THIRD-PARTY-NOTICES.md).
        "fontawesome-webfont-4.7.0.woff2" => {
            let font = include_bytes!("../assets/fontawesome-webfont-4.7.0.woff2");
            return ([(header::CONTENT_TYPE, "font/woff2"), immutable], font.as_slice()).into_response();
        }
        "font-awesome-4.7.0.min.css" => {
            let css = include_str!("../assets/font-awesome-4.7.0.min.css");
            return ([(header::CONTENT_TYPE, "text/css; charset=utf-8"), immutable], css).into_response();
        }
        "spellcheck-en_US.aff"
        | "spellcheck-en_US.dic"
        | "font-awesome-LICENSE.txt"
        | "spellcheck-en_US-LICENSE.txt" => {
            let text = match file.as_str() {
                "spellcheck-en_US.aff" => include_str!("../assets/spellcheck-en_US.aff"),
                "spellcheck-en_US.dic" => include_str!("../assets/spellcheck-en_US.dic"),
                "font-awesome-LICENSE.txt" => include_str!("../assets/font-awesome-LICENSE.txt"),
                _ => include_str!("../assets/spellcheck-en_US-LICENSE.txt"),
            };
            return ([(header::CONTENT_TYPE, "text/plain; charset=utf-8"), immutable], text).into_response();
        }
        _ => {}
    }
    let body: &'static str = match file.as_str() {
        // The whole of the admin's styling. Requested with `?v=` a hash of
        // this file (`admin_css_hash`), so the immutable cache below never
        // outlives a change to it.
        "admin.css" => CSS,
        "react.js" => include_str!("../assets/react.production.min.js"),
        "react-jsx.js" => include_str!("../assets/react-jsx-runtime.js"),
        "react-dom.js" => include_str!("../assets/react-dom.production.min.js"),
        // Ships its own stylesheet, which it injects into <head> on load.
        "koenig-lexical.js" => include_str!("../assets/koenig-lexical.umd.js"),
        "veditor-bridge.js" => include_str!("../assets/veditor-bridge.js"),
        "veditor-integrations.js" => include_str!("../assets/veditor-integrations.js"),
        "veditor-forms.js" => include_str!("../assets/veditor-forms.js"),
        // The Slider card (Tools → Slider & Carousel), beside the Form card.
        "veditor-sliders.js" => include_str!("../assets/veditor-sliders.js"),
        // The Table card (Tools → Tables).
        "veditor-tables.js" => include_str!("../assets/veditor-tables.js"),
        "veditor-polls.js" => include_str!("../assets/veditor-polls.js"),
        "veditor-vuuut-tools.js" => include_str!("../assets/veditor-vuuut-tools.js"),
        // The signed-out screens' password reveal. Served like the rest, and
        // reachable without a session on purpose — the sign-in page that
        // loads it has no session either.
        "auth.js" => include_str!("../assets/auth.js"),
        "translations-search.js" => include_str!("../assets/translations-search.js"),
        "forms-builder.js" => include_str!("../assets/forms-builder.js"),
        "media-library.js" => include_str!("../assets/media-library.js"),
        // Apps → Docs & Updates: arranging pages, bulk actions.
        "docs-admin.js" => include_str!("../assets/docs-admin.js"),
        "lms-editor.js" => include_str!("../assets/lms-editor.js"),
        "booking-editor.js" => include_str!("../assets/booking-editor.js"),
        // Tools → Events: recurrence, place and ticket-type rows in the editor.
        "events-editor.js" => include_str!("../assets/events-editor.js"),
        "podcast-editor.js" => include_str!("../assets/podcast-editor.js"),
        // Tools → Properties: sale/rent fields, floor plans, uploads, the map pin.
        "properties-editor.js" => include_str!("../assets/properties-editor.js"),
        // Tools → Jobs: workplace / how-to-apply fields, logo upload, the pipeline.
        "jobs-editor.js" => include_str!("../assets/jobs-editor.js"),
        // Tools → Live Chat: the live inbox — polling, replies, canned replies.
        "support-inbox.js" => include_str!("../assets/support-inbox.js"),
        // Tools → Affiliates: copy buttons.
        "affiliates-admin.js" => include_str!("../assets/affiliates-admin.js"),
        // Tools → User Roles & Permissions: the Compare filter.
        "permissions-admin.js" => include_str!("../assets/permissions-admin.js"),
        "portfolio-editor.js" => include_str!("../assets/portfolio-editor.js"),
        "unsplash-picker.js" => include_str!("../assets/unsplash-picker.js"),
        // The shared "choose from the media library" dialog (sliders, page builder).
        "media-picker.js" => include_str!("../assets/media-picker.js"),
        // Settings → General: the heading and body font.
        "font-picker.js" => include_str!("../assets/font-picker.js"),
        // The tag screen: its picture boxes, slug and live previews.
        "tag-editor.js" => include_str!("../assets/tag-editor.js"),
        "publishing-workflows.js" => PUBLISHING_WORKFLOWS_JS,
        "automation-editor.js" => include_str!("../assets/automation-editor.js"),
        "machine-payments.js" => include_str!("../assets/machine-payments.js"),
        "checkout-design.js" => include_str!("../assets/checkout-design.js"),
        "tools-editor.js" => include_str!("../assets/tools-editor.js"),
        // Tools → Custom fields: the group editor's rows and the post
        // editor's field panels (tag-only groups, image upload, colours).
        "custom-fields.js" => include_str!("../assets/custom-fields.js"),
        "tools-finder.js" => include_str!("../assets/tools-finder.js"),
        "workflows-board.js" => include_str!("../assets/workflows-board.js"),
        "crm.js" => include_str!("../assets/crm.js"),
        // Tools → Page Builder: the visual editor and its own stylesheet.
        "builder-editor.js" => include_str!("../assets/builder-editor.js"),
        "builder-editor.css" => BUILDER_EDITOR_CSS,
        // Tools → E-commerce: the product editor (Koenig mount, media, variants).
        "ecom-editor.js" => ECOM_EDITOR_JS,
        // Tools → Directory: the listing editor's hours, logo and kind.
        "directory-editor.js" => include_str!("../assets/directory-editor.js"),
        "social-compose.js" => include_str!("../assets/social-compose.js"),
        // Tools → Slider & Carousel: the designer beside the live preview.
        "sliders-editor.js" => include_str!("../assets/sliders-editor.js"),
        "maintenance.js" => include_str!("../assets/maintenance.js"),
        "polls-editor.js" => include_str!("../assets/polls-editor.js"),
        "tables-editor.js" => include_str!("../assets/tables-editor.js"),
        // Tools → Navigations & Menus: menu rows (nesting, drag) and the
        // mega menu builder.
        "nav-editor.js" => include_str!("../assets/nav-editor.js"),
        "megamenu-editor.js" => include_str!("../assets/megamenu-editor.js"),
        _ => return (StatusCode::NOT_FOUND, "not found").into_response(),
    };
    let body = dev_body(&file, body);
    (
        [
            (
                header::CONTENT_TYPE,
                if file.ends_with(".json") {
                    "application/json; charset=utf-8"
                } else if file.ends_with(".css") {
                    "text/css; charset=utf-8"
                } else {
                    "text/javascript; charset=utf-8"
                },
            ),
            (header::CACHE_CONTROL, vuuut_core::dev_assets::cache_control()),
        ],
        body,
    )
        .into_response()
}

/// With `VUUUT_DEV_ASSETS` set, the admin's own CSS/JS come off disk, so an
/// edit shows on refresh without a rebuild. The vendored bundles never change
/// by hand and stay embedded. `file` is one of the names matched above.
fn dev_body(file: &str, embedded: &'static str) -> std::borrow::Cow<'static, str> {
    use vuuut_core::dev_assets::load;
    let here = (file!(), env!("CARGO_MANIFEST_DIR"));
    match file {
        _ if !vuuut_core::dev_assets::enabled() => std::borrow::Cow::Borrowed(embedded),
        "react.js" | "react-jsx.js" | "react-dom.js" | "koenig-lexical.js" => std::borrow::Cow::Borrowed(embedded),
        "admin.css" => load(
            embedded,
            here.0,
            here.1,
            &["../assets/admin.css", "../assets/unsplash-picker.css", "../assets/media-picker.css"],
        ),
        "builder-editor.css" => load(
            embedded,
            here.0,
            here.1,
            &["../assets/unsplash-picker.css", "../assets/media-picker.css", "../assets/builder-editor.css"],
        ),
        _ => load(embedded, here.0, here.1, &[&format!("../assets/{file}")]),
    }
}
