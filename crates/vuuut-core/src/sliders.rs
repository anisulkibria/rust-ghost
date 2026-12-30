//! Tools → Slider & Carousel: the rules, and the one renderer.
//!
//! A slider is a single JSON document ([`Slider`]): what kind it is, where its
//! slides come from, how it is laid out, how it moves, how it is navigated and
//! how it looks, plus its slides. The admin edits that document, the database
//! stores it as one column, and [`render`] turns it into HTML.
//!
//! **[`render`] is the only place a slider becomes markup.** The live site
//! (posts, pages, theme templates, page-builder layouts) and the admin's live
//! preview all call it, so the preview can never show something the site will
//! not. It is pure — no database, no HTTP — so every case is unit-tested here.
//!
//! ## The trust argument
//!
//! Everything in a slider is typed by staff, but it is still treated as
//! untrusted text on the way out:
//!
//! * [`normalise`] is the only way a document gets saved. It maps every enum
//!   to one of the values on offer (anything else becomes the default), clamps
//!   every number, caps every string, keeps only `#rrggbb` colours, and drops
//!   any link or media address that is not `http(s)://`, a site path (`/…`,
//!   never `//…`), an anchor (`#…`) or `mailto:`/`tel:`. A `javascript:` link
//!   cannot survive a save.
//! * [`render`] escapes every value again where it is written, including the
//!   ones `normalise` already checked, and re-checks addresses, so a document
//!   that reached the database some other way still renders safely.
//! * Nothing here ever emits a `<script>`. Behaviour comes from the shared
//!   runtime (`vuuut-front/assets/sliders.js`), which reads the options from a
//!   `data-vsl` attribute holding escaped JSON.
//!
//! ## Without JavaScript
//!
//! The markup works on its own: before the runtime marks a slider
//! `.is-ready`, its track is a horizontal scroll-snap strip, so every slide can
//! be reached by swiping or scrolling. Arrows and dots are hidden until then,
//! because they would do nothing. The page builder's canvas, which runs no
//! scripts, shows the same strip.

use serde::{Deserialize, Serialize};

/// The kinds of slider, as `(value, label, what it is)`.
pub const KINDS: &[(&str, &str, &str)] = &[
    ("slider", "Slider", "One slide at a time, edge to edge — heroes and banners."),
    ("carousel", "Carousel", "Several cards in view, sliding along a row."),
    ("ticker", "Ticker", "A row that scrolls on its own, without stopping — logos, badges."),
    ("gallery", "Gallery", "A large slide with a strip of thumbnails beneath it."),
    ("coverflow", "Coverflow", "The middle slide faces you; the others turn away in 3D."),
];

pub const EFFECTS: &[(&str, &str)] =
    &[("slide", "Slide"), ("fade", "Fade"), ("zoom", "Zoom"), ("flip", "Flip"), ("stack", "Card stack")];

pub const SOURCES: &[(&str, &str)] = &[("manual", "Slides I add"), ("posts", "Latest posts"), ("pages", "Pages")];

pub const HEIGHTS: &[(&str, &str)] =
    &[("ratio", "Aspect ratio"), ("fixed", "Fixed height"), ("screen", "Full screen"), ("auto", "Fit the content")];

pub const RATIOS: &[(&str, &str)] = &[
    ("21/9", "21:9 cinema"),
    ("16/9", "16:9 wide"),
    ("3/2", "3:2 photo"),
    ("4/3", "4:3"),
    ("1/1", "1:1 square"),
    ("4/5", "4:5 portrait"),
    ("3/4", "3:4 tall"),
];

pub const WIDTHS: &[(&str, &str)] = &[("full", "Full width"), ("wide", "Wide"), ("content", "Text width")];

pub const ARROWS: &[(&str, &str)] =
    &[("circle", "Round"), ("square", "Square"), ("minimal", "Minimal"), ("bar", "Side bars"), ("none", "None")];

pub const ARROW_POSITIONS: &[(&str, &str)] = &[
    ("inside", "On the slides"),
    ("corner", "On the slides, bottom left"),
    ("outside", "Outside"),
    ("bottom", "Below, right"),
];

/// What is drawn behind the words of a slider or a gallery.
pub const PANELS: &[(&str, &str)] =
    &[("none", "Nothing"), ("box", "Card"), ("circle", "Circle"), ("dial", "Speedometer dial")];

pub const DOTS: &[(&str, &str)] = &[
    ("dots", "Dots"),
    ("lines", "Lines"),
    ("numbers", "Numbers"),
    ("fraction", "1 / 5"),
    ("thumbs", "Thumbnails"),
    ("none", "None"),
];

pub const TONES: &[(&str, &str)] = &[("light", "Light text"), ("dark", "Dark text")];

pub const FONTS: &[(&str, &str)] = &[
    ("inherit", "The theme's"),
    ("sans", "Sans-serif"),
    ("serif", "Serif"),
    ("display", "Display"),
    ("mono", "Monospace"),
];

pub const SIZES: &[(&str, &str)] = &[("s", "Small"), ("m", "Medium"), ("l", "Large"), ("xl", "Huge")];

pub const OVERLAYS: &[(&str, &str)] =
    &[("solid", "Even"), ("bottom", "Fade from bottom"), ("left", "Fade from left"), ("radial", "Vignette")];

pub const POSITIONS: &[(&str, &str)] = &[
    ("top-left", "Top left"),
    ("top-center", "Top centre"),
    ("top-right", "Top right"),
    ("center-left", "Middle left"),
    ("center", "Middle"),
    ("center-right", "Middle right"),
    ("bottom-left", "Bottom left"),
    ("bottom-center", "Bottom centre"),
    ("bottom-right", "Bottom right"),
];

pub const ALIGNS: &[(&str, &str)] = &[("left", "Left"), ("center", "Centre"), ("right", "Right")];

pub const CARDS: &[(&str, &str)] =
    &[("overlay", "Text over the image"), ("card", "Image above the text"), ("quote", "Testimonial"), ("logo", "Logo")];

pub const ANIMS: &[(&str, &str)] = &[
    ("fade-up", "Rise"),
    ("fade", "Fade in"),
    ("zoom", "Zoom in"),
    ("slide-left", "From the right"),
    ("slide-right", "From the left"),
    ("blur", "Blur in"),
    ("none", "None"),
];

