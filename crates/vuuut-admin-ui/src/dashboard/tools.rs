//! The tools on the home screen: what they are waiting on, what is coming up,
//! and how busy they have been.
//!
//! Since the dashboard was built the admin grew a shop, bookings, events,
//! courses, a job board, a CRM, live chat, a community, forums, a podcast and
//! more. Each has its own overview; this file is the one place that asks all
//! of them the three questions the home screen exists for, and answers with a
//! count and a link — never a copy of the tool's own screen.
//!
//! **Gating.** Every row and tile belongs to one tool and is drawn only when
//! the viewer's grants let them open that tool — the same matrix the rail and
//! the Tools hub read, so an Editor who has been given the shop sees the
//! orders to ship and nothing else. A tool nobody has set up is left out
//! rather than shown as a zero.

use super::*;

use vuuut_db::repos::dashboard::{Booked, ToolActivity, ToolQueues};

/// Whether this viewer may open a tool.
fn may(role: Role, key: &str) -> bool {
    permissions::current_grants(role).tools.access(key).may_read()
}

// ---------------------------------------------------------------------------
// what the tools are waiting on
// ---------------------------------------------------------------------------

/// One tool's waiting work, as a "Needs you" row.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Queue {
    /// The tool's key in [`crate::tools::TOOLS`], for the icon and the grant.
    pub(super) tool: &'static str,
    /// A person outside is waiting in real time, so it leads and is red.
    pub(super) fault: bool,
    /// What is waiting, one phrase per kind: `["3 paid orders to ship"]`.
    pub(super) parts: Vec<String>,
    pub(super) detail: &'static str,
    pub(super) href: &'static str,
    pub(super) count: i64,
}

/// "1 thing" / "3 things", for a noun whose plural is not just `+s`.
fn counted(n: i64, one: &str, many: &str) -> String {
    match n {
        1 => format!("1 {one}"),
        n => format!("{n} {many}"),
    }
}

