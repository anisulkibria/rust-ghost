//! The navigation every app shares, and the one every tool shares.
//!
//! An app is a small admin of its own, so it carries a bar of its own: which
//! app this is, whether it is on the site, and every section it has, on every
//! one of its screens — the lists, the editors and the settings alike. One
//! component draws it for all of them; an app only lists its sections in
//! [`items`]. A tool's bar comes from the same place ([`tool_items`]) and
//! works the same way, but is drawn as one slim line rather than a card with
//! two storeys, so a glance says which of the two you are in; a settings page
//! with several screens ([`settings_items`]) has the same line, marked its own
//! way. The bar is worked out by [`scope`] before the handler runs and
//! placed by `shell::page_for`, so a screen cannot forget it.
//!
//! **Shared screens.** Calendars, enquiries, reviews and reports are one tool
//! each, over data several apps put there. Opened from an app they used to
//! leave it. [`mount`] serves the same handlers again under the app's own
//! address, already filtered to that app: `/vuuut/booking/calendar/` is the
//! one calendar, showing bookings, with Booking's bar over it. The tool's
//! addresses in what it answers are rewritten to the mounted ones (the way
//! `apply_base_path` does for a site in a folder), so every link, form and
//! redirect stays inside the app without the handler knowing.

use super::*;
use axum::body::Body;
use axum::extract::Request;
use axum::middleware::Next;

/// One section of an app.
pub(crate) struct Item {
    pub label: String,
    pub href: &'static str,
    pub icon: &'static str,
    /// Things waiting in it.
    pub badge: i64,
}

/// What the shell and the page heads need to know about the app being served.
#[derive(Clone, Default)]
struct Current {
    /// The bar, drawn.
    html: String,
    /// The section this address is in.
    section: String,
    /// The app's front page.
    home: bool,
    /// The address is a section itself, not a screen inside one.
    exact: bool,
    /// Where that section is.
    href: &'static str,
}

/// Where the screen being served is under its bar.
pub(crate) struct Place {
    pub section: String,
    pub href: &'static str,
    pub home: bool,
    pub exact: bool,
}

/// A shared screen being served inside an app.
#[derive(Clone, Copy)]
pub(crate) struct Mount {
    /// Where it is in the app.
    pub root: &'static str,
    /// The tool's own address, and the page of it the root shows.
    tool: &'static str,
    front: &'static str,
    /// What the app looks at there, as query parameters.
    fixed: &'static [(&'static str, &'static str)],
    /// Parameters the page starts with, which the reader may change.
    start: &'static [(&'static str, &'static str)],
}

tokio::task_local! {
    static CURRENT: Current;
    static MOUNTED: Mount;
}

/// The bar for the app being served, or nothing outside an app.
pub(crate) fn bar() -> String {
    CURRENT.try_with(|c| c.html.clone()).unwrap_or_default()
}

/// The section being served: its name, and whether it is the app's front page.
pub(crate) fn section() -> Option<(String, bool)> {
    CURRENT.try_with(|c| (c.section.clone(), c.home)).ok().filter(|(s, _)| !s.is_empty())
}

/// Where this screen is under its bar, or `None` when it has no bar.
pub(crate) fn place() -> Option<Place> {
    CURRENT
        .try_with(|c| Place { section: c.section.clone(), href: c.href, home: c.home, exact: c.exact })
        .ok()
        .filter(|p| !p.section.is_empty())
}

/// A screen's heading, escaped: its section's name under a bar, `name`
/// without one.
pub(crate) fn title(name: &str) -> String {
    esc(&place().map_or_else(|| name.to_string(), |p| p.section))
}

/// Whether the screen being served is one the bar links to, which needs no
/// way back of its own.
pub(crate) fn at_section() -> bool {
    CURRENT.try_with(|c| c.exact).unwrap_or(false)
}

/// The shared screen being served inside an app, if this is one. Its choices
/// between apps have nothing to offer there and are left out.
pub(crate) fn mounted() -> Option<Mount> {
    MOUNTED.try_with(|m| *m).ok()
}

/// Whether this is the front page of a mounted screen, which needs no way
/// back: the bar is over it.
pub(crate) fn at_mount_root() -> bool {
    let path = crate::REQUEST_PATH.try_with(|p| p.clone()).unwrap_or_default();
    mounted().is_some_and(|m| m.root.strip_prefix("/vuuut") == Some(path.as_str()))
}

// ---------------------------------------------------------------------------
// the sections
// ---------------------------------------------------------------------------

