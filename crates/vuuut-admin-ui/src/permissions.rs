//! Permissions: what each staff role may reach, and the screen the Owner
//! sets it from.
//!
//! The rules — the levels, the defaults, the reading and writing of the one
//! `permissions` setting — are [`vuuut_core::permissions`], unit-tested there
//! without a database. This file is the admin half: the catalogue of things
//! that can be granted, the enforcement, and the Owner's editor at
//! `/vuuut/permissions/`.
//!
//! ## How enforcement works, and why it is not 147 edits
//!
//! Every admin handler already starts with `require_role(…, Administrator)`
//! — 147 of them. Editing each one to ask about permissions instead would be
//! 147 chances to miss one, and a missed one is a hole rather than a bug.
//!
//! Instead there is a single middleware, [`enforce`], mounted on the admin
//! router. For every request it maps the path to a [`Resource`] — a module, a
//! tool or a settings group — and refuses before the handler runs if the
//! viewer's grant does not cover it. A `GET` needs `View`; anything that
//! changes state needs `Edit`. That is the whole of "can see it" against
//! "can change it", and it is enforced in one place that fails closed.
//!
//! That handles *narrowing*. **Widening** — the Owner giving an Editor the
//! SEO module, which the handler itself would refuse — is what
//! [`request_is_granted`] is for: the middleware records, in a task-local for
//! the life of the request, that this request already passed a resource check,
//! and `require_role` accepts that in place of the role it was asking for.
//! A task-local rather than a request header, because a header carrying
//! "already authorised" is a header a client can also send.
//!
//! Three properties follow, and all three are the point:
//!
//! - A path the catalogue does not know is not affected at all. Posts, pages,
//!   tags, the dashboard, sign-in and the assets keep exactly the checks they
//!   had; content levels are enforced where that content is handled.
//! - The middleware refuses *before* the handler, so a narrowed role never
//!   reaches code that would have trusted it.
//! - `require_role` only ever becomes *more* permissive through a grant that
//!   the middleware has already checked for this exact request. It cannot be
//!   reached by a request the middleware did not bless.
//!
//! ## The Owner
//!
//! Owner-only, and the Owner is not in the table: every check short-circuits
//! to full access for them. The one person who can repair a mistake on this
//! screen must not be able to lock themselves out with one.

use super::*;
use std::collections::BTreeMap;
use vuuut_core::permissions::{self as rules, Access, Content, Grants, Rules, Tags};

mod manage;
pub(crate) use manage::*;

// ---------------------------------------------------------------------------
// the catalogue: everything that can be granted, and the paths it owns
// ---------------------------------------------------------------------------

/// Tool and settings grants are independent, including on settings pages
/// opened from a tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Family {
    Tool,
    Settings,
}

/// One grantable thing: its key, what to call it, and the admin paths it owns.
pub(crate) struct Entry {
    pub(crate) key: String,
    pub(crate) title: String,
    pub(crate) detail: String,
    /// Path prefixes, relative to `/vuuut`, that belong to this entry.
    pub(crate) paths: Vec<String>,
}

/// Modules that answer to more than the one path their card links to.
///
/// Memberships adopted the members list without moving it, and Analytics owns
/// the click report. A module whose extra screens are not listed here is
/// reachable by anybody the middleware does not know to ask about — so this
/// table is a security boundary, not a convenience.
const EXTRA_TOOL_PATHS: &[(&str, &[&str])] = &[
    // Tools merged in 2026-12 whose old addresses still take posts.
    ("crm", &["/automations/"]),
    ("backups", &["/migrations/"]),
    ("routes", &["/redirects/"]),
];

/// How the Tools grants are grouped on the Roles screen. A tool missing here
/// lands in "Other tools", so a new tool is never left off the screen.
pub(crate) const TOOL_CATEGORIES: &[(&str, &str, &[&str])] = &[
    (
        "content",
        "Content & publishing",
        &[
            "builder",
            "fields",
            "media",
            "sliders",
            "tables",
            "polls",
            "notices",
            "reviews",
            "calendars",
            "maps",
            "people",
            "podcast",
            "portfolio",
            "workflows",
            "dummies",
        ],
    ),
    ("marketing", "Marketing & growth", &["crm", "enquiries", "popups", "forms", "announcement", "ads", "affiliates"]),
    ("commerce", "Selling & bookings", &["ecom", "booking", "events", "lms"]),
    ("education", "Education", &["ims"]),
    ("community", "Community & support", &["comments", "moderation", "communities", "forums", "support"]),
    ("listings", "Listings", &["directories", "jobs", "properties"]),
    ("site", "Site & administration", &["navigations", "routes", "maintenance", "backups"]),
];

/// Keys that are deliberately not grantable.
///
/// This module is a card on the Modules hub like any other, but the screen
/// that decides who may reach what cannot be one of the things that decision
/// is made about: a grant of `permissions: edit` to a role would hand that
/// role the ability to grant itself everything else, and a grant of
/// `permissions: none` to the Owner is a locked door with the key inside.
/// It is Owner-only through its own guard, and the middleware never sees it.
///
/// It became a *tool* key on 2026-11-20 when Permissions moved off the
/// Modules hub; the filter below is applied to every family, so moving it
/// again cannot quietly make it grantable.
pub(crate) const UNGRANTABLE: &[&str] = &["permissions"];

