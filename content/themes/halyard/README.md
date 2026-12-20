# Halyard

A SaaS theme for Vuuut. Bone paper by day and night sea after dark. The site
accent colour runs into brass for the spectrum gradient. Headlines are set in
Funnel Display, text in Funnel Sans and labels in Geist Mono; all three are
bundled in `assets/fonts`.

## Homepage (home.hbs), top to bottom

| Section | Where its content comes from |
| --- | --- |
| Announcement pill, headline, line, buttons | Design settings: `announcement`, `hero_heading` + `hero_accent` (gradient), `hero_text`, `cta_*`, `demo_*` |
| Product console | drawn in `partials/console.hbs`: words in the markup, motion from the script |
| Logo strip | `logos`, comma separated, set as typographic wordmarks |
| Figures | `hero_stats`: `number \| label; …` |
| Platform tour | pages tagged `#feature`, oldest first; a sticky screen beside them changes with the step in view |
| Workflow canvas | `partials/workflow.hbs`; switch off with `show_workflow` |
| Capabilities bento | `partials/bento.hbs` |
| Customer stories | posts tagged `customers`; their second tag shows as the industry |
| Wall of quotes | pages tagged `#testimonial`: title = person and role, excerpt = quote, feature image = portrait |
| Pricing | your tiers (Settings → Membership): price, yearly price, description, benefits; the middle plan is lifted; `show_pricing` |
| Questions | pages tagged `#faq`: title = question, text = answer |
| What's new | posts tagged `changelog` plus the two latest other posts; `show_journal` |

## Other templates

- `post.hbs`: a centred header, a contents rail built from the headings, and a side card with the main button. Customer stories and changelog entries get their own label.
- `page.hbs`: pages tagged `#feature` get a product header (their feature image, or the drawn screens).
- `page-pricing.hbs`: the page with the slug `pricing` shows the tiers, then its own text, then the questions.
- `tag.hbs`: the `changelog` tag is a dated timeline with full entries. Other tags are card grids.
- Light, dark or auto: the `color_scheme` setting sets the default (Light unless changed), and readers can switch with the header toggle, which is remembered.

## Demo

`python3 tools/demos/halyard-demo.py` writes `demo/halyard-demo.json`. Load it with
`vuuut import-content content/themes/halyard/demo/halyard-demo.json --with-settings`.
It contains 4 feature pages, 8 testimonials, 6 questions, 3 customer stories,
5 changelog entries, 6 journal posts, the pages Pricing, Contact and About,
the Team and Scale tiers with benefits, and both menus. The photos are from
Unsplash.
