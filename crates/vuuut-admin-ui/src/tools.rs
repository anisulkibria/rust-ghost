//! Tools: the screens that shape the public site itself — its look, its
//! menus, the code and banner on every page, how its URLs are built and
//! where old ones go — plus what connects to it and who can sign in to
//! change any of it.
//!
//! Most of these were Settings groups. They moved because they are not
//! configuration you set once: they are things you work on. Each keeps its
//! own top-level URL, and the old Settings URLs redirect here.
//!
//! Redirects and Routes used to be a file upload and nothing else, so what
//! was in force could only be found by downloading the file again. Both are
//! editors now: every rule on screen, in the order it is tried, with a tester
//! that says which rule (or route) an address hits and why. The file is still
//! there for anyone who keeps it in version control.

use super::*;
use vuuut_routing::routes_yaml::{CollectionEntry, RouteEntry, RouteSettings};
use vuuut_routing::{RouteMatch, RouterTree};

pub(crate) struct Tool {
    pub(crate) key: &'static str,
    pub(crate) title: &'static str,
    pub(crate) href: &'static str,
    pub(crate) icon: &'static str,
    pub(crate) tint: &'static str,
    pub(crate) description: &'static str,
}

/// A–Z by title, like `SETTINGS_GROUPS`, so a name is looked up rather than
/// hunted for. Keep it sorted when adding a tool.
///
/// Since 2026-11-21 this is the only hub: the ten cards that were Modules
/// (Analytics, Cookie Consent, Forms, Languages, Media, Memberships,
/// Newsletters, Popups, Security, SEO) moved here and `/vuuut/modules/`
/// redirects. Their permission grants were carried across by
/// `vuuut_core::permissions::FORMER_MODULES`.
pub(crate) const TOOLS: &[Tool] = &[
    Tool { key: "ads", title: "Advertisement", href: "/vuuut/ads/", icon: "campaign", tint: "amber",
        description: "Sell and run ads: banners, sponsors and network code, with reports for each advertiser." },
    Tool { key: "affiliates", title: "Affiliate Marketing", href: "/vuuut/affiliates/", icon: "handshake", tint: "green",
        description: "An affiliate programme with referral links, commissions, payouts and a partner portal — plus cloaked /go/ links with click counts." },
    // Analytics became a Settings group on 2026-12-10; its reports keep /vuuut/analytics/.
    Tool { key: "announcement", title: "Announcement", href: "/vuuut/announcement/", icon: "flag", tint: "amber",
        description: "Bars across the top of the site — as many as you like, each for chosen audiences, on a timer that shows and expires it." },
    // Backups and Migrations were two tools until 2026-12.
    Tool { key: "backups", title: "Backup & Migration", href: "/vuuut/backups/", icon: "history", tint: "green",
        description: "Back up and restore the whole site, migrate in from Ghost, WordPress, Substack or any feed in one click, and export for Ghost or WordPress." },
    Tool { key: "booking", title: "Booking & Appointment", href: "/vuuut/booking/", icon: "calendar", tint: "teal",
        description: "Take appointments and class bookings online: services, staff hours, time off, payments, reminders and a calendar." },
    // Caching became a Settings group on 2026-12-10; its screens keep /vuuut/caching/.
    Tool { key: "calendars", title: "Calendars & Schedules", href: "/vuuut/calendars/", icon: "calendar", tint: "blue",
        description: "Every calendar and schedule on the site — holidays, term dates, opening hours, event and booking calendars — each with its own page, views and a feed phones subscribe to. Apps file their events and bookings in them." },
    Tool { key: "comments", title: "Comments", href: "/vuuut/comments/", icon: "comment", tint: "purple",
        description: "Moderate discussions, switch comments on or off, and choose who can comment and who can read them." },
    // Cookie Consent & Privacy became a Settings group on 2026-12-10; its screens keep /vuuut/cookies/.
    // CRM and Automations were two tools until 2026-12.
    Tool { key: "crm", title: "CRM & Automations", href: "/vuuut/crm/", icon: "group", tint: "blue",
        description: "Every contact from members, forms, orders and bookings in one place: pipeline, tasks, segments and lead scoring — plus automated journeys and member email sequences." },
    Tool { key: "fields", title: "Custom fields", href: "/vuuut/fields/", icon: "tune", tint: "amber",
        description: "Add your own fields — a cooking time, a rating, a price — to posts and pages, and print them from your theme." },
    Tool { key: "dummies", title: "Demo content", href: "/vuuut/demos/", icon: "box", tint: "purple",
        description: "Sample content for each tool and the demo content themes ship, removable in one click." },
    Tool { key: "directories", title: "Directory & Classified Listings", href: "/vuuut/directories/", icon: "library", tint: "teal",
        description: "A public directory and classifieds in your theme: categories, visitor submissions, review and expiry." },
    Tool { key: "docs", title: "Docs & Updates", href: "/vuuut/docs/", icon: "book", tint: "blue",
        description: "Documentation, a helpdesk and product updates: sections you arrange by dragging, search, reader feedback, and Markdown in and out." },
    Tool { key: "ecom", title: "E-commerce & Online Stores", href: "/vuuut/ecom/", icon: "store", tint: "green",
        description: "Sell from your site: products and variants, collections, orders, customers, discounts, shipping and taxes." },
    Tool { key: "enquiries", title: "Enquiries", href: "/vuuut/enquiries/", icon: "mail", tint: "amber",
        description: "One inbox for what visitors send through the apps — property enquiries and viewings, project briefs, podcast guest pitches and questions." },
    Tool { key: "events", title: "Event Management", href: "/vuuut/events/", icon: "event", tint: "red",
        description: "Publish one-off and repeating events with RSVPs, tickets, waitlists, check-in and calendar feeds people subscribe to." },
    Tool { key: "forms", title: "Forms", href: "/vuuut/forms/", icon: "form", tint: "amber",
        description: "Build contact forms and read the responses visitors send." },
    Tool { key: "forums", title: "Forums & Discussion Boards", href: "/vuuut/forums/", icon: "forum", tint: "blue",
        description: "A discussion board for your members: categories and forums, topics and replies, Q&A, moderation, reports and ranks." },
    // Two halves under one card since 2026-11-21: the social web (the site as
    // its own fediverse account) and social media (accounts it posts to).
    // Growth and Social were two tools until 2026-12.
    // Sharing became a Settings group on 2026-12-10; its screens keep /vuuut/sharing/.
    // History became a Settings group on 2026-12-10; its screens keep
    // /vuuut/history/.
    Tool { key: "ims", title: "Institute Management System", href: "/vuuut/ims/", icon: "school", tint: "blue",
        description: "Run a school, college or university: admissions, students and guardians, staff, timetable, attendance, exams and report cards, fees, notices, and the institute's website." },
    // Integrations and Code injection became one Settings group,
    // "Integrations & Code injection", on 2026-12-10, then two groups again the
    // same day. Both pages keep their
    // addresses and answer to that group's settings grant.
    Tool { key: "jobs", title: "Job Boards & Recruitment", href: "/vuuut/jobs/", icon: "badge", tint: "blue",
        description: "A job board with companies, categories and salaries; applications with CVs in a hiring pipeline; job alerts and Google for Jobs." },
    // Languages moved back to Settings on 2026-12-10 — its settings page is
    // the Settings hub's Languages group, and the coverage report keeps its
    // own address, reached from there. Its old grant key is carried by
    // `vuuut_core::permissions::FORMER_MODULES`.
    Tool { key: "support", title: "Live Chat & Customer Support", href: "/vuuut/support/", icon: "support", tint: "pink",
        description: "A chat widget on every page and a live team inbox: canned replies, private notes, help articles, offline messages by email, ratings and opening hours." },
    Tool { key: "lms", title: "LMS & Online Courses", href: "/vuuut/lms/", icon: "school", tint: "purple",
        description: "Sell and teach courses: lessons, video, quizzes, assignments, drip, progress, reviews and certificates." },
    // Machine payments became a section of Settings → Payments on 2026-12-10;
    // /vuuut/machine-payments/ redirects there. Its grant key lives on only
    // as a stored exception, never offered again.
    Tool { key: "maintenance", title: "Maintenance & Coming soon", href: "/vuuut/maintenance/", icon: "lock", tint: "amber",
        description: "Close the site behind a beautiful coming-soon or maintenance page, designed in the page builder, with a countdown and a preview link." },
    Tool { key: "maps", title: "Maps & Places", href: "/vuuut/maps/", icon: "map", tint: "teal",
        description: "Maps with your places — or every listing, property or venue — pinned, a list and search beside them, directions, and no API key." },
    Tool { key: "media", title: "Media", href: "/vuuut/media/", icon: "library", tint: "pink",
        description: "Upload and manage every image, video and file on your site." },
    // Memberships became the Membership settings group on 2026-12-10; its screens keep /vuuut/memberships/ and /vuuut/members/.
    Tool { key: "moderation", title: "Moderation & Reports", href: "/vuuut/moderation/", icon: "flag", tint: "red",
        description: "One queue for everything readers report — forum posts, network posts and members, and comments — with the post beside each report and the action to take." },
    Tool { key: "navigations", title: "Navigations & Menus", href: "/vuuut/navigations/", icon: "menu", tint: "red",
        description: "Menus with dropdowns and per-item classes, plus mega menus — from templates — that take on your theme's look." },
    // Newsletters became a Settings group on 2026-12-10; its screens keep /vuuut/newsletters/.
    Tool { key: "notices", title: "Notice board", href: "/vuuut/notices/", icon: "campaign", tint: "amber",
        description: "Notices and circulars with PDFs, Word files and spreadsheets visitors download straight from the list — scheduled, pinned, filed by category and archived when they expire." },
    Tool { key: "builder", title: "Page Builder & Visual Editor", href: "/vuuut/builder/", icon: "layout", tint: "pink",
        description: "Design any page visually: drag-and-drop sections, columns and widgets, inside your theme." },
    Tool { key: "podcast", title: "Podcast", href: "/vuuut/podcast/", icon: "mic", tint: "purple",
        description: "Host a podcast: shows, episodes, an Apple- and Spotify-ready feed, player, chapters, transcripts, members-only episodes and download stats." },
    Tool { key: "polls", title: "Polls", href: "/vuuut/polls/", icon: "chart", tint: "teal",
        description: "Polls, ratings, rankings, NPS and open questions with a schedule, voting rules and live results — for posts, pages, themes and the page builder." },
    Tool { key: "popups", title: "Popups & Lead Generation", href: "/vuuut/popups/", icon: "panel-show", tint: "pink",
        description: "Modals, slide-ins and bars that ask readers for an address." },
    Tool { key: "portfolio", title: "Portfolio", href: "/vuuut/portfolio/", icon: "work", tint: "blue",
        description: "Show your work: case studies, galleries, services, clients, testimonials, a résumé or a team, and a project-brief form." },
    Tool { key: "properties", title: "Real Estate & Property", href: "/vuuut/properties/", icon: "house", tint: "green",
        description: "Homes for sale and to rent with photos, maps and enquiries — plus IDX: MLS feeds, saved searches and listing alerts." },
    // Routes and Redirects were two tools until 2026-12; redirects are the
    // second tab, at /vuuut/routes/redirects/.
    Tool { key: "reviews", title: "Reviews & Testimonials", href: "/vuuut/reviews/", icon: "star", tint: "amber",
        description: "Every review on the site in one inbox — of the business, courses, shows, projects, products and more — with star summaries, approval, replies and a form for visitors." },
    Tool { key: "routes", title: "Routes & Redirects", href: "/vuuut/routes/", icon: "layout", tint: "green",
        description: "How every address on the site is answered: the URLs posts, tags and authors live at, and the old addresses sent somewhere new." },
    // Search and Filtering became a Settings group on 2026-12-10; its three
    // screens keep /vuuut/search/.
    // Security moved back to Settings on 2026-12-10, alongside Languages: the
    // settings page is the Settings hub's Security group, and the posture,
    // sessions and firewall screens keep their addresses, reached from there.
    // SEO became a Settings group on 2026-12-10; its report and settings
    // screens keep /vuuut/seo/.
    Tool { key: "sliders", title: "Slider & Carousel", href: "/vuuut/sliders/", icon: "carousel", tint: "purple",
        description: "Hero sliders, card carousels, testimonials, logo tickers, galleries and 3D coverflows — for posts, pages, themes and the page builder." },
    Tool { key: "communities", title: "Social Networking", href: "/vuuut/networks/", icon: "group", tint: "purple",
        description: "A social network for your members: profiles, an activity feed, groups, following, private messages and moderation." },
    // Staffs, Roles & Permissions became a Settings group on 2026-12-10. The
    // people screens keep /vuuut/staffs/; the permission screens keep their
    // Owner-only /vuuut/permissions/ address, outside the grant system (see
    // `permissions::UNGRANTABLE`).
    Tool { key: "tables", title: "Tables", href: "/vuuut/tables/", icon: "table", tint: "green",
        description: "Build any table — price lists, comparisons, specs, schedules, rankings — sortable, searchable, responsive, and placed in posts, pages, themes or the page builder." },
    // Owner only, and never grantable — see `crate::permissions::UNGRANTABLE`.
    Tool { key: "people", title: "Team & People", href: "/vuuut/people/", icon: "group", tint: "blue",
        description: "One profile for everyone your site shows — staff, agents, hosts and guests, the team, teachers — shared by every app they're in." },
    Tool { key: "workflows", title: "Workflow Management", href: "/vuuut/workflows/", icon: "flow", tint: "teal",
        description: "An editorial board for drafts: stages, assignments, due dates, notes and approval before publishing." },
];

