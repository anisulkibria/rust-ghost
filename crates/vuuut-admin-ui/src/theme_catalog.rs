//! Settings → Themes: the theme browser. Category cards first, in the manner
//! of a template marketplace; a card opens that category's themes in place.
//!
//! Opening a category loads nothing: every category's themes are already on
//! the page, and the card is a link to the category's `#fragment`. CSS shows
//! the targeted category and hides the cards, so the browser's own Back
//! button closes it again, and so does the panel's back link.
//!
//! Vuuut's own themes are sold at vuuut.com, so a theme that is not here
//! links to its page there. One that is here (uploaded, or linked into
//! `content/themes/` on a developer's machine) offers Activate instead.
//! Ghost's free themes keep their one-click install.

use super::*;

/// A theme made for Vuuut.
pub(crate) struct VuuutTheme {
    pub name: &'static str,
    /// Folder it installs as, and its page at vuuut.com/themes/{slug}/.
    pub slug: &'static str,
    /// What it is for, in a few words: the card's second line.
    pub kind: &'static str,
    /// Free and open source (MIT), as opposed to sold.
    pub free: bool,
    /// Price in US dollars, one of three tiers; 0 for the free themes.
    pub price: u16,
}

/// Blogs, newsletters and most publications, documentation and help centers,
/// and the portfolios for consultants and marketing agencies.
pub(crate) const PRICE_PUBLISH: u16 = 49;
/// Every other site that sells nothing through the theme: agencies,
/// portfolios, firms, forums, directories.
pub(crate) const PRICE_SITE: u16 = 99;
/// Themes built over a whole system: e-commerce, school management (IMS)
/// and courses (LMS).
pub(crate) const PRICE_SYSTEM: u16 = 149;

/// A group of themes on the browser's front.
pub(crate) struct Category {
    /// The `#fragment` the card opens.
    pub key: &'static str,
    pub name: &'static str,
    pub blurb: &'static str,
    /// Theme slugs, in the order the category shows them. The first three
    /// make the card's picture.
    pub themes: &'static [&'static str],
    /// Ghost's free themes it also lists, after Vuuut's, by Ghost's own
    /// category for them (News, Blog, Podcast, ...).
    pub ghost: &'static [&'static str],
}

const fn t(name: &'static str, slug: &'static str, kind: &'static str, price: u16) -> VuuutTheme {
    VuuutTheme { name, slug, kind, free: false, price }
}

