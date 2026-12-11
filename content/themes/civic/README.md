# Civic

A theme for government offices, councils and public agencies: a district administration, a city hall, a ministry or a regulator. People come to a government site to get something done, so Civic is built like a public counter, not a brochure. The homepage opens with "What do you need to do?", and every page puts the next step, the documents and a way to get help in plain view.

- **A counter, not a hero image.** The homepage opens with a search that suggests services, pages and news as you type, plus the most requested tasks. Beside it, a **Today** panel shows whether the offices are open now (worked out in the site's time zone from the opening hours), the next public meeting, the next tender to close and the emergency number.
- **Services by topic.** Each topic (Tax and payments, Health, Land and property…) has its own icon and lists its services. The **All services** page lists every service A to Z, with a filter as you type.
- **Service pages that read like instructions.** An On this page list, numbered steps, a fees table, an Apply online button, a Get help box (helpline, phone, email, address), a Print button, "Last updated", and other services in the same topic.
- **Notices, tenders and recruitment** through Civic's own templates for the Notice board tool. Each notice shows its date, reference, memo date, the office that issued it, its downloads (PDF, CSV…) and its deadline: "Valid until", "Last date" or "Closes", with the days left. On the homepage a bar shows how much of each open tender's window has passed.
- **Public meetings** from the Events tool, the message from the head of office, news and press releases, and departments A to Z.
- **Trust and access built in.** An "official website" banner explains how to tell the site is genuine. An alert bar carries the newest post tagged `#alert` and can be dismissed. An Accessibility panel offers three text sizes and high contrast, remembered on the device. Focus states use GOV.UK-style yellow, every control works by keyboard, motion respects reduced-motion settings, and print styles drop the site's chrome.

One typeface, Atkinson Hyperlegible Next (bundled), designed by the Braille Institute for readers with low vision. The body text is 18px and set in rem, so the text-size setting scales the whole page. The site seal is drawn from the site's title, with a guilloché rosette like the ones on banknotes and certificates; a logo replaces it when the site has one. There are five palettes: Harbour (petrol blue), Republic green, Federal navy, Civic maroon and Desert gold.

## How content is organised

Pages do most of the work. Internal tags decide how a page is laid out:

| Tag | Page | Notes |
|---|---|---|
| `#topic` | A topic: its services, listed | The page's slug must match the public tag its services carry first (topic page `/health/`, services tagged `health`). |
| `#service` | A service | Give it a custom excerpt (shown under the title and in lists). Mark the most requested ones **featured**. |
| `#department` | An office | Listed on `/departments/` and the homepage. |
| `#leader` | The message from the head of office | The feature image is the portrait, and its caption is the person's role. |
| `#alert` (on a post) | The alert bar | The newest post with the tag. |

Custom templates: **All services** (`page-services.hbs`), **Departments** (`page-departments.hbs`) and **News** (`page-news.hbs`).

## Templates

| Screen | Template |
|---|---|
| Homepage | `home.hbs` (uses `{{#get "pages"}}`, `"posts"`, `"notices"` and `"events"`) |
| Topic, service, office, leader, other pages | `page.hbs` |
| A board's notices (Notices, Tenders, Recruitment…) | `notices/index.hbs` |
| A notice | `notices/notice.hbs` |
| News, a post, a tag, an author | `page-news.hbs`, `post.hbs`, `tag.hbs`, `author.hbs` |

The notice templates get `notice_board` (boards, categories, years, file types, filters, pagination, the deadline wording), `notices` and, on a notice, `notice` and `related` (more from the same category). Write `{{./date}}`, not `{{date}}`, for a notice's or an event's date: `date` is also a helper, and the helper wins.

## Settings

| Setting | What it does |
|---|---|
| `palette` | Harbour, Republic green, Federal navy, Civic maroon or Desert gold |
| `official_line` | The banner at the top of every page (empty hides it) |
| `hero_title` | The homepage headline above the search |
| `top_tasks` | Most requested, as `label \| address; …` (empty lists the featured services) |
| `office_hours` | e.g. `Sun-Thu 09:00-17:00; Sat 10:00-13:00`. Drives Open now / Closed now, and is shown as "Sunday to Thursday, 9 am to 5 pm" |
| `emergency`, `helpline` | Numbers in the header, the Today panel and the footer |
| `address`, `phone`, `email` | The contact band, the Get help box and the footer |
| `stats` | Up to four figures, as `number \| label; …` |
| `show_leader`, `show_meetings`, `show_departments` | Homepage sections |

## Demo content

`demo/civic-demo.json` loads Riverside District, a fictional district administration: 27 services in 9 topics (each with steps, fees and an Apply online button), 8 offices, the Deputy Commissioner's message, news and an alert. It also loads the Notice board sample for a public office (notices and circulars, tenders and recruitment, with documents) and the Events sample for public meetings (hearings, council meetings, health camps). Install it from **Tools → Dummy content → Theme demo content**, or with `vuuut seed-theme-demo --theme civic`.