/// The non-empty queues, the ones a person is waiting on in real time first,
/// then the most work first.
pub(super) fn queues(q: &ToolQueues, out_of_stock: i64) -> Vec<Queue> {
    let mut out = Vec::new();
    let mut push = |tool, fault, parts: Vec<(i64, String)>, detail, href| {
        let parts: Vec<(i64, String)> = parts.into_iter().filter(|(n, _)| *n > 0).collect();
        if parts.is_empty() {
            return;
        }
        out.push(Queue {
            tool,
            fault,
            count: parts.iter().map(|(n, _)| n).sum(),
            parts: parts.into_iter().map(|(_, s)| s).collect(),
            detail,
            href,
        });
    };

    push(
        "support",
        true,
        vec![(q.chats_waiting, counted(q.chats_waiting, "chat waiting for a reply", "chats waiting for a reply"))],
        "A visitor wrote in through live chat and nobody has answered yet.",
        "/vuuut/support/inbox/?status=open",
    );
    push(
        "ecom",
        false,
        vec![
            (q.orders_to_ship, counted(q.orders_to_ship, "paid order to ship", "paid orders to ship")),
            (out_of_stock, counted(out_of_stock, "product out of stock", "products out of stock")),
        ],
        "Customers have paid and are waiting for their order.",
        "/vuuut/ecom/orders/?view=unfulfilled",
    );
    push(
        "booking",
        false,
        vec![(q.booking_requests, counted(q.booking_requests, "booking to confirm", "bookings to confirm"))],
        "Somebody asked for a time and has not heard back.",
        "/vuuut/booking/bookings/?status=pending",
    );
    push(
        "events",
        false,
        vec![(q.event_requests, counted(q.event_requests, "registration to approve", "registrations to approve"))],
        "These people signed up for an event that asks you to approve each place.",
        "/vuuut/events/registrations/?status=pending",
    );
    push(
        "jobs",
        false,
        vec![
            (q.new_applications, counted(q.new_applications, "new job application", "new job applications")),
            (q.jobs_pending, counted(q.jobs_pending, "job post to approve", "job posts to approve")),
        ],
        "Candidates and employers are waiting on a reply.",
        "/vuuut/jobs/applications/?status=new",
    );
    push(
        "ims",
        false,
        vec![(q.admissions_new, counted(q.admissions_new, "new admission application", "new admission applications"))],
        "Families applied to the institute and are waiting to hear back.",
        "/vuuut/ims/admissions/?status=new",
    );
    push(
        "lms",
        false,
        vec![(q.submissions_to_grade, counted(q.submissions_to_grade, "assignment to grade", "assignments to grade"))],
        "Students handed these in and cannot move on until they are graded.",
        "/vuuut/lms/grading/",
    );
    push(
        "crm",
        false,
        vec![(q.crm_overdue, counted(q.crm_overdue, "overdue CRM task", "overdue CRM tasks"))],
        "Follow-ups that were due and have not been done.",
        "/vuuut/crm/tasks/?view=overdue",
    );
    push(
        "properties",
        false,
        vec![(q.property_enquiries, counted(q.property_enquiries, "new property enquiry", "new property enquiries"))],
        "Somebody asked about a listing.",
        "/vuuut/enquiries/?source=properties",
    );
    push(
        "portfolio",
        false,
        vec![(
            q.portfolio_enquiries,
            counted(q.portfolio_enquiries, "new portfolio enquiry", "new portfolio enquiries"),
        )],
        "A possible client got in touch through your portfolio.",
        "/vuuut/portfolio/enquiries/?status=new",
    );
    push(
        "podcast",
        false,
        vec![(q.podcast_requests, counted(q.podcast_requests, "new listener request", "new listener requests"))],
        "Questions, topic ideas and guest pitches from listeners.",
        "/vuuut/enquiries/?source=podcast",
    );
    push(
        "directories",
        false,
        vec![(q.listings_pending, counted(q.listings_pending, "listing to review", "listings to review"))],
        "Sent in from the site and not live until somebody approves them.",
        "/vuuut/directories/listings/?status=pending",
    );
    push(
        "affiliates",
        false,
        vec![
            (q.affiliates_pending, counted(q.affiliates_pending, "affiliate application", "affiliate applications")),
            (q.referrals_pending, counted(q.referrals_pending, "referral to approve", "referrals to approve")),
        ],
        "Partners waiting to be let in, or to be told what they are owed.",
        "/vuuut/affiliates/list/?status=pending",
    );
    push(
        "communities",
        false,
        vec![
            (q.community_reports, counted(q.community_reports, "community report", "community reports")),
            (q.community_pending, counted(q.community_pending, "post to moderate", "posts to moderate")),
        ],
        "Members flagged something, or posted into a group that holds posts for review.",
        if q.community_reports > 0 {
            "/vuuut/moderation/?source=networks"
        } else {
            "/vuuut/networks/activity/?status=pending"
        },
    );
    push(
        "forums",
        false,
        vec![
            (q.forum_reports, counted(q.forum_reports, "forum report", "forum reports")),
            (q.forum_pending, counted(q.forum_pending, "forum post to moderate", "forum posts to moderate")),
        ],
        "Flagged or held posts are not seen by anyone until they are dealt with.",
        if q.forum_reports > 0 { "/vuuut/moderation/?source=forums" } else { "/vuuut/forums/queue/" },
    );

    // Stable: equal counts keep the order above, which is roughly how much
    // a delay costs the person waiting.
    out.sort_by(|a, b| b.fault.cmp(&a.fault).then(b.count.cmp(&a.count)));
    out
}