pub(crate) fn tool(key: &str) -> &'static Tool {
    TOOLS.iter().find(|t| t.key == key).expect("known tool")
}

/// A tool page's header: back to Tools, the title with its one-line purpose,
/// any extra actions, and Save when the page has a form.
pub(crate) fn tool_head(key: &str, form_id: Option<&str>, extra: &str) -> String {
    tool_head_back(key, if is_app(key) { "/vuuut/apps/" } else { "/vuuut/tools/" }, form_id, extra)
}

/// `tool_head` for a screen one level inside a tool — a popup's editor, say —
/// whose back arrow belongs to the tool's own list rather than to the Tools
/// hub. Jumping two levels up from an editor loses the list the person came
/// from, which is the one place they almost certainly want to go back to.
pub(crate) fn tool_head_back(key: &str, back_href: &str, form_id: Option<&str>, extra: &str) -> String {
    let t = tool(key);
    let save = form_id
        .map(|id| {
            format!(
                r#"<button class="btn" type="submit" form="{id}">{check} Save</button>"#,
                id = esc(id),
                check = svg("check")
            )
        })
        .unwrap_or_default();
    // The bar above (`app_nav`) names the app or the tool and leads out of it,
    // so the head names the section — and needs an arrow only on a screen
    // one level deeper than the section itself.
    if let Some((section, home)) = crate::app_nav::section() {
        let hub = back_href == "/vuuut/apps/" || back_href == "/vuuut/tools/";
        let top = crate::app_nav::at_section() || hub || (is_app(key) && back_href == t.href);
        return format!(
            r#"<header class="page-head app-head rise">{arrow}<div><h1>{section}</h1>{sub}</div>
<div class="actions">{extra}{save}</div></header>"#,
            arrow =
                if top { String::new() } else { back_arrow(back_href, &format!("Back to {}", section.to_lowercase())) },
            section = esc(&section),
            sub = if home { format!(r#"<p class="sub">{}</p>"#, esc(t.description)) } else { String::new() },
        );
    }
    format!(
        r#"<header class="page-head rise"><a class="icon-btn" style="transform:rotate(180deg)" href="{back_href}" title="{back_title}">{back}</a>
<div><h1>{title}</h1><p class="sub">{sub}</p></div>
<div class="actions">{extra}{save}</div></header>"#,
        back_href = esc(back_href),
        back_title = match back_href {
            "/vuuut/tools/" => "Back to tools".to_string(),
            "/vuuut/apps/" => "Back to apps".to_string(),
            _ => format!("Back to {}", t.title),
        },
        back = svg("chevron"),
        title = esc(t.title),
        sub = esc(t.description),
    )
}

fn back_arrow(href: &str, title: &str) -> String {
    format!(
        r#"<a class="icon-btn" style="transform:rotate(180deg)" href="{}" title="{}">{}</a>"#,
        esc(href),
        esc(title),
        svg("chevron")
    )
}

/// The header of one item inside a tool — a review, a calendar, a map: its
/// own name and a short line about it, with the back arrow to the tool's list.
/// The tool's long description belongs on the list, not above every item,
/// where it pushed the status chip and Save onto two lines.
pub(crate) fn item_head(
    key: &str,
    back_href: &str,
    title: &str,
    sub: &str,
    form_id: Option<&str>,
    extra: &str,
) -> String {
    let t = tool(key);
    let save = form_id
        .map(|id| {
            format!(
                r#"<button class="btn" type="submit" form="{id}">{check} Save</button>"#,
                id = esc(id),
                check = svg("check")
            )
        })
        .unwrap_or_default();
    if let (true, Some((section, _))) = (crate::app_nav::at_mount_root(), crate::app_nav::section()) {
        return format!(
            r#"<header class="page-head app-head rise"><div><h1>{}</h1></div>
<div class="actions">{extra}{save}</div></header>"#,
            esc(&section)
        );
    }
    format!(
        r#"<header class="page-head rise"><a class="icon-btn" style="transform:rotate(180deg)" href="{back_href}" title="Back to {tool}">{back}</a>
<div><h1>{title}</h1><p class="sub">{sub}</p></div>
<div class="actions">{extra}{save}</div></header>"#,
        back_href = esc(back_href),
        tool = esc(t.title),
        back = svg("chevron"),
        title = esc(title),
        sub = sub,
    )
}

pub(crate) fn tool_flash(path: &str, kind: &str, message: &str) -> Response {
    let encoded: String = form_urlencoded::Serializer::new(String::new()).append_pair(kind, message).finish();
    let sep = if path.contains('?') { '&' } else { '?' };
    Redirect::to(&format!("{path}{sep}{encoded}")).into_response()
}

pub(crate) fn tool_saved(state: &AppState, path: &str, message: &str) -> Response {
    fire_site_changed(state);
    tool_flash(path, "ok", message)
}

/// The upload handlers also serve the Admin API, which wants JSON rather
/// than a redirect to an HTML page.
pub(crate) fn tool_flash_or_json(headers: &HeaderMap, path: &str, kind: &str, message: &str) -> Response {
    if !wants_json(headers) {
        return tool_flash(path, kind, message);
    }
    if kind == "error" {
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            axum::Json(serde_json::json!({"errors":[{"message":message,"errorType":"ValidationError"}]})),
        )
            .into_response()
    } else {
        axum::Json(serde_json::json!({"meta":{"message":message}})).into_response()
    }
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

// ---------------------------------------------------------------------------
// the hub
// ---------------------------------------------------------------------------

/// One line of live state per tool, so the hub says what is set up before
/// anything is opened.
async fn tool_states(state: &AppState) -> HashMap<&'static str, (bool, String)> {
    let mut out = HashMap::new();

    let primary = nav_items_from_setting(state.settings.get("navigation")).len();
    let secondary = nav_items_from_setting(state.settings.get("secondary_navigation")).len();
    out.insert("navigations", (primary + secondary > 0, format!("{primary} primary · {secondary} secondary")));

    let now = vuuut_core::dates::now_db();
    let anns = vuuut_db::repos::announcements::list(&state.db).await.unwrap_or_default();
    let live = anns.iter().filter(|a| a.is_live_at(&now)).count();
    let scheduled =
        anns.iter().filter(|a| a.state_at(&now) == vuuut_db::repos::announcements::State::Scheduled).count();
    let ann = match (live, scheduled, anns.len()) {
        (0, 0, 0) => (false, "No announcements".to_string()),
        (0, 0, n) => (false, format!("{n} saved, none live")),
        (0, s, _) => (false, format!("{s} scheduled")),
        (l, 0, _) => (true, format!("{l} live")),
        (l, s, _) => (true, format!("{l} live · {s} scheduled")),
    };
    out.insert("announcement", ann);

    let rules = state.redirects.read().await.rules().len();

    let routes = load_route_settings(state).await.0;
    out.insert(
        "routes",
        (
            true,
            match &routes {
                Ok(s) => format!(
                    "{} · {} · {}",
                    plural(s.collections.len(), "collection", "collections"),
                    plural(s.routes.len(), "custom route", "custom routes"),
                    plural(rules, "redirect", "redirects")
                ),
                Err(_) => "routes.yaml cannot be read".into(),
            },
        ),
    );

    let kept = vuuut_api::backups::list(state).await;
    let keep = vuuut_api::backups::keep(state);
    let schedule = vuuut_api::backups::Schedule::from_settings(state);
    let latest = kept
        .first()
        .map(|b| format!(" · last {}", vuuut_api::backups::local_time(state, b.taken_at).to_lowercase()))
        .unwrap_or_default();
    out.insert(
        "backups",
        (
            schedule != vuuut_api::backups::Schedule::Off,
            match schedule {
                vuuut_api::backups::Schedule::Off if kept.is_empty() => "No backups yet · automatic off".to_string(),
                vuuut_api::backups::Schedule::Off => {
                    format!("{} of {keep} kept · automatic off{latest}", kept.len().min(keep))
                }
                s => format!(
                    "{} · {} of {keep} kept{latest}",
                    s.as_str()[..1].to_uppercase() + &s.as_str()[1..],
                    kept.len().min(keep)
                ),
            },
        ),
    );

    let comments = state.settings.get_str("comments_enabled").unwrap_or_else(|| "off".into());
    out.insert(
        "comments",
        match comments.as_str() {
            "all" => (true, "Open to everyone".to_string()),
            "paid" if !vuuut_api::comments::allowed_tiers(state).is_empty() => (true, "Chosen tiers only".to_string()),
            "paid" => (true, "Paid members only".to_string()),
            _ => (false, "Off".to_string()),
        },
    );

    // The system switch, not a count: an automation that exists while the
    // system is off is not running, and the card should say the thing that
    // decides whether anything happens.
    let journeys_live = vuuut_db::repos::crm::journeys(&state.db).await.iter().filter(|j| j.status == "active").count();
    let members_live =
        if crate::automations::system_off(state) { 0 } else { crate::automations::member_totals(state).await.0 };
    let live = journeys_live + members_live;
    out.insert(
        "crm",
        (
            live > 0,
            match live {
                0 => "No automations live".to_string(),
                1 => "1 automation live".to_string(),
                n => format!("{n} automations live"),
            },
        ),
    );

    out
}

/// The tools that are whole applications — each with its own content type,
/// public pages and admin — listed under Apps (`/vuuut/apps/`) rather than
/// Tools. Their URLs did not change; only the hub and the rail item that
/// lights for them did (2026-12-10).
pub(crate) const APPS: &[&str] = &[
    "booking",
    "communities",
    "directories",
    "docs",
    "ecom",
    "events",
    "forums",
    "ims",
    "jobs",
    "lms",
    "podcast",
    "portfolio",
    "properties",
];

pub(crate) fn is_app(key: &str) -> bool {
    APPS.contains(&key)
}

/// What each App can put in the admin's sidebar: its main list (or, for the
/// apps whose list *is* the homepage, the homepage), under the label people
/// call those things. Off by default — the switch is on each app's settings page
/// and saves `{app}_in_sidebar` (migration 0083). Three apps call their
/// things Listings, so the rail item carries the app's own icon and name in
/// its tooltip. Order is the Apps hub's, A–Z by title.
pub(crate) const APP_PINS: &[(&str, &str, &str)] = &[
    ("booking", "Bookings", "/vuuut/booking/bookings/"),
    ("directories", "Listings", "/vuuut/directories/listings/"),
    ("docs", "Docs & Updates", "/vuuut/docs/"),
    ("ecom", "Products", "/vuuut/ecom/products/"),
    ("events", "Events", "/vuuut/events/all/"),
    ("forums", "Forums", "/vuuut/forums/"),
    ("ims", "Institute", "/vuuut/ims/"),
    ("jobs", "Listings", "/vuuut/jobs/listings/"),
    ("lms", "Courses", "/vuuut/lms/courses/"),
    ("podcast", "Episodes", "/vuuut/podcast/episodes/"),
    ("portfolio", "Projects", "/vuuut/portfolio/projects/"),
    ("properties", "Listings", "/vuuut/properties/listings/"),
    ("communities", "Social Networking", "/vuuut/networks/"),
];

/// Each app's settings page.
pub(crate) const APP_SETTINGS: &[(&str, &str)] = &[
    ("booking", "/vuuut/booking/settings/"),
    ("communities", "/vuuut/networks/settings/"),
    ("directories", "/vuuut/directories/settings/"),
    ("docs", "/vuuut/docs/settings/"),
    ("ecom", "/vuuut/ecom/settings/"),
    ("events", "/vuuut/events/settings/"),
    ("forums", "/vuuut/forums/settings/"),
    ("ims", "/vuuut/ims/settings/"),
    ("jobs", "/vuuut/jobs/settings/"),
    ("lms", "/vuuut/lms/settings/"),
    ("podcast", "/vuuut/podcast/settings/"),
    ("portfolio", "/vuuut/portfolio/settings/"),
    ("properties", "/vuuut/properties/settings/"),
];

/// The setting behind an app's "Show in sidebar" switch.
pub(crate) fn sidebar_setting(app: &str) -> String {
    format!("{app}_in_sidebar")
}

/// Whether an app is pinned to the sidebar, read from this request's settings.
pub(crate) fn in_sidebar(app: &str) -> bool {
    crate::ADMIN_SETTINGS.try_with(|s| s.get_bool(&sidebar_setting(app))).unwrap_or(false)
}

/// The "Sidebar" card at the top of an app's settings page: one switch that
/// puts the app's main list in the admin's sidebar. Its own small form, saved
/// the moment it changes, so it never mixes with the app's settings form.
pub(crate) fn sidebar_card(key: &str) -> String {
    let Some((_, label, _)) = APP_PINS.iter().find(|p| p.0 == key) else { return String::new() };
    let may = crate::permissions::viewer_grants().map(|g| g.tools.access(key).may_write()).unwrap_or(true);
    if !may {
        return String::new();
    }
    let t = tool(key);
    format!(
        r#"<div class="section">Sidebar</div>
<form method="post" action="{home}sidebar/" class="card rows rise sb-pin" style="--i:1" data-no-boost>
<div class="row"><span class="ic tint-{tint}">{icon}</span>
<div class="body"><span class="title">Show {label} in the sidebar</span><span class="detail">Adds {label} to the admin's left-hand menu, for everyone allowed to open {title}</span></div>
<div class="trailing"><label class="switch"><input type="checkbox" name="on" value="1" data-submit-on-change aria-label="Show {label} in the sidebar"{ck}><span class="track"><span class="thumb"></span></span></label><noscript><button class="btn text" type="submit">Save</button></noscript></div></div>
</form>
"#,
        home = esc(t.href),
        tint = t.tint,
        icon = svg(t.icon),
        label = esc(label),
        title = esc(t.title),
        ck = if in_sidebar(key) { " checked" } else { "" },
    )
}

/// POST `{app home}sidebar/` — the settings page's Sidebar switch. Mounted under each app's
/// own address so the permissions middleware judges it as a write to that
/// app.
pub(crate) async fn app_sidebar_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    uri: axum::http::Uri,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    let Some((key, _, _)) = APP_PINS.iter().find(|(k, _, _)| {
        let home = tool(k).href.strip_prefix("/vuuut").unwrap_or("");
        uri.path() == format!("{home}sidebar/")
    }) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    if let Err(r) = crate::reviews::guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    let on = form.get("on").map(|v| v == "1").unwrap_or(false);
    let _ = state.settings.set(&state.db, &sidebar_setting(key), &serde_json::json!(on)).await;
    Redirect::to(&format!("{}settings/", tool(key).href)).into_response()
}