/// `counting` is off when only the names are wanted; the badges are then 0.
async fn items(state: &AppState, key: &str, admin: bool, counting: bool) -> Vec<Item> {
    let count = |sql: &'static str| async move {
        match counting {
            true => sqlx::query_scalar::<_, i64>(sql).fetch_one(&state.db).await.unwrap_or(0),
            false => 0,
        }
    };
    let item = |label: &str, href: &'static str, icon: &'static str, badge: i64| Item {
        label: label.to_string(),
        href,
        icon,
        badge,
    };
    let mut out = Vec::new();
    match key {
        "booking" => {
            let pending = count("SELECT COUNT(*) FROM booking_bookings WHERE status = 'pending'").await;
            out.push(item("Overview", "/vuuut/booking/", "dashboard", 0));
            out.push(item("Calendar", "/vuuut/booking/calendar/", "calendar", 0));
            out.push(item("Bookings", "/vuuut/booking/bookings/", "event", pending));
            out.push(item("Services", "/vuuut/booking/services/", "list", 0));
            out.push(item("Staff", "/vuuut/booking/staff/", "badge", 0));
            out.push(item("Time off", "/vuuut/booking/time-off/", "block", 0));
            out.push(item("Customers", "/vuuut/booking/customers/", "group", 0));
        }
        "communities" => {
            let pending = count("SELECT COUNT(*) FROM community_posts WHERE status = 'pending'").await;
            let reports =
                count("SELECT COUNT(*) FROM network_reports WHERE app = 'community' AND status = 'open'").await;
            out.push(item("Overview", "/vuuut/networks/", "dashboard", 0));
            out.push(item("Activity", "/vuuut/networks/activity/", "comment", pending));
            out.push(item("Members", "/vuuut/networks/members/", "group", 0));
            out.push(item("Groups", "/vuuut/networks/groups/", "forum", 0));
            out.push(item("Reports", "/vuuut/networks/reports/", "flag", reports));
        }
        "directories" => {
            let pending = count("SELECT COUNT(*) FROM directory_listings WHERE status = 'pending'").await;
            out.push(item("Overview", "/vuuut/directories/", "dashboard", 0));
            out.push(item("Listings", "/vuuut/directories/listings/", "list", pending));
            if admin {
                out.push(item("Categories", "/vuuut/directories/categories/", "folder", 0));
            }
        }
        "ecom" => {
            let to_ship =
                count("SELECT COUNT(*) FROM ecom_orders WHERE status = 'open' AND fulfillment_status = 'unfulfilled'")
                    .await;
            out.push(item("Overview", "/vuuut/ecom/", "dashboard", 0));
            out.push(item("Orders", "/vuuut/ecom/orders/", "receipt", to_ship));
            out.push(item("Products", "/vuuut/ecom/products/", "sell", 0));
            out.push(item("Collections", "/vuuut/ecom/collections/", "folder", 0));
            out.push(item("Inventory", "/vuuut/ecom/inventory/", "box", 0));
            out.push(item("Customers", "/vuuut/ecom/customers/", "group", 0));
            if admin {
                out.push(item("Discounts", "/vuuut/ecom/discounts/", "percent", 0));
            }
            out.push(item("Analytics", "/vuuut/ecom/analytics/", "chart", 0));
        }
        "events" => {
            let pending = count("SELECT COUNT(*) FROM event_registrations WHERE status = 'pending'").await;
            out.push(item("Overview", "/vuuut/events/", "dashboard", 0));
            out.push(item("Calendar", "/vuuut/events/calendar/", "calendar", 0));
            out.push(item("Events", "/vuuut/events/all/", "event", 0));
            out.push(item("Registrations", "/vuuut/events/registrations/", "ticket", pending));
            out.push(item("Venues", "/vuuut/events/venues/", "place", 0));
        }
        "forums" => {
            let pending = count("SELECT COUNT(*) FROM forum_posts WHERE status = 'pending'").await;
            let reports = count("SELECT COUNT(*) FROM network_reports WHERE app = 'forums' AND status = 'open'").await;
            out.push(item("Overview", "/vuuut/forums/", "dashboard", 0));
            out.push(item("Structure", "/vuuut/forums/boards/", "folder", 0));
            out.push(item("Topics", "/vuuut/forums/topics/", "forum", 0));
            out.push(item("Queue", "/vuuut/forums/queue/", "history", pending));
            out.push(item("Reports", "/vuuut/forums/reports/", "flag", reports));
            out.push(item("Members", "/vuuut/forums/members/", "group", 0));
        }
        "ims" => {
            let new_apps = if counting {
                vuuut_db::repos::ims::application_counts(&state.db).await.get("new").copied().unwrap_or(0)
            } else {
                0
            };
            let terms = vuuut_api::ims::settings(state).terms();
            out.push(item("Overview", "/vuuut/ims/", "dashboard", 0));
            out.push(item("Admissions", "/vuuut/ims/admissions/", "form", new_apps));
            out.push(item(terms.students, "/vuuut/ims/students/", "group", 0));
            out.push(item(terms.staff_plural, "/vuuut/ims/staff/", "badge", 0));
            if admin {
                out.push(item("Academics", "/vuuut/ims/academics/", "school", 0));
            }
            out.push(item("Timetable", "/vuuut/ims/timetable/", "table", 0));
            out.push(item("Attendance", "/vuuut/ims/attendance/", "checkin", 0));
            out.push(item("Exams & results", "/vuuut/ims/exams/", "notes", 0));
            out.push(item("Fees", "/vuuut/ims/fees/", "receipt", 0));
            out.push(item("Calendar", "/vuuut/ims/calendar/", "calendar", 0));
        }
        "docs" => {
            // The bar's link to the site is drawn from what this reads.
            vuuut_api::docs::spaces(state).await;
            let said = if counting { vuuut_db::repos::docs::feedback_count(&state.db).await } else { 0 };
            out.push(item("Overview", "/vuuut/docs/", "dashboard", 0));
            out.push(item("Documentation", "/vuuut/docs/documentation/", "book", 0));
            out.push(item("Helpdesk", "/vuuut/docs/helpdesk/", "support", 0));
            out.push(item("Updates", "/vuuut/docs/updates/", "history", 0));
            out.push(item("Feedback", "/vuuut/docs/feedback/", "comment", said));
            out.push(item("Searches", "/vuuut/docs/searches/", "search", 0));
            if admin {
                out.push(item("Spaces", "/vuuut/docs/spaces/", "folder", 0));
            }
        }
        "jobs" => {
            let new_apps = if counting {
                vuuut_db::repos::jobs::application_counts(&state.db, None).await.get("new").copied().unwrap_or(0)
            } else {
                0
            };
            let pending = if counting {
                vuuut_db::repos::jobs::counts(&state.db).await.get("status:pending").copied().unwrap_or(0)
            } else {
                0
            };
            out.push(item("Overview", "/vuuut/jobs/", "dashboard", 0));
            out.push(item("Jobs", "/vuuut/jobs/listings/", "work", pending));
            out.push(item("Applications", "/vuuut/jobs/applications/", "inbox", new_apps));
            out.push(item("Companies", "/vuuut/jobs/companies/", "house", 0));
            out.push(item("Alerts", "/vuuut/jobs/alerts/", "mail", 0));
            if admin {
                out.push(item("Categories", "/vuuut/jobs/categories/", "folder", 0));
            }
        }
        "lms" => {
            let waiting = if counting { vuuut_db::repos::lms::waiting_submissions(&state.db).await } else { 0 };
            out.push(item("Overview", "/vuuut/lms/", "dashboard", 0));
            out.push(item("Courses", "/vuuut/lms/courses/", "school", 0));
            out.push(item("Students", "/vuuut/lms/students/", "group", 0));
            out.push(item("Grading", "/vuuut/lms/grading/", "check", waiting));
            out.push(item("Reviews", "/vuuut/lms/reviews/", "star", 0));
            if admin {
                out.push(item("Categories", "/vuuut/lms/categories/", "folder", 0));
            }
        }
        "podcast" => {
            let new_requests = if counting { vuuut_db::repos::podcast::new_requests(&state.db).await } else { 0 };
            out.push(item("Overview", "/vuuut/podcast/", "dashboard", 0));
            out.push(item("Episodes", "/vuuut/podcast/episodes/", "play", 0));
            out.push(item("Shows", "/vuuut/podcast/shows/", "mic", 0));
            out.push(item("Hosts & guests", "/vuuut/podcast/people/", "group", 0));
            out.push(item("Sponsors", "/vuuut/podcast/sponsors/", "handshake", 0));
            out.push(item("Inbox", "/vuuut/podcast/inbox/", "inbox", new_requests));
            out.push(item("Reviews", "/vuuut/podcast/reviews/", "star", 0));
            out.push(item("Analytics", "/vuuut/podcast/analytics/", "chart", 0));
        }
        "portfolio" => {
            let new_enquiries = if counting {
                vuuut_db::repos::portfolio::enquiry_counts(&state.db).await.get("new").copied().unwrap_or(0)
            } else {
                0
            };
            let studio = vuuut_api::portfolio::settings(state).studio();
            out.push(item("Overview", "/vuuut/portfolio/", "dashboard", 0));
            out.push(item("Projects", "/vuuut/portfolio/projects/", "work", 0));
            out.push(item("Services", "/vuuut/portfolio/services/", "list", 0));
            out.push(item("Disciplines", "/vuuut/portfolio/disciplines/", "folder", 0));
            out.push(item("Clients", "/vuuut/portfolio/clients/", "handshake", 0));
            out.push(item("Testimonials", "/vuuut/portfolio/testimonials/", "star", 0));
            let team = item(if studio { "Team" } else { "Collaborators" }, "/vuuut/portfolio/team/", "group", 0);
            let resume = item(if studio { "Awards & press" } else { "Résumé" }, "/vuuut/portfolio/resume/", "badge", 0);
            out.extend(if studio { [team, resume] } else { [resume, team] });
            out.push(item("Enquiries", "/vuuut/portfolio/inbox/", "inbox", new_enquiries));
        }
        "properties" => {
            let new_enquiries = if counting {
                vuuut_db::repos::properties::enquiry_counts(&state.db).await.get("new").copied().unwrap_or(0)
            } else {
                0
            };
            out.push(item("Overview", "/vuuut/properties/", "dashboard", 0));
            out.push(item("Properties", "/vuuut/properties/listings/", "house", 0));
            out.push(item("Enquiries", "/vuuut/properties/inbox/", "inbox", new_enquiries));
            out.push(item("Agents", "/vuuut/properties/agents/", "badge", 0));
            if admin {
                out.push(item("IDX & MLS", "/vuuut/properties/idx/", "repeat", 0));
                out.push(item("Types", "/vuuut/properties/types/", "folder", 0));
            }
        }
        _ => {}
    }
    if admin && !out.is_empty() {
        let href = crate::tools::APP_SETTINGS.iter().find(|(app, _)| *app == key).map_or("", |(_, href)| *href);
        out.push(item("Settings", href, "settings", 0));
    }
    out
}

