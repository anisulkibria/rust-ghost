//! What is inside each tool, so the Tools hub's search box can find a tool by
//! anything on its screens — "firewall" finds Security, "synonyms" finds
//! Search and Filtering, and the name of a popup somebody made last week
//! finds Popups.
//!
//! Two halves:
//!
//! * [`CONTENT`] — each tool's own section headings and field names, as they
//!   read on its screens. Static, because the screens are. Taken from the
//!   pages themselves on 2026-11-21; when a screen gains a section, add its
//!   heading here (a test checks every tool has an entry).
//! * [`things_inside`] — the names of what staff have made inside a tool:
//!   popups, forms, automations, redirects, firewall rules, staff, custom
//!   integrations, declared cookies. Read per request, a handful of small
//!   queries; each list is bounded.
//!
//! Every phrase is user-visible text or staff-made content, so the hub
//! escapes it into a `data-` attribute and the script places matches with
//! `textContent` — never markup.
//!
//! The same index feeds the rail's search palette (`crate::search`), so a
//! tool is found by the same words in both boxes.

use super::*;

/// Each tool's sections and fields, by tool key. Titles and descriptions are
/// searched as well, so they are not repeated here.
pub(crate) const CONTENT: &[(&str, &[&str])] = &[
    (
        "ads",
        &[
            "Ads",
            "Advertisers",
            "Sponsors",
            "Banner",
            "Image banner",
            "Text ad",
            "Ad network code",
            "AdSense",
            "Placement",
            "Sticky bar",
            "Ad slot",
            "data-ad-slot",
            "Impressions",
            "Clicks",
            "CTR",
            "CPM",
            "CPC",
            "Revenue",
            "ads.txt",
            "No ads for paying members",
            "Advertisement label",
            "Sponsored",
            "Campaign",
            "Schedule",
            "Frequency cap",
        ],
    ),
    (
        "workflows",
        &[
            "Editorial board",
            "Kanban",
            "Stages",
            "Ideas",
            "Writing",
            "In review",
            "Approved",
            "Assigned to",
            "Reviewer",
            "Due date",
            "Overdue",
            "Priority",
            "Calendar",
            "Editorial calendar",
            "Checklist",
            "Notes",
            "History",
            "Require approval to publish",
            "Approval stage",
            "Work in progress limit",
        ],
    ),
    (
        "builder",
        &[
            "Page builder",
            "Visual editor",
            "Drag and drop",
            "Sections",
            "Columns",
            "Widgets",
            "Heading",
            "Button",
            "Icon box",
            "Gallery",
            "Testimonial",
            "Accordion",
            "FAQ",
            "Pricing table",
            "Counter",
            "Video",
            "Map",
            "Templates",
            "Global colours",
            "Content width",
            "Responsive",
            "Mobile preview",
            "Landing page",
            "VBuilder",
            "Hero section",
        ],
    ),
    (
        "communities",
        &[
            "Community",
            "Social network",
            "Activity feed",
            "Activity stream",
            "Profiles",
            "Member profiles",
            "Handles",
            "Groups",
            "Private groups",
            "Hidden groups",
            "Follow",
            "Followers",
            "Private messages",
            "Direct messages",
            "Notifications",
            "Likes",
            "Comments",
            "Mentions",
            "Hashtags",
            "Moderation",
            "Approve posts",
            "Reports",
            "Block",
            "Suspend",
            "Blocked words",
            "Profile fields",
            "Community guidelines",
            "BuddyPress",
            "BuddyBoss",
            "PeepSo",
        ],
    ),
    (
        "properties",
        &[
            "Real estate",
            "Properties",
            "Property listings",
            "Homes for sale",
            "To rent",
            "Rentals",
            "Listings",
            "Agents",
            "Realtor",
            "Broker",
            "Enquiries",
            "Viewing requests",
            "Open houses",
            "Floor plans",
            "Virtual tour",
            "Mortgage calculator",
            "Map search",
            "Price",
            "Bedrooms",
            "Bathrooms",
            "Square feet",
            "Property types",
            "Sold",
            "Under offer",
            "Let",
            "IDX",
            "MLS",
            "RESO",
            "RESO Web API",
            "Listing feed",
            "Sync listings",
            "Listing courtesy",
            "MLS disclaimer",
            "Saved searches",
            "Listing alerts",
            "Favorites",
            "Forced registration",
            "Compare",
            "Estatik",
            "Easy Property Listings",
            "Essential Real Estate",
            "IDX Broker",
            "iHomefinder",
            "Showcase IDX",
        ],
    ),
    (
        "forums",
        &[
            "Forums",
            "Forum",
            "Discussion board",
            "Message board",
            "Bulletin board",
            "Categories",
            "Subforums",
            "Topics",
            "Threads",
            "Replies",
            "Posts",
            "Sticky",
            "Pinned",
            "Announcements",
            "Lock topic",
            "Close topic",
            "Move topic",
            "Q&A",
            "Questions and answers",
            "Accepted answer",
            "Solved",
            "Tags",
            "Likes",
            "Mentions",
            "Quote",
            "Markdown",
            "Watching",
            "Subscriptions",
            "Bookmarks",
            "Unread",
            "Ranks",
            "Signatures",
            "Who's online",
            "Moderators",
            "Review queue",
            "Approve posts",
            "Reports",
            "Suspend",
            "Blocked words",
            "Edit window",
            "vBulletin",
            "XenForo",
        ],
    ),
    (
        "affiliates",
        &[
            "Affiliates",
            "Affiliate programme",
            "Partner programme",
            "Referral program",
            "Referral links",
            "Referral code",
            "ref=",
            "Commission",
            "Percentage commission",
            "Flat commission",
            "Recurring commission",
            "Lifetime commission",
            "Cookie length",
            "First click",
            "Last click",
            "Visits",
            "Conversions",
            "Referrals",
            "Approve referrals",
            "Payouts",
            "Mass payment",
            "PayPal",
            "Minimum payout",
            "Creatives",
            "Banners",
            "Affiliate portal",
            "Affiliate dashboard",
            "Cloaked links",
            "Link cloaking",
            "Short links",
            "Pretty links",
            "Redirects",
            "301",
            "307",
            "nofollow",
            "sponsored",
            "Link clicks",
            "AffiliateWP",
            "Pretty Links",
            "ThirstyAffiliates",
            "Easy Affiliate",
            "Refersion",
        ],
    ),
    (
        "support",
        &[
            "Live chat",
            "Chat widget",
            "Customer support",
            "Help desk",
            "Helpdesk",
            "Inbox",
            "Conversations",
            "Tickets",
            "Messages",
            "Agents",
            "Assign",
            "Private notes",
            "Canned replies",
            "Saved replies",
            "Shortcuts",
            "Help articles",
            "Knowledge base",
            "FAQ",
            "Help center",
            "Pre-chat form",
            "Offline messages",
            "Away message",
            "Greeting",
            "Opening hours",
            "Business hours",
            "Availability",
            "Online",
            "Away",
            "Typing indicator",
            "Ratings",
            "CSAT",
            "Satisfaction",
            "First response time",
            "Labels",
            "Block visitor",
            "Widget colour",
        ],
    ),
    (
        "ims",
        &[
            "Institute",
            "School",
            "College",
            "University",
            "Academy",
            "Madrasa",
            "Students",
            "Guardians",
            "Parents",
            "Admissions",
            "Admission form",
            "Applications",
            "Enrol",
            "Teachers",
            "Faculty",
            "Staff",
            "Departments",
            "Classes",
            "Grades",
            "Sections",
            "Batches",
            "Programmes",
            "Subjects",
            "Courses",
            "Sessions",
            "Academic year",
            "Timetable",
            "Routine",
            "Class routine",
            "Attendance",
            "Register",
            "Exams",
            "Marks",
            "Results",
            "Report card",
            "Mark sheet",
            "Transcript",
            "GPA",
            "Grade scale",
            "Promotion",
            "ID cards",
            "Fees",
            "Tuition",
            "Invoices",
            "Payments",
            "Receipts",
            "Dues",
            "Notices",
            "Notice board",
            "Circulars",
            "Academic calendar",
            "Holidays",
            "Student portal",
            "Parent portal",
            "SIS",
            "School management",
            "ERP",
            "Fedena",
            "OpenSIS",
        ],
    ),
    (
        "docs",
        &[
            "Docs",
            "Docs & Help",
            "Documentation",
            "Knowledge base",
            "Helpdesk",
            "Help center",
            "Help centre",
            "FAQ",
            "Questions",
            "Support articles",
            "Product updates",
            "Changelog",
            "Release notes",
            "What's new",
            "Sections",
            "Spaces",
            "Was this helpful",
            "Feedback",
            "Searches",
            "Markdown import",
            "Export",
            "GitBook",
            "Zendesk",
            "Intercom",
        ],
    ),
    (
        "jobs",
        &[
            "Jobs",
            "Job board",
            "Careers",
            "Recruitment",
            "Hiring",
            "Vacancies",
            "Job listings",
            "Post a job",
            "Employers",
            "Companies",
            "Categories",
            "Job types",
            "Full-time",
            "Part-time",
            "Contract",
            "Freelance",
            "Internship",
            "Remote",
            "Hybrid",
            "On-site",
            "Salary",
            "Salary range",
            "Applications",
            "Applicants",
            "Candidates",
            "CV",
            "Resume",
            "Cover letter",
            "Screening questions",
            "Pipeline",
            "Shortlist",
            "Interview",
            "Hired",
            "Rejected",
            "Rating",
            "Job alerts",
            "Expiry",
            "Closing date",
            "Filled",
            "Featured jobs",
            "Moderation",
            "Google for Jobs",
            "JobPosting",
            "RSS",
            "WP Job Manager",
            "Simple Job Board",
            "JobSearch",
            "Greenhouse",
            "Workable",
        ],
    ),
    (
        "events",
        &[
            "Events",
            "Event calendar",
            "Calendars",
            "What's on",
            "Recurring events",
            "Repeating events",
            "Series",
            "Venues",
            "Locations",
            "RSVP",
            "Tickets",
            "Ticket types",
            "Early bird",
            "Capacity",
            "Sold out",
            "Waitlist",
            "Attendees",
            "Registrations",
            "Check-in",
            "Guest list",
            "Approve sign-ups",
            "Online events",
            "Hybrid events",
            "Webinar",
            "iCal feed",
            "ICS",
            "Subscribe to calendar",
            "Google Calendar",
            "Reminders",
            "Cancel event",
            "Email attendees",
        ],
    ),
    (
        "ecom",
        &[
            "Store",
            "Shop",
            "Products",
            "Variants",
            "Options",
            "Inventory",
            "Stock",
            "SKU",
            "Collections",
            "Smart collections",
            "Orders",
            "Fulfil",
            "Refund",
            "Customers",
            "Discount codes",
            "Coupons",
            "Shipping rates",
            "Taxes",
            "VAT",
            "Checkout",
            "Cart",
            "Abandoned checkouts",
            "Payments",
            "Bank transfer",
            "Cash on delivery",
            "Stripe",
            "Packing slip",
            "Refund policy",
            "Digital downloads",
            "Downloadable files",
            "Download limit",
            "Revoke downloads",
        ],
    ),
    (
        "directories",
        &[
            "Directory",
            "Classifieds",
            "Listings",
            "Business listings",
            "For sale",
            "Wanted",
            "Jobs",
            "Categories",
            "Waiting for review",
            "Approve",
            "Reject",
            "Featured",
            "Expiry",
            "Renew",
            "Submit a listing",
            "Visitor submissions",
            "Price",
            "Location",
            "Contact details",
        ],
    ),
    (
        "portfolio",
        &[
            "Portfolio",
            "Projects",
            "Case studies",
            "Work",
            "Gallery",
            "Lightbox",
            "Disciplines",
            "Categories",
            "Services",
            "Pricing",
            "Clients",
            "Logo wall",
            "Testimonials",
            "Team",
            "Résumé",
            "Resume",
            "CV",
            "Experience",
            "Education",
            "Awards",
            "Press",
            "Skills",
            "Availability",
            "Hire me",
            "Contact form",
            "Project brief",
            "Budget",
            "Enquiries",
            "Leads",
            "Password-protected project",
            "NDA",
            "Results",
            "Credits",
            "Personal portfolio",
            "Studio",
            "Agency",
            "Behance",
            "Dribbble",
        ],
    ),
    (
        "podcast",
        &[
            "Podcast",
            "Shows",
            "Episodes",
            "Audio",
            "MP3",
            "RSS feed",
            "Apple Podcasts",
            "Spotify",
            "YouTube Music",
            "Seasons",
            "Trailer",
            "Bonus episode",
            "Show notes",
            "Chapters",
            "Transcript",
            "Hosts",
            "Guests",
            "Sponsors",
            "Promo code",
            "Downloads",
            "Listening apps",
            "Members-only episodes",
            "Private feed",
            "Guest requests",
            "Listener questions",
            "Reviews",
            "Import feed",
            "Transistor",
            "Buzzsprout",
            "Captivate",
            "Podbean",
            "Libsyn",
            "Podcasting 2.0",
            "Explicit",
        ],
    ),
    (
        "booking",
        &[
            "Bookings",
            "Appointments",
            "Scheduling",
            "Calendar",
            "Services",
            "Staff",
            "Working hours",
            "Business hours",
            "Time off",
            "Holidays",
            "Availability",
            "Buffers",
            "Group classes",
            "Approve bookings",
            "Reschedule",
            "Cancel booking",
            "Reminders",
            "Deposits",
            "Pay online",
            "Customers",
            "No-show",
        ],
    ),
    (
        "lms",
        &[
            "Courses",
            "Online courses",
            "Lessons",
            "Curriculum",
            "Sections",
            "Quizzes",
            "Questions",
            "Assignments",
            "Grading",
            "Students",
            "Enrolments",
            "Enrol a student",
            "Progress",
            "Drip content",
            "Free preview",
            "Certificates",
            "Course reviews",
            "Ratings",
            "Instructor",
            "Pass mark",
            "Sell courses",
            "E-learning",
            "My learning",
        ],
    ),
    (
        "fields",
        &[
            "Custom fields",
            "Field groups",
            "Meta fields",
            "ACF",
            "Advanced custom fields",
            "Post fields",
            "Extra fields",
            "Key",
            "Number field",
            "Choice",
            "Switch",
            "List",
            "Required to publish",
            "Only for posts tagged",
            "In your theme",
            "fields.key",
        ],
    ),
    (
        "dummies",
        &[
            "Demo content",
            "Dummy content",
            "Theme demo",
            "Sample content",
            "Demo site",
            "Placeholder posts",
            "Lorem ipsum",
            "Generate posts",
            "Generate members",
            "Test data",
            "Remove dummy content",
        ],
    ),
    (
        "announcement",
        &[
            "Announcement bar",
            "Banner text",
            "Background colour",
            "Visibility",
            "Visitors",
            "Free members",
            "Paid members",
            "Dismiss",
            "Schedule",
            "Expire",
            "Timer",
            "Priority",
            "Multiple announcements",
        ],
    ),
    (
        "backups",
        &[
            "Backup now",
            "Automatic backups",
            "Restore",
            "Download backup",
            "Export content",
            "Schedule",
            "Keep backups",
            "Backups",
            "Migrations",
            "Migration",
            "Migrate",
            "Import",
            "Export",
            "WordPress",
            "Substack",
            "Medium",
            "Blogger",
            "RSS import",
            "Ghost import",
            "Ghost API",
            "One-click migration",
            "Export for WordPress",
            "Export for Ghost",
            "WXR",
            "Members CSV",
            "Universal import",
            "Tools data",
        ],
    ),
    ("comments", &["All comments", "Reported", "Reply", "Commenting", "Moderation", "Hide comment", "Spam"]),
    (
        "crm",
        &[
            "CRM",
            "Contacts",
            "Leads",
            "Companies",
            "Accounts",
            "Deals",
            "Pipeline",
            "Sales",
            "Kanban",
            "Tasks",
            "Follow-ups",
            "Notes",
            "Calls",
            "Meetings",
            "Lifecycle stage",
            "Lead scoring",
            "Segments",
            "Audiences",
            "Journeys",
            "Marketing automation",
            "Drip campaigns",
            "Email sequences",
            "Nurture",
            "Workflows",
            "Tags",
            "Import contacts",
            "Export contacts",
            "Unsubscribe",
            "Zoho CRM",
            "ActiveCampaign",
            "Klaviyo",
            "FluentCRM",
            "Automations",
            "New automation",
            "Member sequences",
            "Welcome email",
            "Trigger",
            "Sequence",
            "Entries",
            "Exit automation",
            "Delay",
        ],
    ),
    (
        "forms",
        &[
            "Fields",
            "Responses",
            "Answers",
            "Notifications",
            "Email me about new responses",
            "Spam protection",
            "Hidden decoy field",
            "Minimum fill time",
            "Rate limits",
            "Privacy & retention",
            "Keep responses for",
            "Export CSV",
            "Contact form",
        ],
    ),
    (
        "maintenance",
        &[
            "Maintenance mode",
            "Coming soon",
            "Under construction",
            "Launch page",
            "Countdown",
            "Site closed",
            "503",
            "Retry-After",
            "Preview link",
            "Open addresses",
            "IP allow list",
            "Premade designs",
            "Page builder",
            "Reopen automatically",
        ],
    ),
    (
        "media",
        &[
            "Library",
            "Images",
            "Videos",
            "Files",
            "Upload",
            "Used by",
            "Where it lives",
            "Alt text",
            "Unused media",
            "Optimise images",
        ],
    ),
    (
        "navigations",
        &[
            "Primary navigation",
            "Secondary navigation",
            "Menu items",
            "Footer links",
            "Language switcher",
            "Dropdown menu",
            "Sub-menu items",
            "Menu CSS classes",
            "Mega menu",
            "Mega menu templates",
            "Extra menus",
            "Footer menu",
            "Shared language menus",
        ],
    ),
    (
        "notices",
        &[
            "Notice board",
            "Notices",
            "Circulars",
            "Announcements",
            "Tenders",
            "Downloads",
            "PDF",
            "Attachments",
            "Files",
            "Memo",
            "Memo date",
            "Gazette",
            "Office orders",
            "Reference number",
            "Last date",
            "Closing date",
            "Deadline",
            "Pinned notice",
            "Urgent",
            "Expiry",
            "Archive",
            "Categories",
            "Boards",
            "Recruitment",
            "RSS",
            "{{#get \"notices\"}}",
        ],
    ),
    (
        "popups",
        &[
            "New popup",
            "Modal",
            "Slide-in",
            "Bar",
            "Who sees it",
            "What makes it appear",
            "Exit intent",
            "Scroll",
            "Frequency",
            "Leads",
            "Leads captured",
            "Collect email addresses",
            "Hide popups on phones",
            "Space between popups",
            "Consent note",
            "Lead generation",
        ],
    ),
    (
        "routes",
        &[
            "Redirects",
            "Rules",
            "Test an address",
            "301 Permanent",
            "302 Temporary",
            "redirects.yaml",
            "redirects.json",
            "Upload",
            "Download",
            "Old address",
            "New address",
            "Collections",
            "Custom routes",
            "Taxonomies",
            "Tag archive",
            "Author archive",
            "Posts per page",
            "Template",
            "routes.yaml",
            "Permalink",
            "Test an address",
        ],
    ),
    (
        "tables",
        &[
            "Table",
            "Tables",
            "TablePress",
            "Data table",
            "Pricing table",
            "Comparison table",
            "Spreadsheet",
            "Import CSV",
            "Excel",
            "Google Sheets",
            "Sort",
            "Search",
            "Pagination",
            "Responsive table",
            "Stack rows",
            "Merge cells",
            "Sticky header",
            "{{table}}",
        ],
    ),
    (
        "polls",
        &[
            "Poll",
            "Polls",
            "Survey",
            "Vote",
            "Voting",
            "Quiz",
            "Rating",
            "Star rating",
            "NPS",
            "Net Promoter Score",
            "Ranking",
            "Reactions",
            "Emoji poll",
            "Image poll",
            "Yes/No",
            "Open question",
            "Results",
            "Percentages",
            "Schedule",
            "{{poll}}",
        ],
    ),
    (
        "enquiries",
        &[
            "Enquiries",
            "Inquiries",
            "Inbox",
            "Leads",
            "Contact requests",
            "Property enquiries",
            "Viewing requests",
            "Project briefs",
            "Guest pitches",
            "Listener questions",
            "Sponsorship requests",
            "Reply to an enquiry",
        ],
    ),
    (
        "moderation",
        &[
            "Moderation",
            "Reports",
            "Reported posts",
            "Flagged",
            "Abuse",
            "Spam reports",
            "Report queue",
            "Reported comments",
            "Forum reports",
            "Community reports",
            "Suspend a member",
            "Trust and safety",
        ],
    ),
    (
        "people",
        &[
            "Team",
            "People",
            "Staff",
            "Team members",
            "Our team",
            "Staff profiles",
            "Bios",
            "Agents",
            "Hosts",
            "Guests",
            "Teachers",
            "Profile photo",
            "Who we are",
        ],
    ),
    (
        "reviews",
        &[
            "Reviews",
            "Testimonials",
            "Star rating",
            "Ratings",
            "Customer reviews",
            "Google reviews",
            "Trustpilot",
            "Review form",
            "Approve reviews",
            "Reply to a review",
            "Featured reviews",
            "Course reviews",
            "Podcast reviews",
            "Client quotes",
            "Social proof",
            "Review badge",
        ],
    ),
    (
        "calendars",
        &[
            "Calendar",
            "Calendars",
            "Schedules",
            "Schedule",
            "Calendars & Schedules",
            "Booking calendar",
            "Event calendars",
            "Rota",
            "Holidays",
            "Term dates",
            "Academic calendar",
            "Opening hours",
            "Closures",
            "Exam dates",
            "Deadlines",
            "Month view",
            "Agenda",
            "Subscribe",
            "iCal",
            ".ics feed",
            "Google Calendar",
            "Outlook",
            "Recurring dates",
        ],
    ),
    (
        "maps",
        &[
            "Map",
            "Maps",
            "Places",
            "Maps & Places",
            "Google Maps",
            "Store locator",
            "Find us",
            "Locations",
            "Pins",
            "Markers",
            "Directions",
            "Address look-up",
            "OpenStreetMap",
            "Leaflet",
            "Satellite",
            "Dark map",
            "Venue map",
            "Listing map",
        ],
    ),
    (
        "sliders",
        &[
            "Slider",
            "Carousel",
            "Hero slider",
            "Slideshow",
            "Banner",
            "Testimonials",
            "Logo ticker",
            "Marquee",
            "Gallery",
            "Thumbnails",
            "Coverflow",
            "Card stack",
            "Ken Burns",
            "Fade",
            "Autoplay",
            "Arrows",
            "Dots",
            "Slides",
            "Latest posts slider",
            "{{slider}}",
        ],
    ),
];