pub(crate) async fn apps_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    catalogue(&state, &headers, true, &q).await
}

pub(crate) async fn tools_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    catalogue(&state, &headers, false, &q).await
}

type Tabs = &'static [(&'static str, &'static str, Option<&'static str>)];

/// The Tools hub's tabs: what a tool is for.
const TOOL_TABS: Tabs = &[
    ("all", "All tools", None),
    ("content", "Content", Some("content")),
    ("audience", "Audience", Some("audience")),
    ("site", "Site", Some("site")),
    ("team", "Team", Some("team")),
];

/// Which tab a tool is under.
fn tool_group(key: &str) -> &'static str {
    match key {
        "ads" | "affiliates" | "announcement" | "comments" | "crm" | "enquiries" | "popups" | "reviews" | "support" => {
            "audience"
        }
        "backups" | "builder" | "dummies" | "maintenance" | "navigations" | "routes" => "site",
        "moderation" | "people" | "workflows" => "team",
        _ => "content",
    }
}

/// The Tools hub and the Apps hub: the same search and tabs over different
/// cards, split by [`APPS`]. An app's card (`apps_hub.rs`) is a picture with a
/// switch; a tool's is a small one that leads with how the tool stands.
async fn catalogue(state: &AppState, headers: &HeaderMap, apps: bool, query: &HashMap<String, String>) -> Response {
    let actor = match require_role(state, headers, Role::Administrator).await {
        Ok(actor) => actor,
        Err(response) => return response,
    };
    let mut states = tool_states(state).await;
    states.extend(crate::tool_finder::former_module_states(state).await);
    let inside = crate::tool_finder::things_inside(state).await;
    // Only the tools this viewer may open — the middleware refuses the rest,
    // and a card that answers "Not allowed" is worse than no card.
    let grants = crate::permissions::grants_for(state, actor.role);
    let visible: Vec<&Tool> = TOOLS
        .iter()
        .filter(|t| is_app(t.key) == apps)
        .filter(|t| {
            // Permissions is Owner-only and deliberately outside the matrix,
            // so it is not offered to anybody else — see
            // `crate::permissions::UNGRANTABLE`.
            if crate::permissions::UNGRANTABLE.contains(&t.key) {
                return actor.role == Role::Owner;
            }
            grants.tools.access(t.key).may_read()
        })
        .collect();
    const APP_TABS: Tabs = &[("all", "All apps", None), ("on", "On", Some("on")), ("off", "Off", Some("off"))];
    let tabs = if apps { APP_TABS } else { TOOL_TABS };
    let show = query
        .get("filter")
        .and_then(|asked| tabs.iter().find(|(key, _, _)| key == asked))
        .map_or("all", |(key, _, _)| *key);
    let mut counts: HashMap<String, i64> = HashMap::new();
    let visible: Vec<&Tool> = visible
        .into_iter()
        .filter(|t| {
            let tab = match apps {
                true if crate::apps_hub::is_on(state, t.key) => "on",
                true => "off",
                false => tool_group(t.key),
            };
            *counts.entry(tab.to_string()).or_insert(0) += 1;
            show == "all" || show == tab
        })
        .collect();
    let cards: String = visible
        .iter()
        .map(|t| {
            let (on, line) = states.get(t.key).cloned().unwrap_or((false, String::new()));
            // What the search box matches inside this tool: its own headings
            // and fields, then what staff made in it. Escaped JSON in an
            // attribute, read by `tools-finder.js` and placed with
            // textContent.
            let mut phrases: Vec<String> =
                crate::tool_finder::content_of(t.key).iter().map(|p| p.to_string()).collect();
            phrases.extend(
                crate::settings::settings_entries(Some(t.key))
                    .into_iter()
                    .filter(|entry| grants.settings.access(entry.group).may_read())
                    .map(|entry| entry.title),
            );
            if let Some(made) = inside.get(t.key) {
                phrases.extend(made.iter().cloned());
            }
            if apps {
                let find = serde_json::Value::from(phrases).to_string();
                let may_write = grants.tools.access(t.key).may_write();
                return crate::apps_hub::card(state, t, &esc(&find), &line, may_write, show);
            }
            format!(
                r#"<a class="tool-card" href="{href}" data-tool="{key}" data-find="{find}">
<div class="tool-top"><span class="ic tint-{tint}">{icon}</span><h2>{title}</h2></div>
<div class="tool-text"><p title="{description}">{description}</p></div>
<span class="tool-found" hidden></span>
{state}</a>"#,
                href = t.href,
                key = esc(t.key),
                find = esc(&serde_json::Value::from(phrases).to_string()),
                tint = t.tint,
                icon = svg(t.icon),
                title = esc(t.title),
                description = esc(t.description),
                state = if line.is_empty() {
                    String::new()
                } else {
                    format!(r#"<span class="tool-state{}"><i></i>{}</span>"#, if on { " on" } else { "" }, esc(&line))
                },
            )
        })
        .collect();
    let (title, key, sub, noun) = if apps {
        ("Apps", "apps", "Complete applications that run inside your site. Switch one on and its pages join the site; switch it off and they leave, with everything in it kept.", "apps")
    } else {
        (
            "Tools",
            "tools",
            "Everything that runs this publication — its audience, its pages, its reports and the people behind it.",
            "tools",
        )
    };
    page_for_role(actor.role, title, key, Some(&actor.user), &format!(
        r#"<header class="page-head rise"><div><h1>{title}</h1>
<p class="sub">{sub}</p></div></header>
{banner}
<div class="tool-finder rise" style="--i:1" role="search">
<span class="tool-finder-ic" aria-hidden="true">{search}</span>
<input type="search" id="tool-find" placeholder="Search {n} {noun} and everything in them" aria-label="Search {noun}" autocomplete="off" spellcheck="false" aria-controls="tool-grid" data-one="{one}" data-many="{noun}">
<span class="tool-finder-count" id="tool-find-count" role="status" aria-live="polite"></span>
</div>
{tabs}
<div class="tool-grid{grid} rise" style="--i:2" id="tool-grid">{cards}</div>
<div class="card padded tool-none rise" id="tool-none" hidden>
<p><b>No {one} matches “<span id="tool-none-q"></span>”.</b></p>
<p class="muted">The search box in the sidebar also looks through posts, pages, members and every setting.</p>
<button class="btn tonal" type="button" data-omni-open>{search} Search everything</button>
</div>
<noscript><style>.tool-finder{{display:none}}</style></noscript>
<script src="{assets}/tools-finder.js?v={hash}" defer></script>"#,
        search = svg("search"),
        title = title,
        sub = sub,
        noun = noun,
        one = if apps { "app" } else { "tool" },
        banner = flash_banner(query),
        tabs = seg_filter_bar(tabs, if apps { "/vuuut/apps/" } else { "/vuuut/tools/" }, show, "", &counts),
        grid = if apps { " app-grid" } else { "" },
        n = visible.len(),
        assets = ASSETS,
        hash = finder_script_hash(),
    ), true).into_response()
}

fn finder_script_hash() -> &'static str {
    static HASH: std::sync::LazyLock<String> =
        std::sync::LazyLock::new(|| crate::asset_hash(include_str!("../assets/tools-finder.js")));
    &HASH
}

