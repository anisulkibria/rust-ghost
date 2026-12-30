# Podcast and Portfolio: what a theme gets

Tools → Podcast and Tools → Portfolio render their own pages inside any
theme's `page.hbs`, so every theme works with them unchanged. A theme built
for a podcast or a portfolio can take over any screen by shipping a template
of the same name, and can show the tools' content anywhere with `{{#get}}`.
This page lists both.

`podcast` and `portfolio` (below) are on **every** page while the tool is on,
not only the tool's own — so a theme's `home.hbs`, header and footer can
link to the show or the work, and load `{{podcast.script_url}}` for the
player. `{{#if podcast}}` is the way to ask whether the tool is on. The
themes **Sidetone** (one show), **Natter** (a network) and **Studiolo** (portfolio) are worked
examples of everything here.

Both tools are off until switched on in their Settings; while off, every
address below is the theme's 404 and every `{{#get}}` below returns nothing,
so the theme's `{{else}}` shows.

## Podcast

Public addresses (the base `podcast` can be changed in Settings):

| Address | Template | Data |
|---|---|---|
| `/podcast/` | `podcast/index.hbs` | `podcast`, `shows`, `episodes` (latest 8). With exactly one show this address renders that show instead (`podcast/show.hbs`). |
| `/podcast/{show}/` | `podcast/show.hbs` | `podcast`, `show`, `episodes` (this page), `latest`, `trailer`, `seasons`, `reviews`, `pagination`, `search` (what the visitor searched for, `?q=`), `private_url`, `contact_url` |
| `/podcast/{show}/{episode}/` | `podcast/episode.hbs` | `podcast`, `show`, `episode` (with `transcript` cues when the visitor may listen), `older`, `newer`, `signin_url`, `upgrade_url` |
| `/podcast/people/{slug}/` | `podcast/person.hbs` | `podcast`, `person`, `shows`, `episodes` (each with `role`) |
| `/podcast/{show}/feed.xml` | — | The RSS feed (iTunes + Podcasting 2.0 tags) |
| `/podcast/{show}/contact/` | — | Guest pitches and listener questions |
| `/podcast/{show}/private/` | — | A signed-in member's private feed address |

`podcast` carries `title`, `intro`, `url`, `style_url`, `script_url` and
`requests` (whether a show takes messages at `/podcast/{show}/contact/`).

An **episode** (`vuuut_db::repos::podcast::episode_json`): `title`, `url`,
`summary`, `artwork`, `label` ("S2 · E14"), `season`, `number`, `trailer`,
`bonus`, `explicit`, `members_only`, `can_listen`, `audio_url` (only when the
visitor may listen — it goes through the download counter), `duration`,
`duration_label`, `clock`, `date_label`, `published_at`, `notes` (HTML),
`video_embed.url`, `chapters[]` (`start`, `time`, `title`, `url`),
`transcript_url`, `people[]`, `guests[]`, `sponsors[]` (`name`, `url`,
`logo`, `promo_code`), `show.title`, `show.url`, `show.tint` (the show's colour: purple, pink, blue,
teal, green, amber, red or slate), `downloads`.

A **show**: `title`, `subtitle`, `tint`, `description`, `description_html`,
`artwork`, `banner`, `author`, `category_label`, `explicit`, `serial`, `url`,
`feed_url`, `links[]` (`label`, `url` — Apple Podcasts, Spotify, …),
`funding` (`label`, `url`), `hosts[]`, `episode_count`.

`{{#get}}` resources: `podcasts`, `episodes` (`order="oldest"|"popular"`,
filter e.g. `show.slug:my-show`, `featured:true`, `season:2`),
`podcast_people`.

### The player

Load `{{podcast.script_url}}` (and `{{podcast.style_url}}` for the default
look) and mark elements up; the script does the rest — one dock per page,
speed, ±15/30 s, resume where the listener stopped, chapter highlighting,
`#t=12:30` links, the lock screen's controls:

```hbs
<button data-vp-play data-id="{{episode.id}}" data-src="{{episode.audio_url}}?s=web"
  data-title="{{episode.title}}" data-show="{{show.title}}" data-art="{{episode.artwork}}"
  data-url="{{episode.url}}" data-dur="{{episode.duration}}">Play</button>

{{#foreach episode.chapters}}<button data-vp-seek="{{start}}">{{time}}</button> {{title}}{{/foreach}}
```

That is one button. For a whole player in the page, put the same attributes on
a wrapper together with `data-vp-stage`, and any of these inside it:

| Attribute | On | What it does |
|---|---|---|
| `data-vp-toggle` | a button | Plays and pauses; its icon changes |
| `data-vp-bar` | an element holding a `<span>` | The span's width is how far in it is; a click jumps there |
| `data-vp-range` | `<input type="range" max="1000">` | The same, by dragging or with the keyboard |
| `data-vp-now`, `data-vp-total` | any element | The times |
| `data-vp-back="10"`, `data-vp-forward="30"` | buttons | Skip that many seconds |
| `data-vp-speed`, `data-vp-mute` | buttons | Speed; sound off and on (`is-muted`) |
| `data-vp-volume` | `<input type="range" max="100">` | Volume |
| `data-vp-share` | a button | Copies the episode's address at the current time (`is-copied`) |

A page can hold several players. The wrapper gets `is-current` when its
episode is loaded and `is-playing` while it plays. A theme's script can call
`window.vuuutPodcast.play(element.dataset)`, and listen on `document` for
`vp:state` (`id`, `playing`, `time`, `duration`) and `vp:ended` (`id`).

`?s=web` counts the listen as "This site's player" in Analytics.

## Portfolio

Public addresses (the base `portfolio` can be changed — `work` is common):

| Address | Template | Data |
|---|---|---|
| `/portfolio/` | `portfolio/index.hbs` | `portfolio`, `projects`, `featured`, `categories`, `services`, `clients`, `testimonials` |
| `/portfolio/category/{slug}/` | `portfolio/category.hbs`, else `index` | the same, plus `category` |
| `/portfolio/{slug}/` | `portfolio/project.hbs` | `portfolio`, `project`, `prev`, `next`, `related`, `forms.unlock` |
| `/services/` | `portfolio/services.hbs` | `portfolio`, `services` |
| `/services/{slug}/` | `portfolio/service.hbs` | `portfolio`, `service`, `projects` |
| `/about/` | `portfolio/about.hbs` | `portfolio`, `team`, `entries`, `skills`, `clients`, `testimonials`, `stats` |
| `/resume/` | `portfolio/resume.hbs` | `portfolio`, `entries`, `skills` |
| `/team/{slug}/` | `portfolio/member.hbs` | `portfolio`, `team_member`, `projects`. Use `team_member`: the root `member` is the signed-in visitor on every page. |
| `/contact/` | `portfolio/contact.hbs` | `portfolio`, `forms.contact` (the form, ready-made), `forms.sent`, `forms.error` |

The last six are pages of the whole site, so they are at its top and not under
`/portfolio/`. Where one of a site's own pages, routes or redirects has the
address already, or Settings → Portfolio has "General pages at the top of the
site" off, the page is in the portfolio's folder: `/portfolio/about/`. So link
to them with `portfolio.about_url`, `portfolio.contact_url`,
`portfolio.services_url`, `portfolio.resume_page_url` and the `url` of a
service or a person, never with a typed address. In a menu or a demo,
`/portfolio/about/` is right everywhere: menus turn it into the current one.

`portfolio` carries the profile: `name`, `headline`, `intro`, `about`,
`about_html`, `portrait`, `location`, `studio` / `personal`, `available`,
`availability_label`, `availability_note`, `budgets[]` (the choices in the
contact form), `email`, `phone`, `resume_url`,
`founded`, `socials[]` (`label`, `url`), and `url`, `about_url`,
`resume_page_url`, `services_url`, `contact_url`, `style_url`, `script_url`.

A **project** (`vuuut_db::repos::portfolio::project_json`): `title`,
`subtitle`, `summary`, `url`, `cover`, `images[]`, `gallery[]`, `client`,
`client_logo`, `year`, `duration`, `role`, `industry`, `location`, `tools[]`,
`categories[]`, `category_slugs` (space-separated, for filter attributes),
`primary_category`, `accent`, `layout`, `featured`, `protected`, `locked`,
`body` (HTML), `video_embed.url`, `live_url`, `repo_url`, `metrics[]`
(`value`, `label`), `credits[]` (`name`, `role`, `url`), `testimonial`,
`views`. A password-protected project the visitor hasn't unlocked comes with
`locked: true` and no body, gallery, video, links, results or credits at all —
render `{{{forms.unlock}}}` instead.

`{{#get}}` resources: `projects` (`order="newest"|"popular"|"title"|"year"`;
filter e.g. `featured:true`), `project_categories`, `portfolio_services`,
`clients`, `testimonials`, `team_members`, `resume` (filter `kind:work`,
`kind:education`, `kind:award`…), `skills`.

Testimonials and show reviews live in Tools → Reviews & Testimonials since
0079: a project's testimonial is a review about that project, the rest are
reviews of the business. `{{#get "reviews" filter="subject:site"}}` and
`{{review_list}}` reach the same rows.

`portfolio.js` adds in-place filtering to `.vf-chip[data-filter]` links over
`.vf-card[data-cats]` inside `[data-vf-grid]`, a lightbox to
`[data-vf-gallery] a[data-vf-zoom]`, and `[data-vf-print]`.