/// The sections of a tool. The first is its front page.
async fn tool_items(state: &AppState, key: &str, actor: &Actor, counting: bool) -> Vec<Item> {
    let count = |sql: &'static str| async move {
        match counting {
            true => sqlx::query_scalar::<_, i64>(sql).fetch_one(&state.db).await.unwrap_or(0),
            false => 0,
        }
    };
    let admin = actor.role.is_admin();
    let mut out: Vec<Item> = Vec::new();
    let mut add = |label: &str, href: &'static str, badge: i64| {
        out.push(Item { label: label.to_string(), href, icon: "", badge });
    };
    match key {
        "ads" => {
            add("Overview", "/vuuut/ads/", 0);
            add("Ads", "/vuuut/ads/list/", 0);
            add("Advertisers", "/vuuut/ads/advertisers/", 0);
            add("Settings", "/vuuut/ads/settings/", 0);
        }
        "affiliates" => {
            let people =
                if counting { vuuut_db::repos::affiliates::counts(&state.db).await } else { Default::default() };
            let referrals = if counting {
                vuuut_db::repos::affiliates::referral_counts(&state.db).await
            } else {
                Default::default()
            };
            add("Overview", "/vuuut/affiliates/", 0);
            add("Affiliates", "/vuuut/affiliates/list/", people.get("pending").copied().unwrap_or(0));
            add("Referrals", "/vuuut/affiliates/referrals/", referrals.get("pending").copied().unwrap_or(0));
            add("Payouts", "/vuuut/affiliates/payouts/", 0);
            add("Visits", "/vuuut/affiliates/visits/", 0);
            add("Creatives", "/vuuut/affiliates/creatives/", 0);
            add("Links", "/vuuut/affiliates/links/", 0);
            if admin {
                add("Settings", "/vuuut/affiliates/settings/", 0);
            }
        }
        "announcement" => {
            add("Announcements", "/vuuut/announcement/", 0);
            add("New announcement", "/vuuut/announcement/new/", 0);
        }
        "backups" => {
            let running = crate::settings::backups::migrating();
            add("Backups", "/vuuut/backups/", 0);
            add(if running { "Migrating now…" } else { "Migrate a site" }, "/vuuut/backups/migrate/", 0);
            add("Import a file", "/vuuut/backups/import/", 0);
            add("Export", "/vuuut/backups/exports/", 0);
        }
        "calendars" => {
            add("Calendars", "/vuuut/calendars/", 0);
            add("All dates", "/vuuut/calendars/all/", 0);
        }
        "comments" => {
            add("Moderation", "/vuuut/comments/", 0);
            add("Settings", "/vuuut/comments/settings/", 0);
        }
        "crm" => {
            let (_, overdue, today) = if counting {
                vuuut_db::repos::crm::task_counts(&state.db, Some(&actor.user.id)).await
            } else {
                Default::default()
            };
            add("Overview", "/vuuut/crm/", 0);
            add("Contacts", "/vuuut/crm/contacts/", 0);
            add("Companies", "/vuuut/crm/companies/", 0);
            add("Deals", "/vuuut/crm/deals/", 0);
            add("Tasks", "/vuuut/crm/tasks/", overdue + today);
            add("Segments", "/vuuut/crm/segments/", 0);
            add("Automations", "/vuuut/crm/automations/", 0);
            if admin {
                add("Settings", "/vuuut/crm/settings/", 0);
            }
        }
        "fields" => {
            add("Field groups", "/vuuut/fields/", 0);
            add("New group", "/vuuut/fields/new/", 0);
        }
        "dummies" => add("Samples", "/vuuut/demos/", 0),
        "enquiries" => add("Inbox", "/vuuut/enquiries/", 0),
        "forms" => {
            let new = count("SELECT COUNT(*) FROM form_responses WHERE status = 'new'").await;
            add("Forms", "/vuuut/forms/", 0);
            add("Responses", "/vuuut/forms/responses/", new);
            if admin {
                add("Settings", "/vuuut/forms/settings/", 0);
            }
        }
        "support" => {
            let unread = if counting {
                vuuut_db::repos::support::counts(&state.db, &actor.user.id).await.unread
            } else {
                Default::default()
            };
            add("Overview", "/vuuut/support/", 0);
            add("Inbox", "/vuuut/support/inbox/", unread);
            add("Canned replies", "/vuuut/support/canned/", 0);
            add("Help articles", "/vuuut/support/articles/", 0);
            if admin {
                add("Settings", "/vuuut/support/settings/", 0);
            }
        }
        "maintenance" => add("Mode & designs", "/vuuut/maintenance/", 0),
        "maps" => {
            add("Maps", "/vuuut/maps/", 0);
            add("Defaults", "/vuuut/maps/settings/", 0);
        }
        "media" => {
            add("Library", "/vuuut/media/", 0);
            if admin {
                add("Settings", "/vuuut/media/settings/", 0);
            }
        }
        "moderation" => add("Reports", "/vuuut/moderation/", 0),
        "navigations" => {
            add("Menus", "/vuuut/navigations/", 0);
            add("Mega menus", "/vuuut/navigations/mega/", 0);
            add("Extra menus", "/vuuut/navigations/extra/", 0);
        }
        "notices" => {
            add("Notices", "/vuuut/notices/", 0);
            add("Categories", "/vuuut/notices/categories/", 0);
            if admin {
                add("Boards", "/vuuut/notices/boards/", 0);
            }
        }
        "builder" => {
            add("Overview", "/vuuut/builder/", 0);
            add("Theme Builder", "/vuuut/builder/theme/", 0);
            add("Templates", "/vuuut/builder/templates/", 0);
            add("Settings", "/vuuut/builder/settings/", 0);
        }
        "polls" => {
            add("Polls", "/vuuut/polls/", 0);
            add("New poll", "/vuuut/polls/new/", 0);
        }
        "popups" => {
            add("Popups", "/vuuut/popups/", 0);
            add("Leads", "/vuuut/popups/leads/", 0);
            if admin {
                add("Settings", "/vuuut/popups/settings/", 0);
            }
        }
        "reviews" => {
            add("Reviews", "/vuuut/reviews/", 0);
            add("Settings", "/vuuut/reviews/settings/", 0);
        }
        "routes" => {
            add("Routes", "/vuuut/routes/", 0);
            add("Redirects", "/vuuut/routes/redirects/", 0);
        }
        "sliders" => {
            add("Sliders", "/vuuut/sliders/", 0);
            add("New slider", "/vuuut/sliders/new/", 0);
        }
        "tables" => {
            add("Tables", "/vuuut/tables/", 0);
            add("New table", "/vuuut/tables/new/", 0);
        }
        "people" => {
            add("People", "/vuuut/people/", 0);
            add("New person", "/vuuut/people/new/", 0);
        }
        "workflows" => {
            add("Board", "/vuuut/workflows/", 0);
            add("Calendar", "/vuuut/workflows/calendar/", 0);
            if actor.role.is_admin() || actor.role == Role::Editor {
                add("Settings", "/vuuut/workflows/settings/", 0);
            }
        }
        _ => {}
    }
    out
}

