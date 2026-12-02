# Cozy

A free storefront theme for Vuuut, made for a luxury fashion house: warm
ivory, deep obsidian, brushed gold, and Cormorant Garamond with Montserrat.
The homepage is built from your store (Tools → E-commerce): collections fill
the banners, products fill the grids, and a journal runs alongside.

## Menus

Both menus are yours, in Settings → Navigation:

- **Primary navigation** is the header menu (and the mobile menu), and the
  footer's *Maison* column. Until it has links, the header shows Shop,
  Collections, New In and the Journal, so a new site has a way in.
  Useful links: `/shop/`, `/shop/collections/`, `/shop/?sort=newest`,
  `/journal/`.
- **Secondary navigation** runs along the bottom of the footer.

The footer's *Shop* column lists your collections and *Client Services*
lists the visitor's orders, bag and your store policies; both come from
the store. A **Private Sale** link appears in the header and footer when
`sale_url` is set.

## How the homepage reads your store

| Block | Comes from |
| --- | --- |
| Cover | `hero_eyebrow`, `hero_title`, `hero_description`; photos from `hero_left_image` / `hero_right_image`, else your featured products; buttons to the first two collections |
| Discount strip | `discount_offers` (offers split by `\|`, each `headline / small print`) and `discount_code`; hidden when the code is empty |
| Curated Collections | published collections with products |
| The Essential Edit | the first collection, with `essential_season` above it |
| Private Sale | a product on sale; `sale_discount`, `sale_note`, and a countdown to `sale_ends` (hidden once past) |
| Designer Spotlight | the second collection and two of its pieces |
| Côte d'Azur banner | the third collection |
| New Arrivals | the newest products |
| Curated Selection | the first five products marked **Feature on the store's home** |
| Current Obsession | collections four to six |
| Featured Pieces | featured products six to ten |
| Style Gallery | six products in stock |

A block with nothing to show is left out. Collections show in their admin
order, so put the one you want first at the top.

## Products

| Product field | Where it shows |
| --- | --- |
| Images | the first fills the card; all of them appear in the product gallery and quick view |
| Vendor (else product type) | the small label above the name |
| Compare-at price | the struck-through price, a Sale badge and "Save n%" |
| An option named `Color`, `Colour` or `Finish` | swatches; colour names such as champagne, camel, burgundy, sky blue and tortoise are painted |
| Tags written `key:value` | rows in the description tab, e.g. `material:Mulberry silk` |
| A single variant in stock | **Add to Cart** right in the quick view |

The product page links to a page with the slug `size-guide` when it exists.

## Pages and the journal

The store owns `/`, so the journal's front page is any page with the slug
**`journal`**; older stories continue at `/page/2/`. Posts, tags and
authors share the journal's layout with its sidebar.

## Theme settings (Settings → Design)

`announcement`, `phone`, `contact_email`, `address`, `sale_url`,
`instagram_handle`, `pinterest_url`, and for the homepage `hero_eyebrow`,
`hero_title`, `hero_description`, `hero_left_image`, `hero_right_image`,
`discount_code`, `discount_offers`, `essential_season`, `sale_ends`,
`sale_discount`, `sale_note`.

## Store templates

`shop/shop.hbs` (the catalogue, and the search page when there is a query),
`shop/collection.hbs`, `shop/collections.hbs` and `shop/product.hbs`
replace the store's own pages. Cart, checkout, orders and the account keep
the store's markup inside `page.hbs`, restyled in Cozy's palette. The
availability and price filters narrow the pieces on the current page; sort
and search are the store's own.

## Demo

`demo/` holds a fashion catalogue (`cozy-products.csv`) and the journal,
pages and menus (`cozy-demo.json`). Load it from Tools → Dummy content, or
`vuuut seed-theme-demo --theme cozy`. Collections are not part of a demo:
create them in the store (smart collections by product type work well:
Dresses, Outerwear, Tailoring, Knitwear, Denim, Accessories).

## Licence

MIT. Fonts: Cormorant Garamond and Montserrat (SIL Open Font Licence),
loaded from Google Fonts. Demo photographs are from Unsplash.