/// The queues this viewer may act on, read and ranked.
pub(super) async fn visible_queues(state: &AppState, role: Role, now: &str) -> Vec<Queue> {
    let q = match repo::tool_queues(&state.db, now).await {
        Ok(q) => q,
        Err(e) => {
            tracing::error!("dashboard could not count the tools' queues: {e}");
            ToolQueues::default()
        }
    };
    let out_of_stock = match may(role, "ecom") {
        true => {
            let low = crate::ecom::store_settings(state).low_stock;
            vuuut_db::repos::ecom::stock_summary(&state.db, low).await.1
        }
        false => 0,
    };
    queues(&q, out_of_stock).into_iter().filter(|item| may(role, item.tool)).collect()
}

/// One tool's queue as a row, drawn in the tool's own icon and tint.
pub(super) fn queue_row(item: &Queue) -> String {
    let tool = crate::tools::tool(item.tool);
    format!(
        r#"<a class="row" href="{href}"><span class="ic tint-{tint}">{ic}</span>
<div class="body"><span class="title">{title}</span><span class="detail">{detail}</span></div>
<div class="trailing"><span class="dash-tool">{name}</span><span class="chip {chip}">{count}</span>{chev}</div></a>"#,
        href = item.href,
        tint = if item.fault { "red" } else { tool.tint },
        ic = svg(tool.icon),
        title = esc(&item.parts.join(" · ")),
        detail = esc(item.detail),
        name = esc(short_name(item.tool)),
        chip = if item.fault { "error" } else { "tonal" },
        count = item.count,
        chev = svg("chevron"),
    )
}

/// A tool's name as a word, not its full catalogue title — "Shop", not
/// "E-commerce & Online Stores".
pub(super) fn short_name(key: &str) -> &'static str {
    match key {
        "support" => "Live chat",
        "ecom" => "Shop",
        "booking" => "Bookings",
        "events" => "Events",
        "jobs" => "Jobs",
        "ims" => "Institute",
        "lms" => "Courses",
        "crm" => "CRM",
        "properties" => "Properties",
        "portfolio" => "Portfolio",
        "podcast" => "Podcast",
        "directories" => "Directory",
        "affiliates" => "Affiliates",
        "communities" => "Community",
        "forums" => "Forums",
        _ => crate::tools::TOOLS.iter().find(|t| t.key == key).map(|t| t.title).unwrap_or(""),
    }
}

// ---------------------------------------------------------------------------
// what is coming up
// ---------------------------------------------------------------------------

/// How far ahead "Coming up" looks.
const AGENDA_DAYS: i64 = 7;
/// How many entries it lists.
const AGENDA_LIMIT: usize = 6;

/// One thing on the agenda.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Agenda {
    pub(super) start: chrono::DateTime<chrono::Utc>,
    pub(super) tool: &'static str,
    pub(super) title: String,
    pub(super) detail: String,
    pub(super) href: String,
    /// "Pending", "3 registered" — what the trailing chip says.
    pub(super) chip: String,
    pub(super) tentative: bool,
}

/// "Today, 14:30" / "Tomorrow, 09:00" / "Thu 4 Dec, 18:00", in the site's zone.
pub(super) fn agenda_when(
    at: chrono::DateTime<chrono::Utc>,
    now: chrono::DateTime<chrono::Utc>,
    timezone: &str,
) -> String {
    let tz: chrono_tz::Tz = timezone.parse().unwrap_or(chrono_tz::UTC);
    let local = at.with_timezone(&tz);
    let today = now.with_timezone(&tz).date_naive();
    let day = match (local.date_naive() - today).num_days() {
        0 => "Today".to_string(),
        1 => "Tomorrow".to_string(),
        _ => local.format("%a %-d %b").to_string(),
    };
    format!("{day}, {}", local.format("%H:%M"))
}

