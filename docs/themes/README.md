# Theme development

Vuuut runs Ghost themes unchanged: the same Handlebars templates, the same
helpers, the same `package.json` and the same `{{#get}}` resources. Start with
[Ghost's theme documentation](https://ghost.org/docs/themes/); this folder
covers only what Vuuut adds on top.

Uploading a theme under Settings → Themes checks it with vscan, Vuuut's
theme checker (it applies gscan's rules plus Vuuut's own) and lists any
problems. From a checkout, `cargo run -p vuuut-render --example vscan-report
-- <theme folder>` prints the same report.

## Head and foot

`{{vuuut_head}}` and `{{vuuut_foot}}` are Vuuut's names for `{{ghost_head}}`
and `{{ghost_foot}}`. Both pairs do the same thing, so a Ghost theme works
as it is, and a Vuuut theme can use either. They write the meta tags,
structured data, Portal, search, code injection, and the scripts of every
tool switched on for the site (forms, popups, cookie banner, live chat,
sliders and so on).

## Accent color and fonts

Both are set once for the whole site, under Settings → General.
`{{vuuut_head}}` writes them as CSS variables, and a theme uses the
variables with its own look as the fallback:

```css
:root {
  --acc: var(--ghost-accent-color, #5b3cff);           /* fills, borders */
  --acc-text: oklch(from var(--acc) min(l, .53) c h);  /* words on a light page */
  --acc-lit: oklch(from var(--acc) max(l, .76) c h);   /* words on a dark area */
  --acc-on: oklch(from var(--acc) clamp(0, (.68 - l) * 1000, 1) 0 0); /* words on a fill */
  --text: var(--gh-font-body, "Inter"), sans-serif;
  --head: var(--gh-font-heading, "Fraunces"), serif;
}
```

The site always has an accent color, so the fallback in the CSS is seen only
outside Vuuut. To show the theme in the color it was designed with, name it
in the demo file (`demo/<theme>-demo.json`):

```json
"vuuut": { "title": "…", "accent_color": "#5b3cff" }
```

Installing the demo makes it the site's accent color, and removing the demo
puts back the one the site had. Sliders in the demo drawn in that color
follow the site's from then on.

The apps (shop, events, forums…) use the accent for their buttons too, with
black or white words, whichever can be read. A theme that gives those buttons
a background of its own also sets the words, for example
`--vs-on-accent: #fff` for the shop.

## Helpers Vuuut adds

Each one writes a placeholder that the site fills in when the page is
served, so edits made in the admin show without touching the theme. A
draft, missing or malformed handle leaves nothing behind.

| Helper | What it shows | Tool |
|---|---|---|
| `{{slider "handle"}}` | A slider or carousel | Slider & Carousel |
| `{{table "handle"}}` | A data table | Tables |
| `{{poll "handle"}}` | A poll, with its results and schedule | Polls |
| `{{review_list "about" layout="grid"}}` | Reviews: `about` is the business (default), `featured`, `all`, a kind (`course`, `show`…) or one thing (`course:<id>`); `layout` is grid, list, carousel, quote or badge; `summary=false` hides the score; `form=true` lets visitors write one | Reviews |
| `{{calendar "handle" view="list"}}` | A calendar: `view` is month, list or agenda | Calendars |
| `{{map "handle"}}` or `{{map lat=… lng=… title="…"}}` | A saved map, or one point in the site's map style | Maps |
| `{{mega_menu "handle"}}` | A mega menu; with no handle, the one that replaces the primary navigation | Navigations & Menus |

`.length` works on arrays, objects and strings in any path
(`{{#if posts.length}}`), and `{{json value}}` writes a value as JSON for a
script.

## Custom fields

Values set under Tools → Custom fields are on every post and page as
`{{fields.key}}`. A theme declares its own fields in `custom-fields.json`
at its root; they appear in the editor when the theme is active.

## `{{#get}}` resources Vuuut adds

Ghost's resources (`posts`, `pages`, `tags`, `authors`, `tiers`,
`newsletters`) work as in Ghost. Vuuut adds one or more resources per
tool. They take the usual `filter`, `limit`, `order` and `include`
arguments; only published, public items are returned.

| Tool | Resources |
|---|---|
| E-commerce | `products`, `collections` |
| Directories & listings | `listings`, `listing_categories`, `listing_places` |
| LMS & online courses | `courses`, `course_categories` |
| Booking & appointments | `services`, `service_categories`, `booking_staff` |
| Podcast | `podcasts`, `episodes`, `podcast_people` |
| Portfolio | `projects`, `project_categories`, `portfolio_services`, `clients`, `testimonials`, `team_members`, `resume`, `skills` |
| Events | `events`, `event_calendars` |
| Jobs | `jobs`, `job_categories`, `companies` |
| Real estate | `properties`, `property_types`, `property_cities`, `agents` |
| Social networking | `community_posts`, `community_members`, `community_groups`, `community_tags` |
| Forums | `forum_topics`, `forum_boards`, `forum_categories`, `forum_members`, `forum_tags` |
| Forms | `forms` |
| Institute management | `ims_programs`, `ims_departments`, `ims_staff`, `ims_calendar`, `ims_institute` |
| Notice boards | `notices`, `notice_categories`, `notice_boards` |
| Reviews | `reviews`, `review_summary` |
| Calendars | `calendars`, `calendar_entries` |
| Maps | `maps`, `map_places` |
| Team & people | `people` |

## Tool pages

Every tool with public pages (shop, events, jobs, forums…) draws them with
its own markup inside the theme's `default.hbs`. To take a page over, add
the template the tool looks for in the theme's folder for it (for example
`events/event.hbs`). The guides list each tool's templates and the data
they get:

- [Events](events.md)
- [People](people.md)
- [Podcast and portfolio](podcast-and-portfolio.md)