pub(crate) const THEMES: &[VuuutTheme] = &[
    t("Brightside", "brightside", "Digital agency", PRICE_SITE),
    t("Broadsheet", "broadsheet", "Newspaper", PRICE_PUBLISH),
    t("Civic", "civic", "Local government", PRICE_SITE),
    t("Collegium", "collegium", "University", PRICE_SYSTEM),
    t("Coverline", "coverline", "Magazine", PRICE_PUBLISH),
    t("Cozy", "cozy", "Luxury fashion store", PRICE_SYSTEM),
    t("Dovetail", "dovetail", "Furniture store", PRICE_SYSTEM),
    t("Ferrule", "ferrule", "Plumber", PRICE_SITE),
    t("Groundswell", "groundswell", "Non-profit", PRICE_SITE),
    t("Halyard", "halyard", "SaaS product", PRICE_SITE),
    t("Cairn", "cairn", "Documentation", PRICE_PUBLISH),
    t("Handbook", "handbook", "Documentation", PRICE_PUBLISH),
    t("Tandem", "tandem", "Help center", PRICE_PUBLISH),
    t("Bellhop", "bellhop", "Help center", PRICE_PUBLISH),
    t("Kantha", "kantha", "Fashion store", PRICE_SYSTEM),
    t("Larkspur", "larkspur", "Homewares store", PRICE_SYSTEM),
    t("Limewash", "limewash", "Interior design studio", PRICE_SITE),
    t("Lingua Atlas", "lingua-atlas", "Language courses", PRICE_SYSTEM),
    t("Margin", "margin", "Literary blog", PRICE_PUBLISH),
    t("Milepost", "milepost", "Tour operator", PRICE_SITE),
    t("Cassis", "cassis", "Beauty store", PRICE_SYSTEM),
    t("Cloche", "cloche", "Restaurant and cafe", PRICE_SITE),
    t("Placket", "placket", "Womenswear store", PRICE_SYSTEM),
    t("Tola", "tola", "Perfume store", PRICE_SYSTEM),
    t("Trug", "trug", "Grocery store", PRICE_SYSTEM),
    t("Troth", "troth", "Wedding", PRICE_SITE),
    t("Dashlight", "dashlight", "Car dealer", PRICE_SITE),
    t("Halogen", "halogen", "Eyewear store", PRICE_SYSTEM),
    t("Natter", "natter", "Podcast network", PRICE_SITE),
    t("Autograph", "autograph", "Personal portfolio", PRICE_PUBLISH),
    t("Nudge", "nudge", "Designer portfolio", PRICE_PUBLISH),
    t("Overprint", "overprint", "Creative agency", PRICE_SITE),
    t("Pegboard", "pegboard", "Product designer portfolio", PRICE_PUBLISH),
    t("Pastille", "pastille", "City magazine", PRICE_SITE),
    t("Parlance", "parlance", "Discussion forum", PRICE_SITE),
    t("Plenum", "plenum", "Heating & cooling", PRICE_SITE),
    t("Porchlight", "porchlight", "Social network", PRICE_SITE),
    t("Quire", "quire", "Multi-author publication", PRICE_PUBLISH),
    t("Satchel", "satchel", "School", PRICE_SYSTEM),
    t("Sawtooth", "sawtooth", "Factory", PRICE_SITE),
    t("Shortlist", "shortlist", "Job board", PRICE_SITE),
    t("Sidetone", "sidetone", "Podcast", PRICE_SITE),
    t("Silvergrain", "silvergrain", "Photography", PRICE_SITE),
    t("Sorrel", "sorrel", "Recipes", PRICE_PUBLISH),
    t("Stackline", "stackline", "Coding courses", PRICE_SYSTEM),
    t("Stormline", "stormline", "Roofing contractor", PRICE_SITE),
    t("Stride", "stride", "Footwear store", PRICE_SYSTEM),
    t("Studiolo", "studiolo", "Portfolio", PRICE_SITE),
    t("Upturn", "upturn", "SEO and growth portfolio", PRICE_PUBLISH),
    t("Inroads", "inroads", "SEO and marketing agency", PRICE_PUBLISH),
    t("Threshold", "threshold", "Real estate", PRICE_SITE),
    t("Wayfinder", "wayfinder", "City guide & directory", PRICE_SITE),
    VuuutTheme { name: "Wayletter", slug: "wayletter", kind: "Newsletter", free: true, price: 0 },
    VuuutTheme { name: "Wellspring", slug: "wellspring", kind: "Publication", free: true, price: 0 },
    t("Whereas", "whereas", "Law firm", PRICE_SITE),
    t("Wire", "wire", "Live news", PRICE_PUBLISH),
];

/// The catalogue as JSON, for the hosting platform's theme library.
pub fn theme_catalog_json() -> String {
    let themes: Vec<_> = THEMES
        .iter()
        .map(|t| serde_json::json!({"slug": t.slug, "name": t.name, "kind": t.kind, "free": t.free, "price": t.price}))
        .collect();
    serde_json::json!({ "themes": themes }).to_string()
}