/// Bookings and event sessions in the next week, soonest first.
pub(super) async fn agenda(
    state: &AppState,
    role: Role,
    timezone: &str,
    now: chrono::DateTime<chrono::Utc>,
) -> Vec<Agenda> {
    let until = now + chrono::Duration::days(AGENDA_DAYS);
    let mut out: Vec<Agenda> = Vec::new();

    if may(role, "booking") {
        let from = vuuut_core::dates::to_db_string(&now);
        let to = vuuut_core::dates::to_db_string(&until);
        for b in repo::upcoming_bookings(&state.db, &from, &to, AGENDA_LIMIT as i64).await {
            let Some(start) = vuuut_core::dates::from_db_string(&b.starts_at) else { continue };
            out.push(booking_entry(&b, start, now, timezone));
        }
    }

    if may(role, "events") {
        let all = vuuut_db::repos::events::events(&state.db, false).await;
        let live: Vec<_> = all.into_iter().filter(|e| e.status == "published").collect();
        let tz = vuuut_api::events::tz(state, &vuuut_api::events::settings(state));
        let taken = vuuut_db::repos::events::taken_all(&state.db).await;
        for (event, session) in vuuut_api::events::sessions(&live, tz, now, until).into_iter().take(AGENDA_LIMIT) {
            let registered =
                taken.get(&(event.id.clone(), vuuut_db::repos::events::db_time(session.start))).copied().unwrap_or(0);
            let href = match vuuut_core::ids::is_objectid(&event.id) {
                true => format!("/vuuut/events/{}/attendees/", event.id),
                false => "/vuuut/events/".to_string(),
            };
            out.push(Agenda {
                start: session.start,
                tool: "events",
                title: event.title.clone(),
                detail: agenda_when(session.start, now, timezone),
                href,
                chip: match (registered, event.capacity) {
                    (n, cap) if cap > 0 => format!("{n} of {cap} places"),
                    (n, _) => countable(n, "sign-up"),
                },
                tentative: false,
            });
        }
    }

    out.sort_by(|a, b| a.start.cmp(&b.start));
    out.truncate(AGENDA_LIMIT);
    out
}

fn booking_entry(
    b: &Booked,
    start: chrono::DateTime<chrono::Utc>,
    now: chrono::DateTime<chrono::Utc>,
    timezone: &str,
) -> Agenda {
    let service = b.service.as_deref().map(str::trim).filter(|s| !s.is_empty()).unwrap_or("Booking");
    let who = match b.seats {
        n if n > 1 => format!("{} · {n} people", b.name.trim()),
        _ => b.name.trim().to_string(),
    };
    Agenda {
        start,
        tool: "booking",
        title: format!("{service} with {who}"),
        detail: agenda_when(start, now, timezone),
        href: match vuuut_core::ids::is_objectid(&b.id) {
            true => format!("/vuuut/booking/bookings/{}/", b.id),
            false => "/vuuut/booking/bookings/".to_string(),
        },
        chip: match b.status.as_str() {
            "pending" => "To confirm".to_string(),
            _ => "Confirmed".to_string(),
        },
        tentative: b.status == "pending",
    }
}

/// "Coming up" — or nothing, on a site with nothing booked.
pub(super) fn agenda_card(entries: &[Agenda], role: Role) -> String {
    if entries.is_empty() {
        return String::new();
    }
    let rows: String = entries
        .iter()
        .map(|e| {
            let tool = crate::tools::tool(e.tool);
            format!(
                r#"<a class="row" href="{href}"><span class="ic tint-{tint}">{ic}</span>
<div class="body"><span class="title">{title}</span><span class="detail">{detail} · {name}</span></div>
<div class="trailing"><span class="chip {chip}">{label}</span>{chev}</div></a>"#,
                href = esc(&e.href),
                tint = tool.tint,
                ic = svg(tool.icon),
                title = esc(&e.title),
                detail = esc(&e.detail),
                name = esc(short_name(e.tool)),
                chip = if e.tentative { "tint-amber" } else { "tonal" },
                label = esc(&e.chip),
                chev = svg("chevron"),
            )
        })
        .collect();
    let more = match (may(role, "booking"), may(role, "events")) {
        (true, _) => format!(
            r#"<a class="dash-more" href="/vuuut/calendars/all/?view=week&amp;app=booking">Calendar {}</a>"#,
            svg("chevron")
        ),
        (false, true) => {
            format!(r#"<a class="dash-more" href="/vuuut/calendars/all/?app=events">Calendar {}</a>"#, svg("chevron"))
        }
        _ => String::new(),
    };
    format!(
        r#"<div class="section dash-head">Coming up{more}</div>
<div class="card rows dash-rows rise" style="--i:4">{rows}</div>"#,
    )
}

// ---------------------------------------------------------------------------
// how busy the tools have been
// ---------------------------------------------------------------------------

/// One figure on the business strip.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Figure {
    pub(super) tool: &'static str,
    pub(super) label: &'static str,
    pub(super) value: String,
    /// `(now, before)` for the change line, or a line of its own.
    pub(super) change: Result<(i64, i64), String>,
    pub(super) href: &'static str,
}