pub(crate) fn entries(family: Family) -> Vec<Entry> {
    match family {
        Family::Tool => crate::tools::TOOLS
            .iter()
            .filter(|t| !UNGRANTABLE.contains(&t.key))
            .map(|t| {
                let mut paths = vec![t.href.trim_start_matches("/vuuut").to_string()];
                for (tool, extra) in EXTRA_TOOL_PATHS {
                    if *tool == t.key {
                        paths.extend(extra.iter().map(|p| (*p).to_string()));
                    }
                }
                Entry { key: t.key.to_string(), title: t.title.to_string(), detail: t.description.to_string(), paths }
            })
            .collect(),
        Family::Settings => crate::settings::SETTINGS_GROUPS
            .iter()
            .map(|g| {
                let mut paths = vec![g.path().trim_start_matches("/vuuut").to_string()];
                // The group's former address (core pages moved out of
                // /settings/ on 2026-12-10; tools' settings before that).
                paths.push(format!("/settings/{}/", g.slug));
                paths.extend(
                    crate::settings::LEGACY_SETTINGS_ALIASES
                        .iter()
                        .filter(|(_, group, _)| *group == g.slug)
                        .map(|(path, _, _)| path.to_string()),
                );
                // Groups that were tools until 2026-12-10 keep every screen
                // that came with them — the coverage report; the posture,
                // sessions and firewall screens; search's try-it and
                // insights; the built-in apps, custom integrations and code
                // injection. They answer to the same settings grant as the
                // group's own page, so a role narrowed out of Security does
                // not gain the firewall back.
                let extra: &[&str] = match g.slug {
                    "languages" => &["/languages/"],
                    "security" => &["/security/"],
                    "seo" => &["/seo/"],
                    "analytics" => &["/analytics/"],
                    "cookies" => &["/cookies/"],
                    "caching" => &["/caching/"],
                    "newsletters" => &["/newsletters/"],
                    // Memberships also owns the Members screens, which kept
                    // their Ghost address.
                    "memberships" => &["/memberships/", "/members/"],
                    // Sharing's group path is /sharing/ (key `social`);
                    // the old /growth/ and /social/ addresses redirect into it.
                    "social" => &["/growth/", "/social/"],
                    "integrations" => &["/settings/advanced/integrations/"],
                    _ => &[],
                };
                paths.extend(extra.iter().map(|p| (*p).to_string()));
                Entry { key: g.slug.to_string(), title: g.title.to_string(), detail: g.items.join(" · "), paths }
            })
            .collect(),
    }
}

/// A request's target, once the path has been recognised.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Resource {
    /// One module, tool or settings group.
    One(Family, String),
    /// A hub — Modules, Tools or Settings. Opening it needs at least one
    /// grant in that family; the page itself only lists what the viewer may
    /// reach.
    Hub(Family),
}

/// Map an admin path to the thing it belongs to, if the catalogue knows it.
///
/// `path` is relative to `/vuuut` and the leading prefix is tolerated either
/// way, because axum's `nest` strips it for the inner router but not for
/// every caller.
pub(crate) fn resource_for_path(path: &str) -> Option<Resource> {
    let path = path.strip_prefix("/vuuut").unwrap_or(path);
    let path = if path.starts_with('/') { path.to_string() } else { format!("/{path}") };
    // A hub is an exact match: `/settings/` is the hub, `/settings/security/`
    // is a group.
    match path.as_str() {
        // The Modules hub was folded into Tools on 2026-11-21; its old
        // address redirects there and is judged as the hub it leads to.
        "/modules/" | "/modules" => return Some(Resource::Hub(Family::Tool)),
        "/tools/" | "/tools" => return Some(Resource::Hub(Family::Tool)),
        "/apps/" | "/apps" => return Some(Resource::Hub(Family::Tool)),
        "/settings/" | "/settings" => return Some(Resource::Hub(Family::Settings)),
        _ => {}
    }
    // `/emails/{id}/retry` re-sends a newsletter; it shares a prefix with the
    // Emails settings page but is not part of it.
    if path.starts_with("/emails/") && path.trim_end_matches('/').ends_with("/retry") {
        return None;
    }
    // Keep settings grants on the relocated forms and their old URLs.
    // Match them before the parent tool's broader prefix.
    for family in [Family::Settings, Family::Tool] {
        for entry in entries(family) {
            if entry.paths.iter().any(|p| path.starts_with(p.as_str())) {
                return Some(Resource::One(family, entry.key));
            }
        }
    }
    None
}

// ---------------------------------------------------------------------------
// reading a viewer's grants
// ---------------------------------------------------------------------------

/// Everything the viewer is allowed on this site.
///
/// Inside a request this is the signed-in person's *effective* grants — their
/// custom role and personal overrides included — which [`enforce`] worked
/// out once for the request. Every caller asks about the viewer, so the
/// built-in `role` is only the fallback outside a request (tests, background
/// work), where it gives that role's grants as before.
pub(crate) fn grants_for(state: &AppState, role: Role) -> Grants {
    if let Some(g) = DECISION.try_with(|d| d.grants.clone()).ok().flatten() {
        return g;
    }
    role_grants(state, role)
}

/// What a built-in role is allowed, ignoring anybody's custom role or
/// overrides.
pub(crate) fn role_grants(state: &AppState, role: Role) -> Grants {
    rules::for_role(state.settings.get(rules::SETTING_KEY).as_ref(), role.label())
}

/// One person's effective grants and where they come from — what the
/// middleware enforces and what the Users screen explains.
pub(crate) async fn effective_for(
    state: &AppState,
    user_id: &str,
    role: Role,
) -> (Grants, rules::RoleSource, rules::Overrides) {
    let (custom, overrides) = vuuut_db::repos::staff_roles::access_for(&state.db, user_id).await;
    let (g, src) =
        rules::effective(state.settings.get(rules::SETTING_KEY).as_ref(), role.label(), custom.as_ref(), &overrides);
    (g, src, overrides)
}

/// Every role's grants, for the editor.
pub(crate) fn all_grants(state: &AppState) -> BTreeMap<String, Grants> {
    rules::read(state.settings.get(rules::SETTING_KEY).as_ref())
}

/// The rules for one family. A free function rather than a method: `Grants`
/// belongs to `vuuut-core`, and the three families are an admin-side grouping.
pub(crate) fn family_rules(grants: &Grants, family: Family) -> &Rules {
    match family {
        Family::Tool => &grants.tools,
        Family::Settings => &grants.settings,
    }
}

/// What this viewer may do with a resource.
pub(crate) fn access_to(grants: &Grants, resource: &Resource) -> Access {
    match resource {
        Resource::One(family, key) => family_rules(grants, *family).access(key),
        // The best grant in the family: a hub that lists one reachable row is
        // worth opening, and the row itself is still checked when it is
        // followed.
        Resource::Hub(Family::Settings) => crate::settings::SETTINGS_GROUPS
            .iter()
            .filter(|g| g.tool.is_none())
            .map(|g| grants.settings.access(g.slug))
            .max()
            .unwrap_or(Access::None),
        Resource::Hub(family) => {
            let rules = family_rules(grants, *family);
            entries(*family).iter().map(|e| rules.access(&e.key)).max().unwrap_or(rules.default).max(rules.default)
        }
    }
}