// ---------------------------------------------------------------------------
// redirects
// ---------------------------------------------------------------------------

/// One rule as the editor holds it: old address, new address, 301 or not.
type Rule = (String, String, bool);

/// Characters that make a `from` a pattern rather than a plain path. A dot
/// is left out: `/feed.xml` is a path to anyone reading it.
fn is_pattern(from: &str) -> bool {
    from.chars().any(|c| "^$*+?()[]{}|\\".contains(c))
}

fn redirect_row(i: Option<usize>, rule: &Rule, hit: bool) -> String {
    let (from, to, permanent) = rule;
    let pattern = is_pattern(from);
    format!(
        r#"<div class="rx-row{hit}" data-row>
<span class="rx-num" data-num>{num}</span>
<label class="rx-cell rx-status-cell"><span class="rx-lbl">Type</span><select name="status" class="rx-in" aria-label="Type">
<option value="301"{p}>301 · Permanent</option><option value="302"{t}>302 · Temporary</option></select></label>
<label class="rx-cell"><span class="rx-lbl">When someone visits</span><input class="rx-in mono" name="from" value="{from}" aria-label="When someone visits" placeholder="/old-post/" data-from spellcheck="false" autocomplete="off"></label>
<span class="rx-arrow" aria-hidden="true">{arrow}</span>
<label class="rx-cell"><span class="rx-lbl">Send them to</span><input class="rx-in mono" name="to" value="{to}" aria-label="Send them to" placeholder="/new-post/ or https://…" spellcheck="false" autocomplete="off"></label>
<span class="chip rx-kind{pat}" data-kind title="Exact matches one address. A pattern is a regular expression and can match many; use $1, $2 in the destination for what it captured.">{kind}</span>
<div class="rx-tools">{tools}</div>
</div>"#,
        hit = if hit { " rx-hit" } else { "" },
        num = i.map(|i| (i + 1).to_string()).unwrap_or_default(),
        p = if *permanent { " selected" } else { "" },
        t = if *permanent { "" } else { " selected" },
        from = esc(from),
        to = esc(to),
        arrow = svg("chevron"),
        pat = if pattern { " pat" } else { "" },
        kind = if pattern { "Pattern" } else { "Exact" },
        tools = row_tools("rule"),
    )
}

fn row_tools(what: &str) -> String {
    format!(
        r#"<button class="icon-btn" type="button" data-move="up" title="Move up" aria-label="Move {what} up">{up}</button>
<button class="icon-btn" type="button" data-move="down" title="Move down" aria-label="Move {what} down">{down}</button>
<button class="icon-btn danger" type="button" data-remove-row title="Remove" aria-label="Remove {what}">{del}</button>"#,
        up = svg("up"),
        down = svg("down"),
        del = svg("delete"),
    )
}