/// The phrases for one tool.
pub(crate) fn content_of(key: &str) -> &'static [&'static str] {
    CONTENT.iter().find(|(k, _)| *k == key).map(|(_, words)| *words).unwrap_or(&[])
}

/// How many of each kind of thing are listed. A site with five hundred
/// redirects is found by searching Redirects, not by shipping all of them.
const PER_TOOL: usize = 60;

/// Names of what staff have made inside each tool, labelled so a match says
/// what it is: `Popup: Spring sale`.
pub(crate) async fn things_inside(state: &AppState) -> HashMap<&'static str, Vec<String>> {
    let mut out: HashMap<&'static str, Vec<String>> = HashMap::new();
    let mut put = |key: &'static str, label: &str, name: &str| {
        let name = name.trim();
        if name.is_empty() {
            return;
        }
        let list = out.entry(key).or_default();
        if list.len() < PER_TOOL {
            list.push(format!("{label}: {name}"));
        }
    };
    for p in vuuut_db::repos::popups::list(&state.db).await.unwrap_or_default() {
        put("popups", "Popup", &p.name);
    }
    for f in vuuut_db::repos::forms::list(&state.db).await.unwrap_or_default() {
        put("forms", "Form", &f.name);
    }
    for (_, _, name, _, _, _) in vuuut_db::repos::tables::names(&state.db).await.unwrap_or_default() {
        put("tables", "Table", &name);
    }
    for p in vuuut_db::repos::polls::list(&state.db).await.unwrap_or_default() {
        put("polls", "Poll", &p.name);
    }
    for n in vuuut_db::repos::notices::all(&state.db).await.into_iter().take(200) {
        put("notices", "Notice", &n.title);
    }
    for c in vuuut_db::repos::calendars::list(&state.db).await.unwrap_or_default() {
        put("calendars", "Calendar", &c.name);
    }
    for m in vuuut_db::repos::maps::list(&state.db).await.unwrap_or_default() {
        put("maps", "Map", &m.name);
    }
    for sl in vuuut_db::repos::sliders::list(&state.db).await.unwrap_or_default() {
        put("sliders", "Slider", &sl.name);
    }
    for a in vuuut_db::repos::automations::browse(&state.db, &["active", "inactive", "draft"]).await.unwrap_or_default()
    {
        put("crm", "Member sequence", &a.name);
    }
    for a in vuuut_db::repos::ads::list(&state.db).await.unwrap_or_default() {
        put("ads", "Ad", &a.name);
    }
    for a in vuuut_db::repos::ads::advertisers(&state.db).await.unwrap_or_default() {
        put("ads", "Advertiser", &a.name);
    }
    for c in vuuut_db::repos::ecom::collections(&state.db).await {
        put("ecom", "Collection", &c.title);
    }
    for c in vuuut_db::repos::directory::categories(&state.db).await.unwrap_or_default() {
        put("directories", "Category", &c.name);
    }
    if let Ok((courses, _)) =
        vuuut_db::repos::lms::browse(&state.db, &vuuut_db::repos::lms::Browse { limit: 200, ..Default::default() })
            .await
    {
        for c in courses {
            put("lms", "Course", &c.title);
        }
    }
    {
        let redirects = state.redirects.read().await.clone();
        for r in redirects.rules() {
            put("routes", "Redirect", &format!("{} → {}", r.from_raw, r.to));
        }
    }
    for key in ["navigation", "secondary_navigation"] {
        if let Some(serde_json::Value::Array(items)) = state.settings.get(key) {
            for item in items {
                if let Some(label) = item.get("label").and_then(|l| l.as_str()) {
                    put("navigations", "Menu item", label);
                }
            }
        }
    }
    out
}

