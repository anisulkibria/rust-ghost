//! Tools → Navigations & Menus → Mega menus: the rules and the renderer.
//!
//! A mega menu is one JSON document ([`MegaMenu`]): a row of top-level
//! [`Item`]s, each a plain link, a classic dropdown (with fly-out
//! sub-menus) or a mega panel — a grid of [`Block`]s (link lists, rich
//! links with icons, latest posts, tags, an image, a call-to-action card,
//! a search box, a newsletter sign-up, free text or HTML) — plus
//! [`Settings`] for how it opens, moves and looks.
//!
//! ## Made safe in one place
//!
//! [`normalise`] is the only way a document is made safe: it keeps values
//! that are on offer, clamps numbers, drops links that are not ordinary
//! addresses (`javascript:`, `data:`, protocol-relative…), and caps every
//! length. The admin's editor and the database both go through it, and
//! [`parse`] runs it again on the way out. The one deliberate hole is the
//! HTML block: the tool is for Administrators only, like Code injection,
//! and its HTML is placed as written.
//!
//! ## Adopts the theme
//!
//! Nothing here names a colour or a font unless the menu's colour mode is
//! `custom`. The markup inherits the theme's font and text colour; the
//! runtime (`vuuut-front/assets/megamenu.js`) reads the background behind
//! the menu and the theme's accent (`--ghost-accent-color`) and sets the
//! panel's colours from them, so one menu looks native in every theme.
//!
//! ## Rendering
//!
//! [`render`] is pure: what needs the database — the posts a Latest-posts
//! block shows, the site's tags — arrives already fetched in [`Resolved`].
//! The site and the admin's preview call the same function.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub use crate::sliders::{colour, esc, safe_link, safe_media, slugify, tag_slug};

const MAX_ITEMS: usize = 24;
const MAX_LINKS: usize = 60;
const MAX_BLOCKS: usize = 24;
const MAX_SHORT: usize = 160;
const MAX_TEXT: usize = 1200;
const MAX_HTML: usize = 20_000;

// ---------------------------------------------------------------------------
// what is on offer
// ---------------------------------------------------------------------------

pub const ITEM_KINDS: &[(&str, &str)] = &[("link", "Link"), ("dropdown", "Dropdown"), ("mega", "Mega panel")];
pub const ITEM_STYLES: &[(&str, &str)] = &[("link", "Text link"), ("button", "Button")];
pub const BADGE_TONES: &[(&str, &str)] = &[("accent", "Accent"), ("new", "Green"), ("hot", "Red"), ("muted", "Muted")];
pub const BLOCK_KINDS: &[(&str, &str, &str)] = &[
    ("links", "Links", "A heading and a list of links"),
    ("posts", "Latest posts", "Recent posts, optionally from one tag"),
    ("tags", "Tags", "Your most used tags"),
    ("image", "Image", "A picture with a caption and link"),
    ("cta", "Call to action", "A card with a heading and a button"),
    ("text", "Text", "A heading and a paragraph"),
    ("search", "Search", "Opens the site's search"),
    ("subscribe", "Newsletter", "Email sign-up for members"),
    ("html", "HTML", "Anything — a form, an embed, a widget"),
];
pub const LINK_STYLES: &[(&str, &str)] = &[
    ("list", "Simple list"),
    ("rich", "Icons + descriptions"),
    ("icons", "Icons"),
    ("grid", "Tiles"),
    ("columns", "Two columns"),
    ("photos", "Photo tiles"),
];
/// How the whole menu is drawn. `classic` is the neutral design every theme
/// has had; `showroom` is a richer one for stores and studios: display-face
/// headings, roomy lists, a photo "stage" that shows the picture of the
/// link under the pointer, a tinted footer, and a staggered entrance.
pub const LOOKS: &[(&str, &str)] = &[("classic", "Classic"), ("showroom", "Showroom")];
pub const POST_LAYOUTS: &[(&str, &str)] =
    &[("cards", "Cards"), ("list", "List with thumbnails"), ("titles", "Titles only")];
pub const CTA_TONES: &[(&str, &str)] =
    &[("accent", "Accent"), ("tinted", "Tinted"), ("dark", "Dark"), ("outline", "Outline"), ("photo", "Photo")];
pub const PANEL_WIDTHS: &[(&str, &str)] =
    &[("", "Menu default"), ("container", "Container"), ("full", "Full width"), ("auto", "Fit content")];
pub const TRIGGERS: &[(&str, &str)] = &[("hover", "Hover (click on touch)"), ("click", "Click")];
pub const ANIMATIONS: &[(&str, &str)] =
    &[("fade", "Fade"), ("slide", "Slide up"), ("zoom", "Zoom"), ("drop", "Drop down"), ("none", "None")];
pub const WIDTHS: &[(&str, &str)] = &[("container", "Container"), ("full", "Full width"), ("auto", "Fit content")];
pub const ALIGN_TO: &[(&str, &str)] = &[("header", "Under the header"), ("bar", "Under the menu")];
pub const MOBILE: &[(&str, &str)] =
    &[("accordion", "Accordion inside the theme's mobile menu"), ("drawer", "Its own button and drawer")];
pub const COLOR_MODES: &[(&str, &str)] = &[("theme", "From the theme"), ("custom", "Custom")];
pub const SHADOWS: &[(&str, &str)] = &[("none", "None"), ("soft", "Soft"), ("strong", "Strong")];
pub const TOP_HOVERS: &[(&str, &str)] =
    &[("underline", "Underline"), ("pill", "Pill"), ("color", "Accent colour"), ("none", "None")];
pub const FONT_SIZES: &[(&str, &str)] = &[("inherit", "As the theme"), ("s", "Small"), ("m", "Medium"), ("l", "Large")];

// ---------------------------------------------------------------------------
// the document
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct MegaMenu {
    pub items: Vec<Item>,
    pub settings: Settings,
}

/// One entry on the bar.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Item {
    pub id: String,
    pub label: String,
    pub url: String,
    /// Extra CSS classes on the item's `<li>`, for a theme to style it.
    pub class: String,
    /// A built-in icon name (`builder::ICONS`) or an emoji.
    pub icon: String,
    pub badge: String,
    pub badge_tone: String,
    /// `link`, `dropdown` or `mega`.
    pub kind: String,
    /// `link` or `button` (a call-to-action at the end of the bar).
    pub style: String,
    pub new_tab: bool,
    /// Icon only on the bar; the label is kept for screen readers.
    pub hide_label: bool,
    /// The dropdown's entries (kind `dropdown`), with fly-outs.
    pub children: Vec<Link>,
    /// The mega panel (kind `mega`).
    pub panel: Panel,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Link {
    pub label: String,
    pub url: String,
    pub desc: String,
    pub icon: String,
    /// A picture of where the link goes: drawn by the Photo tiles style,
    /// and shown on the panel's image block while the link is pointed at.
    pub image: String,
    pub badge: String,
    pub class: String,
    pub new_tab: bool,
    /// A fly-out (dropdowns only; one level more).
    pub children: Vec<Link>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Panel {
    /// Grid columns, 1–6. A block spans one or more.
    pub columns: i64,
    /// `""` (the menu's), `container`, `full` or `auto`.
    pub width: String,
    /// A picture behind the panel's right side, faded in.
    pub image: String,
    /// Tinted background for the panel.
    pub tinted: bool,
    /// A strip along the bottom: text and one link.
    pub footer_text: String,
    pub footer_label: String,
    pub footer_url: String,
    pub blocks: Vec<Block>,
}

impl Default for Panel {
    fn default() -> Self {
        Panel {
            columns: 4,
            width: String::new(),
            image: String::new(),
            tinted: false,
            footer_text: String::new(),
            footer_label: String::new(),
            footer_url: String::new(),
            blocks: Vec::new(),
        }
    }
}

/// One cell of a mega panel. One struct for every kind, so the editor can
/// switch a block's kind without losing what was typed; the renderer reads
/// only the fields its kind uses.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Block {
    pub id: String,
    pub kind: String,
    /// How many of the panel's columns it spans.
    pub span: i64,
    pub title: String,
    pub class: String,
    // links
    pub links: Vec<Link>,
    pub list_style: String,
    // text / cta / image
    pub text: String,
    pub image: String,
    pub alt: String,
    pub url: String,
    pub caption: String,
    pub heading: String,
    pub button: String,
    pub tone: String,
    // posts / tags
    pub tag: String,
    pub limit: i64,
    pub layout: String,
    pub show_image: bool,
    pub show_excerpt: bool,
    pub show_date: bool,
    // search / subscribe
    pub placeholder: String,
    // html
    pub html: String,
}