/// How many slides one slider may hold.
pub const MAX_SLIDES: usize = 50;
/// The longest `heading`, `text`… a slide may carry, in characters.
const MAX_TEXT: usize = 600;
const MAX_SHORT: usize = 160;
const MAX_URL: usize = 1000;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Slider {
    pub kind: String,
    pub source: Source,
    pub layout: Layout,
    pub motion: Motion,
    pub nav: Nav,
    pub style: Style,
    pub slides: Vec<Slide>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Source {
    /// `manual`, `posts` or `pages`.
    pub kind: String,
    /// A tag slug to narrow posts to; empty for all.
    pub tag: String,
    pub featured: bool,
    pub limit: i64,
    pub show_excerpt: bool,
    pub show_meta: bool,
    /// The button on each post's slide; empty for none (the slide still links).
    pub button: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Layout {
    pub height: String,
    pub ratio: String,
    pub height_px: i64,
    pub height_px_m: i64,
    pub width: String,
    /// Slides in view on a desktop, tablet and phone (carousel and coverflow).
    pub per_view: i64,
    pub per_view_t: i64,
    pub per_view_m: i64,
    pub gap: i64,
    /// Pixels of the next slide left showing at the edge.
    pub peek: i64,
    pub center: bool,
    pub radius: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Motion {
    pub effect: String,
    /// Transition length in milliseconds.
    pub speed: i64,
    pub autoplay: bool,
    /// Milliseconds each slide stays.
    pub delay: i64,
    pub pause_hover: bool,
    #[serde(rename = "loop")]
    pub looped: bool,
    /// A slow zoom on the active slide's photo.
    pub ken_burns: bool,
    /// Ticker speed in pixels a second.
    pub ticker_speed: i64,
    pub reverse: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Nav {
    pub arrows: String,
    pub arrows_pos: String,
    pub dots: String,
    /// A bar that fills while autoplay waits.
    pub progress: bool,
    pub keyboard: bool,
    pub drag: bool,
    pub wheel: bool,
    /// A button that stops autoplay and starts it again.
    pub pause: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Style {
    pub tone: String,
    /// A hex colour, or [`SITE`].
    pub accent: String,
    pub font: String,
    pub size: String,
    /// Shade over photos, 0–90 per cent.
    pub overlay: i64,
    pub overlay_color: String,
    pub overlay_kind: String,
    pub position: String,
    pub align: String,
    pub card: String,
    pub shadow: bool,
    /// The widest the text block gets, in pixels.
    pub content_width: i64,
    pub card_bg: String,
    /// The shape behind the words, one of [`PANELS`]; its colour; and how wide
    /// a circle or dial is, in pixels.
    pub panel: String,
    pub panel_color: String,
    pub panel_size: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Slide {
    /// Stable within the slider, for the editor's list. Not shown.
    pub id: String,
    pub hidden: bool,
    pub image: String,
    pub alt: String,
    /// The side of the photo to keep when a narrow screen cuts it: a key of
    /// [`FOCUS`], or empty for the middle.
    pub focus: String,
    /// An `.mp4`/`.webm` played muted behind the slide.
    pub video: String,
    /// Background colour, and an optional second colour for a gradient.
    pub bg: String,
    pub bg2: String,
    pub eyebrow: String,
    /// `Built to |last` draws everything after the `|` in the accent colour.
    pub heading: String,
    /// Set very large — a price, a percentage, a date — with small words
    /// under it.
    pub figure: String,
    pub figure_note: String,
    pub text: String,
    pub button: String,
    pub url: String,
    pub button2: String,
    pub url2: String,
    /// A small picture for the second button, which then stands in the lower
    /// right corner of the slide: the product or the person in the photo.
    pub picture2: String,
    /// Products in the photo, one per line: `44% 24% | Linen shirt | /shop/…`,
    /// the point from the left and from the top, the name and the address.
    /// Each is a round + on the photo. See [`pins`].
    pub pins: String,
    /// The whole slide links here (under the buttons).
    pub link: String,
    /// Empty means the slider's own setting.
    pub position: String,
    pub align: String,
    pub tone: String,
    pub anim: String,
    /// Opens the links in a new tab.
    pub new_tab: bool,
}

impl Default for Slider {
    fn default() -> Self {
        Slider {
            kind: "slider".into(),
            source: Source::default(),
            layout: Layout::default(),
            motion: Motion::default(),
            nav: Nav::default(),
            style: Style::default(),
            slides: Vec::new(),
        }
    }
}

impl Default for Source {
    fn default() -> Self {
        Source {
            kind: "manual".into(),
            tag: String::new(),
            featured: false,
            limit: 6,
            show_excerpt: true,
            show_meta: true,
            button: "Read more".into(),
        }
    }
}

impl Default for Layout {
    fn default() -> Self {
        Layout {
            height: "ratio".into(),
            ratio: "21/9".into(),
            height_px: 560,
            height_px_m: 440,
            width: "full".into(),
            per_view: 3,
            per_view_t: 2,
            per_view_m: 1,
            gap: 24,
            peek: 0,
            center: false,
            radius: 0,
        }
    }
}

impl Default for Motion {
    fn default() -> Self {
        Motion {
            effect: "slide".into(),
            speed: 700,
            autoplay: true,
            delay: 6000,
            pause_hover: true,
            looped: true,
            ken_burns: false,
            ticker_speed: 60,
            reverse: false,
        }
    }
}

impl Default for Nav {
    fn default() -> Self {
        Nav {
            arrows: "circle".into(),
            arrows_pos: "inside".into(),
            dots: "dots".into(),
            progress: false,
            keyboard: true,
            drag: true,
            wheel: false,
            pause: false,
        }
    }
}

impl Default for Style {
    fn default() -> Self {
        Style {
            tone: "light".into(),
            accent: SITE.into(),
            font: "inherit".into(),
            size: "l".into(),
            overlay: 35,
            overlay_color: "#0b0f19".into(),
            overlay_kind: "bottom".into(),
            position: "center-left".into(),
            align: "left".into(),
            card: "overlay".into(),
            shadow: false,
            content_width: 680,
            card_bg: "#ffffff".into(),
            panel: "none".into(),
            panel_color: "#0b0f19".into(),
            panel_size: 480,
        }
    }
}

// ---------------------------------------------------------------------------
// normalising
// ---------------------------------------------------------------------------

/// Which side of a slide's photo stays in view when it is cut.
pub const FOCUS: &[(&str, &str)] = &[("left", "The left side"), ("right", "The right side"), ("top", "The top")];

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

/// `pick`, but an empty value is kept: it means "the slider's own setting".
fn pick_or_inherit(v: &str, allowed: &[(&str, &str)]) -> String {
    if v.is_empty() {
        String::new()
    } else {
        pick(v, allowed, "")
    }
}

fn cap(s: &str, n: usize) -> String {
    let t = s.trim();
    if t.chars().count() <= n {
        t.to_string()
    } else {
        t.chars().take(n).collect()
    }
}

/// Dark or white text, whichever reads on `bg` (a `#rrggbb` or `#rgb`).
pub fn on_colour(bg: &str) -> &'static str {
    let hex = bg.trim_start_matches('#');
    let full: String = if hex.len() == 3 { hex.chars().flat_map(|c| [c, c]).collect() } else { hex.to_string() };
    let ch = |i: usize| u8::from_str_radix(full.get(i..i + 2).unwrap_or("00"), 16).unwrap_or(0) as f64 / 255.0;
    let lum = 0.2126 * ch(0) + 0.7152 * ch(2) + 0.0722 * ch(4);
    if lum > 0.55 {
        "#0b0f19"
    } else {
        "#ffffff"
    }
}

/// `#rgb` or `#rrggbb`, lower-cased; anything else is `default`.
pub fn colour(v: &str, default: &str) -> String {
    let v = v.trim().to_ascii_lowercase();
    let hex = v.strip_prefix('#').unwrap_or("");
    if (hex.len() == 3 || hex.len() == 6) && hex.chars().all(|c| c.is_ascii_hexdigit()) {
        v
    } else {
        default.to_string()
    }
}

/// A colour of the slider's own choosing that is the site's instead: the
/// accent colour from Settings → General, whatever it is changed to.
pub const SITE: &str = "site";

/// As [`colour`], with [`SITE`] let through.
fn colour_or_site(v: &str, default: &str) -> String {
    if v.trim().eq_ignore_ascii_case(SITE) {
        SITE.to_string()
    } else {
        colour(v, default)
    }
}

/// The CSS for a colour that may be [`SITE`], and for words on top of it.
fn css_colour(v: &str, default: &str, on: fn(&str) -> &'static str) -> (String, String) {
    let v = colour_or_site(v, default);
    if v == SITE {
        // The words turn dark where white would not read (as in the apps' own styles).
        const ACCENT: &str = "var(--ghost-accent-color,#1f4e79)";
        return (ACCENT.into(), format!("oklch(from {ACCENT} clamp(0,(.68 - l)*1000,1) 0 0)"));
    }
    let words = on(&v).to_string();
    (v, words)
}

/// A link a visitor may be sent to: `http(s)://…`, a site path `/…` (not
/// `//…`), an anchor `#…`, `mailto:` or `tel:`. Anything else — `javascript:`,
/// `data:`, a bare word — is dropped, and so is anything holding a quote,
/// angle bracket, backslash or control character.
pub fn safe_link(v: &str) -> String {
    let v = v.trim();
    if v.is_empty()
        || v.len() > MAX_URL
        || v.chars().any(|c| c.is_control() || matches!(c, '"' | '\'' | '<' | '>' | '\\' | '`' | ' '))
    {
        return String::new();
    }
    let lower = v.to_ascii_lowercase();
    let ok = lower.starts_with("https://")
        || lower.starts_with("http://")
        || (lower.starts_with('/') && !lower.starts_with("//"))
        || lower.starts_with('#')
        || lower.starts_with("mailto:")
        || lower.starts_with("tel:");
    if ok {
        v.to_string()
    } else {
        String::new()
    }
}

/// A photo or video address: `http(s)://…` or a site path. No anchors or
/// `mailto:` — they are not media.
pub fn safe_media(v: &str) -> String {
    let link = safe_link(v);
    let lower = link.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with('/') {
        link
    } else {
        String::new()
    }
}

fn clamp(v: i64, lo: i64, hi: i64) -> i64 {
    v.clamp(lo, hi)
}

/// A short id for a slide: lower-case letters and digits only, up to 16.
fn slide_id(v: &str, index: usize) -> String {
    let cleaned: String =
        v.chars().filter(|c| c.is_ascii_alphanumeric()).take(16).collect::<String>().to_ascii_lowercase();
    if cleaned.is_empty() {
        format!("s{}", index + 1)
    } else {
        cleaned
    }
}

/// The one way a slider is made safe to store. See the module docs.
pub fn normalise(mut s: Slider) -> Slider {
    let d = Slider::default();
    s.kind = pick3(&s.kind, KINDS, "slider");

    let src = &mut s.source;
    src.kind = pick(&src.kind, SOURCES, "manual");
    src.tag = tag_slug(&src.tag);
    src.limit = clamp(src.limit, 1, 24);
    src.button = cap(&src.button, 40);

    let l = &mut s.layout;
    l.height = pick(&l.height, HEIGHTS, "ratio");
    l.ratio = pick(&l.ratio, RATIOS, "16/9");
    l.height_px = clamp(l.height_px, 160, 1400);
    l.height_px_m = clamp(l.height_px_m, 160, 1400);
    l.width = pick(&l.width, WIDTHS, "full");
    l.per_view = clamp(l.per_view, 1, 8);
    l.per_view_t = clamp(l.per_view_t, 1, 6);
    l.per_view_m = clamp(l.per_view_m, 1, 4);
    l.gap = clamp(l.gap, 0, 96);
    l.peek = clamp(l.peek, 0, 240);
    l.radius = clamp(l.radius, 0, 64);

    let m = &mut s.motion;
    m.effect = pick(&m.effect, EFFECTS, "slide");
    m.speed = clamp(m.speed, 150, 4000);
    m.delay = clamp(m.delay, 1000, 30000);
    m.ticker_speed = clamp(m.ticker_speed, 10, 600);

    let n = &mut s.nav;
    n.arrows = pick(&n.arrows, ARROWS, "circle");
    n.arrows_pos = pick(&n.arrows_pos, ARROW_POSITIONS, "inside");
    n.dots = pick(&n.dots, DOTS, "dots");

    let st = &mut s.style;
    st.tone = pick(&st.tone, TONES, "light");
    st.accent = colour_or_site(&st.accent, &d.style.accent);
    st.font = pick(&st.font, FONTS, "inherit");
    st.size = pick(&st.size, SIZES, "l");
    st.overlay = clamp(st.overlay, 0, 90);
    st.overlay_color = colour(&st.overlay_color, &d.style.overlay_color);
    st.overlay_kind = pick(&st.overlay_kind, OVERLAYS, "bottom");
    st.position = pick(&st.position, POSITIONS, "center-left");
    st.align = pick(&st.align, ALIGNS, "left");
    st.card = pick(&st.card, CARDS, "overlay");
    st.content_width = clamp(st.content_width, 240, 1400);
    st.card_bg = colour(&st.card_bg, &d.style.card_bg);
    st.panel = pick(&st.panel, PANELS, "none");
    st.panel_color = colour_or_site(&st.panel_color, &d.style.panel_color);
    st.panel_size = clamp(st.panel_size, 280, 760);

    s.slides.truncate(MAX_SLIDES);
    let mut seen: Vec<String> = Vec::new();
    for (i, sl) in s.slides.iter_mut().enumerate() {
        let mut id = slide_id(&sl.id, i);
        if seen.contains(&id) {
            id = format!("{}{}", id.chars().take(12).collect::<String>(), i + 1);
        }
        seen.push(id.clone());
        sl.id = id;
        sl.image = safe_media(&sl.image);
        sl.video = safe_media(&sl.video);
        sl.alt = cap(&sl.alt, MAX_SHORT);
        sl.focus = pick_or_inherit(&sl.focus, FOCUS);
        sl.bg = if sl.bg.trim().is_empty() { String::new() } else { colour(&sl.bg, "") };
        sl.bg2 = if sl.bg2.trim().is_empty() { String::new() } else { colour(&sl.bg2, "") };
        sl.eyebrow = cap(&sl.eyebrow, MAX_SHORT);
        sl.heading = cap(&sl.heading, MAX_SHORT * 2);
        sl.figure = cap(&sl.figure, 24);
        sl.figure_note = cap(&sl.figure_note, 60);
        sl.text = cap(&sl.text, MAX_TEXT);
        sl.button = cap(&sl.button, 60);
        sl.button2 = cap(&sl.button2, 60);
        sl.url = safe_link(&sl.url);
        sl.url2 = safe_link(&sl.url2);
        sl.picture2 = safe_media(&sl.picture2);
        sl.pins = pins(&sl.pins)
            .iter()
            .map(|p| format!("{}% {}% | {} | {}", p.x, p.y, p.label, p.url))
            .collect::<Vec<_>>()
            .join("\n");
        sl.link = safe_link(&sl.link);
        sl.position = pick_or_inherit(&sl.position, POSITIONS);
        sl.align = pick_or_inherit(&sl.align, ALIGNS);
        sl.tone = pick_or_inherit(&sl.tone, TONES);
        sl.anim = pick(&sl.anim, ANIMS, "fade-up");
    }
    s
}

/// A product in a slide's photo: a point in percent, a name and an address.
#[derive(Debug, Clone, PartialEq)]
pub struct Pin {
    pub x: f64,
    pub y: f64,
    pub label: String,
    pub url: String,
}

/// Reads the lines of [`Slide::pins`]. A line without a point, a name or a
/// safe address is left out, and so is everything after the eighth.
pub fn pins(text: &str) -> Vec<Pin> {
    let percent = |v: &str| v.trim_end_matches('%').parse::<f64>().ok().filter(|n| (0.0..=100.0).contains(n));
    text.lines()
        .filter_map(|line| {
            let mut parts = line.splitn(3, '|').map(str::trim);
            let mut at = parts.next()?.split(|c: char| c.is_whitespace() || c == ',').filter(|p| !p.is_empty());
            let (x, y) = (percent(at.next()?)?, percent(at.next()?)?);
            let label = cap(parts.next()?, MAX_SHORT);
            let url = safe_link(parts.next()?);
            (!label.is_empty() && !url.is_empty()).then_some(Pin { x, y, label, url })
        })
        .take(8)
        .collect()
}

/// A tag slug as `{{#get}}` and NQL take it: lower-case letters, digits and
/// hyphens, in any script. Anything else is dropped, so it can be spliced into
/// a filter.
pub fn tag_slug(v: &str) -> String {
    v.trim().to_lowercase().chars().filter(|c| crate::slug::is_word(*c) || *c == '-').take(120).collect()
}

/// Reads a stored document. A document that will not parse is an empty
/// slider rather than an error — the page it is on still renders.
pub fn parse(json: &str) -> Slider {
    serde_json::from_str::<Slider>(json).map(normalise).unwrap_or_default()
}

/// A URL-safe handle made from a name: `Spring sale hero` → `spring-sale-hero`.
pub fn slugify(name: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for c in name.trim().to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
            dash = false;
        } else if !dash && !out.is_empty() {
            out.push('-');
            dash = true;
        }
        if out.len() >= 60 {
            break;
        }
    }
    let out = out.trim_matches('-').to_string();
    if out.is_empty() {
        "slider".into()
    } else {
        out
    }
}

/// Whether a theme or editor reference (`{{slider "x"}}`, a card) is a
/// well-formed handle: an id or a slug.
pub fn is_handle(v: &str) -> bool {
    !v.is_empty() && v.len() <= 80 && v.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// The element an editor card, a theme helper or a page-builder widget leaves
/// in a page, which the site swaps for the slider each time the page is
/// served. Kept to this one exact spelling so the server can find it with one
/// pattern. `None` for a malformed handle.
pub fn placeholder(handle: &str) -> Option<String> {
    is_handle(handle).then(|| format!(r#"<div class="kg-card kg-slider-card" data-slider="{handle}"></div>"#))
}

// ---------------------------------------------------------------------------
// rendering
// ---------------------------------------------------------------------------

pub fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

/// `Built to |last` → `Built to <em>last</em>`, escaped.
fn accent_heading(h: &str) -> String {
    match h.split_once('|') {
        Some((a, b)) => format!("{}<em>{}</em>", esc(a), esc(b)),
        None => esc(h),
    }
}

fn is_video(url: &str) -> bool {
    let path = url.split(['?', '#']).next().unwrap_or("").to_ascii_lowercase();
    path.ends_with(".mp4") || path.ends_with(".webm") || path.ends_with(".mov")
}

/// What [`render`] needs beyond the document.
pub struct RenderOpts<'a> {
    /// The element id, unique on the page (`vsl-1`, `vsl-2`…).
    pub dom_id: &'a str,
    /// For screen readers: "Spring sale carousel".
    pub label: &'a str,
}

/// The slider as HTML. `slides` are the slides to show — the document's own
/// for a manual slider (hidden ones are skipped here), or ones the caller
/// built from posts. Nothing at all for no slides.
pub fn render(s: &Slider, slides: &[Slide], opts: &RenderOpts<'_>) -> String {
    let slides: Vec<&Slide> = slides.iter().filter(|x| !x.hidden).collect();
    if slides.is_empty() {
        return String::new();
    }
    let l = &s.layout;
    let m = &s.motion;
    let n = &s.nav;
    let st = &s.style;
    let kind = s.kind.as_str();
    // The gallery and coverflow fix what the dots must be and how many show.
    let dots = match kind {
        "gallery" => "thumbs",
        "ticker" => "none",
        _ => n.dots.as_str(),
    };
    let arrows = if kind == "ticker" { "none" } else { n.arrows.as_str() };
    let (pv, pvt, pvm) = match kind {
        "slider" | "gallery" => (1, 1, 1),
        "coverflow" => (l.per_view.max(3) | 1, 3, 1),
        _ => (l.per_view, l.per_view_t, l.per_view_m),
    };
    // Effects other than "slide" stack the slides, which only makes sense
    // one at a time.
    let effect = if matches!(kind, "slider" | "gallery") { m.effect.as_str() } else { "slide" };
    let card = if matches!(kind, "slider" | "gallery") { "overlay" } else { st.card.as_str() };
    let panel = panel_of(s);

    let mut classes = vec![
        "vsl".to_string(),
        format!("vsl-k-{kind}"),
        format!("vsl-e-{effect}"),
        format!("vsl-w-{}", l.width),
        format!("vsl-h-{}", l.height),
        format!("vsl-t-{}", st.tone),
        format!("vsl-f-{}", st.font),
        format!("vsl-s-{}", st.size),
        format!("vsl-c-{card}"),
        format!("vsl-a-{arrows}"),
        format!("vsl-ap-{}", n.arrows_pos),
        format!("vsl-d-{dots}"),
        format!("vsl-o-{}", st.overlay_kind),
    ];
    if panel != "none" {
        classes.push("vsl-paneled".into());
        classes.push(format!("vsl-b-{panel}"));
    }
    if st.shadow {
        classes.push("vsl-shadow".into());
    }
    if m.ken_burns {
        classes.push("vsl-kb".into());
    }
    if l.center {
        classes.push("vsl-center".into());
    }
    if m.reverse {
        classes.push("vsl-rev".into());
    }

    if st.accent == SITE {
        classes.push("vsl-site".into());
    }

    let ov = st.overlay as f64 / 100.0;
    let (accent, on_accent) = css_colour(&st.accent, SITE, on_colour);
    let (pc, on_pc) = css_colour(&st.panel_color, "#0b0f19", on_panel);
    let style = format!(
        "--vsl-pv:{pv};--vsl-pv-t:{pvt};--vsl-pv-m:{pvm};--vsl-gap:{gap}px;--vsl-peek:{peek}px;--vsl-r:{r}px;--vsl-h:{h}px;--vsl-h-m:{hm}px;--vsl-ratio:{ratio};--vsl-accent:{accent};--vsl-on-accent:{on_accent};--vsl-ov:{ov};--vsl-ovc:{ovc};--vsl-speed:{speed}ms;--vsl-delay:{delay}ms;--vsl-cw:{cw}px;--vsl-card:{cbg};--vsl-n:{count};--vsl-tick:{tick}s;--vsl-pc:{pc};--vsl-on-pc:{on_pc};--vsl-ps:{ps}px",
        gap = l.gap,
        peek = l.peek,
        r = l.radius,
        h = l.height_px,
        hm = l.height_px_m,
        ratio = l.ratio,
        ovc = colour(&st.overlay_color, "#0b0f19"),
        speed = m.speed,
        delay = m.delay,
        cw = st.content_width,
        cbg = colour(&st.card_bg, "#ffffff"),
        ps = st.panel_size,
        count = slides.len(),
        // A first guess for the ticker's lap; the runtime measures the real
        // width and sets it from the speed.
        tick = (slides.len() as i64 * 240 / m.ticker_speed.max(1)).max(8),
    );
    let runtime = serde_json::json!({
        "kind": kind,
        "effect": effect,
        "speed": m.speed,
        "autoplay": m.autoplay && kind != "ticker",
        "delay": m.delay,
        "pauseHover": m.pause_hover,
        "loop": m.looped,
        "drag": n.drag,
        "keyboard": n.keyboard,
        "wheel": n.wheel,
        "progress": n.progress && m.autoplay,
        "center": l.center || kind == "coverflow",
        "tickerSpeed": m.ticker_speed,
        "reverse": m.reverse,
    });

    let total = slides.len();
    let mut body = String::new();
    for (i, sl) in slides.iter().enumerate() {
        body.push_str(&slide_html(s, sl, i, total, card, false));
    }
    // The ticker runs a second copy behind the first, so the row never ends.
    if kind == "ticker" {
        for (i, sl) in slides.iter().enumerate() {
            body.push_str(&slide_html(s, sl, i, total, card, true));
        }
    }

    // Only of use while something plays by itself. The runtime hides it for
    // visitors who asked for less motion, who never see autoplay.
    let pause = if n.pause && m.autoplay && kind != "ticker" && total > 1 {
        r#"<button class="vsl-arrow vsl-pause" type="button" aria-pressed="false" aria-label="Pause the slides"><svg viewBox="0 0 24 24" aria-hidden="true"><path class="vsl-i-pause" d="M7 5h3.6v14H7zM13.4 5H17v14h-3.6z"/><path class="vsl-i-play" d="M8 5v14l11-7z"/></svg></button>"#
    } else {
        ""
    };
    let arrows_html = if arrows == "none" || total < 2 {
        if pause.is_empty() {
            String::new()
        } else {
            format!(r#"<div class="vsl-arrows">{pause}</div>"#)
        }
    } else {
        format!(
            r#"<div class="vsl-arrows"><button class="vsl-arrow vsl-prev" type="button" aria-label="Previous slide" aria-controls="{id}-track"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M15.4 7.4 14 6l-6 6 6 6 1.4-1.4L10.8 12z"/></svg></button><button class="vsl-arrow vsl-next" type="button" aria-label="Next slide" aria-controls="{id}-track"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M8.6 16.6 10 18l6-6-6-6-1.4 1.4 4.6 4.6z"/></svg></button>{pause}</div>"#,
            id = esc(opts.dom_id)
        )
    };
    let dots_html = if total < 2 {
        String::new()
    } else {
        match dots {
            "none" => String::new(),
            "fraction" => format!(
                r#"<div class="vsl-dots vsl-fraction" aria-hidden="true"><b class="vsl-now">1</b> / {total}</div>"#
            ),
            "thumbs" => {
                let thumbs: String = slides
                    .iter()
                    .enumerate()
                    .map(|(i, sl)| {
                        let pic = safe_media(&sl.image);
                        let inner = if !pic.is_empty() && !is_video(&pic) {
                            format!(r#"<img src="{}" alt="" loading="lazy" decoding="async">"#, esc(&pic))
                        } else {
                            format!(r#"<span style="{}"></span>"#, esc(&slide_bg(sl)))
                        };
                        format!(r#"<button class="vsl-dot vsl-thumb{on}" type="button" aria-label="Go to slide {n}" data-go="{i}">{inner}</button>"#, on = if i == 0 { " is-on" } else { "" }, n = i + 1)
                    })
                    .collect();
                format!(r#"<div class="vsl-dots vsl-thumbs">{thumbs}</div>"#)
            }
            _ => {
                let items: String = (0..total)
                    .map(|i| {
                        format!(
                            r#"<button class="vsl-dot{on}" type="button" aria-label="Go to slide {n}" data-go="{i}">{label}</button>"#,
                            on = if i == 0 { " is-on" } else { "" },
                            n = i + 1,
                            label = if dots == "numbers" { format!("{:02}", i + 1) } else { String::new() }
                        )
                    })
                    .collect();
                format!(r#"<div class="vsl-dots">{items}</div>"#)
            }
        }
    };
    let progress = if n.progress && m.autoplay && kind != "ticker" && total > 1 {
        r#"<div class="vsl-progress" aria-hidden="true"><i></i></div>"#
    } else {
        ""
    };
    let live = if kind == "ticker" {
        "off"
    } else if m.autoplay {
        "off"
    } else {
        "polite"
    };

    format!(
        r#"<div class="{classes}" id="{id}" role="region" aria-roledescription="carousel" aria-label="{label}" style="{style}" data-vsl="{rt}"><div class="vsl-viewport"><div class="vsl-track" id="{id}-track" aria-live="{live}">{body}</div></div>{arrows_html}{progress}{dots_html}</div>"#,
        classes = classes.join(" "),
        id = esc(opts.dom_id),
        label = esc(opts.label),
        style = esc(&style),
        rt = esc(&runtime.to_string()),
    )
}

/// The panel behind the words. Cards of a carousel have a card of their own.
fn panel_of(s: &Slider) -> &str {
    if matches!(s.kind.as_str(), "slider" | "gallery") {
        s.style.panel.as_str()
    } else {
        "none"
    }
}

/// Text colour on a panel: white as long as it is readable (3:1, the measure
/// for large text), because a panel is a strong colour and white is what
/// designers put on one; dark on the light ones.
fn on_panel(bg: &str) -> &'static str {
    let hex = bg.trim_start_matches('#');
    let full: String = if hex.len() == 3 { hex.chars().flat_map(|c| [c, c]).collect() } else { hex.to_string() };
    let ch = |i: usize| {
        let v = u8::from_str_radix(full.get(i..i + 2).unwrap_or("00"), 16).unwrap_or(0) as f64 / 255.0;
        if v <= 0.040_45 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    let lum = 0.2126 * ch(0) + 0.7152 * ch(2) + 0.0722 * ch(4);
    if 1.05 / (lum + 0.05) >= 3.0 {
        "#ffffff"
    } else {
        "#0b0f19"
    }
}

/// A speedometer: a disc, its scale over three quarters of the edge, a needle
/// that climbs when the slide arrives, and a line that runs round while
/// autoplay waits. Fixed markup: nothing typed by anybody goes into it.
const DIAL: &str = r#"<svg class="vsl-dial" viewBox="0 0 400 400" fill="none" aria-hidden="true"><circle class="vsl-dial-halo" cx="200" cy="200" r="198"/><circle class="vsl-dial-disc" cx="200" cy="200" r="174"/><path class="vsl-dial-ticks" pathLength="270.6" d="M88.28 311.72A158 158 0 1 1 310.55 312.89"/><path class="vsl-dial-marks" pathLength="270.6" d="M91.1 308.9A154 154 0 1 1 307.75 310.03"/><path class="vsl-dial-clock" pathLength="270" d="M102.42 297.58A138 138 0 1 1 297.58 297.58"/><path class="vsl-dial-needle" d="M200 68l6 27h-12z"/></svg>"#;

/// The background colour or gradient of a slide with no photo.
fn slide_bg(sl: &Slide) -> String {
    let a = colour(&sl.bg, "");
    let b = colour(&sl.bg2, "");
    match (a.is_empty(), b.is_empty()) {
        (false, false) => format!("background:linear-gradient(135deg,{a},{b})"),
        (false, true) => format!("background:{a}"),
        (true, false) => format!("background:{b}"),
        (true, true) => String::new(),
    }
}

fn slide_html(s: &Slider, sl: &Slide, i: usize, total: usize, card: &str, copy: bool) -> String {
    let st = &s.style;
    let image = safe_media(&sl.image);
    let video = safe_media(&sl.video);
    // A video in the photo field plays as one.
    let (image, video) = if video.is_empty() && is_video(&image) { (String::new(), image) } else { (image, video) };
    let first = i == 0 && !copy;
    let loading = if first { r#" fetchpriority="high""# } else { r#" loading="lazy""# };
    let alt = if copy || card == "logo" && sl.alt.is_empty() { String::new() } else { sl.alt.clone() };
    let mut media = String::new();
    if !video.is_empty() {
        let poster = if image.is_empty() { String::new() } else { format!(r#" poster="{}""#, esc(&image)) };
        media.push_str(&format!(
            r#"<video src="{}"{poster} muted loop playsinline autoplay preload="metadata" aria-hidden="true"></video>"#,
            esc(&video)
        ));
    } else if !image.is_empty() {
        media.push_str(&format!(r#"<img src="{}" alt="{}" decoding="async"{loading}>"#, esc(&image), esc(&alt)));
    }
    let bg = slide_bg(sl);
    let has_media = !media.is_empty();
    let media_html = if has_media || !bg.is_empty() {
        format!(
            r#"<div class="vsl-media{}"{}>{media}</div>"#,
            if sl.focus.is_empty() { String::new() } else { format!(" vsl-see-{}", sl.focus) },
            if bg.is_empty() { String::new() } else { format!(r#" style="{}""#, esc(&bg)) }
        )
    } else {
        String::new()
    };

    let position = if sl.position.is_empty() { st.position.as_str() } else { sl.position.as_str() };
    let align = if sl.align.is_empty() { st.align.as_str() } else { sl.align.as_str() };
    let tone = if sl.tone.is_empty() { String::new() } else { format!(" vsl-t-{}", sl.tone) };
    let target = if sl.new_tab { r#" target="_blank" rel="noopener""# } else { "" };

    let mut layers: Vec<String> = Vec::new();
    if !sl.eyebrow.is_empty() {
        layers.push(format!(r#"<p class="vsl-eyebrow">{}</p>"#, esc(&sl.eyebrow)));
    }
    if !sl.heading.is_empty() {
        let tag = if card == "overlay" && i == 0 && !copy { "h2" } else { "h3" };
        layers.push(format!(r#"<{tag} class="vsl-heading">{}</{tag}>"#, accent_heading(&sl.heading)));
    }
    if !sl.figure.is_empty() {
        let note =
            if sl.figure_note.is_empty() { String::new() } else { format!(r#"<span>{}</span>"#, esc(&sl.figure_note)) };
        layers.push(format!(r#"<p class="vsl-figure"><b>{}</b>{note}</p>"#, esc(&sl.figure)));
    }
    if !sl.text.is_empty() {
        let text: String = sl
            .text
            .split("\n\n")
            .map(|p| esc(p.trim()).replace('\n', "<br>"))
            .filter(|p| !p.is_empty())
            .map(|p| format!("<span>{p}</span>"))
            .collect();
        layers.push(format!(r#"<p class="vsl-text">{text}</p>"#));
    }
    let url = safe_link(&sl.url);
    let url2 = safe_link(&sl.url2);
    let mut btns = String::new();
    if !sl.button.is_empty() && !url.is_empty() {
        btns.push_str(&format!(r#"<a class="vsl-btn" href="{}"{target}>{}</a>"#, esc(&url), esc(&sl.button)));
    }
    let picture2 = safe_media(&sl.picture2);
    let mut tag = String::new();
    if !sl.button2.is_empty() && !url2.is_empty() && !picture2.is_empty() && card == "overlay" {
        tag = format!(
            r#"<a class="vsl-tag" href="{}"{target}><img src="{}" alt="" loading="lazy" decoding="async"><span>{}</span><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 12h13M12.500 6l6 6-6 6"/></svg></a>"#,
            esc(&url2),
            esc(&picture2),
            esc(&sl.button2)
        );
    } else if !sl.button2.is_empty() && !url2.is_empty() {
        btns.push_str(&format!(
            r#"<a class="vsl-btn vsl-btn2" href="{}"{target}>{}</a>"#,
            esc(&url2),
            esc(&sl.button2)
        ));
    }
    if card == "overlay" && has_media {
        for p in pins(&sl.pins) {
            // sliders.js moves each to the same spot when the photo is cut
            tag.push_str(&format!(
                r#"<a class="vsl-pin" href="{url}"{target} data-x="{x}" data-y="{y}" style="left:{x}%;top:{y}%"><span>{label}</span></a>"#,
                url = esc(&p.url),
                x = p.x,
                y = p.y,
                label = esc(&p.label)
            ));
        }
    }
    if !btns.is_empty() {
        layers.push(format!(r#"<div class="vsl-btns">{btns}</div>"#));
    }
    let layers: String = layers
        .into_iter()
        .enumerate()
        .map(|(k, html)| {
            // Each layer is wrapped so it animates in on its own beat.
            format!(r#"<div class="vsl-l" style="--d:{}ms">{html}</div>"#, 120 + k * 110)
        })
        .collect();
    let body = if layers.is_empty() {
        String::new()
    } else {
        format!(
            r#"<div class="vsl-body vsl-p-{position} vsl-al-{align}{tone}"><div class="vsl-inner vsl-an-{anim}">{dial}{layers}</div></div>"#,
            anim = sl.anim,
            dial = if panel_of(s) == "dial" { DIAL } else { "" },
        )
    };
    let link = safe_link(&sl.link);
    let cover = if link.is_empty() || copy {
        String::new()
    } else {
        let label = if sl.heading.is_empty() { sl.alt.as_str() } else { sl.heading.as_str() };
        format!(
            r#"<a class="vsl-cover" href="{}"{target} aria-label="{}"></a>"#,
            esc(&link),
            esc(&label.replace('|', ""))
        )
    };
    let hidden = if copy { r#" aria-hidden="true""# } else { "" };
    format!(
        r#"<div class="vsl-slide{active}{media_cls}" role="group" aria-roledescription="slide" aria-label="{n} of {total}" data-i="{i}"{hidden}>{media_html}<div class="vsl-shade"></div>{body}{cover}{tag}</div>"#,
        active = if first { " is-active" } else { "" },
        media_cls = if has_media { " vsl-has-media" } else { "" },
        n = i + 1,
    )
}

// ---------------------------------------------------------------------------
// templates
// ---------------------------------------------------------------------------

const PHOTOS: &[&str] = &[
    "https://images.unsplash.com/photo-1470246973918-29a93221c455?w=1800&q=80&auto=format&fit=crop",
    "https://images.unsplash.com/photo-1504280390367-361c6d9f38f4?w=1800&q=80&auto=format&fit=crop",
    "https://images.unsplash.com/photo-1449844908441-8829872d2607?w=1800&q=80&auto=format&fit=crop",
    "https://images.unsplash.com/photo-1502672260266-1c1ef2d93688?w=1800&q=80&auto=format&fit=crop",
    "https://images.unsplash.com/photo-1512917774080-9991f1c4c750?w=1800&q=80&auto=format&fit=crop",
    "https://images.unsplash.com/photo-1526491109672-74740652b963?w=1800&q=80&auto=format&fit=crop",
    "https://images.unsplash.com/photo-1513506003901-1e6a229e2d15?w=1800&q=80&auto=format&fit=crop",
];

fn photo(i: usize) -> String {
    PHOTOS[i % PHOTOS.len()].to_string()
}

fn slide(id: &str, image: String, eyebrow: &str, heading: &str, text: &str, button: &str, url: &str) -> Slide {
    Slide {
        id: id.into(),
        image,
        eyebrow: eyebrow.into(),
        heading: heading.into(),
        text: text.into(),
        button: button.into(),
        url: url.into(),
        anim: "fade-up".into(),
        ..Default::default()
    }
}

/// A starting point on the "New slider" screen: `(key, name, what it is, document)`.
pub struct Template {
    pub key: &'static str,
    pub name: &'static str,
    pub about: &'static str,
    pub slider: Slider,
}

/// The templates offered when creating a slider. Every one is a normal
/// document that can be changed in every respect after it is made.
pub fn templates() -> Vec<Template> {
    let mut out = Vec::new();

    let mut hero = Slider::default();
    hero.slides = vec![
        Slide {
            button2: "See how it works".into(),
            url2: "#".into(),
            ..slide(
                "a",
                photo(0),
                "New season",
                "Made for the |long way round",
                "Gear tested on the trails it was designed for — and guaranteed for as long as you own it.",
                "Shop the collection",
                "/",
            )
        },
        slide(
            "b",
            photo(1),
            "Field notes",
            "Nights under |open sky",
            "Our guide to the quietest campsites, written by the people who sleep there.",
            "Read the guide",
            "/",
        ),
        slide(
            "c",
            photo(5),
            "Since 2009",
            "Small team, |big outdoors",
            "Twelve people, one workshop and a habit of fixing things instead of replacing them.",
            "Our story",
            "/about/",
        ),
    ];
    hero.nav.progress = true;
    out.push(Template {
        key: "hero",
        name: "Hero slider",
        about: "Full-width photos with a headline, text and two buttons. Slides across.",
        slider: hero,
    });

    let mut fade = Slider::default();
    fade.motion.effect = "fade".into();
    fade.motion.ken_burns = true;
    fade.motion.speed = 1200;
    fade.layout.height = "screen".into();
    fade.style.position = "center".into();
    fade.style.align = "center".into();
    fade.style.overlay_kind = "radial".into();
    fade.style.overlay = 45;
    fade.style.size = "xl".into();
    fade.style.font = "serif".into();
    fade.nav.dots = "lines".into();
    fade.nav.arrows = "minimal".into();
    fade.slides = vec![
        slide("a", photo(2), "Coastal homes", "Light, |space, quiet", "", "View the house", "/"),
        slide("b", photo(3), "Interiors", "Rooms that |breathe", "", "See the rooms", "/"),
        slide("c", photo(4), "Architecture", "Built around |the view", "", "Book a visit", "/contact/"),
    ];
    out.push(Template {
        key: "cinematic",
        name: "Cinematic fade",
        about: "Full-screen photos that dissolve into each other with a slow Ken Burns zoom.",
        slider: fade,
    });

    let mut offers = Slider::default();
    offers.motion.effect = "fade".into();
    offers.motion.pause_hover = false;
    offers.layout.height = "fixed".into();
    offers.layout.height_px = 660;
    offers.layout.height_px_m = 720;
    offers.nav.arrows = "square".into();
    offers.nav.arrows_pos = "corner".into();
    offers.nav.dots = "none".into();
    offers.nav.pause = true;
    offers.style.position = "center-right".into();
    offers.style.align = "center".into();
    offers.style.panel = "dial".into();
    offers.style.panel_color = SITE.into();
    offers.style.overlay = 0;
    offers.slides = [
        (
            "a",
            1,
            "Weekend offer",
            "Camping set for two",
            "$129",
            "a weekend",
            "Pick up on Friday, bring it back on Monday.",
        ),
        ("b", 2, "New this month", "House on the coast", "$2,150", "a month", "Three bedrooms, available from May."),
    ]
    .into_iter()
    .map(|(id, pic, eyebrow, heading, figure, note, text)| Slide {
        figure: figure.into(),
        figure_note: note.into(),
        ..slide(id, photo(pic), eyebrow, heading, text, "See the offer", "/")
    })
    .collect();
    out.push(Template {
        key: "offers",
        name: "Offer dial",
        about: "A photo with a large price in a speedometer whose needle climbs as the slide arrives.",
        slider: offers,
    });

    let mut cards = Slider::default();
    cards.kind = "carousel".into();
    cards.style.card = "card".into();
    cards.style.tone = "dark".into();
    cards.style.size = "s".into();
    cards.style.shadow = true;
    cards.layout.radius = 18;
    cards.layout.ratio = "4/3".into();
    cards.layout.width = "wide".into();
    cards.layout.peek = 60;
    cards.motion.autoplay = false;
    cards.nav.arrows_pos = "bottom".into();
    cards.nav.dots = "none".into();
    cards.nav.arrows = "square".into();
    cards.slides = (0..6)
        .map(|i| {
            let titles = ["Lakeside cabin", "Desert camp", "Hill house", "City loft", "Garden villa", "Forest retreat"];
            Slide {
                link: "/".into(),
                ..slide(
                    &format!("c{i}"),
                    photo(i),
                    "From £120 a night",
                    titles[i],
                    "Sleeps four · Wood stove · Ten minutes to the water.",
                    "",
                    "",
                )
            }
        })
        .collect();
    out.push(Template {
        key: "cards",
        name: "Card carousel",
        about: "Three cards in view with the next one peeking in. For products, stays, articles.",
        slider: cards,
    });

    let mut quotes = Slider::default();
    quotes.kind = "carousel".into();
    quotes.style.card = "quote".into();
    quotes.style.tone = "dark".into();
    quotes.style.size = "m".into();
    quotes.style.align = "left".into();
    quotes.style.card_bg = "#f6f3ee".into();
    quotes.layout.per_view = 2;
    quotes.layout.per_view_t = 1;
    quotes.layout.radius = 22;
    quotes.layout.width = "wide".into();
    quotes.motion.delay = 7000;
    quotes.nav.arrows = "none".into();
    quotes.nav.dots = "lines".into();
    let people = [
        ("Maya Ortiz", "Founder, Little Fern", "“They rebuilt our shop in three weeks and sales went up by a third. I keep recommending them to everyone.”"),
        ("Tom Becker", "Head of growth, Northwind", "“The clearest team we have worked with. Every question had an answer before we thought to ask it.”"),
        ("Aisha Khan", "Editor, The Weekly", "“Our newsletter finally looks like us. Readers noticed in the first week.”"),
        ("Leo Martin", "Owner, Martin & Sons", "“Fair price, on time, and they picked up the phone. That is the whole review.”"),
    ];
    quotes.slides = people
        .iter()
        .enumerate()
        .map(|(i, (name, role, text))| Slide {
            id: format!("q{i}"),
            eyebrow: (*role).into(),
            heading: (*name).into(),
            text: (*text).into(),
            alt: (*name).into(),
            image: photo(i + 2),
            anim: "fade-up".into(),
            ..Default::default()
        })
        .collect();
    out.push(Template {
        key: "testimonials",
        name: "Testimonials",
        about: "Quotes from customers, two at a time, with their name and stars.",
        slider: quotes,
    });

    let mut ticker = Slider::default();
    ticker.kind = "ticker".into();
    ticker.style.card = "logo".into();
    ticker.style.tone = "dark".into();
    ticker.layout.per_view = 6;
    ticker.layout.per_view_t = 4;
    ticker.layout.per_view_m = 3;
    ticker.layout.gap = 48;
    ticker.layout.height = "auto".into();
    ticker.motion.ticker_speed = 50;
    let brands = [
        ("Northwind", "#2b5876", "#4e4376"),
        ("Little Fern", "#11998e", "#38ef7d"),
        ("Halcyon", "#ee9ca7", "#ffdde1"),
        ("Orbit", "#141e30", "#243b55"),
        ("Juniper", "#56ab2f", "#a8e063"),
        ("Copperline", "#b06ab3", "#4568dc"),
        ("Meridian", "#e65c00", "#f9d423"),
    ];
    ticker.slides = brands
        .iter()
        .enumerate()
        .map(|(i, (name, a, b))| Slide {
            id: format!("l{i}"),
            heading: (*name).into(),
            bg: (*a).into(),
            bg2: (*b).into(),
            anim: "none".into(),
            ..Default::default()
        })
        .collect();
    out.push(Template {
        key: "logos",
        name: "Logo ticker",
        about: "A row of logos that scrolls on its own and pauses under the pointer.",
        slider: ticker,
    });

    let mut gallery = Slider::default();
    gallery.kind = "gallery".into();
    gallery.layout.ratio = "16/9".into();
    gallery.layout.width = "wide".into();
    gallery.layout.radius = 14;
    gallery.motion.autoplay = false;
    gallery.motion.effect = "fade".into();
    gallery.style.overlay = 0;
    gallery.slides = (0..6)
        .map(|i| Slide {
            id: format!("g{i}"),
            image: photo(i),
            alt: format!("Photo {}", i + 1),
            anim: "none".into(),
            ..Default::default()
        })
        .collect();
    out.push(Template {
        key: "gallery",
        name: "Photo gallery",
        about: "A large photo with a strip of thumbnails to jump between them.",
        slider: gallery,
    });

    let mut flow = Slider::default();
    flow.kind = "coverflow".into();
    flow.layout.ratio = "3/4".into();
    flow.layout.radius = 16;
    flow.layout.width = "wide".into();
    flow.style.size = "s".into();
    flow.style.position = "bottom-left".into();
    flow.motion.delay = 4000;
    flow.nav.dots = "dots".into();
    flow.slides = (0..7)
        .map(|i| {
            slide(
                &format!("f{i}"),
                photo(i),
                "",
                ["Dawn", "Drift", "Ember", "Field", "Grove", "Harbour", "Isle"][i],
                "",
                "",
                "",
            )
        })
        .collect();
    out.push(Template {
        key: "coverflow",
        name: "3D coverflow",
        about: "The middle slide faces you while the rest turn away. Striking for portfolios.",
        slider: flow,
    });

    let mut posts = Slider::default();
    posts.source.kind = "posts".into();
    posts.layout.ratio = "21/9".into();
    posts.nav.dots = "numbers".into();
    posts.style.position = "bottom-left".into();
    out.push(Template {
        key: "posts",
        name: "Latest posts",
        about: "Your newest posts as slides, kept up to date as you publish. No slides to add.",
        slider: posts,
    });

    let mut stack = Slider::default();
    stack.motion.effect = "stack".into();
    stack.layout.width = "content".into();
    stack.layout.ratio = "4/5".into();
    stack.layout.radius = 24;
    stack.style.size = "m".into();
    stack.style.position = "bottom-left".into();
    stack.style.shadow = true;
    stack.nav.dots = "fraction".into();
    stack.slides = (0..5)
        .map(|i| {
            slide(
                &format!("k{i}"),
                photo(i + 1),
                "Story",
                ["The quiet hour", "Salt and cedar", "Low tide", "First frost", "Back roads"][i],
                "",
                "Read",
                "/",
            )
        })
        .collect();
    out.push(Template {
        key: "stack",
        name: "Card stack",
        about: "Slides piled like cards; swiping sends the top one away.",
        slider: stack,
    });

    out.push(Template {
        key: "blank",
        name: "Blank",
        about: "An empty slider with the default settings.",
        slider: Slider {
            slides: vec![slide(
                "a",
                String::new(),
                "",
                "Your first slide",
                "Add a photo, a headline and a button.",
                "",
                "",
            )],
            ..Slider::default()
        },
    });
    for t in out.iter_mut() {
        t.slider = normalise(t.slider.clone());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts() -> RenderOpts<'static> {
        RenderOpts { dom_id: "vsl-1", label: "Test" }
    }

    #[test]
    fn a_javascript_link_does_not_survive_a_save() {
        let s = Slider {
            slides: vec![Slide {
                url: "javascript:alert(1)".into(),
                link: " JAVASCRIPT:alert(1)".into(),
                url2: "//evil.example/".into(),
                image: "data:image/png;base64,xx".into(),
                ..Default::default()
            }],
            ..Default::default()
        };
        let n = normalise(s);
        assert_eq!(n.slides[0].url, "");
        assert_eq!(n.slides[0].link, "");
        assert_eq!(n.slides[0].url2, "");
        assert_eq!(n.slides[0].image, "");
    }

    #[test]
    fn good_links_are_kept() {
        for ok in ["https://a.example/x?y=1", "/about/", "#top", "mailto:a@b.c", "tel:+4412"] {
            assert_eq!(safe_link(ok), ok);
        }
        assert_eq!(safe_link("/a\"onmouseover=x"), "");
        assert_eq!(safe_media("#top"), "");
    }

    #[test]
    fn unknown_settings_fall_back_to_the_defaults() {
        let raw = r##"{"kind":"wobble","layout":{"per_view":99,"gap":-5,"ratio":"7/1"},"style":{"accent":"red;}","overlay":400},"motion":{"effect":"explode","speed":1}}"##;
        let s = parse(raw);
        assert_eq!(s.kind, "slider");
        assert_eq!(s.layout.per_view, 8);
        assert_eq!(s.layout.gap, 0);
        assert_eq!(s.layout.ratio, "16/9");
        assert_eq!(s.style.accent, Slider::default().style.accent);
        assert_eq!(s.style.overlay, 90);
        assert_eq!(s.motion.effect, "slide");
        assert_eq!(s.motion.speed, 150);
    }

    #[test]
    fn a_broken_document_reads_as_an_empty_slider() {
        assert_eq!(parse("{not json"), Slider::default());
    }

    #[test]
    fn hostile_text_comes_back_escaped() {
        let s = Slider {
            slides: vec![Slide {
                heading: "<script>x</script>|<b>".into(),
                text: "\"><img src=x onerror=1>".into(),
                ..Default::default()
            }],
            ..Default::default()
        };
        let html = render(&normalise(s.clone()), &normalise(s).slides, &opts());
        assert!(!html.contains("<script>"));
        assert!(!html.contains("<img src=x"));
        assert!(html.contains("&lt;script&gt;x&lt;/script&gt;<em>&lt;b&gt;</em>"));
    }

    #[test]
    fn button_text_reads_on_its_accent() {
        assert_eq!(on_colour("#ffb547"), "#0b0f19");
        assert_eq!(on_colour("#1d4ed8"), "#ffffff");
        assert_eq!(on_colour("#fff"), "#0b0f19");
    }

    #[test]
    fn the_accent_and_the_panel_can_be_the_sites() {
        let mut s = parse(
            r##"{"style":{"accent":" Site ","panel":"circle","panel_color":"site"},"slides":[{"heading":"A"}]}"##,
        );
        assert_eq!((s.style.accent.as_str(), s.style.panel_color.as_str()), (SITE, SITE));
        let html = render(&s, &s.slides, &opts());
        assert!(html.contains("vsl-site"));
        assert!(html.contains("--vsl-accent:var(--ghost-accent-color,#1f4e79);--vsl-on-accent:oklch(from var(--ghost"));
        assert!(html.contains("--vsl-pc:var(--ghost-accent-color,#1f4e79);--vsl-on-pc:oklch(from var(--ghost"));
        // A colour of its own stays as it is.
        s.style.accent = "#ffb547".into();
        let html = render(&s, &s.slides, &opts());
        assert!(html.contains("--vsl-accent:#ffb547;--vsl-on-accent:#0b0f19") && !html.contains("vsl-site"));
    }

    /// Sliders saved before panels, figures and the pause button existed look
    /// exactly as they did.
    #[test]
    fn an_older_document_gets_no_panel_figure_or_pause_button() {
        let s = parse(r##"{"kind":"slider","slides":[{"heading":"A"},{"heading":"B"}]}"##);
        let html = render(&s, &s.slides, &opts());
        for new in ["vsl-paneled", "vsl-dial", "vsl-figure", "vsl-pause"] {
            assert!(!html.contains(new), "{new}");
        }
    }

    #[test]
    fn a_second_button_with_a_picture_stands_in_the_corner() {
        let mut s = Slider::default();
        let slide = |picture: &str| Slide {
            heading: "A".into(),
            button2: "Cloud <Cream>".into(),
            url2: "/shop/".into(),
            picture2: picture.into(),
            ..Default::default()
        };
        s.slides = vec![slide("/cream.webp"), slide(""), slide("javascript:alert(1)")];
        let s = normalise(s);
        let html = render(&s, &s.slides, &opts());
        assert_eq!(html.matches("class=\"vsl-tag\"").count(), 1);
        assert!(html.contains(
            "<img src=\"/cream.webp\" alt=\"\" loading=\"lazy\" decoding=\"async\"><span>Cloud &lt;Cream&gt;</span>"
        ));
        assert_eq!(html.matches("vsl-btn2").count(), 2, "without a picture it is a button as before");
        assert!(!html.contains("javascript:"));
    }

    #[test]
    fn products_in_a_photo_are_pins() {
        let text = "44% 24% | Linen <shirt> | /shop/products/shirt/\n10,20|Skirt|/skirt/\nno point | A | /a/\n120% 5% | B | /b/\n5% 5% | C | javascript:alert(1)";
        let list = pins(text);
        assert_eq!(list.len(), 2);
        assert_eq!((list[1].x, list[1].y, list[1].url.as_str()), (10.0, 20.0, "/skirt/"));
        let mut s = Slider::default();
        s.slides = vec![
            Slide { image: "/a.jpg".into(), pins: text.into(), ..Default::default() },
            Slide { heading: "No photo".into(), pins: text.into(), ..Default::default() },
        ];
        let s = normalise(s);
        assert_eq!(normalise(s.clone()).slides[0].pins, s.slides[0].pins, "saving twice changes nothing");
        let html = render(&s, &s.slides, &opts());
        assert_eq!(html.matches("class=\"vsl-pin\"").count(), 2);
        assert!(html.contains("style=\"left:44%;top:24%\"><span>Linen &lt;shirt&gt;</span>"));
        assert!(!html.contains("javascript:"));
    }

    #[test]
    fn a_slide_keeps_a_side_of_its_photo() {
        let mut s = Slider::default();
        let slide = |focus: &str| Slide { image: "/a.jpg".into(), focus: focus.into(), ..Default::default() };
        s.slides = vec![slide("left"), slide(""), slide("\"><b>")];
        let s = normalise(s);
        let html = render(&s, &s.slides, &opts());
        assert_eq!(html.matches("vsl-media vsl-see-left").count(), 1);
        assert_eq!(html.matches("vsl-see-").count(), 1);
        assert_eq!(html.matches("class=\"vsl-media\"").count(), 2);
    }

    #[test]
    fn a_dial_shows_its_figure_and_can_be_paused() {
        let mut s = Slider::default();
        s.style.panel = "dial".into();
        s.style.panel_color = "#c2540a".into();
        s.nav.pause = true;
        s.slides = vec![
            Slide { figure: "$2,283".into(), figure_note: "a <month>".into(), ..Default::default() },
            Slide { figure: "$1,065".into(), ..Default::default() },
        ];
        let s = normalise(s);
        let html = render(&s, &s.slides, &opts());
        assert!(html.contains("vsl-paneled vsl-b-dial"));
        assert_eq!(html.matches("<svg class=\"vsl-dial\"").count(), 2);
        assert!(html.contains("<b>$2,283</b><span>a &lt;month&gt;</span>"));
        assert!(html.contains("--vsl-pc:#c2540a;--vsl-on-pc:#ffffff"));
        assert!(html.contains("vsl-pause"));
        // Nothing plays by itself: nothing to pause.
        let mut still = s.clone();
        still.motion.autoplay = false;
        assert!(!render(&still, &still.slides, &opts()).contains("vsl-pause"));
        // A carousel's cards have a card of their own.
        let mut cards = s;
        cards.kind = "carousel".into();
        assert!(!render(&cards, &cards.slides, &opts()).contains("vsl-dial"));
    }

    #[test]
    fn text_on_a_panel_is_readable() {
        for (bg, on) in [("#c2540a", "#ffffff"), ("#0b0f19", "#ffffff"), ("#f7b733", "#0b0f19"), ("#fff", "#0b0f19")] {
            assert_eq!(on_panel(bg), on, "{bg}");
        }
    }

    #[test]
    fn the_accent_marker_becomes_emphasis() {
        assert_eq!(accent_heading("Built to |last"), "Built to <em>last</em>");
    }

    #[test]
    fn no_slides_render_nothing_and_hidden_ones_are_skipped() {
        let s = Slider::default();
        assert_eq!(render(&s, &[], &opts()), "");
        let hidden = vec![Slide { hidden: true, heading: "x".into(), ..Default::default() }];
        assert_eq!(render(&s, &hidden, &opts()), "");
    }

    #[test]
    fn a_ticker_runs_a_hidden_second_copy() {
        let mut s = Slider::default();
        s.kind = "ticker".into();
        s.slides = vec![
            Slide { heading: "A".into(), ..Default::default() },
            Slide { heading: "B".into(), ..Default::default() },
        ];
        let html = render(&s, &s.slides, &opts());
        assert_eq!(html.matches("class=\"vsl-slide").count(), 4);
        assert!(html.matches("aria-hidden=\"true\" ").count() + html.matches("aria-hidden=\"true\">").count() >= 2);
        assert!(!html.contains("vsl-arrow"));
    }

    #[test]
    fn the_placeholder_only_accepts_a_handle() {
        assert!(placeholder("spring-sale").is_some());
        assert!(placeholder("\"><x").is_none());
        assert!(placeholder("").is_none());
    }

    #[test]
    fn every_template_is_already_normal() {
        for t in templates() {
            assert_eq!(normalise(t.slider.clone()), t.slider, "{}", t.key);
        }
    }

    #[test]
    fn slugs_are_url_safe() {
        assert_eq!(slugify("  Spring Sale — Hero!! "), "spring-sale-hero");
        assert_eq!(slugify("***"), "slider");
        assert!(is_handle(&slugify("Ünïcode name 2")));
    }

    #[test]
    fn duplicate_slide_ids_are_made_unique() {
        let s = Slider {
            slides: vec![
                Slide { id: "a".into(), ..Default::default() },
                Slide { id: "a".into(), ..Default::default() },
            ],
            ..Default::default()
        };
        let n = normalise(s);
        assert_ne!(n.slides[0].id, n.slides[1].id);
    }
}