/// The line of figures over both screens of Routes & Redirects.
async fn rr_stats(state: &AppState) -> String {
    let rules = state.redirects.read().await.rules().to_vec();
    let permanent = rules.iter().filter(|r| r.permanent).count();
    let (collections, custom) = match load_route_settings(state).await.0 {
        Ok(s) => (s.collections.len(), s.routes.len()),
        Err(_) => (0, 0),
    };
    let stat = |value: String, label: &str| format!(r#"<span class="rr-stat"><b>{value}</b> {}</span>"#, esc(label));
    format!(
        r#"<p class="rr-stats rise" style="--i:1">{s1}{s2}{s3}{s4}<span class="rr-order" title="The order the site answers an address in">Redirects → custom routes → collections → pages → archives</span></p>"#,
        s1 = stat(collections.to_string(), if collections == 1 { "collection" } else { "collections" }),
        s2 = stat(custom.to_string(), if custom == 1 { "custom route" } else { "custom routes" }),
        s3 = stat(permanent.to_string(), "permanent redirects"),
        s4 = stat((rules.len() - permanent).to_string(), "temporary"),
    )
}

/// Put a line straight under the page header.
fn with_nav(html: &str, nav: &str) -> String {
    match html.find("</header>") {
        Some(i) => format!("{}{nav}{}", &html[..i + "</header>".len()], &html[i + "</header>".len()..]),
        None => format!("{nav}{html}"),
    }
}

async fn redirects_file_text(state: &AppState) -> Option<String> {
    tokio::fs::read_to_string(state.config.content_path().join("redirects.yaml")).await.ok()
}

fn redirects_html(rules: &[Rule], banner: &str, test: &str, file: Option<&str>, hit: Option<usize>) -> String {
    let rows: String = rules.iter().enumerate().map(|(i, r)| redirect_row(Some(i), r, hit == Some(i))).collect();
    let template = redirect_row(None, &(String::new(), String::new(), true), false);
    let file_view = match file {
        Some(text) if !text.trim().is_empty() => format!(
            r#"<details class="file-view"><summary>{eye} View redirects.yaml as it is on disk</summary><pre>{text}</pre></details>"#,
            eye = svg("eye"),
            text = esc(text),
        ),
        _ => r#"<p class="muted" style="margin:10px 0 0">There is no redirects.yaml yet; saving rules here writes one.</p>"#.into(),
    };
    format!(
        r#"{head}{banner}
<div class="section">Test an address</div>
<div class="card padded rise" style="--i:1">
<form method="get" action="/vuuut/routes/redirects/" class="inline-form">
<label class="field" style="flex:1;min-width:220px"><input name="test" value="{test_value}" placeholder="/an-old-post/" spellcheck="false" class="code"><span>Address on this site</span></label>
<button class="btn tonal" type="submit">{search} Test</button></form>
{test}
<p class="muted" style="margin:10px 0 0">Tests the saved rules. Redirects run before anything else on the site, so a rule here wins over a post at the same address.</p>
</div>

<div class="section">Rules · tried top to bottom, first match wins</div>
<form method="post" action="/vuuut/routes/redirects/" id="redirects-form" class="rise" style="--i:2">
<div class="card rx-card">
<div class="rx-list" id="rx-list">{rows}
<div class="rx-empty"><span class="ic tint-blue">{link}</span><div><b>No redirects yet</b><span>Add a rule below, or upload a redirects file.</span></div></div>
</div>
<div class="rx-foot"><button class="btn tonal small" type="button" data-add-row="rx-template" data-target="rx-list">{add} Add rule</button>
<span class="muted">Leave a row empty to drop it. Nothing changes on the site until you save.</span></div>
</div>
</form>
<template id="rx-template">{template}</template>

<div class="section">File</div>
<div class="card padded rise" style="--i:3">
<div style="display:flex;gap:12px;align-items:center;flex-wrap:wrap">
<a class="btn tonal small" href="/vuuut/routes/redirects/download/">{download} Download redirects.yaml</a>
<form method="post" action="/vuuut/routes/redirects/upload/" enctype="multipart/form-data" style="display:flex;gap:12px;align-items:center;flex-wrap:wrap;margin:0" data-confirm="Replace every rule|The uploaded file replaces all the rules above.">
<input type="file" name="file" accept=".yaml,.yml,.json" required class="filefield">
<button class="btn tonal small" type="submit">{upload} Upload &amp; replace</button></form></div>
<p class="muted" style="margin:10px 0 0">Ghost-compatible format — <code>301:</code> and <code>302:</code> groups, or a <code>redirects.json</code> list. The file is checked before it replaces anything.</p>
{file_view}
</div>
<script src="{assets}/tools-editor.js" defer></script>"#,
        head = tool_head("routes", Some("redirects-form"), ""),
        banner = banner,
        test_value = "",
        search = svg("search"),
        test = test,
        rows = rows,
        link = svg("link"),
        add = svg("add"),
        template = template,
        download = svg("import"),
        upload = svg("upload"),
        file_view = file_view,
        assets = ASSETS,
    )
}

/// The tester's verdict for one address against the saved rules.
fn redirect_test_html(redirects: &vuuut_routing::redirects::Redirects, raw: &str) -> (String, Option<usize>) {
    let (path, query) = split_test_address(raw);
    match redirects.match_rule(&path, query.as_deref()) {
        Some((i, target, permanent)) => (
            format!(
                r#"<div class="test-result hit"><span class="ic tint-green">{check}</span><div><b>Rule {n} catches <code>{path}</code></b>
<span>Visitors are sent to <code>{target}</code> with a {code} ({kind}). The rule is highlighted below.</span></div></div>"#,
                check = svg("check"),
                n = i + 1,
                path = esc(&path),
                target = esc(&target),
                code = if permanent { 301 } else { 302 },
                kind = if permanent {
                    "permanent — browsers and search engines remember it"
                } else {
                    "temporary — nothing is remembered"
                },
            ),
            Some(i),
        ),
        None => (
            format!(
                r#"<div class="test-result"><span class="ic tint-slate">{flag}</span><div><b>No rule catches <code>{path}</code></b>
<span>The site serves it as usual. <a href="/vuuut/routes/?test={q}">See what it renders in Routes</a>.</span></div></div>"#,
                flag = svg("flag"),
                path = esc(&path),
                q = esc(&form_urlencoded::byte_serialize(path.as_bytes()).collect::<String>()),
            ),
            None,
        ),
    }
}

/// Accept a full URL as readily as a path: the part after the host is what
/// the rules see.
fn split_test_address(raw: &str) -> (String, Option<String>) {
    let mut s = raw.trim();
    if let Some(rest) = s.strip_prefix("http://").or_else(|| s.strip_prefix("https://")) {
        s = rest.find('/').map(|i| &rest[i..]).unwrap_or("/");
    }
    let (path, query) = match s.split_once('?') {
        Some((p, q)) => (p, Some(q.to_string())),
        None => (s, None),
    };
    let path = if path.starts_with('/') { path.to_string() } else { format!("/{path}") };
    (path, query)
}

fn test_value_input(html: String, value: &str) -> String {
    html.replacen(r#"<input name="test" value="""#, &format!(r#"<input name="test" value="{}""#, esc(value)), 1)
}

pub(crate) async fn redirects_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match require_role(&state, &headers, Role::Administrator).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let redirects = state.redirects.read().await.clone();
    let rules: Vec<Rule> = redirects.rules().iter().map(|r| (r.from_raw.clone(), r.to.clone(), r.permanent)).collect();
    let tested = q.get("test").map(|t| t.trim()).filter(|t| !t.is_empty());
    let (test, hit) = match tested {
        Some(t) => match redirect_test_html(&redirects, t) {
            (_, None) => {
                let tree = state.router.read().await.clone();
                (
                    format!(
                        r#"<p class="rr-then">No redirect rule catches it, so routing answers:</p>{}"#,
                        route_test_html(&state, &tree, t).await
                    ),
                    None,
                )
            }
            hit => hit,
        },
        None => (String::new(), None),
    };
    let file = redirects_file_text(&state).await;
    let html = redirects_html(&rules, &flash_banner(&q), &test, file.as_deref(), hit);
    let html = test_value_input(html, tested.unwrap_or(""));
    let html = with_nav(&html, &rr_stats(&state).await);
    page_for_role(actor.role, "Redirects", "tools", Some(&actor.user), &html, true).into_response()
}

/// Parse, write and swap in a redirects file. Nothing is written unless it parses.
async fn apply_redirects(state: &AppState, text: &str) -> Result<usize, String> {
    let parsed =
        vuuut_routing::redirects::parse_redirects_yaml(text).map_err(|e| format!("Not a valid redirects file: {e}"))?;
    let path = state.config.content_path().join("redirects.yaml");
    tokio::fs::write(&path, text).await.map_err(|e| format!("Could not write redirects.yaml: {e}"))?;
    let count = parsed.rules().len();
    *state.redirects.write().await = Arc::new(parsed);
    fire_site_changed(state);
    Ok(count)
}

pub(crate) async fn redirects_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(pairs): Form<Vec<(String, String)>>,
) -> Response {
    let actor = match require_role(&state, &headers, Role::Administrator).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    // Each row posts status, from, to — in that order — so a status starts a row.
    let mut rows: Vec<Rule> = Vec::new();
    for (key, value) in pairs {
        match key.as_str() {
            "status" => rows.push((String::new(), String::new(), value != "302")),
            "from" => {
                if let Some(r) = rows.last_mut() {
                    r.0 = value.trim().to_string()
                }
            }
            "to" => {
                if let Some(r) = rows.last_mut() {
                    r.1 = value.trim().to_string()
                }
            }
            _ => {}
        }
    }
    rows.retain(|(from, to, _)| !(from.is_empty() && to.is_empty()));

    let mut errors = Vec::new();
    for (i, (from, to, _)) in rows.iter().enumerate() {
        if let Err(e) = vuuut_routing::redirects::validate_from(from) {
            errors.push(format!("Rule {}: {e}", i + 1));
        }
        if to.is_empty() {
            errors.push(format!("Rule {}: where should “{from}” go?", i + 1));
        }
    }
    let mut seen = HashSet::new();
    for (i, (from, _, _)) in rows.iter().enumerate() {
        if !from.is_empty() && !seen.insert(from.clone()) {
            errors.push(format!(
                "Rule {}: “{from}” is already handled by an earlier rule, so this one would never run.",
                i + 1
            ));
        }
    }

    let result = if errors.is_empty() {
        apply_redirects(&state, &vuuut_routing::redirects::to_yaml(&rows)).await.map_err(|e| vec![e])
    } else {
        Err(errors)
    };
    match result {
        Ok(n) => tool_flash(
            "/vuuut/routes/redirects/",
            "ok",
            &format!("Redirects saved — {} in force.", plural(n, "rule", "rules")),
        ),
        Err(errors) => {
            // Re-render what was posted, so a typo does not cost the other rows.
            let banner = format!(
                r#"<div class="banner error rise" style="--i:1">{warn}<div class="msg"><b>Nothing was saved.</b><ul style="margin:6px 0 0;padding-left:18px">{items}</ul></div></div>"#,
                warn = svg("flag"),
                items = errors.iter().map(|e| format!("<li>{}</li>", esc(e))).collect::<String>(),
            );
            let file = redirects_file_text(&state).await;
            let html = test_value_input(redirects_html(&rows, &banner, "", file.as_deref(), None), "");
            let html = with_nav(&html, &rr_stats(&state).await);
            (
                StatusCode::UNPROCESSABLE_ENTITY,
                page_for_role(actor.role, "Redirects", "tools", Some(&actor.user), &html, true),
            )
                .into_response()
        }
    }
}

/// The current redirects.yaml. A site that has never had any gets the
/// neutral document rather than an error.
pub(crate) async fn redirects_download(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = require_role(&state, &headers, Role::Administrator).await {
        return r;
    }
    let body = redirects_file_text(&state).await.unwrap_or_else(|| "# No redirects configured yet.\n".to_string());
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/yaml; charset=utf-8"),
            (header::CONTENT_DISPOSITION, "attachment; filename=\"redirects.yaml\""),
        ],
        body,
    )
        .into_response()
}

pub(crate) async fn redirects_upload(
    State(state): State<AppState>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Response {
    if let Err(r) = require_role(&state, &headers, Role::Administrator).await {
        return r;
    }
    let back = "/vuuut/routes/redirects/";
    while let Ok(Some(field)) = multipart.next_field().await {
        if !matches!(field.name(), Some("file" | "redirects")) {
            continue;
        }
        let text = match field.text().await {
            Ok(t) => t,
            Err(e) => return tool_flash_or_json(&headers, back, "error", &format!("Upload failed: {e}")),
        };
        return match apply_redirects(&state, &text).await {
            Ok(n) => tool_flash_or_json(
                &headers,
                back,
                "ok",
                &format!("Redirects uploaded — {} in force.", plural(n, "rule", "rules")),
            ),
            Err(e) => tool_flash_or_json(&headers, back, "error", &e),
        };
    }
    tool_flash_or_json(&headers, back, "error", "No file was uploaded.")
}

// ---------------------------------------------------------------------------
// routes
// ---------------------------------------------------------------------------

/// The routes file as text (the default when there is none), and its parse.
async fn load_route_settings(state: &AppState) -> (Result<RouteSettings, String>, String, bool) {
    let (text, on_disk) = match tokio::fs::read_to_string(state.config.content_path().join("routes.yaml")).await {
        Ok(t) => (t, true),
        Err(_) => (vuuut_routing::DEFAULT_ROUTES_YAML.to_string(), false),
    };
    (vuuut_routing::routes_yaml::parse_routes_yaml(&text).map_err(|e| e.message()), text, on_disk)
}

/// A YAML value as one line an input can hold: strings bare, anything
/// structured as JSON (which YAML reads back).
fn yaml_inline(v: &Option<serde_yaml::Value>) -> String {
    match v {
        None | Some(serde_yaml::Value::Null) => String::new(),
        Some(serde_yaml::Value::String(s)) => s.clone(),
        Some(serde_yaml::Value::Number(n)) => n.to_string(),
        Some(serde_yaml::Value::Bool(b)) => b.to_string(),
        Some(other) => serde_json::to_string(other).unwrap_or_default(),
    }
}

fn yaml_from_input(s: &str) -> Option<serde_yaml::Value> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    Some(serde_yaml::from_str(s).unwrap_or_else(|_| serde_yaml::Value::String(s.to_string())))
}