/// The settings pages with screens of their own, and what is under each one's
/// address. A page not here is a single screen and needs no bar.
const SETTINGS_BARS: &[(&str, &[&str])] = &[
    ("analytics", &["/analytics/"]),
    ("caching", &["/caching/"]),
    ("cookies", &["/cookies/"]),
    ("history", &["/history/"]),
    ("languages", &["/languages/"]),
    ("memberships", &["/memberships/", "/members/"]),
    ("newsletters", &["/newsletters/"]),
    ("search", &["/search/"]),
    ("security", &["/security/"]),
    ("seo", &["/seo/"]),
    ("social", &["/sharing/"]),
    ("staff", &["/staffs/", "/permissions/"]),
];

/// The screens of a settings page.
fn settings_items(slug: &str, actor: &Actor) -> Vec<Item> {
    let admin = actor.role.is_admin();
    let list: &[(&str, &'static str, bool)] = match slug {
        "analytics" => &[
            ("Reports", "/vuuut/analytics/", true),
            ("Vuuut Click", "/vuuut/analytics/click/", admin),
            ("Settings", "/vuuut/analytics/settings/", true),
        ],
        "caching" => &[
            ("Overview", "/vuuut/caching/", true),
            ("Cached pages", "/vuuut/caching/pages/", true),
            ("Settings", "/vuuut/caching/settings/", true),
        ],
        "cookies" => &[
            ("Overview", "/vuuut/cookies/", true),
            ("Cookies", "/vuuut/cookies/declarations/", true),
            ("Consent log", "/vuuut/cookies/log/", true),
            ("Settings", "/vuuut/cookies/settings/", true),
        ],
        "history" => &[("Activity", "/vuuut/history/", true), ("Settings", "/vuuut/history/settings/", true)],
        "languages" => &[("Coverage", "/vuuut/languages/", true), ("Settings", "/vuuut/languages/settings/", true)],
        "memberships" => &[
            ("Overview", "/vuuut/memberships/", true),
            ("Members", "/vuuut/members/", admin),
            ("Tiers", "/vuuut/memberships/tiers/", true),
            ("Offers", "/vuuut/memberships/offers/", true),
            ("Checkout", "/vuuut/memberships/settings/checkout/", true),
            ("Settings", "/vuuut/memberships/settings/", true),
        ],
        "newsletters" => &[
            ("Overview", "/vuuut/newsletters/", true),
            ("Editions", "/vuuut/newsletters/editions/", true),
            ("Settings", "/vuuut/newsletters/settings/", true),
        ],
        "search" => &[
            ("Settings", "/vuuut/search/", true),
            ("Try it", "/vuuut/search/try/", true),
            ("Insights", "/vuuut/search/insights/", true),
        ],
        "security" => &[
            ("Overview", "/vuuut/security/", true),
            ("Sessions & lockouts", "/vuuut/security/sessions/", true),
            ("Firewall", "/vuuut/security/firewall/", true),
            ("Settings", "/vuuut/security/settings/", true),
        ],
        "seo" => &[
            ("Overview", "/vuuut/seo/", true),
            ("Content", "/vuuut/seo/content/", true),
            ("Settings", "/vuuut/seo/settings/", true),
        ],
        "social" => &[
            ("Fediverse", "/vuuut/sharing/", true),
            ("Social sharing", "/vuuut/sharing/media/", true),
            ("Recommendations", "/vuuut/sharing/recommendations/", admin),
            ("Signup forms", "/vuuut/sharing/signup-forms/", admin),
            ("Explore", "/vuuut/sharing/explore/", admin),
        ],
        // The permission screens are the Owner's alone.
        "staff" => {
            let owner = actor.role == Role::Owner;
            &[
                ("People", "/vuuut/staffs/", true),
                ("Roles", "/vuuut/permissions/", owner),
                ("Access by person", "/vuuut/permissions/users/", owner),
                ("Compare", "/vuuut/permissions/compare/", owner),
                ("Activity", "/vuuut/permissions/activity/", owner),
                ("Backup", "/vuuut/permissions/backup/", owner),
            ]
        }
        _ => &[],
    };
    let items: Vec<Item> = list
        .iter()
        .filter(|(_, _, may)| *may)
        .map(|(label, href, _)| Item { label: label.to_string(), href, icon: "", badge: 0 })
        .collect();
    // One screen is not something to move between.
    if items.len() < 2 {
        Vec::new()
    } else {
        items
    }
}

/// The names and addresses of every settings page's screens this person may
/// open, with the page each belongs to, for the search.
pub(crate) fn settings_sections(
    state: &AppState,
    actor: &Actor,
) -> Vec<(&'static crate::settings::SettingsGroup, String, &'static str)> {
    let grants = crate::permissions::grants_for(state, actor.role);
    SETTINGS_BARS
        .iter()
        .filter(|(slug, _)| grants.settings.access(slug).may_read())
        .filter_map(|(slug, _)| crate::settings::SETTINGS_GROUPS.iter().find(|g| g.slug == *slug))
        .flat_map(|g| settings_items(g.slug, actor).into_iter().map(move |i| (g, i.label, i.href)))
        .collect()
}

/// The names and addresses of an app's or a tool's sections, for the search.
pub(crate) async fn sections(state: &AppState, key: &str, actor: &Actor) -> Vec<(String, &'static str)> {
    let items = if crate::tools::is_app(key) {
        items(state, key, actor.role.is_admin(), false).await
    } else {
        tool_items(state, key, actor, false).await
    };
    items.into_iter().map(|i| (i.label, i.href)).collect()
}

/// Which section an address belongs to: the one it is inside, the deepest if
/// several fit. The front page is only itself. An address inside none — an
/// event's editor is `/events/{id}/` — belongs to the app's main list.
fn active(items: &[Item], key: &str, path: &str) -> usize {
    let path = format!("/vuuut{path}");
    if items.first().is_some_and(|home| home.href == path) {
        return 0;
    }
    items
        .iter()
        .enumerate()
        .skip(1)
        .filter(|(_, i)| path.starts_with(i.href))
        .max_by_key(|(_, i)| i.href.len())
        .map(|(n, _)| n)
        .or_else(|| {
            let main = crate::tools::APP_PINS.iter().find(|(app, _, _)| *app == key).map(|(_, _, href)| *href);
            items.iter().position(|i| Some(i.href) == main)
        })
        .unwrap_or(0)
}

fn draw(state: &AppState, key: &str, items: &[Item], on: usize) -> String {
    let t = crate::tools::tool(key);
    let links: String = items
        .iter()
        .enumerate()
        .map(|(n, i)| {
            format!(
                r#"<a class="app-nav-item{cls}" href="{href}"{current}>{icon}<span>{label}</span>{badge}</a>"#,
                cls = if n == on { " on" } else { "" },
                href = i.href,
                current = if n == on { r#" aria-current="page""# } else { "" },
                icon = svg(i.icon),
                label = esc(&i.label),
                badge =
                    if i.badge > 0 { format!(r#"<b class="app-nav-badge">{}</b>"#, i.badge) } else { String::new() },
            )
        })
        .collect();
    let status = match crate::apps_hub::public_page(state, key) {
        Some(url) => format!(
            r#"<a class="app-nav-visit" href="{url}" target="_blank" rel="noopener" title="Open it on the site"><i></i>On the site {open}</a>"#,
            url = esc(&url),
            open = svg("open"),
        ),
        None => r#"<a class="app-nav-visit off" href="/vuuut/apps/" title="Switch it on from Apps"><i></i>Off</a>"#
            .to_string(),
    };
    format!(
        r#"<nav class="app-nav" data-tint="{tint}" aria-label="{title}">
<div class="app-nav-top"><a class="app-nav-all" href="/vuuut/apps/" title="All apps">{back}Apps</a><a class="app-nav-name" href="{home}"><span class="ic">{icon}</span><b>{title}</b></a>{status}</div>
<div class="app-nav-items">{links}</div></nav>"#,
        tint = t.tint,
        title = esc(t.title),
        back = svg("chevron"),
        home = t.href,
        icon = svg(t.icon),
    )
}

/// What a slim bar is headed by.
struct Face<'a> {
    /// The hub it leads back to, in a word, and where that is.
    hub: (&'a str, &'a str),
    /// Extra classes: a settings page's bar marks its section differently.
    class: &'a str,
    title: &'a str,
    icon: &'a str,
    tint: &'a str,
}

/// A slim bar: the way back to the hub, the name, the sections. Tools and
/// settings pages both wear it. `exact` is whether the screen is the section
/// itself, which needs no arrow of its own beside the bar.
fn draw_line(face: &Face, items: &[Item], on: usize, exact: bool) -> String {
    let links: String = items
        .iter()
        .enumerate()
        .map(|(n, i)| {
            let unread = if i.href == "/vuuut/support/inbox/" { " data-sp-unread" } else { "" };
            format!(
                r#"<a class="tool-nav-item{cls}" href="{href}"{current}><span>{label}</span>{badge}</a>"#,
                cls = if n == on { " on" } else { "" },
                href = i.href,
                current = if n == on { r#" aria-current="page""# } else { "" },
                label = esc(&i.label),
                badge = match i.badge {
                    0 if unread.is_empty() => String::new(),
                    0 => format!(r#"<b class="app-nav-badge"{unread} hidden>0</b>"#),
                    n => format!(r#"<b class="app-nav-badge"{unread}>{n}</b>"#),
                },
            )
        })
        .collect();
    format!(
        r#"<nav class="tool-nav{class}{at}" data-tint="{tint}" aria-label="{title}">
<div class="tool-nav-id"><a class="tool-nav-all" href="{hub_href}">{back}{hub}</a><a class="tool-nav-name" href="{home}"><span class="ic tint-{tint}">{icon}</span><b>{title}</b></a></div>
<div class="tool-nav-items">{links}</div></nav>"#,
        class = face.class,
        at = if exact { " at" } else { "" },
        tint = face.tint,
        title = esc(face.title),
        hub = face.hub.0,
        hub_href = face.hub.1,
        back = svg("chevron"),
        home = items.first().map_or(face.hub.1, |i| i.href),
        icon = svg(face.icon),
    )
}

/// The tool or app whose screen this is. Not asked of the permission rules:
/// a tool's settings page answers to a settings grant there.
pub(crate) fn owner(path: &str) -> Option<&'static crate::tools::Tool> {
    let path = format!("/vuuut{path}");
    crate::tools::TOOLS.iter().find(|t| path.starts_with(t.href))
}

/// Works out the bar before an app's or a tool's screen is drawn. Only for pages: a form
/// post or a download draws nothing.
pub(crate) async fn scope(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let path = req.uri().path().to_string();
    if req.method() != axum::http::Method::GET {
        return next.run(req).await;
    }
    let tool = owner(&path);
    let page = SETTINGS_BARS.iter().find(|(_, roots)| roots.iter().any(|r| path.starts_with(r))).map(|(slug, _)| *slug);
    if tool.is_none() && page.is_none() {
        return next.run(req).await;
    }
    let Ok(actor) = require_actor(&state, req.headers()).await else {
        return next.run(req).await;
    };
    let (key, items) = match (tool, page) {
        (Some(t), _) if crate::tools::is_app(t.key) => (t.key, items(&state, t.key, actor.role.is_admin(), true).await),
        (Some(t), _) => (t.key, tool_items(&state, t.key, &actor, true).await),
        // Somebody on their own profile, who may not open Staffs, is not in it.
        (None, Some(slug)) if crate::permissions::grants_for(&state, actor.role).settings.access(slug).may_read() => {
            (slug, settings_items(slug, &actor))
        }
        _ => ("", Vec::new()),
    };
    if items.is_empty() {
        return next.run(req).await;
    }
    let on = active(&items, key, &path);
    let exact = items[on].href.strip_prefix("/vuuut") == Some(path.as_str());
    let html = match tool {
        Some(t) if crate::tools::is_app(t.key) => draw(&state, key, &items, on),
        Some(t) => draw_line(
            &Face { hub: ("Tools", "/vuuut/tools/"), class: "", title: t.title, icon: t.icon, tint: t.tint },
            &items,
            on,
            exact,
        ),
        None => {
            let g = crate::settings::SETTINGS_GROUPS.iter().find(|g| g.slug == key).expect("known settings group");
            draw_line(
                &Face {
                    hub: ("Settings", "/vuuut/settings/"),
                    class: " set-nav",
                    title: g.title,
                    icon: g.icon,
                    tint: g.tint,
                },
                &items,
                on,
                exact,
            )
        }
    };
    let current = Current { html, section: items[on].label.clone(), href: items[on].href, home: on == 0, exact };
    CURRENT.scope(current, next.run(req)).await
}

// ---------------------------------------------------------------------------
// the shared screens
// ---------------------------------------------------------------------------

const CALENDARS: &str = "/vuuut/calendars/";

macro_rules! mounts {
    ($($name:ident: $root:literal <- $tool:expr, $front:expr, [$($fixed:expr),*], [$($start:expr),*];)*) => {
        $(const $name: Mount = Mount { root: $root, tool: $tool, front: $front, fixed: &[$($fixed),*], start: &[$($start),*] };)*
    };
}

mounts! {
    BOOKING_CALENDAR: "/vuuut/booking/calendar/" <- CALENDARS, "/vuuut/calendars/all/", [("app", "booking")], [("view", "week")];
    EVENTS_CALENDAR: "/vuuut/events/calendar/" <- CALENDARS, "/vuuut/calendars/all/", [("app", "events")], [];
    IMS_CALENDAR: "/vuuut/ims/calendar/" <- CALENDARS, "/vuuut/calendars/all/", [("app", "ims")], [];
    PODCAST_INBOX: "/vuuut/podcast/inbox/" <- "/vuuut/enquiries/", "/vuuut/enquiries/", [("source", "podcast")], [];
    PORTFOLIO_INBOX: "/vuuut/portfolio/inbox/" <- "/vuuut/enquiries/", "/vuuut/enquiries/", [("source", "portfolio")], [];
    PROPERTIES_INBOX: "/vuuut/properties/inbox/" <- "/vuuut/enquiries/", "/vuuut/enquiries/", [("source", "properties")], [];
    LMS_REVIEWS: "/vuuut/lms/reviews/" <- "/vuuut/reviews/", "/vuuut/reviews/", [], [("about", "course")];
    PODCAST_REVIEWS: "/vuuut/podcast/reviews/" <- "/vuuut/reviews/", "/vuuut/reviews/", [], [("about", "show")];
    PORTFOLIO_REVIEWS: "/vuuut/portfolio/testimonials/" <- "/vuuut/reviews/", "/vuuut/reviews/", [], [];
    FORUM_REPORTS: "/vuuut/forums/reports/" <- "/vuuut/moderation/", "/vuuut/moderation/", [("source", "forums")], [];
    NETWORK_REPORTS: "/vuuut/networks/reports/" <- "/vuuut/moderation/", "/vuuut/moderation/", [("source", "networks")], [];
}

impl Mount {
    /// The tool's addresses in an answer, as the app's.
    fn outward(&self, text: &str) -> String {
        text.replace(self.front, self.root).replace(self.tool, self.root)
    }

    /// The app's addresses in what a form sends back, as the tool's: a
    /// handler checks a "back to" address against its own.
    fn inward(&self, body: &str) -> String {
        let encoded = |s: &str| form_urlencoded::byte_serialize(s.as_bytes()).collect::<String>();
        body.replace(&encoded(self.root), &encoded(self.tool))
    }

    fn query(&self, given: Option<&str>) -> String {
        let mut pairs: Vec<(String, String)> = form_urlencoded::parse(given.unwrap_or("").as_bytes())
            .into_owned()
            .filter(|(k, _)| !self.fixed.iter().any(|(fixed, _)| fixed == k))
            .collect();
        for (k, v) in self.start {
            if !pairs.iter().any(|(given, _)| given == k) {
                pairs.push((k.to_string(), v.to_string()));
            }
        }
        pairs.extend(self.fixed.iter().map(|(k, v)| (k.to_string(), v.to_string())));
        form_urlencoded::Serializer::new(String::new()).extend_pairs(pairs).finish()
    }
}

async fn serve_mounted(State(mount): State<Mount>, req: Request, next: Next) -> Response {
    let (mut parts, body) = req.into_parts();
    if parts.method == axum::http::Method::GET {
        // `at_mount_root` pages take the app's filters; a single entry's page
        // has no use for them and ignores what it does not know.
        let uri = format!("{}?{}", parts.uri.path(), mount.query(parts.uri.query()));
        if let Ok(uri) = uri.parse() {
            parts.uri = uri;
        }
    }
    let is_form = parts
        .headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|t| t.starts_with("application/x-www-form-urlencoded"));
    let body = if is_form {
        let Ok(bytes) = axum::body::to_bytes(body, 2 * 1024 * 1024).await else {
            return StatusCode::PAYLOAD_TOO_LARGE.into_response();
        };
        let sent = mount.inward(&String::from_utf8_lossy(&bytes));
        parts.headers.remove(header::CONTENT_LENGTH);
        Body::from(sent)
    } else {
        body
    };

    let mut answer = MOUNTED.scope(mount, next.run(Request::from_parts(parts, body))).await;
    if let Some(to) = answer.headers().get(header::LOCATION).and_then(|v| v.to_str().ok()) {
        if let Ok(value) = mount.outward(to).parse() {
            answer.headers_mut().insert(header::LOCATION, value);
        }
    }
    let is_html = answer
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|t| t.starts_with("text/html"));
    if !is_html {
        return answer;
    }
    let (mut parts, body) = answer.into_parts();
    let Ok(bytes) = axum::body::to_bytes(body, usize::MAX).await else {
        return (StatusCode::INTERNAL_SERVER_ERROR, "admin render failed").into_response();
    };
    parts.headers.remove(header::CONTENT_LENGTH);
    Response::from_parts(parts, Body::from(mount.outward(&String::from_utf8_lossy(&bytes))))
}

fn at(mount: Mount, routes: fn(&str) -> Router<AppState>) -> Router<AppState> {
    let root = mount.root.trim_start_matches("/vuuut").trim_end_matches('/');
    routes(root).route_layer(axum::middleware::from_fn_with_state(mount, serve_mounted))
}

/// Every shared screen, at its address in each app that uses it.
pub(crate) fn mounted_routes() -> Router<AppState> {
    fn calendars(root: &str) -> Router<AppState> {
        Router::new().route(&format!("{root}/"), get(calendars::all::all_page)).merge(calendar_routes(root))
    }
    fn enquiries(root: &str) -> Router<AppState> {
        enquiry_routes(root)
    }
    let mut out = Router::new();
    for (mount, routes) in [
        (BOOKING_CALENDAR, calendars as fn(&str) -> Router<AppState>),
        (EVENTS_CALENDAR, calendars),
        (IMS_CALENDAR, calendars),
        (PODCAST_INBOX, enquiries),
        (PORTFOLIO_INBOX, enquiries),
        (PROPERTIES_INBOX, enquiries),
        (LMS_REVIEWS, review_routes),
        (PODCAST_REVIEWS, review_routes),
        (PORTFOLIO_REVIEWS, review_routes),
        (FORUM_REPORTS, moderation_routes),
        (NETWORK_REPORTS, moderation_routes),
    ] {
        out = out.merge(at(mount, routes));
    }
    out
}

/// One calendar's own screens, under `root`: the tool's and each app's.
pub(crate) fn calendar_routes(root: &str) -> Router<AppState> {
    let at = |tail: &str| format!("{root}/{tail}");
    Router::new()
        .route(&at("new/"), post(calendars::calendar_create))
        .route(&at("{id}/"), get(calendars::calendar_page))
        .route(&at("{id}/preview/"), get(calendars::calendar_preview))
        .route(&at("{id}/settings/"), get(calendars::calendar_settings).post(calendars::calendar_settings_save))
        .route(&at("{id}/delete/"), post(calendars::calendar_delete))
        .route(&at("{id}/entries/"), post(calendars::entry_save))
        .route(&at("{id}/events/new/"), post(calendars::apps::event_create))
        .route(&at("{id}/events/{event}/"), post(calendars::apps::event_save))
        .route(&at("{id}/events/{event}/unfile/"), post(calendars::apps::event_unfile))
        .route(&at("{id}/entries/{entry}/delete/"), post(calendars::entry_delete))
}

pub(crate) fn enquiry_routes(root: &str) -> Router<AppState> {
    Router::new()
        .route(&format!("{root}/"), get(enquiries::enquiries_page))
        .route(&format!("{root}/{{source}}/{{id}}/"), post(enquiries::enquiry_save))
        .route(&format!("{root}/{{source}}/{{id}}/delete/"), post(enquiries::enquiry_delete))
}

pub(crate) fn moderation_routes(root: &str) -> Router<AppState> {
    Router::new()
        .route(&format!("{root}/"), get(moderation::moderation_page))
        .route(&format!("{root}/comments/{{id}}/{{verb}}/"), post(moderation::comment_visibility))
        .route(&format!("{root}/{{source}}/{{id}}/"), post(moderation::mark))
}

pub(crate) fn review_routes(root: &str) -> Router<AppState> {
    let at = |tail: &str| format!("{root}/{tail}");
    Router::new()
        .route(&at(""), get(reviews::reviews_page))
        .route(&at("new/"), get(reviews::review_new).post(reviews::review_create))
        .route(&at("bulk/"), post(reviews::reviews_bulk))
        .route(&at("sample/"), post(reviews::reviews_sample))
        .route(&at("settings/"), get(reviews::settings_page).post(reviews::settings_save))
        .route(&at("{id}/"), get(reviews::review_edit).post(reviews::review_save))
        .route(&at("{id}/feature/"), post(reviews::review_feature))
        // Choosing mode's Add, from an app's editor.
        .route(&at("{id}/attach/"), post(reviews::review_attach))
        .route(&at("{id}/delete/"), post(reviews::review_delete))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screens(slug: &str, role: Role) -> Vec<Item> {
        settings_items(slug, &Actor { user: Default::default(), role })
    }

    /// Every settings page with a bar has somewhere to go, one of its screens
    /// is its Settings or it is all lists, and each address answers to the
    /// page the bar belongs to.
    #[test]
    fn every_settings_bar_leads_to_its_own_screens() {
        for (slug, roots) in SETTINGS_BARS {
            assert!(crate::settings::SETTINGS_GROUPS.iter().any(|g| g.slug == *slug), "{slug}");
            let items = screens(slug, Role::Owner);
            assert!(items.len() > 1, "{slug}");
            for (n, item) in items.iter().enumerate() {
                let path = item.href.strip_prefix("/vuuut").unwrap();
                assert!(roots.iter().any(|r| path.starts_with(r)), "{slug}: {path}");
                assert_eq!(active(&items, slug, path), n, "{slug}: {path} lights another section");
            }
        }
    }

    /// The analytics settings lead back to the reports, and an address inside
    /// a section belongs to it.
    #[test]
    fn a_screen_inside_a_section_lights_that_section() {
        let items = screens("analytics", Role::Administrator);
        assert_eq!(items[active(&items, "analytics", "/analytics/settings/")].label, "Settings");
        assert_eq!(items[0].href, "/vuuut/analytics/");
        let items = screens("memberships", Role::Administrator);
        assert_eq!(items[active(&items, "memberships", "/members/6553f7a1b2c3d4e5f6a7b8c9/")].label, "Members");
    }

    /// The permission screens are the Owner's; with only People left there is
    /// nothing to move between.
    #[test]
    fn only_the_owner_is_shown_the_permission_screens() {
        assert_eq!(screens("staff", Role::Owner).len(), 6);
        assert!(screens("staff", Role::Administrator).is_empty());
        assert!(!screens("social", Role::Editor).iter().any(|i| i.label == "Recommendations"));
    }

    #[test]
    fn a_slim_bar_marks_one_section_and_names_its_hub() {
        let items = screens("security", Role::Owner);
        let face = Face {
            hub: ("Settings", "/vuuut/settings/"),
            class: " set-nav",
            title: "Security",
            icon: "lock",
            tint: "red",
        };
        let html = draw_line(&face, &items, 2, true);
        assert_eq!(html.matches(r#"aria-current="page""#).count(), 1, "{html}");
        assert!(html.contains(r#"href="/vuuut/settings/""#) && html.contains("Settings</a>"), "{html}");
    }
}