// ---------------------------------------------------------------------------
// enforcement
// ---------------------------------------------------------------------------

/// What [`enforce`] works out once per request and leaves where the rest of
/// the request can read it.
#[derive(Clone)]
struct Decision {
    /// The path mapped to a resource this viewer's grants already covered.
    /// This is how a grant *widens* access past the role an old handler asks
    /// for — see [`request_is_granted`].
    granted: bool,
    /// The viewer's whole matrix, so the rail and the hubs can render only
    /// what this person may reach without each needing `&AppState`.
    grants: Option<Grants>,
}

tokio::task_local! {
    /// Set by [`enforce`] for the life of one request.
    ///
    /// A task-local rather than a request header or extension: a header
    /// saying "already authorised" is one a client can also send, and an
    /// extension cannot be read from `rail()`, which takes no request.
    static DECISION: Decision;
}

/// Whether the middleware already cleared this request against the
/// permissions matrix. Consulted by `require_role` when the viewer's role
/// alone is not enough.
pub(crate) fn request_is_granted() -> bool {
    DECISION.try_with(|d| d.granted).unwrap_or(false)
}

/// This request's grants, for code that renders navigation and has no state
/// to read them from.
///
/// Outside a request — a unit test calling `rail()` directly — this falls
/// back to the role's defaults, which reproduce the admin as it behaved
/// before this module existed.
/// The viewer's grants as the middleware worked them out, or `None` outside
/// a request — for markup with no role to fall back on.
pub(crate) fn viewer_grants() -> Option<Grants> {
    DECISION.try_with(|d| d.grants.clone()).ok().flatten()
}

pub(crate) fn current_grants(role: Role) -> Grants {
    DECISION.try_with(|d| d.grants.clone()).ok().flatten().unwrap_or_else(|| rules::defaults(role.label()))
}

/// Whether a role may open at least one thing in a family — the test for
/// whether its hub is worth offering in the rail.
pub(crate) fn any_readable(grants: &Grants, family: Family) -> bool {
    access_to(grants, &Resource::Hub(family)).may_read()
}

// ---------------------------------------------------------------------------
// content levels
//
// Posts, pages and tags are deliberately NOT in the catalogue above. A module
// is reached or it is not; content is a ladder — whose entries, and may they
// publish — and the answer differs per row rather than per path, which is
// something a path-matching middleware cannot decide. These are the readers
// the handlers that own that content ask instead.
// ---------------------------------------------------------------------------

/// What this viewer may do with posts, or with pages.
pub(crate) fn content_for(state: &AppState, role: Role, post_type: &str) -> Content {
    let grants = grants_for(state, role);
    match post_type {
        "page" => grants.pages,
        _ => grants.posts,
    }
}

/// What this viewer may do with tags.
pub(crate) fn tags_for(state: &AppState, role: Role) -> Tags {
    grants_for(state, role).tags
}

/// The refusal a content screen gives. Named for the thing rather than for a
/// role, because "Posts needs the Editor role" is not true any more — the
/// Owner decides it per role on one screen.
pub(crate) fn content_refused(actor: &Actor, headers: &HeaderMap, what: &str) -> Response {
    if !accepts_html(headers) {
        return (
            StatusCode::FORBIDDEN,
            axum::Json(serde_json::json!({"errors":[{
                "message": format!("Your role does not have access to {what}."),
                "errorType": "NoPermissionError",
            }]})),
        )
            .into_response();
    }
    (
        StatusCode::FORBIDDEN,
        page_for(
            "Not allowed",
            "",
            Some(&actor.user),
            actor.role,
            &format!(
                r#"<header class="page-head rise"><div><h1>Not allowed</h1><p class="sub">You are signed in as {role}</p></div></header>
<div class="card padded rise" style="--i:1;text-align:center">
<p class="muted" style="margin:8px 0 16px">Your role does not have access to {what}. Ask the site owner if you need it.</p>
<a class="btn tonal" href="{home}">Back to the dashboard</a></div>"#,
                role = esc(actor.role.label()),
                what = esc(&what.to_lowercase()),
                home = ADMIN_HOME,
            ),
            true,
        ),
    )
        .into_response()
}

/// Whether a method changes state. `GET` and `HEAD` need `View`; everything
/// else needs `Edit`.
fn needs_edit(method: &axum::http::Method) -> bool {
    !matches!(*method, axum::http::Method::GET | axum::http::Method::HEAD)
}

/// The admin router's permissions layer.
pub(crate) async fn enforce(
    State(state): State<AppState>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    // `nest` strips `/vuuut` for the inner router but `OriginalUri` keeps the
    // whole thing; either is accepted by `resource_for_path`.
    let path = req
        .extensions()
        .get::<axum::extract::OriginalUri>()
        .map(|uri| uri.0.path().to_string())
        .unwrap_or_else(|| req.uri().path().to_string());
    // The vendored editor runtime and the stylesheet are the bulk of the
    // admin's requests and none of them renders a rail or reads a grant.
    // Skipping them keeps this layer off the hot path entirely.
    if path.contains("/assets/") {
        return next.run(req).await;
    }
    let resource = resource_for_path(&path);
    let headers = req.headers().clone();
    let Ok(actor) = require_actor(&state, &headers).await else {
        // Not signed in. The handler's own guard owns that answer — it knows
        // whether to redirect a browser or refuse an API client.
        return next.run(req).await;
    };
    // The Owner is never restricted, and never needs to be blessed either:
    // their role already clears every handler.
    if actor.role == Role::Owner {
        let decision = Decision { granted: true, grants: Some(Grants::owner()) };
        return DECISION.scope(decision, next.run(req)).await;
    }
    // Their role — a custom one if they hold it — with their overrides.
    let (grants, _, _) = effective_for(&state, &actor.user.id, actor.role).await;
    if let Some(resource) = &resource {
        let access = access_to(&grants, resource);
        let enough = if needs_edit(req.method()) { access.may_write() } else { access.may_read() };
        if !enough {
            return refused(&actor, &headers, resource, access);
        }
    }
    // `granted` only for a path the catalogue names: an uncatalogued screen —
    // posts, the dashboard — keeps exactly the role check it had, because
    // nothing here has checked anything about it.
    let decision = Decision { granted: resource.is_some(), grants: Some(grants) };
    DECISION.scope(decision, next.run(req)).await
}