fn opt(s: &str) -> Option<String> {
    let s = s.trim();
    (!s.is_empty()).then(|| s.to_string())
}

fn split_templates(s: &str) -> Vec<String> {
    s.split(',').map(str::trim).filter(|t| !t.is_empty()).map(str::to_string).collect()
}

fn rt_field(name: &str, label: &str, value: &str, placeholder: &str, extra: &str) -> String {
    format!(
        r#"<label class="field"><input name="{name}" value="{value}" placeholder="{placeholder}" spellcheck="false" autocomplete="off" class="code"{extra}><span>{label}</span></label>"#,
        name = name,
        value = esc(value),
        placeholder = esc(placeholder),
        label = esc(label),
        extra = extra,
    )
}

/// Where the published posts land under the current routes: per
/// collection, how many and a couple of real addresses — and how many land
/// nowhere at all.
struct Landing {
    by_collection: HashMap<String, (usize, Vec<String>)>,
    orphans: usize,
    total: usize,
}

async fn post_landing(state: &AppState, tree: &RouterTree) -> Landing {
    let posts: Vec<_> = repos::posts::all_published(&state.db)
        .await
        .unwrap_or_default()
        .into_iter()
        .filter(|p| p.post_type == "post")
        .take(2000)
        .collect();
    let rel = repos::posts::load_relations(&state.db, &posts).await.unwrap_or_default();
    let mut landing = Landing { by_collection: HashMap::new(), orphans: 0, total: posts.len() };
    for post in &posts {
        let data = vuuut_core::models::post_to_json(post, &rel.authors_for(&post.id), &rel.tags_for(&post.id), "");
        match tree.permalink_for(&data) {
            Some((name, permalink)) => {
                let entry = landing.by_collection.entry(name).or_default();
                entry.0 += 1;
                if entry.1.len() < 2 {
                    entry.1.push(vuuut_routing::tree::build_permalink(&permalink, &data));
                }
            }
            None => landing.orphans += 1,
        }
    }
    landing
}

fn collection_card(i: Option<usize>, c: &CollectionEntry, landing: Option<&Landing>) -> String {
    let live = match (i, landing) {
        (Some(_), Some(l)) => {
            let name = vuuut_routing::tree::route_name(&c.path);
            match l.by_collection.get(&name) {
                Some((n, examples)) => format!(
                    r#"<p class="rt-live on"><i></i>{count} land here{eg}</p>"#,
                    count = plural(*n, "published post", "published posts"),
                    eg = if examples.is_empty() {
                        String::new()
                    } else {
                        format!(" · e.g. {}", examples.iter().map(|e| format!("<code>{}</code>", esc(e))).collect::<Vec<_>>().join(", "))
                    },
                ),
                None => r#"<p class="rt-live"><i></i>No published post lands here — an earlier collection takes them, or none match the filter.</p>"#.into(),
            }
        }
        _ => r#"<p class="rt-live"><i></i>New — save to see which posts land here.</p>"#.into(),
    };
    format!(
        r#"<div class="rt-card" data-row>
<input type="hidden" name="c_start" value="1">
<div class="rt-head"><span class="rt-num" data-num>{num}</span><span class="chip tonal">Collection</span>
<span class="rt-title">{title}</span><div class="rx-tools">{tools}</div></div>
<div class="rt-grid">
{path}{permalink}{filter}{templates}{order}{limit}
<label class="field fixed"><select name="c_rss"><option value="on"{rss_on}>On</option><option value="off"{rss_off}>Off</option></select><span>RSS feed</span>{car}</label>
{data}
</div>
{live}
</div>"#,
        num = i.map(|i| (i + 1).to_string()).unwrap_or_default(),
        title = if c.path.is_empty() {
            "Lists posts at an address, and gives each post its own".to_string()
        } else {
            format!("Lists at <code>{}</code> · each post at <code>{}</code>", esc(&c.path), esc(&c.permalink))
        },
        tools = row_tools("collection"),
        path = rt_field("c_path", "Listed at", &c.path, "/blog/", " required"),
        permalink = rt_field("c_permalink", "Each post's address", &c.permalink, "/blog/{slug}/", " required"),
        filter = rt_field(
            "c_filter",
            "Which posts (filter)",
            c.filter.as_deref().unwrap_or(""),
            "tag:blog — empty takes the rest",
            ""
        ),
        templates =
            rt_field("c_templates", "Template", &c.templates.join(", "), "index — theme default when empty", ""),
        order = rt_field("c_order", "Order", c.order.as_deref().unwrap_or(""), "published_at desc", ""),
        limit = rt_field("c_limit", "Posts per page", &yaml_inline(&c.limit), "theme default", ""),
        rss_on = if c.rss != Some(false) { " selected" } else { "" },
        rss_off = if c.rss == Some(false) { " selected" } else { "" },
        car = SELECT_CARET,
        data = rt_field("c_data", "Data", &yaml_inline(&c.data), "page.blog", ""),
        live = live,
    )
}

fn route_card(i: Option<usize>, r: &RouteEntry) -> String {
    let channel = r.filter.is_some();
    format!(
        r#"<div class="rt-card" data-row>
<input type="hidden" name="r_start" value="1">
<div class="rt-head"><span class="rt-num" data-num>{num}</span><span class="chip {kind_cls}" data-route-kind>{kind}</span>
<span class="rt-title">{title}</span><div class="rx-tools">{tools}</div></div>
<div class="rt-grid">
{path}{templates}{filter}{order}{limit}{data}{ctype}
</div>
<p class="rt-live"><i></i>{explain}</p>
</div>"#,
        num = i.map(|i| (i + 1).to_string()).unwrap_or_default(),
        kind_cls = if channel { "published" } else { "tonal" },
        kind = if channel { "Channel" } else { "Template page" },
        title =
            if r.path.is_empty() { "A fixed address".to_string() } else { format!("<code>{}</code>", esc(&r.path)) },
        tools = row_tools("route"),
        path = rt_field("r_path", "Address", &r.path, "/about/team/", " required"),
        templates = rt_field("r_templates", "Template", &r.templates.join(", "), "team", ""),
        filter = rt_field(
            "r_filter",
            "Filter — makes it a channel",
            r.filter.as_deref().unwrap_or(""),
            "tag:podcast",
            " data-route-filter"
        ),
        order = rt_field("r_order", "Order", r.order.as_deref().unwrap_or(""), "published_at desc", ""),
        limit = rt_field("r_limit", "Posts per page", &yaml_inline(&r.limit), "theme default", ""),
        data = rt_field("r_data", "Data", &yaml_inline(&r.data), "page.team", ""),
        ctype = rt_field("r_content_type", "Content type", r.content_type.as_deref().unwrap_or(""), "text/html", ""),
        explain = if channel {
            "A channel lists the posts matching its filter, paginated — without taking them out of their collection."
        } else {
            "Renders the template at exactly this address. Give it Data to hand the template a post, page or tag."
        },
    )
}

fn describe_templates(t: &[String]) -> String {
    if t.is_empty() {
        "the theme's default template".into()
    } else {
        format!("template <code>{}</code>", t.iter().map(|x| esc(x)).collect::<Vec<_>>().join("</code>, then <code>"))
    }
}

/// What the router does with one address, in words.
async fn route_test_html(state: &AppState, tree: &RouterTree, raw: &str) -> String {
    let (path, query) = split_test_address(raw);
    let redirects = state.redirects.read().await.clone();
    if let Some((i, target, _)) = redirects.match_rule(&path, query.as_deref()) {
        return format!(
            r#"<div class="test-result"><span class="ic tint-blue">{link}</span><div><b>Redirected before routing</b>
<span><a href="/vuuut/routes/redirects/?test={q}">Redirect rule {n}</a> sends <code>{path}</code> to <code>{target}</code>, so no route is consulted.</span></div></div>"#,
            link = svg("link"),
            q = esc(&form_urlencoded::byte_serialize(path.as_bytes()).collect::<String>()),
            n = i + 1,
            path = esc(&path),
            target = esc(&target),
        );
    }
    let normalised = if path.ends_with('/') || path.contains('.') { path.clone() } else { format!("{path}/") };
    let found = |kind: &str, detail: String| {
        format!(
            r#"<div class="test-result hit"><span class="ic tint-green">{check}</span><div><b>{kind}</b><span>{detail}</span></div></div>"#,
            check = svg("check"),
        )
    };
    match tree.match_path(&normalised) {
        Some(RouteMatch::Preview { .. }) => {
            found("Post preview", "A preview link for a draft — not a public address.".into())
        }
        Some(RouteMatch::Channel { path: p, templates, page, .. }) => found(
            "Channel",
            format!(
                "Custom route <code>{}</code> lists the posts matching its filter (page {page}), rendered with {}.",
                esc(&p),
                describe_templates(&templates)
            ),
        ),
        Some(RouteMatch::Custom { templates, .. }) => found(
            "Template page",
            format!("A custom route renders {} at exactly this address.", describe_templates(&templates)),
        ),
        Some(RouteMatch::CollectionIndex { path: p, templates, page, .. }) => found(
            "Collection index",
            format!(
                "The list of posts in collection <code>{}</code>, page {page}, rendered with {}.",
                esc(&p),
                describe_templates(&templates)
            ),
        ),
        Some(RouteMatch::CollectionEntry { collection, permalink, slug }) => {
            let post = repos::posts::find_by_slug(&state.db, &slug, "post", true).await.ok().flatten();
            let what = match post {
                Some(p) => format!("the post “{}”", esc(p.title.as_deref().unwrap_or("Untitled"))),
                None => "a post — but no published post has that slug, so visitors get a 404".into(),
            };
            found(
                "Post",
                format!(
                    "Matches <code>{}</code> in collection <b>{}</b> with slug <code>{}</code>: {what}.",
                    esc(&permalink),
                    esc(&collection),
                    esc(&slug)
                ),
            )
        }
        Some(RouteMatch::Rss { base, .. }) => found("RSS feed", format!("The feed for <code>{}</code>.", esc(&base))),
        Some(RouteMatch::StaticPage { slug }) => {
            let page = repos::posts::find_by_slug(&state.db, &slug, "page", true).await.ok().flatten();
            match page {
                Some(p) => found(
                    "Page",
                    format!(
                        "The page “{}”. Pages always live at <code>/{{slug}}/</code>.",
                        esc(p.title.as_deref().unwrap_or("Untitled"))
                    ),
                ),
                None => format!(
                    r#"<div class="test-result"><span class="ic tint-amber">{flag}</span><div><b>Not found</b><span>This is where a page with slug <code>{}</code> would live, but there is none — visitors get a 404.</span></div></div>"#,
                    esc(&slug),
                    flag = svg("flag"),
                ),
            }
        }
        Some(RouteMatch::Taxonomy { kind, slug, permalink, page }) => found(
            match kind {
                vuuut_routing::tree::TaxonomyKind::Tag => "Tag archive",
                vuuut_routing::tree::TaxonomyKind::Author => "Author archive",
            },
            format!("Posts with slug <code>{}</code>, page {page}, from <code>{}</code>.", esc(&slug), esc(&permalink)),
        ),
        None => format!(
            r#"<div class="test-result"><span class="ic tint-amber">{flag}</span><div><b>Nothing routes <code>{}</code></b><span>Visitors get a 404.</span></div></div>"#,
            esc(&path),
            flag = svg("flag"),
        ),
    }
}