impl Default for Block {
    fn default() -> Self {
        Block {
            id: String::new(),
            kind: "links".into(),
            span: 1,
            title: String::new(),
            class: String::new(),
            links: Vec::new(),
            list_style: "list".into(),
            text: String::new(),
            image: String::new(),
            alt: String::new(),
            url: String::new(),
            caption: String::new(),
            heading: String::new(),
            button: String::new(),
            tone: "accent".into(),
            tag: String::new(),
            limit: 3,
            layout: "cards".into(),
            show_image: true,
            show_excerpt: false,
            show_date: true,
            placeholder: String::new(),
            html: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Settings {
    /// The design: see [`LOOKS`].
    pub look: String,
    pub trigger: String,
    /// Milliseconds the pointer must rest before a panel opens (hover).
    pub delay: i64,
    pub animation: String,
    /// Panel width unless a panel says otherwise.
    pub width: String,
    /// The container width, in pixels.
    pub max_width: i64,
    /// Panels hang under the theme's header or directly under the bar.
    pub align_to: String,
    /// Below this viewport width (px) the menu becomes its mobile form.
    pub breakpoint: i64,
    pub mobile: String,
    pub colors: String,
    pub bg: String,
    pub fg: String,
    pub accent: String,
    pub radius: i64,
    pub shadow: String,
    pub top_hover: String,
    pub font_size: String,
    /// Chevrons beside items that open something.
    pub indicator: bool,
    /// Dim the page behind an open panel.
    pub overlay: bool,
    /// Space between items on the bar, in pixels.
    pub gap: i64,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            look: "classic".into(),
            trigger: "hover".into(),
            delay: 120,
            animation: "slide".into(),
            width: "container".into(),
            max_width: 1200,
            align_to: "header".into(),
            breakpoint: 900,
            mobile: "accordion".into(),
            colors: "theme".into(),
            bg: "#ffffff".into(),
            fg: "#15171a".into(),
            accent: "#ff1a75".into(),
            radius: 14,
            shadow: "soft".into(),
            top_hover: "underline".into(),
            font_size: "inherit".into(),
            indicator: true,
            overlay: false,
            gap: 4,
        }
    }
}

// ---------------------------------------------------------------------------
// normalising
// ---------------------------------------------------------------------------

fn pick(v: &str, allowed: &[(&str, &str)], default: &str) -> String {
    if allowed.iter().any(|(k, _)| *k == v) {
        v.to_string()
    } else {
        default.to_string()
    }
}

fn pick3(v: &str, allowed: &[(&str, &str, &str)], default: &str) -> String {
    if allowed.iter().any(|(k, _, _)| *k == v) {
        v.to_string()
    } else {
        default.to_string()
    }
}

fn cap(s: &str, n: usize) -> String {
    let t: String = s.chars().filter(|c| !c.is_control() || *c == '\n').collect();
    let t = t.trim();
    if t.chars().count() <= n {
        t.to_string()
    } else {
        t.chars().take(n).collect()
    }
}

/// CSS classes as typed: space-separated names made of letters, digits,
/// `-` and `_`, at most eight of them. Anything else is dropped, so a class
/// can never break out of its attribute.
pub fn css_classes(v: &str) -> String {
    v.split_whitespace()
        .map(|c| {
            c.chars().filter(|ch| ch.is_ascii_alphanumeric() || *ch == '-' || *ch == '_').take(60).collect::<String>()
        })
        .filter(|c| !c.is_empty() && !c.starts_with(|ch: char| ch.is_ascii_digit()))
        .take(8)
        .collect::<Vec<_>>()
        .join(" ")
}

/// An icon: a built-in name, or up to four characters (an emoji).
fn icon_value(v: &str) -> String {
    let v = v.trim();
    if crate::builder::ICONS.iter().any(|(k, _)| *k == v) {
        return v.to_string();
    }
    let short: String =
        v.chars().filter(|c| !c.is_control() && !matches!(c, '<' | '>' | '&' | '"' | '\'')).take(4).collect();
    if short.chars().any(|c| c.is_ascii_alphanumeric()) {
        String::new()
    } else {
        short
    }
}

fn short_id(v: &str, prefix: char, i: usize) -> String {
    let c: String = v.chars().filter(|c| c.is_ascii_alphanumeric()).take(16).collect::<String>().to_ascii_lowercase();
    if c.is_empty() {
        format!("{prefix}{}", i + 1)
    } else {
        c
    }
}

fn clean_link(l: &mut Link, depth: usize) {
    l.label = cap(&l.label, MAX_SHORT);
    l.url = safe_link(&l.url);
    l.desc = cap(&l.desc, 240);
    l.icon = icon_value(&l.icon);
    l.image = safe_media(&l.image);
    l.badge = cap(&l.badge, 24);
    l.class = css_classes(&l.class);
    if depth >= 1 {
        l.children.clear();
    }
    l.children.truncate(MAX_LINKS);
    for c in &mut l.children {
        clean_link(c, depth + 1);
    }
    l.children.retain(|c| !c.label.is_empty());
}

/// The one way a document is made safe to store and draw. See the module docs.
pub fn normalise(mut m: MegaMenu) -> MegaMenu {
    let d = Settings::default();
    let s = &mut m.settings;
    s.look = pick(&s.look, LOOKS, "classic");
    s.trigger = pick(&s.trigger, TRIGGERS, "hover");
    s.delay = s.delay.clamp(0, 800);
    s.animation = pick(&s.animation, ANIMATIONS, "slide");
    s.width = pick(&s.width, WIDTHS, "container");
    s.max_width = s.max_width.clamp(640, 1800);
    s.align_to = pick(&s.align_to, ALIGN_TO, "header");
    s.breakpoint = s.breakpoint.clamp(0, 1600);
    s.mobile = pick(&s.mobile, MOBILE, "accordion");
    s.colors = pick(&s.colors, COLOR_MODES, "theme");
    s.bg = colour(&s.bg, &d.bg);
    s.fg = colour(&s.fg, &d.fg);
    s.accent = colour(&s.accent, &d.accent);
    s.radius = s.radius.clamp(0, 32);
    s.shadow = pick(&s.shadow, SHADOWS, "soft");
    s.top_hover = pick(&s.top_hover, TOP_HOVERS, "underline");
    s.font_size = pick(&s.font_size, FONT_SIZES, "inherit");
    s.gap = s.gap.clamp(0, 40);

    m.items.truncate(MAX_ITEMS);
    let mut seen: Vec<String> = Vec::new();
    for (i, it) in m.items.iter_mut().enumerate() {
        let mut id = short_id(&it.id, 'i', i);
        if seen.contains(&id) {
            id = format!("{}{}", id.chars().take(12).collect::<String>(), i + 1);
        }
        seen.push(id.clone());
        it.id = id;
        it.label = cap(&it.label, MAX_SHORT);
        it.url = safe_link(&it.url);
        it.class = css_classes(&it.class);
        it.icon = icon_value(&it.icon);
        it.badge = cap(&it.badge, 24);
        it.badge_tone = pick(&it.badge_tone, BADGE_TONES, "accent");
        it.kind = pick(&it.kind, ITEM_KINDS, "link");
        it.style = pick(&it.style, ITEM_STYLES, "link");
        if it.icon.is_empty() {
            it.hide_label = false;
        }
        it.children.truncate(MAX_LINKS);
        for c in &mut it.children {
            clean_link(c, 0);
        }
        it.children.retain(|c| !c.label.is_empty());
        let p = &mut it.panel;
        p.columns = p.columns.clamp(1, 6);
        p.width = pick(&p.width, PANEL_WIDTHS, "");
        p.image = safe_media(&p.image);
        p.footer_text = cap(&p.footer_text, 240);
        p.footer_label = cap(&p.footer_label, 60);
        p.footer_url = safe_link(&p.footer_url);
        p.blocks.truncate(MAX_BLOCKS);
        let mut bseen: Vec<String> = Vec::new();
        for (j, b) in p.blocks.iter_mut().enumerate() {
            let mut id = short_id(&b.id, 'b', j);
            if bseen.contains(&id) {
                id = format!("{}{}", id.chars().take(12).collect::<String>(), j + 1);
            }
            bseen.push(id.clone());
            b.id = id;
            b.kind = pick3(&b.kind, BLOCK_KINDS, "links");
            b.span = b.span.clamp(1, p.columns);
            b.title = cap(&b.title, MAX_SHORT);
            b.class = css_classes(&b.class);
            b.links.truncate(MAX_LINKS);
            for l in &mut b.links {
                clean_link(l, 1);
            }
            b.links.retain(|l| !l.label.is_empty());
            b.list_style = pick(&b.list_style, LINK_STYLES, "list");
            b.text = cap(&b.text, MAX_TEXT);
            b.image = safe_media(&b.image);
            b.alt = cap(&b.alt, MAX_SHORT);
            b.url = safe_link(&b.url);
            b.caption = cap(&b.caption, MAX_SHORT);
            b.heading = cap(&b.heading, MAX_SHORT);
            b.button = cap(&b.button, 60);
            b.tone = pick(&b.tone, CTA_TONES, "accent");
            b.tag = tag_slug(&b.tag);
            b.limit = b.limit.clamp(1, 12);
            b.layout = pick(&b.layout, POST_LAYOUTS, "cards");
            b.placeholder = cap(&b.placeholder, 80);
            b.html = if b.html.len() > MAX_HTML { b.html.chars().take(MAX_HTML).collect() } else { b.html.clone() };
        }
    }
    m.items.retain(|it| !it.label.is_empty() || !it.icon.is_empty());
    m
}

/// Reads a stored document; one that will not parse is an empty menu.
pub fn parse(json: &str) -> MegaMenu {
    serde_json::from_str::<MegaMenu>(json).map(normalise).unwrap_or_default()
}

/// Whether a theme reference (`{{mega_menu "x"}}`) is a well-formed handle.
pub fn is_handle(v: &str) -> bool {
    crate::sliders::is_handle(v)
}

/// What `{{navigation}}` and `{{mega_menu}}` leave in a page; the site swaps
/// it for the menu each time the page is served.
pub fn placeholder(handle: &str) -> Option<String> {
    is_handle(handle).then(|| format!(r#"<div class="vmm-slot" data-mega-menu="{handle}"></div>"#))
}

/// The ids of the posts blocks, with what each asks for — what the caller
/// must fetch before [`render`].
pub fn posts_wanted(m: &MegaMenu) -> Vec<(String, String, i64)> {
    m.items
        .iter()
        .filter(|it| it.kind == "mega")
        .flat_map(|it| {
            it.panel
                .blocks
                .iter()
                .filter(|b| b.kind == "posts")
                .map(move |b| (format!("{}-{}", it.id, b.id), b.tag.clone(), b.limit))
        })
        .collect()
}

pub fn wants_tags(m: &MegaMenu) -> bool {
    m.items.iter().any(|it| it.kind == "mega" && it.panel.blocks.iter().any(|b| b.kind == "tags"))
}

// ---------------------------------------------------------------------------
// rendering
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default)]
pub struct PostCard {
    pub title: String,
    pub url: String,
    pub image: String,
    pub excerpt: String,
    pub date: String,
    pub tag: String,
}

#[derive(Debug, Clone, Default)]
pub struct TagLink {
    pub name: String,
    pub url: String,
    pub count: i64,
}

/// What [`render`] needs from the database, fetched by the caller.
#[derive(Debug, Clone, Default)]
pub struct Resolved {
    /// By `"{item id}-{block id}"`.
    pub posts: HashMap<String, Vec<PostCard>>,
    pub tags: Vec<TagLink>,
}

pub struct RenderOpts<'a> {
    /// Unique per element on the page.
    pub dom_id: &'a str,
    pub label: &'a str,
    /// The request path, to mark the current item.
    pub current_path: &'a str,
    /// Put the site's base path on site-relative links.
    pub base: &'a dyn Fn(&str) -> String,
    /// Open this item's panel (by id) on load — the admin's preview.
    pub open: Option<&'a str>,
}