/// The figures for the tools that are in use, in a fixed order — money first.
pub(super) fn figures(
    a: &ToolActivity,
    revenue: Option<(String, i64, i64)>,
    pipeline: Option<(String, i64, i64)>,
) -> Vec<Figure> {
    let mut out = Vec::new();
    let count = |tool, label, used: i64, now: i64, before: i64, href| {
        (used > 0 || now > 0).then(|| Figure { tool, label, value: compact(now), change: Ok((now, before)), href })
    };
    if a.products > 0 || a.orders_now > 0 {
        if let Some((currency, now, before)) = revenue.clone() {
            out.push(Figure {
                tool: "ecom",
                label: "Shop sales",
                value: vuuut_core::ecom::format_money(now, &currency),
                change: Ok((now, before)),
                href: "/vuuut/ecom/analytics/",
            });
        }
    }
    out.extend(count("ecom", "Orders", a.products, a.orders_now, a.orders_before, "/vuuut/ecom/orders/"));
    out.extend(count(
        "booking",
        "Bookings made",
        a.services,
        a.bookings_now,
        a.bookings_before,
        "/vuuut/booking/bookings/",
    ));
    out.extend(count(
        "events",
        "Event sign-ups",
        a.events,
        a.registrations_now,
        a.registrations_before,
        "/vuuut/events/registrations/",
    ));
    out.extend(count(
        "lms",
        "Course enrolments",
        a.courses,
        a.enrolments_now,
        a.enrolments_before,
        "/vuuut/lms/students/",
    ));
    out.extend(count(
        "jobs",
        "Job applications",
        a.jobs,
        a.applications_now,
        a.applications_before,
        "/vuuut/jobs/applications/",
    ));
    out.extend(count("support", "Chats", a.chats, a.chats_now, a.chats_before, "/vuuut/support/inbox/?status=all"));
    out.extend(count(
        "podcast",
        "Podcast downloads",
        a.episodes,
        a.downloads_now,
        a.downloads_before,
        "/vuuut/podcast/analytics/",
    ));
    out.extend(count(
        "communities",
        "Community posts",
        a.discussions,
        a.discussions_now,
        a.discussions_before,
        "/vuuut/networks/activity/",
    ));
    out.extend(count("crm", "New contacts", a.contacts, a.contacts_now, a.contacts_before, "/vuuut/crm/contacts/"));
    if let Some((currency, value, deals)) = pipeline {
        out.push(Figure {
            tool: "crm",
            label: "Open pipeline",
            value: vuuut_core::ecom::format_money(value, &currency),
            change: Err(format!("across {}", countable(deals, "open deal"))),
            href: "/vuuut/crm/deals/",
        });
    }
    out.extend(count(
        "affiliates",
        "Referrals",
        a.affiliates,
        a.referrals_now,
        a.referrals_before,
        "/vuuut/affiliates/referrals/",
    ));
    out
}

