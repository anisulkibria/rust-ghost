//! The frontend apps `ghost_head` injects: Portal (members
//! signup/signin/account), Sodo Search (the search overlay), comments and the
//! announcement bar, plus the embeddable signup form.
//!
//! They are Ghost's MIT-licensed apps, vendored at exact versions into
//! `vuuut-front/assets/apps/` and served by the site at `/public/apps/…`
//! (`vuuut_front::public_app`). No visitor's browser calls a CDN for them, and
//! an upstream release cannot change a live site. The file names carry the
//! version, so the URLs can be cached for good.
//!
//! To update one: download the new `umd` build from
//! `cdn.jsdelivr.net/ghost/<app>@<version>/umd/`, replace the file, change
//! its version here and in `public_app`, and check the app against the
//! Content API and `/members/api/*` shapes Vuuut serves.
//!
//! Portal talks back to `/members/api/*`, Sodo Search to
//! `/vuuut/api/content/search-index/*`.

/// `portal.min.js` — renders every `data-portal` / `#/portal/*` link.
pub const PORTAL_VERSION: &str = "2.72.67";
/// `sodo-search.min.js` — renders every `data-ghost-search` / `#/search` link.
pub const SODO_SEARCH_VERSION: &str = "1.9.11";
/// `comments-ui.min.js` — the comment thread, form and moderation controls
/// that `{{comments}}` mounts.
pub const COMMENTS_VERSION: &str = "1.6.463";
/// `signup-form.min.js` — the embeddable signup form, for pasting onto a site
/// that is not this one. Never injected by `ghost_head`: it only appears in
/// the snippet Settings → Growth hands out, which is why that snippet uses
/// the site's full address.
pub const SIGNUP_FORM_VERSION: &str = "0.4.12";
/// `announcement-bar.min.js` — the bar Settings → Site → Announcement bar
/// fills in. It has to be client-side rather than server-rendered for two
/// reasons: the audience is per-member, so the markup differs by visitor and
/// could not be cached; and a dismissal has to be remembered, which the
/// script does in `localStorage` keyed on the announcement's own content.
pub const ANNOUNCEMENT_BAR_VERSION: &str = "1.1.680";

fn public(file: String) -> String {
    vuuut_core::url::base(&format!("/public/apps/{file}"))
}

pub fn portal_script_url() -> String {
    public(format!("portal-{PORTAL_VERSION}.min.js"))
}

pub fn sodo_search_script_url() -> String {
    public(format!("sodo-search-{SODO_SEARCH_VERSION}.min.js"))
}

pub fn sodo_search_styles_url() -> String {
    public(format!("sodo-search-{SODO_SEARCH_VERSION}.css"))
}

pub fn comments_script_url() -> String {
    public(format!("comments-ui-{COMMENTS_VERSION}.min.js"))
}

/// Root-relative, like the others; the embed snippet puts the site's
/// origin in front, because it runs on other sites.
pub fn signup_form_script_url() -> String {
    public(format!("signup-form-{SIGNUP_FORM_VERSION}.min.js"))
}

pub fn announcement_bar_script_url() -> String {
    public(format!("announcement-bar-{ANNOUNCEMENT_BAR_VERSION}.min.js"))
}

/// Ghost ships these in `core/frontend/helpers/tpl/styles.js` and injects them
/// as `<style id="gh-members-styles">`, because the `{{#unless}}`-gated upgrade
/// CTA that `post_content` emits for gated posts is engine-rendered markup, not
/// theme markup — so no theme stylesheet covers it.
pub const MEMBERS_CTA_STYLES: &str = r#".gh-post-upgrade-cta-content,
.gh-post-upgrade-cta {
    display: flex;
    flex-direction: column;
    align-items: center;
    font-family: var(--gh-font-body, -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Oxygen, Ubuntu, Cantarell, 'Open Sans', 'Helvetica Neue', sans-serif);
    text-align: center;
    width: 100%;
    color: oklch(from var(--ghost-accent-color, #15171a) clamp(0, (.68 - l) * 1000, 1) 0 0);
    font-size: 16px;
}

.gh-post-upgrade-cta-content {
    border-radius: 8px;
    padding: 40px 4vw;
}

.gh-post-upgrade-cta h2 {
    color: inherit;
    font-size: 28px;
    letter-spacing: -0.2px;
    margin: 0;
    padding: 0;
}

.gh-post-upgrade-cta p {
    margin: 20px 0 0;
    padding: 0;
}

.gh-post-upgrade-cta small {
    font-size: 16px;
    letter-spacing: -0.2px;
}

.gh-post-upgrade-cta a {
    color: inherit;
    cursor: pointer;
    font-weight: 500;
    box-shadow: none;
    text-decoration: underline;
}

.gh-post-upgrade-cta a:hover {
    color: inherit;
    opacity: 0.8;
    box-shadow: none;
    text-decoration: underline;
}

.gh-post-upgrade-cta a.gh-btn {
    display: block;
    background: #ffffff;
    color: oklch(from var(--ghost-accent-color, #15171a) min(l, .55) c h);
    text-decoration: none;
    margin: 28px 0 0;
    padding: 8px 18px;
    border-radius: 4px;
    font-size: 16px;
    font-weight: 600;
}

.gh-post-upgrade-cta a.gh-btn:hover {
    opacity: 0.92;
}
"#;