struct RoutesView<'a> {
    settings: &'a RouteSettings,
    banner: &'a str,
    test_value: &'a str,
    test: &'a str,
    file: &'a str,
    on_disk: bool,
    landing: Option<&'a Landing>,
}

fn routes_html(v: RoutesView) -> String {
    let s = v.settings;
    let collections: String =
        s.collections.iter().enumerate().map(|(i, c)| collection_card(Some(i), c, v.landing)).collect();
    let routes: String = s.routes.iter().enumerate().map(|(i, r)| route_card(Some(i), r)).collect();
    let blank_c = CollectionEntry {
        path: String::new(),
        permalink: String::new(),
        template: None,
        templates: vec![],
        filter: None,
        order: None,
        limit: None,
        data: None,
        rss: None,
    };
    let blank_r = RouteEntry {
        path: String::new(),
        template: None,
        templates: vec![],
        filter: None,
        order: None,
        limit: None,
        data: None,
        content_type: None,
    };
    let summary = match v.landing {
        Some(l) => {
            let orphans = if l.orphans > 0 {
                format!(r#" <span class="chip error">{} with no address</span>"#, plural(l.orphans, "post", "posts"))
            } else {
                String::new()
            };
            format!(
                r#"<p class="muted rise" style="--i:1;margin:0 0 4px">{} published.{orphans} Pages always live at <code>/{{slug}}/</code>; everything else follows the rules below.</p>"#,
                plural(l.total, "post", "posts")
            )
        }
        None => String::new(),
    };
    let tax = |name: &str, label: &str, value: &Option<String>, default: &str, ex: &str| -> String {
        format!(
            r#"<div class="rt-tax"><label class="switch-line"><input type="checkbox" name="{name}_on" value="1"{on}><span><b>{label}</b><span class="muted">{ex}</span></span></label>
{field}</div>"#,
            on = if value.is_some() { " checked" } else { "" },
            field = rt_field(name, "Archive address", value.as_deref().unwrap_or(default), default, ""),
        )
    };
    format!(
        r#"{head}{banner}{summary}
<div class="section">Test an address</div>
<div class="card padded rise" style="--i:1">
<form method="get" action="/vuuut/routes/" class="inline-form">
<label class="field" style="flex:1;min-width:220px"><input name="test" value="{test_value}" placeholder="/blog/hello-world/" spellcheck="false" class="code"><span>Address on this site</span></label>
<button class="btn tonal" type="submit">{search} Test</button></form>
{test}
<p class="muted" style="margin:10px 0 0">Answers from the saved routes. Order of precedence: redirects, then custom routes, then collections, then pages, then tag and author archives.</p>
</div>

<form method="post" action="/vuuut/routes/" id="routes-form">
<div class="section">Collections · a post belongs to the first one whose filter it matches</div>
<div class="rt-list rise" style="--i:2" id="rt-collections">{collections}
<div class="rx-empty"><span class="ic tint-amber">{flag}</span><div><b>No collections</b><span>Without one, posts have no address. Add one — <code>/</code> with <code>/{{slug}}/</code> is the default.</span></div></div>
</div>
<div class="rt-add"><button class="btn tonal small" type="button" data-add-row="rt-c-template" data-target="rt-collections">{add} Add collection</button></div>

<div class="section">Custom routes · checked before collections</div>
<div class="rt-list rise" style="--i:3" id="rt-routes">{routes}
<div class="rx-empty"><span class="ic tint-green">{layout}</span><div><b>No custom routes</b><span>Add one to render a template at a fixed address, or — with a filter — a channel of posts.</span></div></div>
</div>
<div class="rt-add"><button class="btn tonal small" type="button" data-add-row="rt-r-template" data-target="rt-routes">{add} Add route</button></div>

<div class="section">Taxonomies</div>
<div class="card padded rise" style="--i:4">
{tag}{author}
<p class="muted" style="margin:6px 0 0">Switch one off and its archives stop existing. The address must contain <code>{{slug}}</code>.</p>
</div>
</form>
<template id="rt-c-template">{blank_c}</template>
<template id="rt-r-template">{blank_r}</template>

<div class="section">File</div>
<div class="card padded rise" style="--i:5">
<div style="display:flex;gap:12px;align-items:center;flex-wrap:wrap">
<a class="btn tonal small" href="/vuuut/routes/download/">{download} Download routes.yaml</a>
<form method="post" action="/vuuut/routes/upload/" enctype="multipart/form-data" style="display:flex;gap:12px;align-items:center;flex-wrap:wrap;margin:0" data-confirm="Replace all routes|The uploaded file replaces everything above, and the theme is rebuilt against it.">
<input type="file" name="file" accept=".yaml,.yml" required class="filefield">
<button class="btn tonal small" type="submit">{upload} Upload &amp; replace</button></form></div>
<p class="muted" style="margin:10px 0 0">Saving here or uploading checks the routes first, then rebuilds routing and the active theme at once.</p>
<details class="file-view"><summary>{eye} View routes.yaml{disk}</summary><pre>{file}</pre></details>
</div>
<script src="{assets}/tools-editor.js" defer></script>"#,
        head = tool_head("routes", Some("routes-form"), ""),
        banner = v.banner,
        summary = summary,
        test_value = esc(v.test_value),
        search = svg("search"),
        test = v.test,
        collections = collections,
        routes = routes,
        flag = svg("flag"),
        layout = svg("layout"),
        add = svg("add"),
        tag = tax("tag", "Tag archives", &s.taxonomies.tag, "/tag/{slug}/", "A page per tag listing its posts"),
        author = tax(
            "author",
            "Author archives",
            &s.taxonomies.author,
            "/author/{slug}/",
            "A page per author listing their posts"
        ),
        blank_c = collection_card(None, &blank_c, None),
        blank_r = route_card(None, &blank_r),
        download = svg("import"),
        upload = svg("upload"),
        eye = svg("eye"),
        disk = if v.on_disk { "" } else { " (the built-in default — no file on disk yet)" },
        file = esc(v.file),
        assets = ASSETS,
    )
}

pub(crate) async fn routes_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match require_role(&state, &headers, Role::Administrator).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let (parsed, text, on_disk) = load_route_settings(&state).await;
    let tree = state.router.read().await.clone();
    let tested = q.get("test").map(|t| t.trim()).filter(|t| !t.is_empty());
    let test = match tested {
        Some(t) => route_test_html(&state, &tree, t).await,
        None => String::new(),
    };
    let mut banner = flash_banner(&q);
    let settings = match parsed {
        Ok(s) => s,
        Err(e) => {
            banner.push_str(&format!(
                r#"<div class="banner error rise" style="--i:1">{warn}routes.yaml on disk cannot be read ({}). The editor shows nothing from it; upload a corrected file below, or build the routes here and save.</div>"#,
                esc(&e),
                warn = svg("flag"),
            ));
            RouteSettings::default()
        }
    };
    let landing = post_landing(&state, &tree).await;
    let html = routes_html(RoutesView {
        settings: &settings,
        banner: &banner,
        test_value: tested.unwrap_or(""),
        test: &test,
        file: &text,
        on_disk,
        landing: Some(&landing),
    });
    let html = with_nav(&html, &rr_stats(&state).await);
    page_for_role(actor.role, "Routes", "tools", Some(&actor.user), &html, true).into_response()
}

/// Check, write and swap in a routes file, then rebuild the theme against
/// it — a theme's resolvers and template choices come from routes. `Ok`
/// carries a warning when routing changed but the theme could not follow.
async fn apply_routes(state: &AppState, text: &str) -> Result<Option<String>, String> {
    let settings = vuuut_routing::routes_yaml::parse_routes_yaml(text)
        .map_err(|e| format!("Not a valid routes file: {}", e.message()))?;
    let tree = RouterTree::build(&settings).map_err(|e| format!("These routes cannot be routed: {}", e.message()))?;
    let path = state.config.content_path().join("routes.yaml");
    tokio::fs::write(&path, text).await.map_err(|e| format!("Could not write routes.yaml: {e}"))?;
    *state.router.write().await = Arc::new(tree);
    let theme = vuuut_api::themes::active_theme_name(state);
    let warning = vuuut_api::themes::activate(state, &theme)
        .await
        .err()
        .map(|e| format!("Routes are in force, but the theme could not be rebuilt against them: {}", e.message()));
    fire_site_changed(state);
    Ok(warning)
}

