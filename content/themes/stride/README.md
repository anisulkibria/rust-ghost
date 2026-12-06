# Stride

A free footwear-led store theme for Vuuut: shoes first, apparel and
accessories after, for men, women and kids. Built around fit, the question
every shoe buyer has:

- every card's **size run** slides up on hover, with sold-out sizes struck
  through; a tap adds that size to the bag without leaving the page;
- **colourway thumbnails** on cards swap the photo;
- the product page's **Find my size** turns a foot length into a size (in
  the `size_system` setting), moved half a size by the product's fit tag,
  and highlights it;
- a **spec strip** (made for, cushioning, weight, drop) under the gallery.

## Built from the tools

| Part | Comes from |
| --- | --- |
| Full-screen hero | Tools → Slider & Carousel, the slider in `hero_slider` (`stride-hero`) |
| Header menu | Tools → Navigations & Menus: a mega menu replacing the primary menu (the demo's is the *Footwear* template, Showroom look); else the primary navigation; else the departments |
| Footer columns | Extra menus `footer-help`, `footer-company`, `footer-more`; headings `footer_col1–3` |
| Departments | Collections with collections under them: Men → Men's shoes, clothing, accessories |
| Shop by style / label | The collections under `styles_collection` and `labels_collection` |

## Products

| Comes from | Shows as |
| --- | --- |
| An option named Size | the size run, size pills, the Size filter, Find my size |
| An option named Colour with a variant image per colour | colourway thumbnails and photo swatches |
| Vendor | the label, and the Label filter |
| Tags `subtitle`, `use`, `cushion`, `weight`, `drop`, `upper`, `outsole`, `fit`, `code` | the subtitle, spec strip, build details, fit note ("runs small" / "runs large" moves Find my size) and style code |
| `best-seller`, `new`, `featured` | flags; Trending; the spotlight and the wide tile on listings |

Tag values cannot contain commas. The page with the slug `size-guide` opens
as the size guide.

## Design system

| Token | Value | Used for |
| --- | --- | --- |
| white | `#FFFFFF` | the page |
| concrete | `#EEEFF1` | the plate under every product photo |
| black | `#000000` | text, the strongest buttons |
| cobalt | `#1F3FE0` | every action, focus, the suggested size |
| gum | `#C9A27C` | the colour of a gum-rubber sole: best sellers, labels, the membership band |
| signal | `#D7261E` | sale only |

Syne ExtraBold for display, in sentence case; Manrope for everything else.
Plates and tiles have a 14px radius; buttons, chips and tabs are pills. One
motion: a shoe lifts off its plate on hover.

## Demo

`vuuut seed-theme-demo --theme stride` or Tools → Dummy content: 30
products (colourways and size runs, a few sizes sold out) in four labels,
departments for men, women and kids, seven styles, the slider, the
*Stride departments* mega menu, footer menus, a size guide and run-club
stories. Photographs are from Unsplash, chosen without other brands' logos.