/// The status line under each card that used to be a module, in the shape
/// `tool_states` gives the others: whether it is doing something, and one
/// short sentence.
pub(crate) async fn former_module_states(state: &AppState) -> Vec<(&'static str, (bool, String))> {
    let count =
        |sql: &'static str| async move { sqlx::query_scalar::<_, i64>(sql).fetch_one(&state.db).await.unwrap_or(0) };
    let plural = |n: i64, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
    let mut out = Vec::new();

    let es = vuuut_api::ecom::settings(state);
    let active = count("SELECT COUNT(*) FROM ecom_products WHERE status = 'active'").await;
    let to_ship =
        count("SELECT COUNT(*) FROM ecom_orders WHERE status = 'open' AND fulfillment_status = 'unfulfilled'").await;
    out.push((
        "ecom",
        (
            es.enabled,
            match (es.enabled, to_ship) {
                (_, n) if n > 0 => format!("{} to fulfil · {active} products", plural(n, "order", "orders")),
                (true, _) => format!("Open · {}", plural(active, "product", "products")),
                (false, _) => format!("Closed · {}", plural(active, "product", "products")),
            },
        ),
    ));

    let ds = crate::directory::dir_settings(state);
    let live = count("SELECT COUNT(*) FROM directory_listings WHERE status = 'published'").await;
    let pending = count("SELECT COUNT(*) FROM directory_listings WHERE status = 'pending'").await;
    out.push((
        "directories",
        (
            ds.enabled,
            match (ds.enabled, pending) {
                (_, p) if p > 0 => format!("{p} to review · {live} live"),
                (true, _) => format!("Public · {live} live"),
                (false, _) => format!("Not public · {live} ready"),
            },
        ),
    ));

    let bs = crate::booking::booking_settings(state);
    let pending = count("SELECT COUNT(*) FROM booking_bookings WHERE status = 'pending'").await;
    let services = count("SELECT COUNT(*) FROM booking_services WHERE status = 'active'").await;
    out.push((
        "booking",
        (
            bs.enabled,
            match (bs.enabled, pending) {
                (_, n) if n > 0 => format!("{} to approve · {services} services", plural(n, "request", "requests")),
                (true, _) => format!("Open · {}", plural(services, "service", "services")),
                (false, _) => format!("Closed · {}", plural(services, "service", "services")),
            },
        ),
    ));

    let cs = vuuut_api::community::settings(state);
    let people = count("SELECT COUNT(*) FROM network_profiles WHERE app = 'community'").await;
    let to_review = count("SELECT COUNT(*) FROM community_posts WHERE status = 'pending'").await
        + count("SELECT COUNT(*) FROM network_reports WHERE app = 'community' AND status = 'open'").await;
    out.push((
        "communities",
        (
            cs.enabled,
            match (cs.enabled, to_review) {
                (_, n) if n > 0 => format!("{n} to review · {}", plural(people, "member", "members")),
                (true, _) => format!("Open · {}", plural(people, "member", "members")),
                (false, _) => format!("Closed · {}", plural(people, "member", "members")),
            },
        ),
    ));

    let ps = crate::properties::property_settings(state);
    let live = count("SELECT COUNT(*) FROM properties WHERE status = 'published'").await;
    let new_enq = count("SELECT COUNT(*) FROM property_enquiries WHERE status = 'new'").await;
    out.push((
        "properties",
        (
            ps.enabled,
            match (ps.enabled, new_enq) {
                (_, n) if n > 0 => {
                    format!("{} · {}", plural(n, "new enquiry", "new enquiries"), plural(live, "listing", "listings"))
                }
                (true, _) => format!("Live · {}", plural(live, "listing", "listings")),
                (false, _) => format!("Not public · {}", plural(live, "listing", "listings")),
            },
        ),
    ));

    let afs = vuuut_api::affiliates::settings(state);
    let active_affs = count("SELECT COUNT(*) FROM affiliates WHERE status = 'active'").await;
    let aff_todo = count("SELECT COUNT(*) FROM affiliates WHERE status = 'pending'").await
        + count("SELECT COUNT(*) FROM affiliate_referrals WHERE status = 'pending'").await;
    let link_n = count("SELECT COUNT(*) FROM affiliate_links").await;
    out.push((
        "affiliates",
        (
            afs.enabled || link_n > 0,
            match (afs.enabled, aff_todo) {
                (_, n) if n > 0 => format!("{n} to review · {}", plural(active_affs, "affiliate", "affiliates")),
                (true, _) => format!("Live · {}", plural(active_affs, "affiliate", "affiliates")),
                (false, _) if link_n > 0 => format!("Programme off · {}", plural(link_n, "link", "links")),
                (false, _) => "Not set up".to_string(),
            },
        ),
    ));

    let sps = vuuut_api::support::settings(state);
    let waiting =
        count("SELECT COUNT(*) FROM support_conversations WHERE status <> 'resolved' AND unread_agent > 0").await;
    let open_convs = count("SELECT COUNT(*) FROM support_conversations WHERE status = 'open'").await;
    out.push((
        "support",
        (
            sps.enabled,
            match (sps.enabled, waiting) {
                (_, n) if n > 0 => format!(
                    "{} · {}",
                    plural(n, "waiting for a reply", "waiting for a reply"),
                    plural(open_convs, "open", "open")
                ),
                (true, _) => format!("Live · {}", plural(open_convs, "open conversation", "open conversations")),
                (false, _) => "Widget off".to_string(),
            },
        ),
    ));

    let jbs = vuuut_api::jobs::settings(state);
    let today = chrono::Utc::now().format("%Y-%m-%d").to_string();
    let open_jobs = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM jobs WHERE status = 'published' AND filled = 0 AND (expires_at = '' OR expires_at >= ?)",
    )
    .bind(&today)
    .fetch_one(&state.db)
    .await
    .unwrap_or(0);
    let job_todo = count("SELECT COUNT(*) FROM job_applications WHERE status = 'new'").await
        + count("SELECT COUNT(*) FROM jobs WHERE status = 'pending'").await;
    out.push((
        "jobs",
        (
            jbs.enabled,
            match (jbs.enabled, job_todo) {
                (_, n) if n > 0 => format!("{n} to review · {}", plural(open_jobs, "open job", "open jobs")),
                (true, _) => format!("Live · {}", plural(open_jobs, "open job", "open jobs")),
                (false, _) => format!("Not public · {}", plural(open_jobs, "job", "jobs")),
            },
        ),
    ));

    out.push(("docs", crate::docs::hub_state(state).await));

    let ims = vuuut_api::ims::settings(state);
    let pupils = count("SELECT COUNT(*) FROM ims_students WHERE status = 'active'").await;
    let new_apps = count("SELECT COUNT(*) FROM ims_applications WHERE status = 'new'").await;
    let pupil_word = ims.terms().students.to_lowercase();
    out.push((
        "ims",
        (
            ims.enabled,
            match (ims.enabled, new_apps) {
                (_, n) if n > 0 => {
                    format!("{} · {pupils} {pupil_word}", plural(n, "new application", "new applications"))
                }
                (true, _) => format!("Live · {pupils} {pupil_word}"),
                (false, _) => format!("Not public · {pupils} {pupil_word}"),
            },
        ),
    ));

    let fos = vuuut_api::forums::settings(state);
    let topics = count("SELECT COUNT(*) FROM forum_topics WHERE status = 'published'").await;
    let to_review = count("SELECT COUNT(*) FROM forum_posts WHERE status = 'pending'").await
        + count("SELECT COUNT(*) FROM network_reports WHERE app = 'forums' AND status = 'open'").await;
    out.push((
        "forums",
        (
            fos.enabled,
            match (fos.enabled, to_review) {
                (_, n) if n > 0 => format!("{n} to review · {}", plural(topics, "topic", "topics")),
                (true, _) => format!("Open · {}", plural(topics, "topic", "topics")),
                (false, _) => format!("Closed · {}", plural(topics, "topic", "topics")),
            },
        ),
    ));

    let evs = vuuut_api::events::settings(state);
    let upcoming = count("SELECT COUNT(*) FROM events WHERE status = 'published'").await;
    let waiting = count("SELECT COUNT(*) FROM event_registrations WHERE status = 'pending'").await;
    out.push((
        "events",
        (
            evs.enabled,
            match (evs.enabled, waiting) {
                (_, n) if n > 0 => {
                    format!("{} to approve · {}", plural(n, "sign-up", "sign-ups"), plural(upcoming, "event", "events"))
                }
                (true, _) => format!("Live · {}", plural(upcoming, "event", "events")),
                (false, _) => format!("Not public · {}", plural(upcoming, "event", "events")),
            },
        ),
    ));

    let fs = crate::portfolio::portfolio_settings(state);
    let projects = count("SELECT COUNT(*) FROM portfolio_projects WHERE status IN ('published', 'protected')").await;
    let leads = count("SELECT COUNT(*) FROM portfolio_enquiries WHERE status = 'new'").await;
    out.push((
        "portfolio",
        (
            fs.enabled,
            match (fs.enabled, leads) {
                (_, n) if n > 0 => format!(
                    "{} · {}",
                    plural(n, "new enquiry", "new enquiries"),
                    plural(projects, "project", "projects")
                ),
                (true, _) => format!("Live · {}", plural(projects, "project", "projects")),
                (false, _) => format!("Not public · {}", plural(projects, "project", "projects")),
            },
        ),
    ));

    let field_groups = vuuut_db::repos::custom_fields::groups(&state.db).await;
    let field_count: usize = field_groups.iter().map(|g| g.def.fields.len()).sum();
    out.push((
        "fields",
        (
            !field_groups.is_empty(),
            match field_groups.len() {
                0 => "No fields yet".to_string(),
                n => format!(
                    "{} · {}",
                    plural(n as i64, "group", "groups"),
                    plural(field_count as i64, "field", "fields")
                ),
            },
        ),
    ));

    let ps = crate::podcast::podcast_settings(state);
    let episodes = count("SELECT COUNT(*) FROM podcast_episodes WHERE status = 'published'").await;
    let inbox = count("SELECT COUNT(*) FROM podcast_requests WHERE status = 'new'").await;
    out.push((
        "podcast",
        (
            ps.enabled,
            match (ps.enabled, inbox) {
                (_, n) if n > 0 => format!(
                    "{} in the inbox · {}",
                    plural(n, "message", "messages"),
                    plural(episodes, "episode", "episodes")
                ),
                (true, _) => format!("Live · {}", plural(episodes, "episode", "episodes")),
                (false, _) => format!("Not public · {}", plural(episodes, "episode", "episodes")),
            },
        ),
    ));

    let ls = crate::lms::lms_settings(state);
    let courses = count("SELECT COUNT(*) FROM lms_courses WHERE status = 'published'").await;
    let to_grade = count("SELECT COUNT(*) FROM lms_submissions WHERE status = 'submitted'").await;
    out.push((
        "lms",
        (
            ls.enabled,
            match (ls.enabled, to_grade) {
                (_, n) if n > 0 => format!("{} to grade · {courses} live", plural(n, "assignment", "assignments")),
                (true, _) => format!("Public · {}", plural(courses, "course", "courses")),
                (false, _) => format!("Not public · {}", plural(courses, "course", "courses")),
            },
        ),
    ));

    let bs = crate::builder::builder_settings(state);
    let built = count("SELECT COUNT(*) FROM builder_layouts WHERE active = 1").await;
    out.push((
        "builder",
        (
            bs.enabled && built > 0,
            match (bs.enabled, built) {
                (false, _) => "Off".to_string(),
                (true, 0) => "On · no layouts yet".to_string(),
                (true, n) => format!("{} live", plural(n, "page", "pages")),
            },
        ),
    ));

    let drafts = count("SELECT COUNT(*) FROM posts WHERE status = 'draft'").await;
    let gate = crate::workflows::settings_of(state).require_approval;
    out.push((
        "workflows",
        (drafts > 0, format!("{}{}", plural(drafts, "draft", "drafts"), if gate { " · approval on" } else { "" })),
    ));

    let ads_on = vuuut_api::ads::settings(state).enabled;
    let live_ads = count("SELECT COUNT(*) FROM ads WHERE status = 'live'").await;
    out.push((
        "ads",
        (
            ads_on && live_ads > 0,
            match (ads_on, live_ads) {
                (false, _) => "Off".to_string(),
                (true, 0) => "On · nothing live".to_string(),
                (true, n) => format!("{} live", n),
            },
        ),
    ));

    let forms = count("SELECT COUNT(*) FROM forms").await;
    out.push(("forms", (forms > 0, if forms == 0 { "No forms yet".into() } else { plural(forms, "form", "forms") })));

    let live = count("SELECT COUNT(*) FROM popups WHERE status = 'live'").await;
    out.push(("popups", (live > 0, if live == 0 { "None live".into() } else { format!("{live} live") })));

    out.push(("maintenance", crate::maintenance::hub_state(state)));

    let tables = count("SELECT COUNT(*) FROM data_tables WHERE status = 'active'").await;
    out.push(("tables", (tables > 0, if tables == 0 { "None live".into() } else { format!("{tables} live") })));

    out.push(("polls", crate::polls::hub_state(state).await));

    out.push(("notices", crate::notices::hub_state(state).await));

    out.push(("reviews", crate::reviews::hub_state(state).await));
    out.push(("calendars", crate::calendars::hub_state(state).await));
    out.push(("maps", crate::maps::hub_state(state).await));
    out.push(("people", crate::people::hub_state(state).await));
    out.push(("moderation", crate::moderation::hub_state(state).await));
    out.push(("enquiries", crate::enquiries::hub_state(state).await));

    let sliders = count("SELECT COUNT(*) FROM sliders WHERE status = 'active'").await;
    out.push(("sliders", (sliders > 0, if sliders == 0 { "None live".into() } else { format!("{sliders} live") })));

    let media = count("SELECT COUNT(*) FROM media_meta").await;
    out.push((
        "media",
        (media > 0, if media == 0 { "Library".into() } else { plural(media, "described file", "described files") }),
    ));

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tool_has_something_inside_it_to_find() {
        for t in crate::tools::TOOLS {
            assert!(!content_of(t.key).is_empty(), "{} has no entry in tool_finder::CONTENT", t.key);
        }
        for (key, _) in CONTENT {
            assert!(crate::tools::TOOLS.iter().any(|t| t.key == *key), "CONTENT names {key}, which is not a tool");
        }
    }
}