/// A theme can sit in several categories, and a free one also sits in its
/// main ones besides Free Themes.
pub(crate) const CATEGORIES: &[Category] = &[
    Category {
        key: "magazine",
        name: "News & Magazine",
        blurb: "Newspapers, magazines and publications with many writers.",
        themes: &["pastille", "broadsheet", "coverline", "wire", "quire", "wellspring"],
        ghost: &["News", "Magazine"],
    },
    Category {
        key: "writing",
        name: "Blog & Newsletter",
        blurb: "Personal blogs, newsletters and recipes, built around reading.",
        themes: &["wayletter", "margin", "sorrel", "wellspring", "quire"],
        ghost: &["Blog", "Newsletter"],
    },
    Category {
        key: "podcast",
        name: "Podcast",
        blurb: "One show or a whole network, on the Podcast app.",
        themes: &["sidetone", "natter"],
        ghost: &["Podcast"],
    },
    Category {
        key: "store",
        name: "Online Store",
        blurb: "Storefronts with the Store app built in: collections, cart and checkout.",
        themes: &["kantha", "dovetail", "stride", "cozy", "larkspur", "halogen", "cassis", "trug", "placket", "tola"],
        ghost: &[],
    },
    Category {
        key: "fashion",
        name: "Fashion & Footwear",
        blurb: "Clothing, shoes, accessories, beauty and perfume, with lookbooks and size guides.",
        themes: &["placket", "cozy", "stride", "kantha", "halogen", "cassis", "tola"],
        ghost: &[],
    },
    Category {
        key: "home",
        name: "Home & Interiors",
        blurb: "Furniture, homewares and the people who design rooms.",
        themes: &["larkspur", "limewash", "dovetail"],
        ghost: &[],
    },
    Category {
        key: "portfolio",
        name: "Portfolio & Photography",
        blurb: "Photographers, designers and anyone who shows their work.",
        themes: &["autograph", "nudge", "pegboard", "upturn", "studiolo", "silvergrain", "limewash", "inroads"],
        ghost: &["Photography"],
    },
    Category {
        key: "agency",
        name: "Agency & Studio",
        blurb: "Creative and digital agencies, with case studies and a team.",
        themes: &["inroads", "brightside", "overprint", "studiolo"],
        ghost: &[],
    },
    Category {
        key: "services",
        name: "Business & Professional",
        blurb: "Firms and companies that win clients online.",
        themes: &["whereas", "halyard", "sawtooth", "brightside"],
        ghost: &[],
    },
    Category {
        key: "trades",
        name: "Trades & Home Services",
        blurb: "Plumbers, heating, roofing: quotes, callbacks and online booking.",
        themes: &["ferrule", "plenum", "stormline"],
        ghost: &[],
    },
    Category {
        key: "industry",
        name: "Industry & Construction",
        blurb: "Factories, builders and suppliers, with projects and quotes.",
        themes: &["sawtooth", "stormline", "plenum"],
        ghost: &[],
    },
    Category {
        key: "food",
        name: "Restaurants & Food",
        blurb: "Restaurants, cafes, grocery stores and recipe sites, with menus and table booking.",
        themes: &["cloche", "sorrel", "trug"],
        ghost: &[],
    },
    Category {
        key: "events",
        name: "Weddings & Events",
        blurb: "Wedding websites, venues and private celebrations.",
        themes: &["troth", "cloche"],
        ghost: &[],
    },
    Category {
        key: "automotive",
        name: "Cars & Automotive",
        blurb: "Car dealers with inventory, comparison and financing.",
        themes: &["dashlight"],
        ghost: &[],
    },
    Category {
        key: "travel",
        name: "Travel & Tours",
        blurb: "Tour operators, guides and city guides, with dates and booking.",
        themes: &["milepost", "wayfinder"],
        ghost: &[],
    },
    Category {
        key: "property",
        name: "Real Estate & Listings",
        blurb: "Homes, places and jobs that people search and filter.",
        themes: &["threshold", "wayfinder", "shortlist"],
        ghost: &[],
    },
    Category {
        key: "education",
        name: "Schools & Universities",
        blurb: "Admissions, timetables and notices, on the Institute app.",
        themes: &["collegium", "satchel"],
        ghost: &[],
    },
    Category {
        key: "courses",
        name: "Online Courses",
        blurb: "Lessons, quizzes and certificates, on the Courses app.",
        themes: &["stackline", "lingua-atlas"],
        ghost: &[],
    },
    Category {
        key: "community",
        name: "Community & Non-profit",
        blurb: "Forums, member networks, charities and public offices.",
        themes: &["porchlight", "parlance", "groundswell", "civic"],
        ghost: &[],
    },
    Category {
        key: "directory",
        name: "Documentation & Software",
        blurb: "Product sites, handbooks and help centers.",
        themes: &["tandem", "bellhop", "cairn", "handbook", "halyard"],
        ghost: &["Documentation"],
    },
    Category {
        key: "free",
        name: "Free Themes",
        blurb: "Vuuut's two MIT-licensed themes, the free ones from ghost-theme.com, and Ghost's own free themes.",
        themes: &["wayletter", "wellspring"],
        ghost: GHOST_ALL,
    },
];

/// Every category Ghost files its free themes under.
const GHOST_ALL: &[&str] = &["News", "Magazine", "Blog", "Newsletter", "Podcast", "Photography", "Documentation"];

fn ghost_themes(c: &Category) -> Vec<&'static vuuut_api::themes::OfficialTheme> {
    vuuut_api::themes::OFFICIAL_THEMES.iter().filter(|t| c.ghost.contains(&t.category)).collect()
}