fn icon_html(name: &str) -> String {
    if name.is_empty() {
        return String::new();
    }
    format!(r#"<span class="vmm-ic" aria-hidden="true">{}</span>"#, crate::builder::icons::icon_or_text(name))
}

fn href(url: &str, o: &RenderOpts<'_>) -> String {
    if url.starts_with('/') {
        (o.base)(url)
    } else {
        url.to_string()
    }
}

fn target(new_tab: bool) -> &'static str {
    if new_tab {
        r#" target="_blank" rel="noopener""#
    } else {
        ""
    }
}

fn badge(text: &str, tone: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    format!(r#"<span class="vmm-badge vmm-badge-{tone}">{}</span>"#, esc(text))
}

fn path_of(url: &str) -> Option<String> {
    url.starts_with('/').then(|| url.split(['?', '#']).next().unwrap_or("/").trim_end_matches('/').to_string())
}

fn is_here(url: &str, here: &str) -> bool {
    match path_of(url) {
        Some(p) => p == here.trim_end_matches('/'),
        None => false,
    }
}

fn link_tree_has(links: &[Link], here: &str) -> bool {
    links.iter().any(|l| is_here(&l.url, here) || link_tree_has(&l.children, here))
}

const CHEVRON: &str = r#"<svg class="vmm-chev" viewBox="0 0 24 24" width="1em" height="1em" aria-hidden="true"><path fill="currentColor" d="M7.41 8.59 12 13.17l4.59-4.58L18 10l-6 6-6-6z"/></svg>"#;
const ARROW: &str = r#"<svg viewBox="0 0 24 24" width="1em" height="1em" aria-hidden="true"><path fill="currentColor" d="M12 4l-1.41 1.41L16.17 11H4v2h12.17l-5.58 5.59L12 20l8-8z"/></svg>"#;

/// One mega menu as HTML.
pub fn render(m: &MegaMenu, r: &Resolved, o: &RenderOpts<'_>) -> String {
    let s = &m.settings;
    let here = o.current_path;
    let dom = esc(o.dom_id);
    let mut style = format!("--vmm-radius:{}px;--vmm-maxw:{}px;--vmm-gap:{}px", s.radius, s.max_width, s.gap);
    if s.colors == "custom" {
        style.push_str(&format!(
            ";--vmm-bg:{};--vmm-fg:{};--vmm-accent:{};--vmm-on-accent:{}",
            s.bg,
            s.fg,
            s.accent,
            crate::sliders::on_colour(&s.accent)
        ));
    }
    let mut bar = String::new();
    for (i, it) in m.items.iter().enumerate() {
        bar.push_str(&item_html(m, it, i, r, o, &dom, here));
    }
    let toggle = if s.mobile == "drawer" {
        format!(
            r#"<button class="vmm-toggle" type="button" aria-expanded="false" aria-controls="{dom}-bar"><span class="vmm-burger" aria-hidden="true"><i></i><i></i><i></i></span><span>Menu</span></button>"#
        )
    } else {
        String::new()
    };
    format!(
        r#"<nav class="vmm vmm-look-{look} vmm-trig-{trig} vmm-anim-{anim} vmm-mob-{mob} vmm-hov-{hov} vmm-fs-{fs} vmm-sh-{sh}{custom}{noind}{overlay}" id="{dom}" data-vmm data-trigger="{trig}" data-delay="{delay}" data-bp="{bp}" data-width="{width}" data-align="{align}"{open} style="{style}" aria-label="{label}">{toggle}<ul class="vmm-bar" id="{dom}-bar">{bar}</ul><div class="vmm-scrim" hidden></div></nav>"#,
        look = s.look,
        trig = s.trigger,
        anim = s.animation,
        mob = s.mobile,
        hov = s.top_hover,
        fs = s.font_size,
        sh = s.shadow,
        custom = if s.colors == "custom" { " vmm-custom" } else { "" },
        noind = if s.indicator { "" } else { " vmm-noind" },
        overlay = if s.overlay { " vmm-overlay" } else { "" },
        delay = s.delay,
        bp = s.breakpoint,
        width = s.width,
        align = s.align_to,
        open = o.open.map(|id| format!(r#" data-open="{}""#, esc(id))).unwrap_or_default(),
        label = esc(o.label),
    )
}

fn item_html(m: &MegaMenu, it: &Item, i: usize, r: &Resolved, o: &RenderOpts<'_>, dom: &str, here: &str) -> String {
    let has_sub = match it.kind.as_str() {
        "dropdown" => !it.children.is_empty(),
        "mega" => !it.panel.blocks.is_empty(),
        _ => false,
    };
    let current = is_here(&it.url, here)
        || (it.kind == "dropdown" && link_tree_has(&it.children, here))
        || (it.kind == "mega" && it.panel.blocks.iter().any(|b| link_tree_has(&b.links, here)));
    let pid = format!("{dom}-p{i}");
    let label_html = if it.hide_label {
        format!(r#"<span class="vmm-sr">{}</span>"#, esc(&it.label))
    } else {
        format!(r#"<span class="vmm-label">{}</span>"#, esc(&it.label))
    };
    let inner = format!("{}{}{}", icon_html(&it.icon), label_html, badge(&it.badge, &it.badge_tone));
    let top = if it.url.is_empty() && has_sub {
        format!(
            r#"<button class="vmm-top vmm-top-btn" type="button" aria-expanded="false" aria-controls="{pid}">{inner}{CHEVRON}</button>"#
        )
    } else {
        let link = format!(
            r#"<a class="vmm-top" href="{h}"{t}{cur}>{inner}</a>"#,
            h = esc(&href(if it.url.is_empty() { "#" } else { &it.url }, o)),
            t = target(it.new_tab),
            cur = if is_here(&it.url, here) { r#" aria-current="page""# } else { "" },
        );
        if has_sub {
            format!(
                r#"{link}<button class="vmm-caret" type="button" aria-expanded="false" aria-controls="{pid}"><span class="vmm-sr">{label} menu</span>{CHEVRON}</button>"#,
                label = esc(&it.label)
            )
        } else {
            link
        }
    };
    let sub = if !has_sub {
        String::new()
    } else if it.kind == "dropdown" {
        format!(
            r#"<ul class="vmm-drop" id="{pid}">{}</ul>"#,
            it.children.iter().map(|l| drop_link(l, o, here)).collect::<String>()
        )
    } else {
        panel_html(m, it, &pid, r, o, here)
    };
    format!(
        r#"<li class="vmm-item vmm-k-{kind}{btn}{has}{cur}{cls}" data-id="{id}">{top}{sub}</li>"#,
        kind = if has_sub { it.kind.as_str() } else { "link" },
        btn = if it.style == "button" { " vmm-is-btn" } else { "" },
        has = if has_sub { " vmm-has-sub" } else { "" },
        cur = if current { " vmm-current" } else { "" },
        cls = if it.class.is_empty() { String::new() } else { format!(" {}", esc(&it.class)) },
        id = esc(&it.id),
    )
}

fn drop_link(l: &Link, o: &RenderOpts<'_>, here: &str) -> String {
    let fly = !l.children.is_empty();
    let desc = if l.desc.is_empty() { String::new() } else { format!(r#"<small>{}</small>"#, esc(&l.desc)) };
    let a = format!(
        r#"<a href="{h}"{t}{cur}>{ic}<span class="vmm-dl-text"><span>{label}{b}</span>{desc}</span></a>"#,
        h = esc(&href(if l.url.is_empty() { "#" } else { &l.url }, o)),
        t = target(l.new_tab),
        cur = if is_here(&l.url, here) { r#" aria-current="page""# } else { "" },
        ic = icon_html(&l.icon),
        label = esc(&l.label),
        b = badge(&l.badge, "accent"),
    );
    let flyout = if fly {
        format!(
            r#"<button class="vmm-caret vmm-fly-caret" type="button" aria-expanded="false"><span class="vmm-sr">{} menu</span>{CHEVRON}</button><ul class="vmm-drop vmm-fly">{}</ul>"#,
            esc(&l.label),
            l.children.iter().map(|c| drop_link(c, o, here)).collect::<String>()
        )
    } else {
        String::new()
    };
    format!(
        r#"<li class="vmm-dl{fly}{cls}">{a}{flyout}</li>"#,
        fly = if fly { " vmm-has-fly" } else { "" },
        cls = if l.class.is_empty() { String::new() } else { format!(" {}", esc(&l.class)) },
    )
}

fn panel_html(m: &MegaMenu, it: &Item, pid: &str, r: &Resolved, o: &RenderOpts<'_>, here: &str) -> String {
    let p = &it.panel;
    let width = if p.width.is_empty() { m.settings.width.as_str() } else { p.width.as_str() };
    let blocks: String = p.blocks.iter().map(|b| block_html(m, it, b, r, o, here)).collect();
    let foot = if p.footer_text.is_empty() && p.footer_label.is_empty() {
        String::new()
    } else {
        let link = if p.footer_label.is_empty() {
            String::new()
        } else {
            format!(
                r#"<a href="{}">{}{ARROW}</a>"#,
                esc(&href(if p.footer_url.is_empty() { "#" } else { &p.footer_url }, o)),
                esc(&p.footer_label)
            )
        };
        format!(r#"<div class="vmm-foot"><span>{}</span>{link}</div>"#, esc(&p.footer_text))
    };
    let bg = if p.image.is_empty() {
        String::new()
    } else {
        format!(r#"<div class="vmm-panel-art" style="background-image:url('{}')"></div>"#, esc(&p.image))
    };
    format!(
        r#"<div class="vmm-panel{tinted}" id="{pid}" data-width="{width}" role="region" aria-label="{label}"><div class="vmm-panel-in">{bg}<div class="vmm-grid" style="--vmm-cols:{cols}">{blocks}</div>{foot}</div></div>"#,
        tinted = if p.tinted { " vmm-tinted" } else { "" },
        label = esc(&it.label),
        cols = p.columns,
    )
}

fn block_html(m: &MegaMenu, it: &Item, b: &Block, r: &Resolved, o: &RenderOpts<'_>, here: &str) -> String {
    let title = if b.title.is_empty() || matches!(b.kind.as_str(), "cta" | "image") {
        String::new()
    } else {
        format!(r#"<h3 class="vmm-h">{}</h3>"#, esc(&b.title))
    };
    let body = match b.kind.as_str() {
        "links" => links_html(b, o, here, m.settings.look == "showroom"),
        "posts" => posts_html(b, r.posts.get(&format!("{}-{}", it.id, b.id)).map(Vec::as_slice).unwrap_or(&[])),
        "tags" => {
            let tags: String = r
                .tags
                .iter()
                .take(b.limit.max(1) as usize * 2)
                .map(|t| {
                    format!(r#"<li><a href="{}">{}<small>{}</small></a></li>"#, esc(&t.url), esc(&t.name), t.count)
                })
                .collect();
            format!(r#"<ul class="vmm-tags">{tags}</ul>"#)
        }
        "image" => {
            if b.image.is_empty() {
                String::new()
            } else {
                let cap = if b.caption.is_empty() && b.title.is_empty() {
                    String::new()
                } else {
                    format!(
                        r#"<span class="vmm-img-cap">{}{}</span>"#,
                        if b.title.is_empty() { String::new() } else { format!("<b>{}</b>", esc(&b.title)) },
                        if b.caption.is_empty() {
                            String::new()
                        } else {
                            format!("<small>{}</small>", esc(&b.caption))
                        }
                    )
                };
                let img = format!(
                    r#"<img src="{}" alt="{}" loading="lazy" decoding="async">{cap}"#,
                    esc(&b.image),
                    esc(&b.alt)
                );
                if b.url.is_empty() {
                    format!(r#"<figure class="vmm-img">{img}</figure>"#)
                } else {
                    format!(r#"<a class="vmm-img" href="{}">{img}</a>"#, esc(&href(&b.url, o)))
                }
            }
        }
        "cta" => {
            let bg = if b.tone == "photo" && !b.image.is_empty() {
                format!(r#" style="background-image:url('{}')""#, esc(&b.image))
            } else {
                String::new()
            };
            let btn = if b.button.is_empty() {
                String::new()
            } else {
                format!(
                    r#"<a class="vmm-btn" href="{}">{}{ARROW}</a>"#,
                    esc(&href(if b.url.is_empty() { "#" } else { &b.url }, o)),
                    esc(&b.button)
                )
            };
            format!(
                r#"<div class="vmm-cta vmm-cta-{tone}"{bg}><div>{eyebrow}<p class="vmm-cta-h">{h}</p>{t}</div>{btn}</div>"#,
                tone = b.tone,
                eyebrow = if b.title.is_empty() {
                    String::new()
                } else {
                    format!(r#"<span class="vmm-eyebrow">{}</span>"#, esc(&b.title))
                },
                h = esc(&b.heading),
                t = if b.text.is_empty() { String::new() } else { format!("<p>{}</p>", esc(&b.text)) },
            )
        }
        "text" => format!(
            r#"<div class="vmm-text">{}</div>"#,
            b.text
                .split("\n\n")
                .filter(|p| !p.trim().is_empty())
                .map(|p| format!("<p>{}</p>", esc(p.trim()).replace('\n', "<br>")))
                .collect::<String>()
        ),
        "search" => format!(
            r#"<button class="vmm-search" type="button" data-ghost-search>{ic}<span>{ph}</span><kbd>/</kbd></button>{t}"#,
            ic = crate::builder::icon_svg("search").unwrap_or_default(),
            ph = esc(if b.placeholder.is_empty() { "Search the site…" } else { &b.placeholder }),
            t = if b.text.is_empty() { String::new() } else { format!(r#"<p class="vmm-muted">{}</p>"#, esc(&b.text)) },
        ),
        "subscribe" => format!(
            r#"{t}<form class="vmm-sub" data-members-form="subscribe"><input type="email" data-members-email required placeholder="{ph}" aria-label="Email address"><button class="vmm-btn" type="submit">{btn}</button><p class="vmm-sub-ok">Check your inbox to confirm.</p><p class="vmm-sub-err">Something went wrong — try again.</p></form>"#,
            t = if b.text.is_empty() { String::new() } else { format!(r#"<p class="vmm-muted">{}</p>"#, esc(&b.text)) },
            ph = esc(if b.placeholder.is_empty() { "you@example.com" } else { &b.placeholder }),
            btn = esc(if b.button.is_empty() { "Subscribe" } else { &b.button }),
        ),
        "html" => format!(r#"<div class="vmm-html">{}</div>"#, b.html),
        _ => String::new(),
    };
    format!(
        r#"<section class="vmm-block vmm-b-{kind}{cls}" style="--vmm-span:{span}">{title}{body}</section>"#,
        kind = b.kind,
        cls = if b.class.is_empty() { String::new() } else { format!(" {}", esc(&b.class)) },
        span = b.span,
    )
}

/// `described`: the look shows descriptions in plain lists too.
fn links_html(b: &Block, o: &RenderOpts<'_>, here: &str, described: bool) -> String {
    let items: String = b
        .links
        .iter()
        .map(|l| {
            let show_desc = matches!(b.list_style.as_str(), "rich" | "grid") || (described && b.list_style == "list");
            let photos = b.list_style == "photos";
            let show_desc = show_desc || photos;
            let show_icon = matches!(b.list_style.as_str(), "rich" | "icons" | "grid");
            let desc = if show_desc && !l.desc.is_empty() { format!(r#"<small>{}</small>"#, esc(&l.desc)) } else { String::new() };
            let pic = if photos {
                if l.image.is_empty() {
                    r#"<span class="vmm-l-pic vmm-l-nopic"></span>"#.to_string()
                } else {
                    format!(r#"<span class="vmm-l-pic"><img src="{}" alt="" loading="lazy" decoding="async"></span>"#, esc(&l.image))
                }
            } else {
                String::new()
            };
            // The panel's image block shows this while the link is pointed at.
            let img_attr = if l.image.is_empty() || photos { String::new() } else { format!(r#" data-img="{}""#, esc(&l.image)) };
            format!(
                r#"<li{cls}><a href="{h}"{t}{cur}{img_attr}>{pic}{ic}<span class="vmm-l-text"><span class="vmm-l-label">{label}{badge}</span>{desc}</span></a></li>"#,
                cls = if l.class.is_empty() { String::new() } else { format!(r#" class="{}""#, esc(&l.class)) },
                h = esc(&href(if l.url.is_empty() { "#" } else { &l.url }, o)),
                t = target(l.new_tab),
                cur = if is_here(&l.url, here) { r#" aria-current="page""# } else { "" },
                ic = if show_icon { icon_html(if l.icon.is_empty() { "arrow" } else { &l.icon }) } else { String::new() },
                label = esc(&l.label),
                badge = badge(&l.badge, "accent"),
            )
        })
        .collect();
    format!(r#"<ul class="vmm-links vmm-ls-{}">{items}</ul>"#, b.list_style)
}

fn posts_html(b: &Block, posts: &[PostCard]) -> String {
    if posts.is_empty() {
        return r#"<p class="vmm-muted">New posts will appear here.</p>"#.into();
    }
    let items: String = posts
        .iter()
        .take(b.limit as usize)
        .map(|p| {
            let img = if b.show_image && b.layout != "titles" {
                if p.image.is_empty() {
                    r#"<span class="vmm-post-img vmm-post-noimg"></span>"#.to_string()
                } else {
                    format!(r#"<span class="vmm-post-img"><img src="{}" alt="" loading="lazy" decoding="async"></span>"#, esc(&p.image))
                }
            } else {
                String::new()
            };
            let meta: Vec<String> = [if b.show_date { p.date.clone() } else { String::new() }, p.tag.clone()].into_iter().filter(|x| !x.is_empty()).collect();
            format!(
                r#"<li><a href="{u}">{img}<span class="vmm-post-text">{meta}<span class="vmm-post-t">{t}</span>{ex}</span></a></li>"#,
                u = esc(&p.url),
                meta = if meta.is_empty() { String::new() } else { format!(r#"<small class="vmm-post-meta">{}</small>"#, esc(&meta.join(" · "))) },
                t = esc(&p.title),
                ex = if b.show_excerpt && !p.excerpt.is_empty() { format!(r#"<small class="vmm-post-ex">{}</small>"#, esc(&p.excerpt)) } else { String::new() },
            )
        })
        .collect();
    format!(
        r#"<ul class="vmm-posts vmm-pl-{}" style="--vmm-n:{}">{items}</ul>"#,
        b.layout,
        posts.len().min(b.limit as usize)
    )
}

// ---------------------------------------------------------------------------
// previewing on the real site
// ---------------------------------------------------------------------------

/// How long a "Preview on your site" link works, in seconds.
pub const PREVIEW_MAX_AGE: i64 = 3600;

fn hmac(key: &[u8], msg: &[u8]) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    const BLOCK: usize = 64;
    let mut k = [0u8; BLOCK];
    if key.len() > BLOCK {
        k[..32].copy_from_slice(&Sha256::digest(key));
    } else {
        k[..key.len()].copy_from_slice(key);
    }
    let mut inner = Sha256::new();
    inner.update(k.iter().map(|b| b ^ 0x36).collect::<Vec<_>>());
    inner.update(msg);
    let mut outer = Sha256::new();
    outer.update(k.iter().map(|b| b ^ 0x5c).collect::<Vec<_>>());
    outer.update(inner.finalize());
    outer.finalize().into()
}

fn preview_mac(secret: &str, id: &str, ts: i64) -> String {
    hmac(secret.as_bytes(), format!("vmm-preview\n{id}\n{ts}").as_bytes())
        .iter()
        .take(16)
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// `?vmm_preview=` for a staff member's "Preview on your site" link: the
/// menu's id, the time, and a signature keyed on the site's admin secret, so
/// nobody can make a site show a menu it does not use by editing an address.
pub fn preview_token(secret: &str, id: &str, now: i64) -> String {
    format!("{id}.{now}.{}", preview_mac(secret, id, now))
}

/// The menu id a preview token names, if it is genuine and recent.
pub fn check_preview(secret: &str, token: &str, now: i64) -> Option<String> {
    let mut parts = token.splitn(3, '.');
    let (id, ts, sig) = (parts.next()?, parts.next()?, parts.next()?);
    if !crate::ids::is_objectid(id) {
        return None;
    }
    let ts: i64 = ts.parse().ok()?;
    if now < ts || now - ts > PREVIEW_MAX_AGE {
        return None;
    }
    let want = preview_mac(secret, id, ts);
    (want.len() == sig.len() && want.bytes().zip(sig.bytes()).fold(0u8, |a, (x, y)| a | (x ^ y)) == 0)
        .then(|| id.to_string())
}

// ---------------------------------------------------------------------------
// from a navigation menu
// ---------------------------------------------------------------------------

/// A mega menu made from a stored navigation menu (`[{label,url,class,
/// children}]`): an item with children becomes a dropdown — or, when its
/// children have children of their own, a mega panel with one column per
/// child.
pub fn from_navigation(nav: &serde_json::Value) -> MegaMenu {
    let empty = Vec::new();
    let arr = nav.as_array().unwrap_or(&empty);
    let link = |v: &serde_json::Value| Link {
        label: v["label"].as_str().unwrap_or("").into(),
        url: v["url"].as_str().unwrap_or("").into(),
        class: v["class"].as_str().unwrap_or("").into(),
        ..Default::default()
    };
    let items = arr
        .iter()
        .enumerate()
        .filter(|(_, v)| !v["url"].as_str().is_some_and(crate::locales::is_switcher))
        .map(|(i, v)| {
            let kids = v["children"].as_array().cloned().unwrap_or_default();
            let deep = kids.iter().any(|k| k["children"].as_array().is_some_and(|a| !a.is_empty()));
            let mut it = Item {
                id: format!("n{}", i + 1),
                label: v["label"].as_str().unwrap_or("").into(),
                url: v["url"].as_str().unwrap_or("").into(),
                class: v["class"].as_str().unwrap_or("").into(),
                kind: "link".into(),
                ..Default::default()
            };
            if deep {
                it.kind = "mega".into();
                let cols = kids.len().clamp(1, 6) as i64;
                it.panel = Panel {
                    columns: cols,
                    blocks: kids
                        .iter()
                        .enumerate()
                        .map(|(j, k)| Block {
                            id: format!("b{}", j + 1),
                            title: k["label"].as_str().unwrap_or("").into(),
                            links: k["children"]
                                .as_array()
                                .map(|a| a.iter().map(link).collect())
                                .unwrap_or_else(|| vec![link(k)]),
                            ..Default::default()
                        })
                        .collect(),
                    ..Default::default()
                };
            } else if !kids.is_empty() {
                it.kind = "dropdown".into();
                it.children = kids.iter().map(link).collect();
            }
            it
        })
        .collect();
    normalise(MegaMenu { items, settings: Settings::default() })
}

// ---------------------------------------------------------------------------
// templates
// ---------------------------------------------------------------------------

pub struct Template {
    pub key: &'static str,
    pub name: &'static str,
    pub about: &'static str,
    /// Which item the template's picture opens.
    pub showcase: &'static str,
    pub menu: MegaMenu,
}

/// The Furniture showroom template (see [`templates`]).
pub const FURNITURE: &str = include_str!("mega/furniture.json");
/// The Fashion & lifestyle template (see [`templates`]).
pub const FASHION: &str = include_str!("mega/fashion.json");
/// The Footwear template (see [`templates`]).
pub const FOOTWEAR: &str = include_str!("mega/footwear.json");
/// The Photographer template (see [`templates`]).
pub const PHOTOGRAPHY: &str = include_str!("mega/photography.json");

const PHOTOS: &[&str] = &[
    "https://images.unsplash.com/photo-1519710164239-da123dc03ef4?w=900&q=80&auto=format&fit=crop",
    "https://images.unsplash.com/photo-1441986300917-64674bd600d8?w=900&q=80&auto=format&fit=crop",
    "https://images.unsplash.com/photo-1522202176988-66273c2fd55f?w=900&q=80&auto=format&fit=crop",
    "https://images.unsplash.com/photo-1498050108023-c5249f4df085?w=900&q=80&auto=format&fit=crop",
    "https://images.unsplash.com/photo-1504674900247-0877df9cc836?w=900&q=80&auto=format&fit=crop",
    "https://images.unsplash.com/photo-1493666438817-866a91353ca9?w=900&q=80&auto=format&fit=crop",
    "https://images.unsplash.com/photo-1469474968028-56623f02e42e?w=900&q=80&auto=format&fit=crop",
    "https://images.unsplash.com/photo-1460925895917-afdab827c52f?w=900&q=80&auto=format&fit=crop",
];

fn l(label: &str, url: &str) -> Link {
    Link { label: label.into(), url: url.into(), ..Default::default() }
}

fn li(label: &str, url: &str, icon: &str, desc: &str) -> Link {
    Link { label: label.into(), url: url.into(), icon: icon.into(), desc: desc.into(), ..Default::default() }
}

fn links(id: &str, title: &str, style: &str, span: i64, links: Vec<Link>) -> Block {
    Block {
        id: id.into(),
        kind: "links".into(),
        title: title.into(),
        list_style: style.into(),
        span,
        links,
        ..Default::default()
    }
}

fn link_item(id: &str, label: &str, url: &str) -> Item {
    Item { id: id.into(), label: label.into(), url: url.into(), kind: "link".into(), ..Default::default() }
}

fn button_item(id: &str, label: &str, url: &str) -> Item {
    Item { style: "button".into(), class: "vmm-cta-item".into(), ..link_item(id, label, url) }
}

fn mega(id: &str, label: &str, url: &str, columns: i64, blocks: Vec<Block>) -> Item {
    Item {
        id: id.into(),
        label: label.into(),
        url: url.into(),
        kind: "mega".into(),
        panel: Panel { columns, blocks, ..Default::default() },
        ..Default::default()
    }
}

fn dropdown(id: &str, label: &str, url: &str, children: Vec<Link>) -> Item {
    Item {
        id: id.into(),
        label: label.into(),
        url: url.into(),
        kind: "dropdown".into(),
        children,
        ..Default::default()
    }
}

fn cta(id: &str, span: i64, tone: &str, eyebrow: &str, heading: &str, text: &str, button: &str, url: &str) -> Block {
    Block {
        id: id.into(),
        kind: "cta".into(),
        span,
        tone: tone.into(),
        title: eyebrow.into(),
        heading: heading.into(),
        text: text.into(),
        button: button.into(),
        url: url.into(),
        ..Default::default()
    }
}

fn image(id: &str, span: i64, photo: usize, title: &str, caption: &str, url: &str) -> Block {
    Block {
        id: id.into(),
        kind: "image".into(),
        span,
        image: PHOTOS[photo % PHOTOS.len()].into(),
        title: title.into(),
        caption: caption.into(),
        url: url.into(),
        ..Default::default()
    }
}

fn posts(id: &str, title: &str, span: i64, limit: i64, layout: &str) -> Block {
    Block {
        id: id.into(),
        kind: "posts".into(),
        title: title.into(),
        span,
        limit,
        layout: layout.into(),
        ..Default::default()
    }
}

/// The templates on the "New mega menu" screen. Each is an ordinary document
/// that can be changed in every respect after it is made.
pub fn templates() -> Vec<Template> {
    let mut out = Vec::new();

    // 1 — a SaaS / product site
    {
        let mut product = mega(
            "product",
            "Product",
            "",
            4,
            vec![
                links(
                    "features",
                    "Platform",
                    "rich",
                    2,
                    vec![
                        li("Analytics", "/features/analytics/", "chart", "Know what works, in real time"),
                        li("Automation", "/features/automation/", "bolt", "Workflows that run themselves"),
                        li("Security", "/features/security/", "shield", "SSO, audit logs and roles"),
                        li("Integrations", "/integrations/", "link", "Connect 200+ tools you use"),
                    ],
                ),
                links(
                    "for",
                    "Built for",
                    "list",
                    1,
                    vec![
                        l("Startups", "/startups/"),
                        l("Agencies", "/agencies/"),
                        l("Enterprise", "/enterprise/"),
                        l("Non-profits", "/non-profits/"),
                    ],
                ),
                cta(
                    "new",
                    1,
                    "accent",
                    "What's new",
                    "Version 4 is here",
                    "Faster everything, and a brand-new editor.",
                    "See the release",
                    "/changelog/",
                ),
            ],
        );
        product.panel.footer_text = "Trusted by 12,000 teams worldwide".into();
        product.panel.footer_label = "Compare plans".into();
        product.panel.footer_url = "/pricing/".into();
        let resources = mega(
            "resources",
            "Resources",
            "",
            3,
            vec![
                links(
                    "learn",
                    "Learn",
                    "icons",
                    1,
                    vec![
                        li("Docs", "/docs/", "book", ""),
                        li("Guides", "/guides/", "target", ""),
                        li("Webinars", "/webinars/", "play", ""),
                        li("Community", "/community/", "users", ""),
                    ],
                ),
                posts("latest", "From the blog", 2, 2, "cards"),
            ],
        );
        out.push(Template {
            key: "saas",
            name: "Product & SaaS",
            about: "Rich feature links with icons, an audience list, a release card and a blog column.",
            showcase: "product",
            menu: normalise(MegaMenu {
                items: vec![
                    product,
                    resources,
                    link_item("pricing", "Pricing", "/pricing/"),
                    link_item("customers", "Customers", "/customers/"),
                    button_item("start", "Start free", "/signup/"),
                ],
                settings: Settings::default(),
            }),
        });
    }

    // 2 — a magazine
    {
        let mut sections = mega(
            "sections",
            "Sections",
            "/",
            4,
            vec![
                links(
                    "topics",
                    "Sections",
                    "list",
                    1,
                    vec![
                        l("News", "/tag/news/"),
                        l("Culture", "/tag/culture/"),
                        l("Science", "/tag/science/"),
                        l("Opinion", "/tag/opinion/"),
                        l("Long reads", "/tag/long-reads/"),
                    ],
                ),
                posts("latest", "Latest stories", 3, 3, "cards"),
            ],
        );
        sections.panel.footer_label = "All stories".into();
        sections.panel.footer_url = "/".into();
        let topics = mega(
            "topics",
            "Topics",
            "",
            3,
            vec![
                Block {
                    id: "tags".into(),
                    kind: "tags".into(),
                    title: "Popular topics".into(),
                    span: 2,
                    limit: 8,
                    ..Default::default()
                },
                Block {
                    id: "nl".into(),
                    kind: "subscribe".into(),
                    title: "The weekly letter".into(),
                    text: "The best of the week, every Sunday morning.".into(),
                    span: 1,
                    ..Default::default()
                },
            ],
        );
        out.push(Template {
            key: "magazine",
            name: "Magazine",
            about: "Sections beside the three latest stories, a tag cloud and a newsletter sign-up.",
            showcase: "sections",
            menu: normalise(MegaMenu {
                items: vec![
                    link_item("home", "Home", "/"),
                    sections,
                    topics,
                    link_item("about", "About", "/about/"),
                    Item { style: "button".into(), ..link_item("sub", "Subscribe", "#/portal/signup") },
                ],
                settings: Settings {
                    animation: "fade".into(),
                    top_hover: "color".into(),
                    width: "container".into(),
                    ..Default::default()
                },
            }),
        });
    }

    // 3 — a shop
    {
        let mut shop = mega(
            "shop",
            "Shop",
            "/shop/",
            5,
            vec![
                links(
                    "women",
                    "Women",
                    "list",
                    1,
                    vec![
                        l("New in", "/shop/women/new/"),
                        l("Dresses", "/shop/women/dresses/"),
                        l("Knitwear", "/shop/women/knitwear/"),
                        l("Shoes", "/shop/women/shoes/"),
                        l("Accessories", "/shop/women/accessories/"),
                    ],
                ),
                links(
                    "men",
                    "Men",
                    "list",
                    1,
                    vec![
                        l("New in", "/shop/men/new/"),
                        l("Shirts", "/shop/men/shirts/"),
                        l("Outerwear", "/shop/men/outerwear/"),
                        l("Shoes", "/shop/men/shoes/"),
                        l("Bags", "/shop/men/bags/"),
                    ],
                ),
                links(
                    "home",
                    "Home",
                    "list",
                    1,
                    vec![
                        l("Living", "/shop/home/living/"),
                        l("Kitchen", "/shop/home/kitchen/"),
                        Link { badge: "Sale".into(), ..l("Lighting", "/shop/home/lighting/") },
                        l("Textiles", "/shop/home/textiles/"),
                    ],
                ),
                image(
                    "season",
                    2,
                    1,
                    "The autumn edit",
                    "Warm layers and soft tones — shop the collection",
                    "/shop/collections/autumn/",
                ),
            ],
        );
        shop.panel.footer_text = "Free delivery over $80 · 30-day returns".into();
        shop.panel.footer_label = "Shop everything".into();
        shop.panel.footer_url = "/shop/".into();
        let collections = mega(
            "collections",
            "Collections",
            "",
            4,
            vec![
                image("c1", 1, 0, "Living room", "", "/shop/collections/living/"),
                image("c2", 1, 5, "Workspace", "", "/shop/collections/work/"),
                image("c3", 1, 4, "Kitchen", "", "/shop/collections/kitchen/"),
                cta(
                    "sale",
                    1,
                    "dark",
                    "Ends Sunday",
                    "Up to 40% off",
                    "Last chance on summer favourites.",
                    "Shop the sale",
                    "/shop/sale/",
                ),
            ],
        );
        out.push(Template {
            key: "shop",
            name: "Store",
            about: "Department columns, a seasonal photo promo, image collections and a sale card.",
            showcase: "shop",
            menu: normalise(MegaMenu {
                items: vec![
                    shop,
                    collections,
                    Item { badge: "-40%".into(), badge_tone: "hot".into(), ..link_item("sale", "Sale", "/shop/sale/") },
                    link_item("journal", "Journal", "/journal/"),
                    Item { icon: "cart".into(), hide_label: true, ..link_item("cart", "Cart", "/shop/cart/") },
                ],
                settings: Settings {
                    width: "full".into(),
                    animation: "drop".into(),
                    radius: 0,
                    shadow: "soft".into(),
                    ..Default::default()
                },
            }),
        });
    }

    // 3b — a furniture store, in the Showroom look. The document is a file
    // so that a theme's demo (Dovetail's) can ship exactly the same menu.
    out.push(Template {
        key: "furniture",
        name: "Furniture showroom",
        about: "Rooms as panels in the Showroom look: category photos that change the stage as you point, room photo tiles and a planning card.",
        showcase: "living",
        menu: parse(FURNITURE),
    });

    // 3c — a fashion and lifestyle store, also in the Showroom look; Kantha's
    // demo ships the same document.
    out.push(Template {
        key: "fashion",
        name: "Fashion & lifestyle",
        about: "Departments as panels in the Showroom look: category photos for the stage, kids by age as photo tiles, a tailoring card and a sale badge.",
        showcase: "women",
        menu: parse(FASHION),
    });

    // 3d — a footwear store (Stride's demo ships the same document).
    out.push(Template {
        key: "footwear",
        name: "Footwear",
        about: "Shoes by style with photos for the stage, clothing and gear, kids and labels as photo tiles, a fit-finder card and a sale badge.",
        showcase: "mens",
        menu: parse(FOOTWEAR),
    });

    // 3e — a photographer's site: work by kind with photos for the stage,
    // packages and a booking card (Silvergrain's demo ships the same file).
    out.push(Template {
        key: "photography",
        name: "Photographer",
        about: "Work by kind and recent stories with photos for the stage, packages with prices and a booking card.",
        showcase: "work",
        menu: parse(PHOTOGRAPHY),
    });

    // 4 — an agency / services
    {
        let services = mega(
            "services",
            "Services",
            "/services/",
            4,
            vec![
                links(
                    "what",
                    "What we do",
                    "grid",
                    3,
                    vec![
                        li("Brand identity", "/services/brand/", "palette", "Names, logos and systems"),
                        li("Web design", "/services/web/", "globe", "Sites that convert"),
                        li("Product design", "/services/product/", "target", "Apps people love"),
                        li("Content", "/services/content/", "doc", "Words and video that work"),
                        li("Growth", "/services/growth/", "chart", "SEO, ads and analytics"),
                        li("Development", "/services/dev/", "code", "Built properly, fast"),
                    ],
                ),
                Block {
                    tone: "photo".into(),
                    image: PHOTOS[2].into(),
                    ..cta(
                        "case",
                        1,
                        "photo",
                        "Case study",
                        "How Northwind doubled sign-ups",
                        "",
                        "Read the story",
                        "/work/northwind/",
                    )
                },
            ],
        );
        out.push(Template {
            key: "agency",
            name: "Agency & services",
            about: "A tile grid of services with icons and a photo case-study card.",
            showcase: "services",
            menu: normalise(MegaMenu {
                items: vec![
                    services,
                    link_item("work", "Work", "/work/"),
                    dropdown(
                        "about",
                        "Studio",
                        "/about/",
                        vec![
                            l("About us", "/about/"),
                            l("Team", "/team/"),
                            l("Careers", "/careers/"),
                            l("Press", "/press/"),
                        ],
                    ),
                    link_item("journal", "Journal", "/journal/"),
                    button_item("contact", "Start a project", "/contact/"),
                ],
                settings: Settings {
                    animation: "zoom".into(),
                    top_hover: "pill".into(),
                    radius: 20,
                    shadow: "strong".into(),
                    ..Default::default()
                },
            }),
        });
    }

    // 5 — documentation
    {
        let docs = mega(
            "docs",
            "Docs",
            "/docs/",
            3,
            vec![
                Block {
                    id: "find".into(),
                    kind: "search".into(),
                    title: "Find an answer".into(),
                    placeholder: "Search the docs…".into(),
                    text: "Or browse by topic below.".into(),
                    span: 3,
                    ..Default::default()
                },
                links(
                    "start",
                    "Get started",
                    "list",
                    1,
                    vec![
                        l("Introduction", "/docs/"),
                        l("Quick start", "/docs/quick-start/"),
                        l("Installation", "/docs/install/"),
                        l("Configuration", "/docs/config/"),
                    ],
                ),
                links(
                    "guides",
                    "Guides",
                    "list",
                    1,
                    vec![
                        l("Deploying", "/docs/deploy/"),
                        l("Migrating", "/docs/migrate/"),
                        l("Theming", "/docs/themes/"),
                        l("Troubleshooting", "/docs/help/"),
                    ],
                ),
                links(
                    "ref",
                    "Reference",
                    "rich",
                    1,
                    vec![
                        li("API", "/docs/api/", "code", "Every endpoint"),
                        li("CLI", "/docs/cli/", "bolt", "Commands and flags"),
                        li("Changelog", "/changelog/", "clock", "What changed"),
                    ],
                ),
            ],
        );
        out.push(Template {
            key: "docs",
            name: "Docs & knowledge base",
            about: "A search bar across the top, then getting started, guides and reference.",
            showcase: "docs",
            menu: normalise(MegaMenu {
                items: vec![
                    docs,
                    dropdown(
                        "community",
                        "Community",
                        "",
                        vec![
                            li("Forum", "/forum/", "chat", "Ask and answer"),
                            li("Events", "/events/", "calendar", "Meetups and talks"),
                            Link {
                                children: vec![
                                    l("Contributing", "/contribute/"),
                                    l("Code of conduct", "/conduct/"),
                                    l("Roadmap", "/roadmap/"),
                                ],
                                ..li("Open source", "/oss/", "code", "Help build it")
                            },
                        ],
                    ),
                    link_item("blog", "Blog", "/blog/"),
                    Item { icon: "star".into(), ..link_item("gh", "GitHub", "https://github.com/") },
                ],
                settings: Settings {
                    animation: "fade".into(),
                    width: "auto".into(),
                    top_hover: "color".into(),
                    radius: 10,
                    ..Default::default()
                },
            }),
        });
    }

    // 6 — classic dropdowns with fly-outs, no panels
    {
        out.push(Template {
            key: "flyouts",
            name: "Classic dropdowns",
            about: "No panels — tidy dropdowns with icons, descriptions and fly-out sub-menus.",
            showcase: "company",
            menu: normalise(MegaMenu {
                items: vec![
                    link_item("home", "Home", "/"),
                    dropdown(
                        "company",
                        "Company",
                        "/about/",
                        vec![
                            li("About", "/about/", "info", "Who we are"),
                            Link {
                                children: vec![
                                    l("Leadership", "/team/leadership/"),
                                    l("Engineering", "/team/engineering/"),
                                    l("Design", "/team/design/"),
                                ],
                                ..li("Team", "/team/", "users", "The people")
                            },
                            li("Careers", "/careers/", "rocket", "We're hiring"),
                            li("Contact", "/contact/", "mail", "Say hello"),
                        ],
                    ),
                    dropdown(
                        "blog",
                        "Blog",
                        "/blog/",
                        vec![
                            l("All posts", "/blog/"),
                            l("Announcements", "/tag/announcements/"),
                            l("Tutorials", "/tag/tutorials/"),
                        ],
                    ),
                    link_item("contact", "Contact", "/contact/"),
                ],
                settings: Settings { animation: "drop".into(), width: "auto".into(), ..Default::default() },
            }),
        });
    }

    // 7 — courses / education
    {
        let courses = mega(
            "courses",
            "Courses",
            "/courses/",
            4,
            vec![
                links(
                    "subjects",
                    "Subjects",
                    "columns",
                    2,
                    vec![
                        li("Design", "/courses/design/", "palette", ""),
                        li("Development", "/courses/dev/", "code", ""),
                        li("Marketing", "/courses/marketing/", "chart", ""),
                        li("Photography", "/courses/photo/", "camera", ""),
                        li("Writing", "/courses/writing/", "doc", ""),
                        li("Music", "/courses/music/", "music", ""),
                        li("Business", "/courses/business/", "wallet", ""),
                        li("Languages", "/courses/languages/", "globe", ""),
                    ],
                ),
                image("pop", 1, 2, "Most popular", "Design systems, from zero", "/courses/design-systems/"),
                cta(
                    "free",
                    1,
                    "tinted",
                    "New here?",
                    "Your first course is free",
                    "Pick any beginner course and start today.",
                    "Browse free courses",
                    "/courses/free/",
                ),
            ],
        );
        out.push(Template {
            key: "courses",
            name: "Courses & learning",
            about: "Subjects in two columns with icons, a featured course and a free-trial card.",
            showcase: "courses",
            menu: normalise(MegaMenu {
                items: vec![
                    courses,
                    link_item("paths", "Learning paths", "/paths/"),
                    dropdown(
                        "teach",
                        "Teach",
                        "",
                        vec![
                            li("Become an instructor", "/teach/", "star", ""),
                            li("Instructor guide", "/teach/guide/", "book", ""),
                        ],
                    ),
                    link_item("pricing", "Pricing", "/pricing/"),
                    button_item("join", "Join free", "#/portal/signup"),
                ],
                settings: Settings {
                    animation: "slide".into(),
                    top_hover: "pill".into(),
                    radius: 18,
                    overlay: true,
                    ..Default::default()
                },
            }),
        });
    }

    // 8 — a restaurant / local business
    {
        let menu = mega(
            "menu",
            "Menu",
            "/menu/",
            4,
            vec![
                links(
                    "food",
                    "Food",
                    "list",
                    1,
                    vec![
                        l("Breakfast", "/menu/#breakfast"),
                        l("Lunch", "/menu/#lunch"),
                        l("Dinner", "/menu/#dinner"),
                        l("Desserts", "/menu/#desserts"),
                    ],
                ),
                links(
                    "drink",
                    "Drinks",
                    "list",
                    1,
                    vec![
                        l("Coffee", "/menu/#coffee"),
                        l("Wine", "/menu/#wine"),
                        Link { badge: "New".into(), ..l("Cocktails", "/menu/#cocktails") },
                    ],
                ),
                image("dish", 1, 4, "Chef's special", "Slow-roasted, seasonal", "/menu/#special"),
                Block {
                    id: "visit".into(),
                    kind: "text".into(),
                    title: "Visit us".into(),
                    text: "12 Harbour Street\nOpen daily 8am – 11pm\n\nWalk-ins welcome at the bar.".into(),
                    span: 1,
                    ..Default::default()
                },
            ],
        );
        out.push(Template {
            key: "restaurant",
            name: "Restaurant & local",
            about: "Food and drink lists, a photo of the special, and opening hours.",
            showcase: "menu",
            menu: normalise(MegaMenu {
                items: vec![
                    menu,
                    link_item("events", "Events", "/events/"),
                    link_item("story", "Our story", "/about/"),
                    button_item("book", "Book a table", "/book/"),
                ],
                settings: Settings {
                    animation: "fade".into(),
                    top_hover: "underline".into(),
                    radius: 6,
                    ..Default::default()
                },
            }),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts<'a>(base: &'a dyn Fn(&str) -> String) -> RenderOpts<'a> {
        RenderOpts { dom_id: "m1", label: "Main", current_path: "/pricing/", base, open: None }
    }

    #[test]
    fn unsafe_links_and_classes_are_cleaned() {
        let m = normalise(MegaMenu {
            items: vec![Item {
                label: "X".into(),
                url: "javascript:alert(1)".into(),
                class: "ok-one \"><script> 9bad good_two".into(),
                kind: "nope".into(),
                ..Default::default()
            }],
            ..Default::default()
        });
        let it = &m.items[0];
        assert_eq!(it.url, "");
        assert_eq!(it.kind, "link");
        assert_eq!(it.class, "ok-one script good_two");
    }

    #[test]
    fn every_template_renders_and_survives_normalising() {
        let base = |u: &str| u.to_string();
        for t in templates() {
            assert_eq!(normalise(t.menu.clone()), t.menu, "{} changes when normalised again", t.key);
            let html = render(&t.menu, &Resolved::default(), &opts(&base));
            assert!(html.starts_with("<nav class=\"vmm"), "{}", t.key);
            assert!(t.menu.items.iter().any(|i| i.id == t.showcase), "{} showcases a missing item", t.key);
        }
    }

    #[test]
    fn the_furniture_template_is_a_showroom_with_pictures_for_the_stage() {
        let base = |u: &str| u.to_string();
        let t = templates().into_iter().find(|t| t.key == "furniture").expect("the furniture template");
        assert_eq!(t.menu.settings.look, "showroom");
        assert!(t.menu.settings.overlay);
        let html = render(&t.menu, &Resolved::default(), &opts(&base));
        assert!(html.contains(r#"class="vmm vmm-look-showroom "#), "the look's class on the nav");
        assert!(
            html.contains(r#"href="/shop/collections/sofas/" data-img="https://images.unsplash.com/"#),
            "links carry their picture for the stage"
        );
        assert!(
            html.contains("<small>Two- and three-seaters</small>"),
            "the Showroom look shows descriptions in plain lists"
        );
        assert!(
            html.contains(r#"class="vmm-links vmm-ls-photos""#) && html.contains(r#"class="vmm-l-pic"><img"#),
            "photo tiles draw their pictures"
        );
        assert!(
            !html.contains(r#"vmm-ls-photos"><li><a href="/shop/collections/living-room/" data-img"#),
            "photo tiles show the picture instead of staging it"
        );
    }

    #[test]
    fn the_fashion_template_is_a_showroom_with_kids_as_photo_tiles() {
        let base = |u: &str| u.to_string();
        let t = templates().into_iter().find(|t| t.key == "fashion").expect("the fashion template");
        assert_eq!(t.menu.settings.look, "showroom");
        let html = render(&t.menu, &Resolved::default(), &opts(&base));
        assert!(html.contains(r#"href="/shop/collections/sarees/" data-img=""#));
        assert!(html.contains(r#"vmm-ls-photos"#) && html.contains("Girls (8Y–15Y)"));
        assert!(html.contains("vmm-badge-hot"), "the sale badge");
    }

    #[test]
    fn the_photography_template_stages_work_and_offers_booking() {
        let base = |u: &str| u.to_string();
        let t = templates().into_iter().find(|t| t.key == "photography").expect("the photography template");
        assert_eq!(t.menu.settings.look, "showroom");
        let html = render(&t.menu, &Resolved::default(), &opts(&base));
        assert!(html.contains(r#"href="/portfolio/category/weddings/" data-img=""#));
        assert!(html.contains(r#"href="/book/""#), "the booking card");
    }

    #[test]
    fn the_footwear_template_stages_shoe_styles() {
        let base = |u: &str| u.to_string();
        let t = templates().into_iter().find(|t| t.key == "footwear").expect("the footwear template");
        assert_eq!(t.menu.settings.look, "showroom");
        let html = render(&t.menu, &Resolved::default(), &opts(&base));
        assert!(html.contains(r#"href="/shop/collections/running/" data-img=""#));
        assert!(html.contains("vmm-ls-photos") && html.contains("Halden &amp; Co."));
    }

    #[test]
    fn looks_and_link_pictures_are_checked() {
        let mut m = MegaMenu::default();
        m.settings.look = "neon".into();
        let mut it = Item { label: "Shop".into(), kind: "mega".into(), ..Default::default() };
        it.panel.blocks.push(Block {
            kind: "links".into(),
            list_style: "photos".into(),
            links: vec![
                Link {
                    label: "Bad".into(),
                    url: "/a/".into(),
                    image: "javascript:alert(1)".into(),
                    ..Default::default()
                },
                Link {
                    label: "Good".into(),
                    url: "/b/".into(),
                    image: "/content/images/b.jpg".into(),
                    ..Default::default()
                },
            ],
            ..Default::default()
        });
        m.items.push(it);
        let m = normalise(m);
        assert_eq!(m.settings.look, "classic", "an unknown look falls back");
        let links = &m.items[0].panel.blocks[0].links;
        assert_eq!(links[0].image, "", "a script address is not a picture");
        assert_eq!(links[1].image, "/content/images/b.jpg");
        assert_eq!(m.items[0].panel.blocks[0].list_style, "photos");
        // classic: a plain list keeps its descriptions hidden
        assert!(!links_html(
            &Block {
                links: vec![Link { label: "A".into(), desc: "about".into(), ..Default::default() }],
                ..Default::default()
            },
            &opts(&|u: &str| u.to_string()),
            "/",
            false
        )
        .contains("about"));
    }

    #[test]
    fn the_current_page_is_marked() {
        let base = |u: &str| u.to_string();
        let t = templates().into_iter().find(|t| t.key == "saas").unwrap();
        let html = render(&t.menu, &Resolved::default(), &opts(&base));
        assert!(html.contains(r#"href="/pricing/" aria-current="page""#));
    }

    #[test]
    fn a_preview_token_is_checked() {
        let id = "0123456789abcdef01234567";
        let t = preview_token("secret", id, 1000);
        assert_eq!(check_preview("secret", &t, 1500).as_deref(), Some(id));
        assert_eq!(check_preview("other", &t, 1500), None);
        assert_eq!(check_preview("secret", &t, 1000 + PREVIEW_MAX_AGE + 1), None);
        assert_eq!(check_preview("secret", &t.replace("0123", "9123"), 1500), None);
    }

    #[test]
    fn labels_are_escaped() {
        let base = |u: &str| u.to_string();
        let m = normalise(MegaMenu { items: vec![link_item("a", "<b>Hi</b>", "/")], ..Default::default() });
        let html = render(&m, &Resolved::default(), &opts(&base));
        assert!(html.contains("&lt;b&gt;Hi"));
        assert!(!html.contains("<b>Hi"));
    }

    #[test]
    fn a_nested_navigation_becomes_dropdowns_and_panels() {
        let nav = serde_json::json!([
            {"label": "Home", "url": "/"},
            {"label": "Blog", "url": "/blog/", "children": [{"label": "News", "url": "/tag/news/"}]},
            {"label": "Shop", "url": "/shop/", "children": [{"label": "Women", "url": "/w/", "children": [{"label": "Dresses", "url": "/w/d/"}]}]},
            {"label": "Language", "url": "#language-switcher"}
        ]);
        let m = from_navigation(&nav);
        assert_eq!(m.items.len(), 3);
        assert_eq!(m.items[1].kind, "dropdown");
        assert_eq!(m.items[2].kind, "mega");
        assert_eq!(m.items[2].panel.blocks[0].title, "Women");
    }
}
