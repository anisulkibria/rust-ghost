# Roadmap: proposed settings, tools and apps

Written 2026-12-11, after the Polls tool shipped. Nothing in this file is
built yet. When an item ships, tick it and add the date. When an item is
dropped, strike it through and give the reason.

Where things go (see [module-pattern.md](module-pattern.md)):

- **Settings** (`/vuuut/settings/`) holds switches for the whole site.
  These have no content of their own.
- **Tools** (`/vuuut/tools/`) holds features used across the site. The
  usual way to place one is the trio used by Tables, Sliders and Polls:
  a placeholder, a `{{helper}}` and a builder widget.
- **Apps** (`/vuuut/apps/`, listed in `tools.rs` `APPS`) holds whole
  products. Each has its own content type, public pages and admin.

Already present when this was written:

- **Settings:** Analytics, Caching, Code injection, Cookies, Emails,
  Features, Forms, General, History, Images, Integrations, Languages,
  Membership, Newsletters, Payments, Popups, Search, Security, SEO,
  Sharing, Staffs.
- **Tools:** Advertisement, Affiliates, Announcement, Backup, Comments,
  CRM, Custom fields, Demo content, Forms, Live chat, Maintenance, Media,
  Navigations, Notice board, Page builder, Polls, Popups, Routes & Redirects, Sliders,
  Tables, Workflows.
- **Apps:** Booking, Social Networking, Directory, E-commerce, Events,
  Forums, IMS, Jobs, LMS, Podcast, Portfolio, Real Estate.

---

## Settings

| ✓ | Name | What it covers | Why it matters |
|---|------|----------------|----------------|
| [ ] | **Accessibility** | Focus outlines, reduced motion, a text-size control, a contrast check of the active theme, warnings for missing alt text | Often a legal requirement: the European Accessibility Act (EU, from 2025) and the ADA (US) |
| [ ] | **Privacy & Legal** | Generators for privacy policy and terms pages; members' GDPR requests to export or delete their data; how long each kind of data is kept | Cookies covers consent, but not requests from members |
| [ ] | **Notifications** | One matrix of who receives which email or admin alert: new member, order, booking, form response, comment, vote limit reached | Each tool decides this separately today |
| [ ] | **Domains & SSL** | Custom domain, www/apex redirect, HTTPS status, the domain mail is sent from (SPF/DKIM checks) | Needed for each tenant on vuuut-pro |
| [ ] | **Storage** | Where uploads are kept (local, S3, R2), a CDN address, disk used by each tool | The disk keeps filling up |
| [ ] | **Taxes & Currency** | Tax rates and currency in one place for E-commerce, Booking, Events, LMS and Payments | Split across several tools today |
| [ ] | **Webhooks & API** | Outgoing webhooks for every tool's events, and API keys in one list | Integrations covers only part of this |

## Tools

| ✓ | Name | What it does | Notes |
|---|------|--------------|-------|
| [ ] | **Quizzes & Surveys** | Surveys over several pages, scored quizzes, personality quizzes, certificates | Reuses the Polls engine (`vuuut_core::polls`: ballot, tally, results). Highest priority. |
| [ ] | **Reviews & Ratings** | Star reviews for products, listings, courses and services, with moderation and review markup for search engines | Four apps would use it straight away. High priority. |
| [ ] | **Link in Bio** | A one-page link list for social profiles | Built on page-builder templates |
| [ ] | **A/B Testing** | Two headlines, popups or page versions shown to different visitors; the winner is chosen from the results | Has to fit the page cache: choose the version in the browser, as Polls does |
| [ ] | **Broken Link Checker** | Scans posts for dead links and missing images, and offers a fix through Redirects | Runs in the background on a schedule |
| [ ] | **Content Calendar** | A month view of scheduled posts, newsletters, social shares and events together | Reads what is already stored; adds no new data |
| [ ] | **Countdown & Timers** | Sale or launch countdowns | Same trio as Tables and Sliders: editor card, helper, builder widget |
| [ ] | **Maps & Locations** | Store locator, embedded maps, location pins | Could be shared by Directory, Real Estate and Events |
| [ ] | **Downloads** | Files gated by email or membership, with download counts | Private storage, as used for CVs in Jobs |
| [ ] | **Testimonials** | Collect testimonials through a form, approve them, show them anywhere | Can feed a Slider |
| [ ] | **Translations** | Translate posts and pages for each language | Languages today covers menus and the interface only |
| [ ] | **Activity Log** | Who changed what, in every tool | History covers posts only |

## Apps

| ✓ | Name | What it is | Builds on |
|---|------|------------|-----------|
| [ ] | **Restaurant & Menu** | Menus, table reservations, online ordering | Booking, E-commerce |
| [ ] | **Donations & Fundraising** | Campaigns with goals and progress bars, one-off and recurring gifts, donor receipts (including tax receipts), donor records, local gateways such as bKash and SSLCommerz | The Portal donation flow (`donation_checkout` in `vuuut-api/src/members.rs`: Stripe, one suggested amount, one-off only), Payments, CRM |
| [ ] | **Helpdesk & Knowledge Base** | Help articles, tickets, response-time targets (SLAs) | Live chat (support tables) |
| [ ] | **Membership Directory** | Searchable profiles of members, for associations and clubs | Members; kept separate from Social Networking |
| [ ] | **Hotel & Rentals** | Rooms and holiday rentals booked by the night, availability calendars, seasonal prices, sync with booking sites | Booking |
| [ ] | **Marketplace** | Several sellers inside E-commerce, each paid out separately | E-commerce, Affiliates (payouts) |
| [ ] | **Gym & Fitness** | Class timetables, memberships, bookings with trainers | Booking, IMS timetable |
| [ ] | **Wiki & Docs** | Documentation with version history and a sidebar tree, for software products | Posts, Navigations |
| [ ] | **Recipes** | Recipe markup for search engines, scaling servings, shopping lists | Custom fields, Sorrel theme |