pub(crate) fn theme(slug: &str) -> Option<&'static VuuutTheme> {
    THEMES.iter().find(|t| t.slug == slug)
}

/// A theme's screenshots, as vuuut.com's theme store serves them:
/// `{slug}-desktop.webp` (600x750) for the theme card and `{slug}-mobile.webp`
/// (a phone, 180 wide) for the category card. They are taken of each
/// theme's homepage with its own demo content and kept in the theme at
/// [`SHOTS_DIR`]; the store is seeded from there.
pub(crate) const SHOTS_DIR: &str = "assets/screenshots";

fn shot_url(slug: &str, phone: bool) -> String {
    format!("https://vuuut.com/content/images/themes/{slug}-{}.webp", if phone { "mobile" } else { "desktop" })
}

fn store_url(slug: &str) -> String {
    format!("https://vuuut.com/themes/{slug}/")
}

/// A theme from the ghost-theme.com store. Not installable in one click: the
/// zip comes from the store's checkout and goes in through Upload.
pub(crate) struct StoreTheme {
    pub name: &'static str,
    /// The store's slug, and the folder the theme installs as.
    pub slug: &'static str,
    /// The store's own label for it: Magazine, Newsletter, ...
    pub kind: &'static str,
    /// Browser categories it sits in (besides Free Themes, if free).
    pub cats: &'static [&'static str],
    pub tagline: &'static str,
    /// As the store shows it: "$29" or "Free".
    pub price: &'static str,
    pub preview_url: &'static str,
    /// Number in the store's screenshot file names (`theme{n}-800.webp`).
    pub shot: u8,
    /// The Lemon Squeezy variant behind the store's Buy / Download button.
    pub buy_id: &'static str,
}

impl StoreTheme {
    pub fn is_free(&self) -> bool {
        self.price.eq_ignore_ascii_case("free")
    }
    /// The checkout, which `lemon.js` opens as an overlay (`?embed=1`).
    /// Followed as a plain link it is still the checkout.
    fn checkout_url(&self) -> String {
        format!("https://shop.ghost-theme.com/checkout/buy/{}?embed=1", self.buy_id)
    }
    fn thumbnail_url(&self) -> String {
        format!("https://ghost-theme.com/assets/images/theme{}-800.webp", self.shot)
    }
}

/// The ghost-theme.com collection, in the order the store lists it.
pub(crate) const STORE_THEMES: &[StoreTheme] = &[
    StoreTheme {
        name: "Newsly",
        slug: "newsly",
        kind: "Magazine",
        cats: &["magazine"],
        tagline: "For news sites with heavy category structure",
        price: "$29",
        preview_url: "https://theme10.ghost-theme.com/",
        shot: 10,
        buy_id: "8f1fe434-4096-4cc9-afc8-483df30c7d81",
    },
    StoreTheme {
        name: "Factum",
        slug: "factum",
        kind: "Magazine",
        cats: &["magazine"],
        tagline: "For journalism and content-heavy publications",
        price: "Free",
        preview_url: "https://theme9.ghost-theme.com/",
        shot: 9,
        buy_id: "53df98aa-fd0b-4b2f-9898-ed34518dfffe",
    },
    StoreTheme {
        name: "Robotical",
        slug: "robotical",
        kind: "Portfolio",
        cats: &["portfolio", "agency"],
        tagline: "For tech portfolios and innovation showcases",
        price: "$29",
        preview_url: "https://theme2.ghost-theme.com/",
        shot: 2,
        buy_id: "bb22d463-329c-4ac1-a8c1-8cc2b0998309",
    },
    StoreTheme {
        name: "Writer",
        slug: "writer",
        kind: "Newsletter",
        cats: &["writing"],
        tagline: "For focused writers and minimalist publications",
        price: "Free",
        preview_url: "https://theme8.ghost-theme.com/",
        shot: 8,
        buy_id: "7ea9304c-7797-4924-8223-36c6e9783f21",
    },
    StoreTheme {
        name: "Ylogger",
        slug: "ylogger",
        kind: "Magazine",
        cats: &["magazine"],
        tagline: "For bloggers who want a familiar, classic layout",
        price: "$29",
        preview_url: "https://theme7.ghost-theme.com/",
        shot: 7,
        buy_id: "6b0ef9df-66ac-4819-9ab1-56955224a41a",
    },
    StoreTheme {
        name: "Bloggie",
        slug: "bloggie",
        kind: "Newsletter",
        cats: &["writing"],
        tagline: "For performance-focused newsletter creators",
        price: "$29",
        preview_url: "https://theme3.ghost-theme.com/",
        shot: 3,
        buy_id: "96bf281d-23e3-4767-ae4c-c08180f8c369",
    },
    StoreTheme {
        name: "Icelog",
        slug: "icelog",
        kind: "Newsletter",
        cats: &["writing"],
        tagline: "For distraction-free reading and calm aesthetics",
        price: "Free",
        preview_url: "https://theme6.ghost-theme.com/",
        shot: 6,
        buy_id: "7b70e7fa-eb6b-4e2f-8995-3131920302a6",
    },
    StoreTheme {
        name: "Beguni",
        slug: "beguni",
        kind: "Photography",
        cats: &["portfolio"],
        tagline: "For photographers and visual storytellers",
        price: "$29",
        preview_url: "https://theme5.ghost-theme.com/",
        shot: 5,
        buy_id: "952c69cf-7325-4191-9583-a895ace77044",
    },
    StoreTheme {
        name: "Acceler",
        slug: "acceler",
        kind: "Portfolio",
        cats: &["agency", "services"],
        tagline: "For agency portfolios and business websites",
        price: "$29",
        preview_url: "https://theme4.ghost-theme.com/",
        shot: 4,
        buy_id: "d5cc9715-97ed-4e05-bfdc-0bee0bd5ed69",
    },
    StoreTheme {
        name: "Asahi",
        slug: "asahi",
        kind: "Magazine",
        cats: &["magazine"],
        tagline: "For fast-loading magazines and modern blogs",
        price: "$29",
        preview_url: "https://theme1.ghost-theme.com/",
        shot: 1,
        buy_id: "205518fe-3146-4bb5-ae04-4a076ab722f2",
    },
];