/// "Your business" — the figures this viewer may see, or nothing.
pub(super) async fn business_section(state: &AppState, role: Role, now: chrono::DateTime<chrono::Utc>) -> String {
    let from = vuuut_core::dates::to_db_string(&(now - chrono::Duration::days(super::WINDOW_DAYS)));
    let before = vuuut_core::dates::to_db_string(&(now - chrono::Duration::days(super::WINDOW_DAYS * 2)));
    let to = vuuut_core::dates::to_db_string(&now);
    let activity = match repo::tool_activity(&state.db, &from, &before).await {
        Ok(a) => a,
        Err(e) => {
            tracing::error!("dashboard could not read the tools' activity: {e}");
            return String::new();
        }
    };
    let revenue = match may(role, "ecom") {
        true => {
            let currency = crate::ecom::store_settings(state).currency.to_uppercase();
            let pick =
                |rows: Vec<(String, i64)>| rows.into_iter().find(|(c, _)| *c == currency).map(|(_, v)| v).unwrap_or(0);
            let now_total = pick(repo::shop_revenue(&state.db, &from, &to).await);
            let before_total = pick(repo::shop_revenue(&state.db, &before, &from).await);
            Some((currency, now_total, before_total))
        }
        false => None,
    };
    let pipeline = match may(role, "crm") {
        true => repo::open_pipeline(&state.db).await.into_iter().next(),
        false => None,
    };
    let shown: Vec<Figure> = figures(&activity, revenue, pipeline).into_iter().filter(|f| may(role, f.tool)).collect();
    business_card(&shown)
}