---

## Government & non-profit sites

Added 2026-12-11. The question was whether government, NGO and non-profit
sites need a new app or can be built from themes and the existing tools.
The answer: themes, plus upgrades to two existing tools. No new app is
needed.

### Covered today by a theme alone

| Need | Existing tool |
|------|---------------|
| News, press releases, notices | Posts and tags (`#notice`, `#press-release`) |
| About, mandate, leadership | Pages and Page builder; staff as authors or a Directory |
| Office, branch and service-centre directory | Directory |
| Programmes, campaigns, events, public hearings | Events |
| Vacancies and recruitment | Jobs |
| Contact, complaints, applications | Forms, CRM & Automations |
| Training and capacity building | LMS |
| Volunteers and members | Memberships, Social Networking |
| Circulars, gazettes, office orders, tenders, RTI forms, reports | Notice board: one board each (Notices, Tenders, Recruitment, Publications) |
| Newsletters and appeals | Newsletters |
| Bangla and English | Languages |
| Fee schedules, budget tables, statistics | Tables |
| Emergency banners | Announcement |
| Approval before publishing (a firm requirement for government) | Workflows, Staffs, Roles & Permissions |
| Help desk | Live chat |
| Cookie and privacy notices | Cookies |

### To build

| ✓ | Item | Kind | Notes |
|---|------|------|-------|
| [x] | **Notice board for official documents** | Tool upgrade | Done 2026-12-11, instead of a separate Documents & Notices app. The Notice board already had several boards, reference numbers, issuing office, categories, expiry with an archive, downloads, search (including references), year and file-type filters, RSS, and `{{#get "notices"}}` for a homepage ticker. Added: a memo date ("Dated") apart from the publish date, and per-board deadline wording ("Valid until", "Last date" or "Closes", then "Expired" or "Closed"), shown on the list as well as the notice. Migration `0077_notice_dates`. |
| [ ] | **Notice board: filter by office** | Tool upgrade | `issued_by` is free text. A ministry with many departments may want it as a filter on the board. Wait for demand. |
| [x] | **Government portal theme** | Theme | Done 2026-12-11: `content/themes/civic`. A public-counter homepage (service search, a Today panel with Open now, the next meeting and the next tender to close), services by topic, service pages with steps and Get help, the Notice board through `notices/*.hbs` (the theme loader now picks up `notices/`), public meetings, an accessibility panel and five palettes. Its demo uses the Notice board and Events (new `events-city` sample). Still open: a Directory, Jobs or Forms sample in the demo. |
| [x] | **NGO / charity theme** | Theme | Done 2026-12-11: `content/themes/groundswell`. A homepage in the order a donor's questions come: hero, the gift translator (pick an amount, read what it does; per-cause gift lists), impact figures, causes with progress from Cause custom fields (goal, raised, donors, days left, emergency), programmes led by their reach, a where-every-৳100-goes split beside the reports board, stories led by the person, volunteering and events. Giving goes to a payment URL, Portal or the Donate page's other ways to give. Four palettes; serif headings with Epilogue figures. Demo: Kheya Foundation, with new `notices-ngo` (reports, procurement, careers) and `events-ngo` samples. Still open: a real Donations & Fundraising app (recurring gifts, receipts), and a Forms sample so the demo can embed the volunteer form. |
| [ ] | **Donations & Fundraising** | App | Listed under [Apps](#apps). Today's Portal donation is too thin for a charity. Could live in Memberships instead of becoming its own app. |
| [ ] | **Accessibility** | Setting | Listed under [Settings](#settings). Government buyers usually require WCAG. Both themes should meet WCAG 2.1 AA on their own and include text-size and contrast controls. |
| [ ] | **Grievance tracking** | Later | A ticket number for each complaint, and a public page to look up its status. Start with Forms and CRM, or Live chat. |
| [ ] | **Transparency / projects tracker** | Later | Projects with budget against amount spent, progress, and a map. Start with Tables and Directory; Maps & Locations would help. |

Order: the two themes, then the Donations upgrade. The two "later" items wait for demand.

---

## Suggested order

1. **Quizzes & Surveys**: most of the engine already exists in Polls.
2. **Reviews & Ratings**: it serves E-commerce, Directory, LMS and Booking.
3. **Notifications** and **Privacy & Legal**: every vuuut-pro tenant
   needs them.
4. For government and non-profit sites: the two themes, then
   **Donations & Fundraising** (see
   [Government & non-profit sites](#government--non-profit-sites)).
5. Then follow demand from tenants.

## Checklist for each new item

Learned from Tables, Sliders and Polls:

- [ ] A migration in both `migrations/sqlite` and `migrations/mysql`.
  Read the MySQL type rules first: no TEXT read-back, no `SUM()`.
- [ ] The rules in `vuuut-core`, the queries in `vuuut-db/src/repos`, the
  public side in `vuuut-front`, the admin in `vuuut-admin-ui`.
- [ ] Registrations:
  - `tools.rs` `TOOLS` (and `APPS` if it is an app)
  - `tool_finder.rs` (keywords, items, hub state)
  - the category in `permissions.rs`
  - the rail mapping in `shell.rs`
  - a group in `snapshot.rs`
  - the delete list in `settings/advanced.rs`
- [ ] Public API paths added to the never-cache list in
  `vuuut-core/src/caching.rs`.
- [ ] Editor card: a `koenig-*.js` asset, the bridge, `editor.rs`, and a
  bump of `KOENIG_VERSION`.
- [ ] An end-to-end test in `crates/vuuut-admin-ui/tests/`.
- [ ] Screenshots of every screen on a scratch instance before release.