/// What a refusal looks like. A page for a browser, JSON for anything else —
/// the same split `require_role` makes, for the same reason.
fn refused(actor: &Actor, headers: &HeaderMap, resource: &Resource, access: Access) -> Response {
    let what = match resource {
        Resource::One(family, key) => {
            entries(*family).into_iter().find(|e| &e.key == key).map(|e| e.title).unwrap_or_else(|| key.clone())
        }
        Resource::Hub(Family::Tool) => "Tools".to_string(),
        Resource::Hub(Family::Settings) => "Settings".to_string(),
    };
    if !accepts_html(headers) {
        return (
            StatusCode::FORBIDDEN,
            axum::Json(serde_json::json!({"errors":[{
                "message": format!("Your role does not have access to {what}."),
                "errorType": "NoPermissionError",
            }]})),
        )
            .into_response();
    }
    // "View" plus a write is a different sentence from "no access at all":
    // one is a mistake the viewer can understand, the other looks broken.
    let detail = if access == Access::View {
        format!("You can view {what} but not change it. Ask the site owner if you need to.")
    } else {
        format!("Your role does not have access to {what}. Ask the site owner if you need it.")
    };
    (
        StatusCode::FORBIDDEN,
        page_for(
            "Not allowed",
            "",
            Some(&actor.user),
            actor.role,
            &format!(
                r#"<header class="page-head rise"><div><h1>Not allowed</h1><p class="sub">You are signed in as {role}</p></div></header>
<div class="card padded rise" style="--i:1;text-align:center">
<p class="muted" style="margin:8px 0 16px">{detail}</p>
<a class="btn tonal" href="{home}">Back to the dashboard</a></div>"#,
                role = esc(actor.role.label()),
                detail = esc(&detail),
                home = ADMIN_HOME,
            ),
            true,
        ),
    )
        .into_response()
}

// ---------------------------------------------------------------------------
// the Owner's editor
// ---------------------------------------------------------------------------

/// Owner only, and an origin check on the save. Nothing below Owner may read
/// this screen either: the matrix names every module on the site, which is a
/// map of the admin for somebody who was given one corner of it.
pub(crate) async fn guard(state: &AppState, headers: &HeaderMap, writes: bool) -> Result<Actor, Response> {
    let actor = require_role(state, headers, Role::Owner).await?;
    if writes && !vuuut_api::forms::same_origin(headers, &state.site_url()) {
        return Err((StatusCode::FORBIDDEN, "This request did not come from the admin.").into_response());
    }
    Ok(actor)
}

/// The role whose matrix is on screen: a built-in one, or a custom one.
/// Anything unrecognised — including `Owner`, who is deliberately not
/// editable — falls back to the first built-in tab.
pub(crate) enum Selected {
    BuiltIn(String),
    Custom(rules::CustomRole),
}

impl Selected {
    fn key(&self) -> String {
        match self {
            Selected::BuiltIn(r) => r.clone(),
            Selected::Custom(c) => c.slug.clone(),
        }
    }
    fn name(&self) -> String {
        match self {
            Selected::BuiltIn(r) => r.clone(),
            Selected::Custom(c) => c.name.clone(),
        }
    }
}

fn selected_role(q: &HashMap<String, String>, custom: &[rules::CustomRole]) -> Selected {
    let want = q.get("role").map(|r| r.trim()).unwrap_or("");
    if let Some(r) = rules::EDITABLE_ROLES.iter().find(|r| **r == want) {
        return Selected::BuiltIn(r.to_string());
    }
    match custom.iter().find(|c| c.slug == want) {
        Some(c) => Selected::Custom(c.clone()),
        None => Selected::BuiltIn(rules::EDITABLE_ROLES[0].to_string()),
    }
}

fn access_select(name: &str, current: Access) -> String {
    let options: String = [Access::None, Access::View, Access::Edit]
        .iter()
        .map(|a| {
            format!(
                r#"<option value="{value}"{sel}>{label}</option>"#,
                value = a.name(),
                sel = if *a == current { " selected" } else { "" },
                label = esc(a.label()),
            )
        })
        .collect();
    format!(
        r#"<label class="field fixed pm-pick"><select name="{name}">{options}</select><span class="sr-only">Access</span>{car}</label>"#,
        name = esc(name),
        car = SELECT_CARET,
    )
}

fn content_select(name: &str, current: Content) -> String {
    let options: String = Content::LADDER
        .iter()
        .map(|c| {
            format!(
                r#"<option value="{value}"{sel}>{label}</option>"#,
                value = c.name(),
                sel = if *c == current { " selected" } else { "" },
                label = esc(c.label()),
            )
        })
        .collect();
    format!(
        r#"<label class="field fixed pm-pick"><select name="{name}">{options}</select><span class="sr-only">Access</span>{car}</label>"#,
        name = esc(name),
        car = SELECT_CARET,
    )
}

fn tags_select(current: Tags) -> String {
    let options: String = [Tags::None, Tags::View, Tags::Manage]
        .iter()
        .map(|t| {
            format!(
                r#"<option value="{value}"{sel}>{label}</option>"#,
                value = t.name(),
                sel = if *t == current { " selected" } else { "" },
                label = esc(t.label()),
            )
        })
        .collect();
    format!(
        r#"<label class="field fixed pm-pick"><select name="tags">{options}</select><span class="sr-only">Access</span>{car}</label>"#,
        car = SELECT_CARET,
    )
}