fn store_themes(c: &Category) -> Vec<&'static StoreTheme> {
    STORE_THEMES.iter().filter(|t| t.cats.contains(&c.key) || (c.key == "free" && t.is_free())).collect()
}

/// A ghost-theme.com theme as a card: its live demo in the preview dialog,
/// and the store's checkout until it is found installed.
fn store_card(t: &StoreTheme, installed: &[vuuut_api::themes::InstalledTheme]) -> String {
    let action = match installed.iter().find(|i| i.name == t.slug) {
        Some(i) if i.active => {
            r#"<span class="chip published" style="flex:1;justify-content:center">Active</span>"#.to_string()
        }
        Some(_) => format!(
            r#"<form method="post" action="/vuuut/themes/{slug}/activate/"><button class="btn tonal small" type="submit">Activate</button></form>"#,
            slug = esc(t.slug)
        ),
        None => format!(
            r#"<a class="btn tonal small lemonsqueezy-button" href="{buy}" target="_blank" rel="noopener noreferrer">{label}</a>"#,
            buy = esc(&t.checkout_url()),
            label = if t.is_free() { "Get it free" } else { "Get theme" },
        ),
    };
    let chip = if t.is_free() {
        r#"<span class="chip free">Free</span>"#.to_string()
    } else {
        format!(r#"<span class="chip">{}</span>"#, esc(t.price))
    };
    format!(
        r#"<div class="card" data-filterable>
<a class="shot" href="{preview}" target="_blank" rel="noopener noreferrer" tabindex="-1" aria-hidden="true" data-theme-preview="{name}" data-theme-kind="{kind}"><img src="{thumb}" alt="" width="800" height="600" loading="lazy" decoding="async" referrerpolicy="no-referrer" onerror="this.remove()"></a>
<div class="meta"><div class="body"><span class="title">{name}{chip}</span><span class="detail" title="{tagline}">{kind}</span></div></div>
<div class="actions"><a class="btn outlined small" href="{preview}" target="_blank" rel="noopener noreferrer" data-theme-preview="{name}" data-theme-kind="{kind}">Preview</a>{action}</div>
</div>"#,
        preview = esc(t.preview_url),
        thumb = esc(&t.thumbnail_url()),
        name = esc(t.name),
        kind = esc(t.kind),
        tagline = esc(t.tagline),
    )
}

/// One of Vuuut's themes as a card, in the same shape as the Ghost cards.
fn theme_card(t: &VuuutTheme, installed: &[vuuut_api::themes::InstalledTheme]) -> String {
    let local = installed.iter().find(|i| i.name == t.slug);
    let page = store_url(t.slug);
    let details = format!(
        r#"<a class="btn outlined small" href="{page}" target="_blank" rel="noopener noreferrer">Details</a>"#,
        page = esc(&page)
    );
    let actions = match local {
        Some(i) if i.active => {
            format!(r#"{details}<span class="chip published" style="flex:1;justify-content:center">Active</span>"#)
        }
        Some(_) => format!(
            r#"{details}<form method="post" action="/vuuut/themes/{slug}/activate/"><button class="btn tonal small" type="submit">Activate</button></form>"#,
            slug = esc(t.slug)
        ),
        None => format!(
            r#"<a class="btn tonal small" href="{page}" target="_blank" rel="noopener noreferrer">{label}</a>"#,
            page = esc(&page),
            label = if t.free { "Get it free" } else { "Get theme" },
        ),
    };
    let chip = if t.free {
        r#"<span class="chip free">Free</span>"#.to_string()
    } else {
        format!(r#"<span class="chip">${}</span>"#, t.price)
    };
    format!(
        r#"<div class="card" data-filterable>
<a class="shot" href="{page}" target="_blank" rel="noopener noreferrer" tabindex="-1" aria-hidden="true"><img src="{img}" alt="" width="600" height="750" loading="lazy" decoding="async" onerror="this.remove()"></a>
<div class="meta"><div class="body"><span class="title">{name}{chip}</span><span class="detail">{kind}</span></div></div>
<div class="actions">{actions}</div>
</div>"#,
        page = esc(&page),
        img = shot_url(t.slug, false),
        name = esc(t.name),
        kind = esc(t.kind),
    )
}

/// The browser: the category cards, and behind each a panel of its themes.
pub(crate) fn browser(installed: &[vuuut_api::themes::InstalledTheme]) -> String {
    let mut cards = String::new();
    let mut panels = String::new();
    for (i, c) in CATEGORIES.iter().enumerate() {
        let themes: Vec<&VuuutTheme> = c.themes.iter().filter_map(|s| theme(s)).collect();
        let ghost = ghost_themes(c);
        let shop = store_themes(c);
        let count = themes.len() + shop.len() + ghost.len();

        // Three phone-sized screenshots, side by side at the card's edge:
        // Vuuut's own first, Ghost's thumbnails making up the three.
        let strips: String = themes
            .iter()
            .map(|t| shot_url(t.slug, true))
            .chain(shop.iter().map(|t| t.thumbnail_url()))
            .chain(ghost.iter().map(|g| format!("/vuuut/themes/official/{}/thumbnail.png", g.slug)))
            .take(3)
            .map(|src| format!(r#"<img src="{src}" alt="" loading="lazy" decoding="async">"#, src = esc(&src)))
            .collect();

        cards.push_str(&format!(
            r##"<a class="tc-card rise" style="--i:{n}" href="#themes-{key}"><span class="tc-card-text"><b>{name}</b><small>{count} theme{s}</small></span><span class="tc-strips" aria-hidden="true">{strips}</span></a>"##,
            n = i + 5,
            key = c.key,
            name = esc(c.name),
            s = if count == 1 { "" } else { "s" },
        ));

        // One grid, the three sources dealt in turn (Vuuut's, then
        // ghost-theme.com's, then Ghost's), so a category reads as one
        // collection rather than three lists.
        let ours: Vec<String> = themes.iter().map(|t| theme_card(t, installed)).collect();
        let shop: Vec<String> = shop.iter().map(|t| store_card(t, installed)).collect();
        let ghost: Vec<String> = ghost.iter().map(|g| official_theme_cards(installed, &[*g])).collect();
        let longest = ours.len().max(shop.len()).max(ghost.len());
        let mixed: String =
            (0..longest).flat_map(|i| [ours.get(i), shop.get(i), ghost.get(i)]).flatten().map(String::as_str).collect();
        panels.push_str(&format!(
            r##"<section class="tc-panel" id="themes-{key}" aria-labelledby="themes-{key}-h">
<div class="tc-panel-head"><a class="btn text small tc-back" href="#themes">{back} All categories</a><div><h2 id="themes-{key}-h">{name}</h2><p class="muted">{blurb}</p></div></div>
<div class="gallery compact">{mixed}</div>
</section>"##,
            key = c.key,
            back = svg("chevron"),
            name = esc(c.name),
            blurb = esc(c.blurb),
        ));
    }
    format!(
        r#"<div class="tc" id="themes">
<div class="tc-head"><div><div class="section big">Browse themes</div><p class="muted">Themes made for Vuuut, with the apps built in, by what your site does.</p></div><a class="tc-all" href="https://vuuut.com/themes/" target="_blank" rel="noopener noreferrer">All themes at vuuut.com {open}</a></div>
<div class="tc-grid">{cards}</div>
{panels}
</div>
<script src="https://assets.lemonsqueezy.com/lemon.js" defer></script>"#,
        open = svg("open"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use vuuut_api::themes::InstalledTheme;

    #[test]
    fn every_paid_theme_has_one_of_the_three_prices() {
        for t in THEMES {
            if t.free {
                assert_eq!(t.price, 0, "{} is free but priced", t.slug);
            } else {
                assert!(
                    [PRICE_PUBLISH, PRICE_SITE, PRICE_SYSTEM].contains(&t.price),
                    "{} has price {}",
                    t.slug,
                    t.price
                );
            }
        }
        let kantha = THEMES.iter().find(|t| t.slug == "kantha").unwrap();
        assert!(theme_card(kantha, &[]).contains(">$149<"));
    }

    fn here(name: &str, active: bool) -> InstalledTheme {
        InstalledTheme { name: name.into(), version: None, description: None, active, error: None }
    }

    #[test]
    fn every_category_names_real_themes_and_every_theme_has_a_category() {
        for c in CATEGORIES {
            assert!(!c.themes.is_empty(), "{} is empty", c.key);
            for slug in c.themes {
                assert!(theme(slug).is_some(), "{} lists unknown theme {slug}", c.key);
            }
        }
        for t in THEMES {
            assert!(CATEGORIES.iter().any(|c| c.themes.contains(&t.slug)), "{} is in no category", t.slug);
        }
    }

    #[test]
    fn store_and_ghost_themes_each_land_in_a_main_category() {
        let main: Vec<&Category> = CATEGORIES.iter().filter(|c| c.key != "free").collect();
        for t in STORE_THEMES {
            assert!(!t.cats.is_empty() && t.cats.iter().all(|k| main.iter().any(|c| c.key == *k)), "{}", t.slug);
        }
        for g in vuuut_api::themes::OFFICIAL_THEMES {
            assert!(
                main.iter().any(|c| c.ghost.contains(&g.category)),
                "{} ({}) is in no category",
                g.slug,
                g.category
            );
        }
        let free = CATEGORIES.iter().find(|c| c.key == "free").unwrap();
        assert_eq!(ghost_themes(free).len(), vuuut_api::themes::OFFICIAL_THEMES.len());
        assert_eq!(store_themes(free).len(), STORE_THEMES.iter().filter(|t| t.is_free()).count());
    }

    #[test]
    fn every_theme_here_has_both_screenshots() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/themes");
        let mut seen = 0;
        for t in THEMES {
            let theme = dir.join(t.slug);
            // The paid themes live in their own repository and are only here
            // when linked in; the free ones always are.
            if !theme.is_dir() {
                assert!(!t.free, "{} is free but missing", t.slug);
                continue;
            }
            seen += 1;
            for file in ["desktop.webp", "mobile.webp"] {
                let bytes = std::fs::read(theme.join(SHOTS_DIR).join(file)).unwrap_or_default();
                assert!(bytes.starts_with(b"RIFF"), "{} has no {file}", t.slug);
            }
        }
        assert!(seen >= 2);
    }

    #[test]
    fn cards_open_their_panels_and_installed_themes_offer_activate() {
        let html = browser(&[here("kantha", false), here("wayletter", true)]);
        for c in CATEGORIES {
            assert!(html.contains(&format!(r##"href="#themes-{}""##, c.key)));
            assert!(html.contains(&format!(r#"id="themes-{}""#, c.key)));
        }
        assert!(html.contains("/vuuut/themes/kantha/activate/"));
        assert!(!html.contains("/vuuut/themes/cozy/activate/"));
        assert!(html.contains("https://vuuut.com/themes/cozy/"));
        // Ghost's free themes are still one click away, in the Free category.
        assert!(html.contains("/vuuut/themes/official/source/install/"));
        // and the ghost-theme.com store's, through its checkout
        assert!(html.contains("https://shop.ghost-theme.com/checkout/buy/8f1fe434-4096-4cc9-afc8-483df30c7d81?embed=1"));
    }
}
