# Dovetail

A free furniture-store theme for Vuuut, drawn to scale. The store's size
data is the design: every card carries a to-scale footprint of the piece,
the product page draws measured front and top views from the product's
tags, and **Will it fit?** checks a piece against your wall, room depth and
narrowest door.

It is built from Vuuut's tools rather than hand-made blocks:

| Part | Tool |
| --- | --- |
| Full-screen hero | Tools → Slider & Carousel, the slider whose handle is in `hero_slider` (`dovetail-hero` in the demo) |
| Header menu | Tools → Navigations & Menus: a mega menu set to replace the primary menu (the demo's is the *Furniture showroom* template, in the Showroom look: category photos that change the panel's picture as you point at them); otherwise the primary navigation, with sub-menus as dropdowns; with neither, your collections |
| Footer columns | Extra menus with the handles `footer-company`, `footer-help`, `footer-more`; headings are the `footer_col1–3` settings. A column with no menu is left out |
| Footer bottom row | Secondary navigation |
| Products, rooms, cart | Tools → E-commerce (products, collections, cart, checkout, orders) |
| Newsletter | Members, when enabled |

## Products

Write sizes and specifications as product tags in the form `key:value`.
Sizes are plain numbers in the unit chosen in the `units` setting (cm or
in).

| Tag | Shown as |
| --- | --- |
| `width:218`, `depth:92`, `height:84` | footprint on cards, measured views, spec table, Will it fit? |
| `seat:44` | seat height, dashed on the front view |
| `seats:3` | spec table and a Seats filter |
| `model:DT-211` | model line on cards and the product page |
| `material:Solid ash frame` | card line, Material filter, spec table |
| `upholstery:…`, `finish:…`, `weight:…`, `assembly:…` | spec table |
| `warranty:10 years` | overrides `warranty_years` for that piece |
| `new` | a New flag |
| `featured` | in *Most loved this season* |

An option named Colour, Finish, Fabric, Wood, Leather or Material whose
values are wood or fabric names (walnut, teak, natural oak, sage, rust,
oat, charcoal, cognac, …) is shown as round swatches; anything else as
buttons. A compare-at price adds a sale flag with the saving.

## Category pages

Collections, the whole shop and search share one layout: a room chip row,
filters built from the pieces on the page (type, material, colour, seats,
a price range and stock) that narrow the grid at once, a sort, a 2/3/4
per-row switch, and **Show more** that loads the next page into the grid.
A collection's description appears under its title and, in full, in
*Good to know*, with the page whose slug is `buying-guide` beside it.

## Monthly payments

With `emi_months` above 0, cards and product pages show the price spread
over that many months (the price divided evenly, no interest added), in
the store's currency, followed on the product page by `emi_note`.

## Homepage

Slider · what every order includes · *Shop by room* (your first six
collections, in their admin order) · featured pieces · the workshop story
(`story_*` settings) · New in / On offer · the three latest journal posts
· a showroom invitation (`showroom_url`, `phone`). A block with nothing to
show is left out.

## Pages and the journal

The store owns `/`, so the journal's front page is a page with the slug
`journal` and the template *Journal*; later stories continue at
`/page/2/`. Cart, checkout and the account come through `page.hbs` and take
Dovetail's colours.

## Design system

| Token | Value | Used for |
| --- | --- | --- |
| plaster | `#EEF0EA` | the page |
| paper | `#FFFFFF` | panels: buy box, spec sheet, header |
| ink | `#1C211F` | text |
| walnut | `#4A3324` | service bar, footer, story band, drawings |
| teal | `#1F5C55` | every action: buttons, links, focus, the menu's accent |
| mustard | `#E2A62B` | money news only: monthly price, sale, Buy now |

Young Serif for display, Albert Sans for everything else (tabular figures
for prices and sizes). Photographs are square-cornered; controls have a
4px radius; chips and pills are fully round.

## Demo

`demo/` installs from Tools → Dummy content (or
`vuuut seed-theme-demo --theme dovetail`): 26 products in four rooms with
sizes and finishes, eleven collections, the `dovetail-hero` slider, the
`dovetail-rooms` mega menu (set to replace the primary menu if none is),
the three footer menus, six pages and four journal posts. Collections,
the slider and the menus stay when the demo is removed, as theme settings
do. Photographs are from Unsplash.