/// Read the editor's form back into settings. Every card starts with a
/// `*_start` marker and its fields follow, so order — which decides which
/// collection a post belongs to — is kept exactly as posted.
fn routes_from_form(pairs: &[(String, String)]) -> RouteSettings {
    let mut s = RouteSettings::default();
    let (mut tag_on, mut author_on) = (false, false);
    let (mut tag, mut author) = (String::new(), String::new());
    for (key, value) in pairs {
        let v = value.as_str();
        match key.as_str() {
            "c_start" => s.collections.push(CollectionEntry {
                path: String::new(),
                permalink: String::new(),
                template: None,
                templates: vec![],
                filter: None,
                order: None,
                limit: None,
                data: None,
                rss: None,
            }),
            "r_start" => s.routes.push(RouteEntry {
                path: String::new(),
                template: None,
                templates: vec![],
                filter: None,
                order: None,
                limit: None,
                data: None,
                content_type: None,
            }),
            "tag_on" => tag_on = true,
            "author_on" => author_on = true,
            "tag" => tag = v.trim().to_string(),
            "author" => author = v.trim().to_string(),
            k if k.starts_with("c_") => {
                let Some(c) = s.collections.last_mut() else { continue };
                match k {
                    "c_path" => c.path = v.trim().to_string(),
                    "c_permalink" => c.permalink = v.trim().to_string(),
                    "c_filter" => c.filter = opt(v),
                    "c_templates" => c.templates = split_templates(v),
                    "c_order" => c.order = opt(v),
                    "c_limit" => c.limit = yaml_from_input(v),
                    "c_rss" => c.rss = (v == "off").then_some(false),
                    "c_data" => c.data = yaml_from_input(v),
                    _ => {}
                }
            }
            k if k.starts_with("r_") => {
                let Some(r) = s.routes.last_mut() else { continue };
                match k {
                    "r_path" => r.path = v.trim().to_string(),
                    "r_templates" => r.templates = split_templates(v),
                    "r_filter" => r.filter = opt(v),
                    "r_order" => r.order = opt(v),
                    "r_limit" => r.limit = yaml_from_input(v),
                    "r_data" => r.data = yaml_from_input(v),
                    "r_content_type" => r.content_type = opt(v),
                    _ => {}
                }
            }
            _ => {}
        }
    }
    // A card left completely empty is a row the editor added and never used.
    s.collections.retain(|c| !(c.path.is_empty() && c.permalink.is_empty()));
    s.routes.retain(|r| !r.path.is_empty() || !r.templates.is_empty() || r.filter.is_some());
    for c in &mut s.collections {
        c.template = c.templates.first().cloned();
    }
    for r in &mut s.routes {
        r.template = r.templates.first().cloned();
    }
    s.taxonomies.tag = (tag_on && !tag.is_empty()).then_some(tag);
    s.taxonomies.author = (author_on && !author.is_empty()).then_some(author);
    s
}

fn route_problems(s: &RouteSettings) -> Vec<String> {
    let mut errors = Vec::new();
    let slashed = |p: &str| p.starts_with('/') && p.ends_with('/');
    for (i, c) in s.collections.iter().enumerate() {
        let n = i + 1;
        if !slashed(&c.path) {
            errors.push(format!("Collection {n}: “{}” must start and end with a slash, like /blog/.", c.path));
        }
        if !slashed(&c.permalink) {
            errors.push(format!(
                "Collection {n}: the post address must start and end with a slash, like /blog/{{slug}}/."
            ));
        } else if !["{slug}", "{id}", "{uuid}"].iter().any(|p| c.permalink.contains(p)) {
            errors.push(format!("Collection {n}: the post address needs {{slug}} (or {{id}}) in it, or every post would share one address."));
        }
    }
    for (i, r) in s.routes.iter().enumerate() {
        if !slashed(&r.path) {
            errors.push(format!("Route {}: “{}” must start and end with a slash, like /about/team/.", i + 1, r.path));
        }
    }
    let mut seen = HashSet::new();
    for p in s.collections.iter().map(|c| &c.path).chain(s.routes.iter().map(|r| &r.path)) {
        if !p.is_empty() && !seen.insert(p.clone()) {
            errors.push(format!("“{p}” is used twice; only the first would ever be reached."));
        }
    }
    for (label, v) in [("Tag", &s.taxonomies.tag), ("Author", &s.taxonomies.author)] {
        if let Some(p) = v {
            if !p.contains("{slug}") || !slashed(p) {
                errors.push(format!(
                    "{label} archives: the address must start and end with a slash and contain {{slug}}."
                ));
            }
        }
    }
    errors
}

pub(crate) async fn routes_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(pairs): Form<Vec<(String, String)>>,
) -> Response {
    let actor = match require_role(&state, &headers, Role::Administrator).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let settings = routes_from_form(&pairs);
    let mut errors = route_problems(&settings);
    let yaml = vuuut_routing::routes_yaml::to_yaml(&settings);
    let result = if errors.is_empty() { apply_routes(&state, &yaml).await } else { Err(String::new()) };
    match result {
        Ok(None) => tool_flash("/vuuut/routes/", "ok", "Routes saved — routing and the theme have been rebuilt."),
        Ok(Some(warning)) => tool_flash("/vuuut/routes/", "error", &warning),
        Err(e) => {
            if !e.is_empty() {
                errors.push(e);
            }
            let banner = format!(
                r#"<div class="banner error rise" style="--i:1">{warn}<div class="msg"><b>Nothing was saved — the site is still on its previous routes.</b><ul style="margin:6px 0 0;padding-left:18px">{items}</ul></div></div>"#,
                warn = svg("flag"),
                items = errors.iter().map(|e| format!("<li>{}</li>", esc(e))).collect::<String>(),
            );
            let (_, text, on_disk) = load_route_settings(&state).await;
            let html = routes_html(RoutesView {
                settings: &settings,
                banner: &banner,
                test_value: "",
                test: "",
                file: &text,
                on_disk,
                landing: None,
            });
            let html = with_nav(&html, &rr_stats(&state).await);
            (
                StatusCode::UNPROCESSABLE_ENTITY,
                page_for_role(actor.role, "Routes", "tools", Some(&actor.user), &html, true),
            )
                .into_response()
        }
    }
}

pub(crate) async fn routes_download(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = require_role(&state, &headers, Role::Administrator).await {
        return r;
    }
    let (_, body, _) = load_route_settings(&state).await;
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/yaml; charset=utf-8"),
            (header::CONTENT_DISPOSITION, "attachment; filename=\"routes.yaml\""),
        ],
        body,
    )
        .into_response()
}

/// Upload a routes.yaml. Routing is live configuration, so the file is
/// parsed *and* built into a router tree before anything is written.
pub(crate) async fn routes_upload(
    State(state): State<AppState>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Response {
    if let Err(r) = require_role(&state, &headers, Role::Administrator).await {
        return r;
    }
    let back = "/vuuut/routes/";
    while let Ok(Some(field)) = multipart.next_field().await {
        if !matches!(field.name(), Some("file" | "routes")) {
            continue;
        }
        let text = match field.text().await {
            Ok(t) => t,
            Err(e) => return tool_flash_or_json(&headers, back, "error", &format!("Upload failed: {e}")),
        };
        return match apply_routes(&state, &text).await {
            Ok(None) => {
                tool_flash_or_json(&headers, back, "ok", "Routes uploaded — routing and the theme have been rebuilt.")
            }
            Ok(Some(warning)) | Err(warning) => tool_flash_or_json(&headers, back, "error", &warning),
        };
    }
    tool_flash_or_json(&headers, back, "error", "No file was uploaded.")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairs(v: &[(&str, &str)]) -> Vec<(String, String)> {
        v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }

    #[test]
    fn the_routes_form_keeps_collection_order_and_fields() {
        let s = routes_from_form(&pairs(&[
            ("c_start", "1"),
            ("c_path", "/blog/"),
            ("c_permalink", "/blog/{slug}/"),
            ("c_filter", "tag:blog"),
            ("c_templates", "blog, index"),
            ("c_order", ""),
            ("c_limit", "5"),
            ("c_rss", "off"),
            ("c_data", "page.blog"),
            ("c_start", "1"),
            ("c_path", "/"),
            ("c_permalink", "/{slug}/"),
            ("c_filter", ""),
            ("c_templates", "index"),
            ("c_order", ""),
            ("c_limit", ""),
            ("c_rss", "on"),
            ("c_data", ""),
            ("r_start", "1"),
            ("r_path", "/podcast/"),
            ("r_templates", ""),
            ("r_filter", "tag:podcast"),
            ("r_start", "1"),
            ("r_path", ""),
            ("r_templates", ""),
            ("r_filter", ""),
            ("tag_on", "1"),
            ("tag", "/topic/{slug}/"),
            ("author", "/author/{slug}/"),
        ]));
        assert_eq!(s.collections.len(), 2);
        assert_eq!(s.collections[0].path, "/blog/");
        assert_eq!(s.collections[0].templates, vec!["blog", "index"]);
        assert_eq!(s.collections[0].rss, Some(false));
        assert_eq!(s.collections[0].limit.as_ref().and_then(|v| v.as_u64()), Some(5));
        assert_eq!(s.collections[1].rss, None);
        assert_eq!(s.routes.len(), 1, "the empty route card is dropped");
        assert_eq!(s.taxonomies.tag.as_deref(), Some("/topic/{slug}/"));
        assert!(s.taxonomies.author.is_none(), "unchecked taxonomy is switched off");
        assert!(route_problems(&s).is_empty());
        // and what is written reads back as the same thing
        let back = vuuut_routing::routes_yaml::parse_routes_yaml(&vuuut_routing::routes_yaml::to_yaml(&s)).unwrap();
        assert_eq!(back.collections[0].filter.as_deref(), Some("tag:blog"));
        assert!(RouterTree::build(&back).is_ok());
    }

    #[test]
    fn a_post_address_without_a_slug_is_refused() {
        let s = routes_from_form(&pairs(&[("c_start", "1"), ("c_path", "/"), ("c_permalink", "/post/")]));
        assert_eq!(route_problems(&s).len(), 1);
    }

    #[test]
    fn a_full_url_is_tested_by_its_path() {
        assert_eq!(split_test_address("https://site.test/old/?a=1"), ("/old/".into(), Some("a=1".into())));
        assert_eq!(split_test_address("old"), ("/old".into(), None));
    }

    #[test]
    fn patterns_are_told_apart_from_paths() {
        assert!(!is_pattern("/feed.xml"));
        assert!(is_pattern("/post/(\\d+)/"));
    }
}