/// One family's block: the fallback for anything not named, then a row per
/// thing that exists today. Tools come grouped, each group with buttons that
/// set all of it at once, and a search over the lot.
fn family_card(family: Family, label: &str, rules: &Rules, index: usize) -> String {
    let prefix = match family {
        Family::Tool => "tools",
        Family::Settings => "settings",
    };
    let row = |e: &Entry| {
        let access = rules.access(&e.key);
        format!(
            r#"<div class="row pm-row pm-{level}" data-filterable><div class="body"><span class="title">{title}</span><span class="detail">{detail}</span></div>
<div class="trailing">{pick}</div></div>"#,
            level = access.name(),
            title = esc(&e.title),
            detail = esc(&e.detail),
            pick = access_select(&format!("{prefix}:{}", e.key), access),
        )
    };
    let default_row = format!(
        r#"<div class="row pm-default"><div class="body"><span class="title">Everything else</span>
<span class="detail">Anything added to this site later, until it is given a setting of its own.</span></div>
<div class="trailing">{}</div></div>"#,
        access_select(&format!("{prefix}:{}", rules::DEFAULT_KEY), rules.default),
    );
    let all = entries(family);
    if family == Family::Settings {
        let rows: String = all.iter().map(row).collect();
        return format!(
            r#"<div class="section">{label}</div>
<div class="card rows rise" style="--i:{index}">{default_row}{rows}</div>"#,
            label = esc(label),
        );
    }

    let set_all = r#"<span class="pm-setall" role="group" aria-label="Set the whole group"><button type="button" class="btn text small" data-pm-all="none">None</button><button type="button" class="btn text small" data-pm-all="view">View</button><button type="button" class="btn text small" data-pm-all="edit">Edit</button></span>"#;
    let mut groups = String::new();
    let mut placed: Vec<&str> = Vec::new();
    let mut group = |name: &str, members: Vec<&Entry>| {
        if members.is_empty() {
            return;
        }
        let reach = members.iter().filter(|e| rules.access(&e.key).may_read()).count();
        groups.push_str(&format!(
            r#"<div class="card rows pm-group"><div class="row pm-grouphead"><div class="body"><span class="title">{name}</span><span class="detail" data-pm-count>{reach} of {n} reachable</span></div><div class="trailing">{set_all}</div></div>{rows}</div>"#,
            name = esc(name),
            n = members.len(),
            rows = members.into_iter().map(row).collect::<String>(),
        ));
    };
    for (_, name, keys) in TOOL_CATEGORIES {
        let members: Vec<&Entry> = keys.iter().filter_map(|k| all.iter().find(|e| e.key == *k)).collect();
        placed.extend(keys.iter().copied());
        group(name, members);
    }
    group("Other tools", all.iter().filter(|e| !placed.contains(&e.key.as_str())).collect());

    format!(
        r#"<div class="pm-toolshead"><div class="section" style="margin:0">{label}</div>
<label class="field st-search" style="margin:0"><input type="search" data-filter placeholder=" " aria-label="Search tools"><span>Search tools</span></label></div>
<div class="card rows rise" style="--i:{index}">{default_row}</div>
<div class="pm-groups rise" style="--i:{index}">{groups}</div>
<div class="card padded filter-empty" data-filter-empty><p class="muted" style="margin:0">No tool matches &#8220;<span data-query></span>&#8221;.</p></div>
<script>
document.querySelectorAll('.pm-group').forEach(function (g) {{
  function count() {{
    var s = Array.from(g.querySelectorAll('.pm-row select'));
    var n = s.filter(function (x) {{ return x.value !== 'none'; }}).length;
    g.querySelector('[data-pm-count]').textContent = n + ' of ' + s.length + ' reachable';
    s.forEach(function (x) {{ var r = x.closest('.pm-row'); r.classList.remove('pm-none', 'pm-view', 'pm-edit'); r.classList.add('pm-' + x.value); }});
  }}
  g.addEventListener('change', count);
  g.querySelectorAll('[data-pm-all]').forEach(function (b) {{
    b.addEventListener('click', function () {{
      g.querySelectorAll('.pm-row select').forEach(function (x) {{ x.value = b.getAttribute('data-pm-all'); }});
      count();
    }});
  }});
}});
</script>"#,
        label = esc(label),
    )
}