pub(super) fn business_card(shown: &[Figure]) -> String {
    if shown.is_empty() {
        return String::new();
    }
    let previous = format!("previous {} days", super::WINDOW_DAYS);
    let tiles: String = shown
        .iter()
        .map(|f| {
            let tool = crate::tools::tool(f.tool);
            let inner = match &f.change {
                Ok((now, before)) => analytics::tile(f.label, &f.value, analytics::Change { now: *now, before: Some(*before) }, &previous),
                Err(line) => format!(
                    r#"<div class="tile"><div class="label">{label}</div><div class="value">{value}</div><div class="delta">{line}</div></div>"#,
                    label = esc(f.label),
                    value = esc(&f.value),
                    line = esc(line),
                ),
            };
            format!(
                r#"<a class="dash-tile" href="{href}" title="Open {name}"><span class="dash-tile-ic ic tint-{tint}">{ic}</span>{inner}</a>"#,
                href = f.href,
                name = esc(short_name(f.tool)),
                tint = tool.tint,
                ic = svg(tool.icon),
            )
        })
        .collect();
    format!(
        r#"<div class="section dash-head">Your business<span class="dash-note">last {days} days</span></div>
<div class="tiles dash-tiles rise" style="--i:6">{tiles}</div>"#,
        days = super::WINDOW_DAYS,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quiet_site_has_no_tool_queues() {
        assert!(queues(&ToolQueues::default(), 0).is_empty());
    }

    #[test]
    fn a_waiting_chat_leads_and_is_a_fault() {
        let q = ToolQueues { chats_waiting: 1, orders_to_ship: 9, booking_requests: 2, ..Default::default() };
        let items = queues(&q, 0);
        assert_eq!(items[0].tool, "support");
        assert!(items[0].fault);
        assert_eq!(items[1].tool, "ecom", "then the most work first");
        let html = queue_row(&items[0]);
        assert!(html.contains("1 chat waiting for a reply"), "{html}");
        assert!(html.contains("chip error"), "{html}");
    }

    #[test]
    fn a_tool_with_two_kinds_of_work_reads_as_one_row() {
        let q = ToolQueues { new_applications: 3, jobs_pending: 1, ..Default::default() };
        let items = queues(&q, 0);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].count, 4);
        let html = queue_row(&items[0]);
        assert!(html.contains("3 new job applications · 1 job post to approve"), "{html}");
    }

    #[test]
    fn every_queue_names_a_real_tool_and_an_admin_link() {
        let q = ToolQueues {
            chats_waiting: 1,
            orders_to_ship: 1,
            booking_requests: 1,
            event_requests: 1,
            new_applications: 1,
            jobs_pending: 1,
            listings_pending: 1,
            affiliates_pending: 1,
            referrals_pending: 1,
            community_reports: 1,
            community_pending: 1,
            forum_reports: 1,
            forum_pending: 1,
            property_enquiries: 1,
            portfolio_enquiries: 1,
            podcast_requests: 1,
            submissions_to_grade: 1,
            crm_overdue: 1,
            admissions_new: 1,
        };
        let items = queues(&q, 1);
        assert_eq!(items.len(), 15);
        for item in &items {
            assert!(crate::tools::TOOLS.iter().any(|t| t.key == item.tool), "{}", item.tool);
            assert!(item.href.starts_with("/vuuut/"), "{}", item.href);
            assert!(!short_name(item.tool).is_empty());
        }
    }

    #[test]
    fn an_unused_tool_shows_no_figure() {
        assert!(figures(&ToolActivity::default(), Some(("USD".into(), 0, 0)), None).is_empty());
        let shown = figures(
            &ToolActivity { services: 2, bookings_now: 5, bookings_before: 4, ..Default::default() },
            None,
            None,
        );
        assert_eq!(shown.len(), 1);
        assert_eq!(shown[0].label, "Bookings made");
    }

    #[test]
    fn the_shop_leads_with_money() {
        let shown = figures(
            &ToolActivity { products: 3, orders_now: 2, ..Default::default() },
            Some(("USD".into(), 12_345, 0)),
            None,
        );
        assert_eq!(shown[0].label, "Shop sales");
        assert!(shown[0].value.contains("123.45"), "{}", shown[0].value);
        let html = business_card(&shown);
        assert!(html.contains("Your business"), "{html}");
        assert!(html.contains("/vuuut/ecom/analytics/"), "{html}");
    }

    #[test]
    fn agenda_times_read_as_days() {
        let now = chrono::DateTime::parse_from_rfc3339("2026-12-02T10:00:00Z").unwrap().with_timezone(&chrono::Utc);
        let later = now + chrono::Duration::hours(4);
        assert_eq!(agenda_when(later, now, "Etc/UTC"), "Today, 14:00");
        assert_eq!(agenda_when(now + chrono::Duration::days(1), now, "Etc/UTC"), "Tomorrow, 10:00");
        assert_eq!(agenda_when(now + chrono::Duration::days(2), now, "Etc/UTC"), "Fri 4 Dec, 10:00");
        // In the site's zone, not the server's: 19:00 UTC is already
        // tomorrow in Dhaka (UTC+6).
        assert_eq!(agenda_when(later, now, "Asia/Dhaka"), "Today, 20:00");
        let evening = now + chrono::Duration::hours(9);
        assert_eq!(agenda_when(evening, now, "Etc/UTC"), "Today, 19:00");
        assert_eq!(agenda_when(evening, now, "Asia/Dhaka"), "Tomorrow, 01:00");
    }

    #[test]
    fn a_hostile_booking_name_is_escaped() {
        let now = chrono::Utc::now();
        let b = Booked {
            id: "x".into(),
            starts_at: String::new(),
            status: "pending".into(),
            name: "<script>x</script>".into(),
            seats: 1,
            service: Some("Haircut".into()),
        };
        let entry = booking_entry(&b, now, now, "Etc/UTC");
        assert_eq!(entry.href, "/vuuut/booking/bookings/", "a malformed id is not linked");
        let html = agenda_card(&[entry], Role::Administrator);
        assert!(!html.contains("<script>"), "{html}");
        assert!(html.contains("To confirm"), "{html}");
    }
}
