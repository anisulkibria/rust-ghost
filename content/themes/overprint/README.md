# Overprint

A digital agency theme for Vuuut, printed like a risograph poster.

- **Two spot inks** (`inks` setting): fluoro pink + riso blue by default, or orange + teal, sunflower + violet, red + green. Where they overlap they multiply into a third colour; on dark paper they screen.
- **Light by default** (`color_scheme`), with Dark and Auto; readers switch with the header toggle, which is remembered.
- **Duotone photos** everywhere: hover pulls the full-colour photo through.

## Where the homepage reads from

| Section | Source |
| --- | --- |
| Hero | `hero_*`, `showreel_url` settings (the main `cta_*` button sits in the header and the closing band) |
| Client strip | `clients` setting (commas) |
| The studio | the page with slug `about` (title, excerpt, photo) |
| Services | pages tagged `#service`, oldest first; photo = the cursor preview |
| Figures | `stats` setting (`number \| label;`) |
| Featured case study | the newest *featured* post tagged `work` |
| Recent work | the next five posts tagged `work` (second and third tags = disciplines) |
| Process | `process` setting (`title \| text;`) |
| Team | your staff (`show_team`) |
| Kind words | pages tagged `#testimonial`: title = who, excerpt = quote, photo = portrait |
| Journal | posts tagged `journal` (`show_journal`) |

Posts tagged `work` render as case studies with a fact strip. `/tag/work/` is a project grid.

Demo content: `python3 tools/demos/overprint-demo.py` writes `demo/overprint-demo.json`; load it with `vuuut import-content FILE --with-settings` or Tools → Demo content.
