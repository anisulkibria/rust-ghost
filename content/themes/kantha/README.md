# Kantha

A free fashion and lifestyle store theme for Vuuut, named for the running
stitch of Bengal's kantha embroidery. The stitch is its one ornament: a
dashed indigo thread under headings, the open tab and the active filter,
around the maker's card, and drawing itself across the craft band.

## Built from the tools

| Part | Comes from |
| --- | --- |
| Full-screen hero | Tools → Slider & Carousel, the slider whose handle is in `hero_slider` (`kantha-hero` in the demo) |
| Header menu | Tools → Navigations & Menus: a mega menu set to replace the primary menu (the demo's is the *Fashion & lifestyle* template, Showroom look); else the primary navigation; else your departments |
| Footer columns | Extra menus `footer-company`, `footer-help`, `footer-more`; headings are `footer_col1–3`. A column with no menu is left out |
| Footer bottom row | Secondary navigation |
| Store | Tools → E-commerce |

## Departments

A collection can sit under another (Collections → *Department → Sits
under*). Put *Girls (8Y–15Y)* under *Kids* and:

- the homepage's *Shop by department* shows only top-level collections;
- *Kids* opens with a banner (its image and description), its collections
  as tiles, then everything in it;
- *Girls (8Y–15Y)* shows Home / Kids / Girls (8Y–15Y), and the other Kids
  collections as chips;
- a product's breadcrumb runs through both.

In themes: `{{#get "collections" filter="top_level:true"}}` (departments),
`filter="parent:kids"` (one department's collections); on a collection
page `collection.parent`, `children` and `siblings`.

## Listings

A tab per product type (with counts), and pop-overs for Colour, Size,
Fabric and Price, plus *In stock*. They are built from the products on the
page and narrow the grid at once; *Show more* adds the next page and the
filters cover it too. `?type=Frock` opens on that tab.

## Products

| Comes from | Shows as |
| --- | --- |
| An option named Size | size pills, the card's sizes, the Size filter |
| An option named Colour (or Shade, Metal) with colour names | swatches, the card's colour dots, the Colour filter |
| Tags written `key:value`: `code`, `fabric`, `care`, `fit`, `model` | product code; Fabric and care; Fabric filter |
| `craft`, `maker`, `region` | *The maker's thread* card |
| `new` / `featured` | a New flag / *Trending now* |
| A compare-at price | a sale flag with the saving, price in madder |

The page with the slug `size-guide` opens as the size guide beside the Size
option; `our-makers` is linked from the maker's card and the craft band.
Tag values cannot contain commas (tags are comma-separated).

## Design system

| Token | Value | Used for |
| --- | --- | --- |
| paper | `#FFFFFF` | the page |
| thread | `#F3F2F0` | second surface: the maker's card, footer, photo backgrounds |
| ink | `#17171C` | text, the strongest buttons |
| indigo | `#24337A` | every action, the stitch, the announcement and craft band |
| madder | `#B23A2E` | sale and new only |

Tenor Sans for display (sentence case), Karla for everything else.
Photographs and buttons are square; chips and swatches are round.

## Demo

`demo/` installs from Tools → Dummy content (or
`vuuut seed-theme-demo --theme kantha`): 49 products, seven departments
with 21 collections under them, the `kantha-hero` slider, the *Kantha
departments* mega menu, the three footer menus, seven pages (including the
size guide and our makers) and three journal posts. Collections, the
slider and menus stay when the demo is removed. Photographs are from
Unsplash.