pub(crate) async fn permissions_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, false).await {
        Ok(actor) => actor,
        Err(response) => return response,
    };
    let custom = vuuut_db::repos::staff_roles::roles(&state.db).await;
    let selected = selected_role(&q, &custom);
    let role = selected.name();
    let key = selected.key();
    let grants = match &selected {
        Selected::BuiltIn(r) => all_grants(&state).get(r).cloned().unwrap_or_else(|| rules::defaults(r)),
        Selected::Custom(c) => c.grants.clone(),
    };
    let staff = vuuut_db::repos::staff::list_staff(&state.db).await.unwrap_or_default();
    let assigned = vuuut_db::repos::staff_roles::assignments(&state.db).await;
    let holders: Vec<&vuuut_db::repos::staff::StaffMember> = staff
        .iter()
        .filter(|m| match &selected {
            Selected::BuiltIn(r) => &m.role == r && !assigned.contains_key(&m.id),
            Selected::Custom(c) => assigned.get(&m.id) == Some(&c.slug),
        })
        .collect();

    let tab = |k: &str, label: &str, tint: Option<&str>| {
        format!(
            r#"<a class="pm-role{on}" href="/vuuut/permissions/?role={k}">{dot}{label}</a>"#,
            on = if k == key { " on" } else { "" },
            k = esc(k),
            dot = tint.map(|t| format!(r#"<span class="pm-dot tint-{}"></span>"#, esc(t))).unwrap_or_default(),
            label = esc(label),
        )
    };
    let tabs: String = rules::EDITABLE_ROLES
        .iter()
        .map(|r| tab(r, r, None))
        .chain(custom.iter().map(|c| tab(&c.slug, &c.name, Some(&c.color))))
        .collect();

    let content = format!(
        r#"<div class="section">Content</div>
<div class="card rows rise" style="--i:1">
<div class="row"><div class="body"><span class="title">Posts</span><span class="detail">Whose posts this role may open, and whether it may publish.</span></div>
<div class="trailing">{posts}</div></div>
<div class="row"><div class="body"><span class="title">Pages</span><span class="detail">The same choice for pages.</span></div>
<div class="trailing">{pages}</div></div>
<div class="row"><div class="body"><span class="title">Tags</span><span class="detail">Viewing the tag list, and creating or editing tags.</span></div>
<div class="trailing">{tags}</div></div>
</div>"#,
        posts = content_select("posts", grants.posts),
        pages = content_select("pages", grants.pages),
        tags = tags_select(grants.tags),
    );

    let people: String = if holders.is_empty() {
        r#"<p class="muted" style="margin:0">Nobody holds this role right now.</p>"#.to_string()
    } else {
        holders
            .iter()
            .take(12)
            .map(|m| {
                format!(
                    r#"<a class="chip" href="/vuuut/permissions/users/{id}/">{n}</a>"#,
                    id = esc(&m.id),
                    n = esc(m.name.as_deref().unwrap_or("Unnamed"))
                )
            })
            .collect::<String>()
            + if holders.len() > 12 {
                format!(r#"<span class="muted"> and {} more</span>"#, holders.len() - 12)
            } else {
                String::new()
            }
            .as_str()
    };
    let about = match &selected {
        Selected::BuiltIn(r) => format!(
            r#"<div class="card padded pm-about rise" style="--i:1"><div><b>{r}</b> <span class="chip tonal">Built-in</span><p class="muted">A built-in role. Its holders below; change who holds it under Users or Settings → Staff.</p></div><div class="pr-chips">{people}</div></div>"#,
            r = esc(r),
        ),
        Selected::Custom(c) => {
            let bases: String = rules::EDITABLE_ROLES
                .iter()
                .map(|b| {
                    format!(r#"<option value="{b}"{s}>{b}</option>"#, s = if *b == c.base { " selected" } else { "" })
                })
                .collect();
            let colors: String = rules::ROLE_COLORS
                .iter()
                .map(|t| {
                    format!(r#"<option value="{t}"{s}>{t}</option>"#, s = if *t == c.color { " selected" } else { "" })
                })
                .collect();
            format!(
                r#"<details class="card padded pm-about rise" style="--i:1"><summary><div><b>{name}</b> <span class="chip tonal">Custom · based on {base}</span><p class="muted">{desc}</p></div><div class="pr-chips">{people}</div><span class="btn text small">{edit} Details</span></summary>
<form method="post" action="/vuuut/permissions/roles/{slug}/" class="pm-details">
<div class="ec-grid2"><label class="field"><input name="name" value="{name}" required maxlength="80" placeholder=" "><span>Name</span></label>
<label class="field fixed"><select name="base">{bases}</select><span>Based on — what its holders are underneath</span>{car}</label></div>
<label class="field"><input name="description" value="{desc}" maxlength="300" placeholder=" "><span>What this role is for</span></label>
<label class="field fixed" style="max-width:200px"><select name="color">{colors}</select><span>Colour</span>{car}</label>
<p class="muted ec-hint">Changing the base moves everyone holding this role to the new built-in role too.</p>
<div class="pr-form-actions"><button class="btn text danger" type="submit" form="pm-role-delete">{del} Delete role</button><button class="btn tonal" type="submit">{check} Save details</button></div></form>
<form method="post" action="/vuuut/permissions/roles/{slug}/delete/" id="pm-role-delete" data-confirm="Delete {name}|Its {n} holders keep their built-in role ({base}) and lose what this role added."></form></details>"#,
                name = esc(&c.name),
                base = esc(&c.base),
                desc = esc(&c.description),
                slug = esc(&c.slug),
                edit = svg("edit"),
                car = SELECT_CARET,
                del = svg("delete"),
                check = svg("check"),
                n = holders.len(),
            )
        }
    };

    let body = format!(
        r#"{nav}{banner}
<div class="pm-roles rise" style="--i:1"><span class="pm-roles-label">Role</span><div class="pm-role-list">{tabs}</div><a class="btn text small" href="/vuuut/permissions/roles/new/">{add} New role</a></div>
{about}
<form method="post" action="/vuuut/permissions/" id="permissions-form">
<input type="hidden" name="role" value="{role_value}">
<div class="pm-savebar"><span class="ic tint-blue">{lock}</span><div class="pm-savebar-text"><b>Editing {role}</b><span>Changes apply to everyone holding it, the next time they load a page.</span></div>
<div class="pm-savebar-actions"><button class="btn tonal" type="submit" name="action" value="reset" title="Back to the defaults for {reset_to}" data-confirm="Reset {role}|Every choice on this tab goes back to the default for {reset_to}.">{undo} Reset to defaults</button>
<button class="btn" type="submit">{check} Save</button></div></div>
{content}
{tools}
{settings}
</form>"#,
        nav = nav("roles"),
        check = svg("check"),
        undo = svg("history"),
        lock = svg("lock"),
        add = svg("add"),
        banner = flash_banner(&q),
        tabs = tabs,
        about = about,
        role = esc(&role),
        role_value = esc(&key),
        reset_to = esc(match &selected {
            Selected::BuiltIn(r) => r.as_str(),
            Selected::Custom(c) => c.base.as_str(),
        }),
        content = content,
        tools = family_card(Family::Tool, "Tools", &grants.tools, 3),
        settings = family_card(Family::Settings, "Settings", &grants.settings, 4),
    );
    page_for_role(actor.role, "Roles", "permissions", Some(&actor.user), &body, true).into_response()
}

/// The tabs of Staffs, Roles & Permissions. The permission screens are the
/// Owner's alone, so anyone else sees no tab bar at all — a bar with one
/// tab is not navigation.
pub(crate) fn tabs(active: &str, owner: bool) -> String {
    if !owner {
        return String::new();
    }
    let tab = |k: &str, icon: &str, label: &str, href: &str| {
        let on = k == active;
        format!(
            r#"<a class="tt-tab{on}" href="{href}"{current}>{ic}<span>{label}</span></a>"#,
            on = if on { " on" } else { "" },
            current = if on { r#" aria-current="page""# } else { "" },
            ic = svg(icon),
        )
    };
    format!(
        r#"<nav class="tool-tabs rise" style="--i:1" aria-label="Staffs">{}{}{}{}{}{}</nav>"#,
        tab("people", "group", "People", "/vuuut/staffs/"),
        tab("roles", "lock", "Roles", "/vuuut/permissions/"),
        tab("users", "person", "Access by person", "/vuuut/permissions/users/"),
        tab("compare", "table", "Compare", "/vuuut/permissions/compare/"),
        tab("activity", "history", "Activity", "/vuuut/permissions/activity/"),
        tab("backup", "archive", "Backup", "/vuuut/permissions/backup/"),
    )
}

/// The header and tabs every permission screen carries.
pub(crate) fn nav(active: &str) -> String {
    format!("{}{}", crate::settings_head("staff", None, ""), tabs(active, true))
}

/// Rebuild one role's grants from the editor form, from the catalogue rather
/// than from the submitted names, so a posted key nobody offered cannot
/// enter the stored object.
fn grants_from_form(form: &HashMap<String, String>, mut grants: Grants) -> Grants {
    for (family, prefix) in [(Family::Tool, "tools"), (Family::Settings, "settings")] {
        let mut rebuilt = Rules {
            default: form
                .get(&format!("{prefix}:{}", rules::DEFAULT_KEY))
                .map(|v| Access::from_name(v))
                .unwrap_or(Access::None),
            by_key: BTreeMap::new(),
        };
        for entry in entries(family) {
            if let Some(value) = form.get(&format!("{prefix}:{}", entry.key)) {
                rebuilt.set(&entry.key, Access::from_name(value));
            }
        }
        match family {
            Family::Tool => grants.tools = rebuilt,
            Family::Settings => grants.settings = rebuilt,
        }
    }
    if let Some(v) = form.get("posts") {
        grants.posts = Content::from_name(v);
    }
    if let Some(v) = form.get("pages") {
        grants.pages = Content::from_name(v);
    }
    if let Some(v) = form.get("tags") {
        grants.tags = Tags::from_name(v);
    }
    grants
}

/// How many answers differ between two sets of grants — for the log.
pub(crate) fn changes_between(a: &Grants, b: &Grants) -> usize {
    let mut n = usize::from(a.posts != b.posts) + usize::from(a.pages != b.pages) + usize::from(a.tags != b.tags);
    for family in [Family::Tool, Family::Settings] {
        let (ra, rb) = (family_rules(a, family), family_rules(b, family));
        n += usize::from(ra.default != rb.default);
        n += entries(family).iter().filter(|e| ra.access(&e.key) != rb.access(&e.key)).count();
    }
    n
}

pub(crate) async fn permissions_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, true).await {
        Ok(a) => a,
        Err(response) => return response,
    };
    let custom = vuuut_db::repos::staff_roles::roles(&state.db).await;
    let wanted = form.get("role").map(|r| r.trim()).unwrap_or("");
    let reset = form.get("action").map(String::as_str) == Some("reset");
    let who = actor.user.name.clone().unwrap_or_default();

    // A custom role.
    if let Some(c) = custom.iter().find(|c| c.slug == wanted) {
        let next = if reset { rules::defaults(&c.base) } else { grants_from_form(&form, c.grants.clone()) };
        let n = changes_between(&c.grants, &next);
        return match vuuut_db::repos::staff_roles::set_grants(&state.db, &c.slug, &next).await {
            Ok(()) => {
                vuuut_db::repos::staff_roles::log(
                    &state.db,
                    &actor.user.id,
                    &who,
                    if reset { "role.reset" } else { "role.grants" },
                    &c.name,
                    &format!("{n} answers changed"),
                )
                .await;
                fire_site_changed(&state);
                flash_for(
                    &c.slug,
                    "ok",
                    &if reset {
                        format!("Put {} back to {}'s defaults.", c.name, c.base)
                    } else {
                        format!("Saved {} — {}.", c.name, countable(n as i64, "change"))
                    },
                )
            }
            Err(_) => flash_for(&c.slug, "error", "That could not be saved."),
        };
    }
    // A built-in role — checked against the list rather than trusted.
    let Some(role) = rules::EDITABLE_ROLES.iter().find(|r| **r == wanted).map(|r| r.to_string()) else {
        return flash("error", "That is not a role this screen can set.");
    };
    let mut all = all_grants(&state);
    let before = all.get(&role).cloned().unwrap_or_else(|| rules::defaults(&role));
    let next = if reset { rules::defaults(&role) } else { grants_from_form(&form, before.clone()) };
    let n = changes_between(&before, &next);
    all.insert(role.clone(), next);
    match state.settings.set(&state.db, rules::SETTING_KEY, &rules::write(&all)).await {
        Ok(()) => {
            vuuut_db::repos::staff_roles::log(
                &state.db,
                &actor.user.id,
                &who,
                if reset { "role.reset" } else { "role.grants" },
                &role,
                &format!("{n} answers changed"),
            )
            .await;
            fire_site_changed(&state);
            flash_for(
                &role,
                "ok",
                &if reset {
                    format!("Put {role} back to the default access.")
                } else {
                    format!("Saved what {role}s may reach.")
                },
            )
        }
        Err(e) => {
            tracing::error!("permissions save failed: {e}");
            flash_for(&role, "error", "That could not be saved.")
        }
    }
}

fn flash(kind: &str, message: &str) -> Response {
    flash_for(rules::EDITABLE_ROLES[0], kind, message)
}

pub(crate) fn flash_for(role: &str, kind: &str, message: &str) -> Response {
    let query =
        form_urlencoded::Serializer::new(String::new()).append_pair("role", role).append_pair(kind, message).finish();
    Redirect::to(&format!("/vuuut/permissions/?{query}")).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tool_settings_keep_their_own_grants() {
        let mut grants = rules::defaults("Administrator");
        grants.settings.set("seo", Access::None);
        for path in ["/vuuut/seo/settings/", "/vuuut/settings/seo/"] {
            let resource = resource_for_path(path).unwrap();
            assert_eq!(resource, Resource::One(Family::Settings, "seo".into()));
            assert_eq!(access_to(&grants, &resource), Access::None);
        }
        // SEO became a settings group on 2026-12-10: its report screens
        // answer to the same grant as its settings page.
        for path in ["/vuuut/seo/", "/vuuut/seo/content/"] {
            let resource = resource_for_path(path).unwrap();
            assert_eq!(resource, Resource::One(Family::Settings, "seo".into()), "{path}");
            assert_eq!(access_to(&grants, &resource), Access::None, "{path}");
        }
        // Security and Languages answer to their settings grants across every
        // screen they own, the report screens included.
        assert_eq!(
            resource_for_path("/vuuut/security/settings/"),
            Some(Resource::One(Family::Settings, "security".into()))
        );
        assert_eq!(
            resource_for_path("/vuuut/security/firewall/"),
            Some(Resource::One(Family::Settings, "security".into()))
        );
        assert_eq!(
            resource_for_path("/vuuut/security/sessions/"),
            Some(Resource::One(Family::Settings, "security".into()))
        );
        assert_eq!(resource_for_path("/vuuut/languages/"), Some(Resource::One(Family::Settings, "languages".into())));
        // One settings grant withdrawn covers the settings page and the
        // screens it reaches.
        let mut grants = rules::defaults("Administrator");
        grants.settings.set("security", Access::None);
        for path in
            ["/vuuut/security/settings/", "/vuuut/security/", "/vuuut/security/sessions/", "/vuuut/security/firewall/"]
        {
            let resource = resource_for_path(path).unwrap();
            assert_eq!(resource, Resource::One(Family::Settings, "security".into()), "{path}");
            assert_eq!(access_to(&grants, &resource), Access::None, "{path}");
        }
    }

    #[test]
    fn the_hubs_are_their_own_resource() {
        assert_eq!(resource_for_path("/vuuut/settings/"), Some(Resource::Hub(Family::Settings)));
        assert_eq!(
            resource_for_path("/vuuut/modules/"),
            Some(Resource::Hub(Family::Tool)),
            "the old hub address is the Tools hub"
        );
        assert_eq!(resource_for_path("/vuuut/tools/"), Some(Resource::Hub(Family::Tool)));
    }

    #[test]
    fn the_nested_path_is_accepted_with_or_without_the_prefix() {
        assert_eq!(resource_for_path("/settings/general/"), Some(Resource::One(Family::Settings, "general".into())));
        assert_eq!(resource_for_path("/vuuut/general/"), Some(Resource::One(Family::Settings, "general".into())));
    }

    #[test]
    fn an_adopted_screen_belongs_to_the_module_that_adopted_it() {
        // Memberships owns /vuuut/members/ without having moved it.
        // Both are settings groups since 2026-12-10.
        assert_eq!(resource_for_path("/vuuut/members/"), Some(Resource::One(Family::Settings, "memberships".into())));
        assert_eq!(
            resource_for_path("/vuuut/analytics/click/"),
            Some(Resource::One(Family::Settings, "analytics".into()))
        );
    }

    #[test]
    fn content_and_sign_in_paths_are_left_alone() {
        // Everything the catalogue does not name keeps the checks it had.
        for path in [
            "/vuuut/posts/",
            "/vuuut/pages/",
            "/vuuut/tags/",
            "/vuuut/dashboard/",
            "/vuuut/signin/",
            "/vuuut/assets/1.8.35/admin.css",
            "/vuuut/permissions/",
        ] {
            assert_eq!(resource_for_path(path), None, "{path} should not be catalogued");
        }
    }

    #[test]
    fn a_hub_opens_for_the_one_row_a_role_can_reach() {
        let mut grants = rules::defaults("Editor");
        assert_eq!(access_to(&grants, &Resource::Hub(Family::Tool)), Access::None);
        grants.tools.set("ads", Access::View);
        assert_eq!(access_to(&grants, &Resource::Hub(Family::Tool)), Access::View);
        assert_eq!(
            access_to(&grants, &Resource::One(Family::Tool, "forms".into())),
            Access::None,
            "the hub opening does not open every row in it"
        );
    }

    #[test]
    fn the_permissions_screen_itself_is_never_grantable() {
        // It is a Modules card, but granting it would let a role grant itself
        // everything else, and denying it could lock the Owner out.
        assert_eq!(resource_for_path("/vuuut/permissions/"), None);
        assert!(
            !entries(Family::Tool).iter().any(|e| e.key == "permissions"),
            "the permissions matrix must not list itself"
        );
    }

    #[test]
    fn merged_tools_keep_their_old_addresses_under_the_new_grant() {
        for (path, key) in
            [("/automations/new/", "crm"), ("/migrations/import/", "backups"), ("/crm/automations/", "crm")]
        {
            assert_eq!(resource_for_path(path), Some(Resource::One(Family::Tool, key.into())), "{path}");
        }
        // Growth joined Social, which is a settings group since 2026-12-10.
        for path in ["/growth/recommendations/new/", "/social/explore/"] {
            assert_eq!(resource_for_path(path), Some(Resource::One(Family::Settings, "social".into())), "{path}");
        }
        // the merged Staffs tool does not swallow the Owner-only screens
        assert_eq!(resource_for_path("/permissions/users/"), None);
    }

    #[test]
    fn every_tool_sits_in_a_category_and_every_preset_names_real_tools() {
        for t in crate::tools::TOOLS.iter().filter(|t| !UNGRANTABLE.contains(&t.key)) {
            assert!(TOOL_CATEGORIES.iter().any(|(_, _, keys)| keys.contains(&t.key)), "{} has no category", t.key);
        }
        for (_, _, keys) in TOOL_CATEGORIES {
            for k in *keys {
                assert!(crate::tools::TOOLS.iter().any(|t| t.key == *k), "category names unknown tool {k}");
            }
        }
        for (key, _, base, color, _, tools) in PRESETS {
            assert!(rules::EDITABLE_ROLES.contains(base), "{key}");
            assert!(rules::ROLE_COLORS.contains(color), "{key}");
            for (tool, _) in tools.iter() {
                assert!(
                    crate::tools::TOOLS.iter().any(|t| t.key == *tool)
                        || crate::settings::SETTINGS_GROUPS.iter().any(|g| g.slug == *tool),
                    "{key} names unknown tool or settings group {tool}"
                );
            }
        }
    }

    #[test]
    fn every_module_card_and_tool_is_grantable() {
        // A card whose path the catalogue does not know would be reachable by
        // anybody, because the middleware would never ask about it.
        for t in crate::tools::TOOLS {
            let path = t.href.trim_start_matches("/vuuut");
            if UNGRANTABLE.contains(&t.key) {
                continue;
            }
            assert!(
                matches!(resource_for_path(path), Some(Resource::One(Family::Tool, _))),
                "tool path {} is not catalogued",
                t.href
            );
        }
        for g in crate::settings::SETTINGS_GROUPS {
            let path = g.path();
            assert!(
                matches!(resource_for_path(&path), Some(Resource::One(Family::Settings, _))),
                "settings path {path} is not catalogued"
            );
        }
    }
}
