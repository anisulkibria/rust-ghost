# Threshold

A real estate theme for Vuuut's **Tools → Properties**. Homes are sold on photographs and price, so Threshold runs pictures large, sets every price in Gloock (a high-contrast serif), and lays each home's specs along a fine dimension line, as on a floor plan.

- **A homepage that is a showroom.** A featured home fills the hero, with a Buy/Rent finder (where, type, bedrooms) and a floating card for the home. Then featured and new homes, property types, an index of places with counts, a section for sellers with your agents, and market notes.
- **Cards built to compare.** Status, featured, new and open-house badges, the photo count, the price in serif (brass when featured), and beds, baths and area on the dimension line. Saving and compare work through Vuuut's catalogue script.
- **A catalogue with a map.** Vuuut's own search (buy or rent, place, type, price, beds, more filters), types as quick chips, and a List/Map switch that puts the map beside the results.
- **Property pages built for a viewing.** A mosaic gallery with a full-screen viewer, a spec strip, details, features, floor plans, open houses, tour and video, the map, the mortgage calculator, and a sticky price card with the agent and the enquiry form ("Ask a question" or "Book a viewing"). On phones a "Book a viewing" bar stays at the bottom until the form is on screen.
- **Agents** in a grid, and each agent's own page with their homes.
- **MLS (IDX) ready.** Listing courtesy, the MLS disclaimer and logo, MLS numbers, and the "sign in after N listings" prompt all come from Vuuut and show where they should.

Graphite is for doing things, brass marks what's featured and the prices that matter, teal marks homes to rent. Light and dark schemes; Gloock and Figtree are bundled.

## Templates

| Screen | Template |
|---|---|
| The catalogue, a type, a search | `properties/index.hbs` |
| A property | `properties/property.hbs` |
| All agents | `properties/agents.hbs` |
| An agent | `properties/agent.hbs` |
| Homepage | `home.hbs` (uses `{{#get "properties"}}`, `"property_types"`, `"agents"` and `"property_cities"`) |

Vuuut hands templates the listings as JSON (`vuuut_db::repos::properties::property_json`, with `saved` and `save_url`) and everything with rules as ready-made HTML: `forms.search`, `forms.save_search`, `forms.enquiry`, `forms.save`, and `parts.map`, `parts.mortgage`, `parts.media`, `parts.photos`, `parts.courtesy`, `parts.disclaimers`, `parts.json_ld`. Templates include `{{{properties.assets}}}` (the catalogue's script and styles, with Leaflet when there's a map) and put `{{{properties.base_attrs}}}` on a `.vh` element so the script finds it. Its styles load after the theme, so overrides are written `.vh.th-vh …`.

Gotcha: write `{{./price}}`, not `{{price}}` — `price` is also a Ghost helper and wins over the field.

Saved homes, compare and saved searches keep the catalogue's own markup, styled to match.

### `{{#get}}` resources

- `properties`: listings visitors can see, newest first; `order="featured"` puts featured first, `order="price"` / `order="-price"` sorts by price. Filter with NQL, e.g. `filter="featured:true"`, `filter="purpose:rent"`, `filter="type.slug:house"`, `filter="city:Portland"`. Use `as |list pagination|` for the total.
- `property_types`: with `count` and `url`.
- `agents`: active agents with `count`, `photo` or `initials`, `url`; phone and email only when the site shows them.
- `property_cities`: `name`, `count`, `url`.

## Settings

| Setting | What it does |
|---|---|
| `properties_address` | Where Tools → Properties lives (default `/properties/`) |
| `hero_heading` / `hero_image` | The homepage headline and its picture (default: the first featured home) |
| `valuation_heading` | Heading of the sellers' section |
| `contact_phone` / `office_address` | For the sellers' section and the footer |
| `color_scheme`, `use_site_accent`, `show_journal` | Light or dark, brass or the site's accent, market notes on the homepage |

## Demo content

`demo/threshold-demo.json` loads the Properties sample (Harbor & Pine Realty: twelve homes for sale and to rent in and around Portland, Maine, with photos, map pins, floor plans and open houses, three agents and enquiries), five market notes, About and Sell with us pages, and the menu. Install it from **Tools → Dummy content → Theme demo content**, or with `vuuut seed-theme-demo --theme threshold`.
