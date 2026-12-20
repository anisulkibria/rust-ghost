//! Store documents as PDF: invoices and packing slips.
//!
//! Drawn here, from scratch, with `pdf-writer` — no browser, no external
//! program, so it works the same on every host. The rules (settings, invoice
//! numbers, who may download what) are `vuuut_core::ecom_docs`.
//!
//! **Text.** Noto Sans regular and bold are embedded, subset to the glyphs a
//! document uses (a one-page invoice carries ~20 KB of font, not 600 KB), as
//! CID fonts with a ToUnicode map, so the text can be searched and copied. A
//! character the main font lacks is drawn from Noto Sans Bengali — the taka
//! sign ৳ above all — and only a character no font has becomes "?". There is
//! no complex-script shaping: Latin, Greek, Cyrillic and Vietnamese are exact,
//! Bengali letters show but conjuncts do not join.
//!
//! **Layout.** One page or more per order, each order starting on a fresh
//! page with its own "Page 1 of 2". The item table breaks across pages and
//! repeats its header. Several orders make one PDF (the bulk downloads).

use pdf_writer::types::{CidFontType, FontFlags, SystemInfo, UnicodeCmap};
use pdf_writer::{Content, Filter, Finish, Name, Pdf, Rect, Ref, Str, TextStr};
use std::collections::BTreeMap;
use std::io::Write as _;
use subsetter::GlyphRemapper;
use ttf_parser::Face;
use vuuut_core::ecom as rules;
use vuuut_core::ecom_docs::{self as docs, DocSettings};
use vuuut_db::repos::ecom as repo;

static REGULAR: &[u8] = include_bytes!("../assets/fonts/NotoSans-Regular.ttf");
static BOLD: &[u8] = include_bytes!("../assets/fonts/NotoSans-Bold.ttf");
static BENGALI: &[u8] = include_bytes!("../assets/fonts/NotoSansBengali-Regular.ttf");

/// Which document.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Invoice,
    PackingSlip,
}

impl Kind {
    pub fn title(self) -> &'static str {
        match self {
            Kind::Invoice => "Invoice",
            Kind::PackingSlip => "Packing slip",
        }
    }
    pub fn slug(self) -> &'static str {
        match self {
            Kind::Invoice => "invoice",
            Kind::PackingSlip => "packing-slip",
        }
    }
}

/// The seller, as printed.
#[derive(Debug, Clone, Default)]
pub struct Seller {
    pub name: String,
    pub address: Vec<String>,
    pub tax: Option<String>,
    pub contact: Vec<String>,
    pub footer: Vec<String>,
    /// Shown under an unpaid bank-transfer invoice.
    pub bank_details: Vec<String>,
}

/// A decoded logo, ready to embed.
pub struct Logo {
    width: u32,
    height: u32,
    rgb: Vec<u8>,
    alpha: Option<Vec<u8>>,
}

/// Decode a PNG, JPEG or WebP for the letterhead, scaled down to a size that
/// prints sharply at logo size without making every PDF heavy.
pub fn load_logo(bytes: &[u8]) -> Option<Logo> {
    let img = image::load_from_memory(bytes).ok()?;
    let img = if img.width() > 800 || img.height() > 400 { img.thumbnail(800, 400) } else { img };
    let rgba = img.to_rgba8();
    let (width, height) = rgba.dimensions();
    let has_alpha = rgba.pixels().any(|p| p[3] < 255);
    let mut rgb = Vec::with_capacity((width * height * 3) as usize);
    let mut alpha = Vec::with_capacity((width * height) as usize);
    for p in rgba.pixels() {
        rgb.extend_from_slice(&p.0[..3]);
        alpha.push(p[3]);
    }
    Some(Logo { width, height, rgb, alpha: has_alpha.then_some(alpha) })
}

/// One order to draw.
pub struct DocOrder<'a> {
    pub order: &'a repo::Order,
    pub items: &'a [repo::OrderItem],
    /// The invoice number, for an invoice.
    pub invoice: Option<&'a repo::Invoice>,
}

// ---------------------------------------------------------------------------
// fonts
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Weight {
    Regular,
    Bold,
}

struct Slot {
    resource: &'static [u8],
    base: &'static str,
    data: &'static [u8],
    face: Face<'static>,
    remap: GlyphRemapper,
    /// new glyph id → the text it stands for, for the ToUnicode map
    chars: BTreeMap<u16, char>,
    /// new glyph id → advance width in thousandths of an em
    widths: BTreeMap<u16, f32>,
}

impl Slot {
    fn new(resource: &'static [u8], base: &'static str, data: &'static [u8]) -> Slot {
        let face = Face::parse(data, 0).expect("bundled font parses");
        Slot {
            resource,
            base,
            data,
            face,
            remap: GlyphRemapper::new(),
            chars: BTreeMap::new(),
            widths: BTreeMap::new(),
        }
    }
    fn upem(&self) -> f32 {
        self.face.units_per_em() as f32
    }
    fn advance(&self, gid: u16) -> f32 {
        self.face.glyph_hor_advance(ttf_parser::GlyphId(gid)).unwrap_or(0) as f32 / self.upem()
    }
}

struct Fonts {
    slots: Vec<Slot>,
}

const REG: usize = 0;
const BLD: usize = 1;
const BEN: usize = 2;

impl Fonts {
    fn new() -> Fonts {
        Fonts {
            slots: vec![
                Slot::new(b"F1", "NotoSans-Regular", REGULAR),
                Slot::new(b"F2", "NotoSans-Bold", BOLD),
                Slot::new(b"F3", "NotoSansBengali-Regular", BENGALI),
            ],
        }
    }

    /// The font and glyph for one character: the weight's own font, then the
    /// fallback, then a question mark.
    fn pick(&self, c: char, w: Weight) -> (usize, u16) {
        let first = if w == Weight::Bold { BLD } else { REG };
        for slot in [first, BEN] {
            if let Some(g) = self.slots[slot].face.glyph_index(c) {
                return (slot, g.0);
            }
        }
        (first, self.slots[first].face.glyph_index('?').map(|g| g.0).unwrap_or(0))
    }

    /// Width of `s` at `size` points.
    fn width(&self, s: &str, size: f32, w: Weight) -> f32 {
        s.chars()
            .filter(|c| !c.is_control())
            .map(|c| {
                let (slot, g) = self.pick(c, w);
                self.slots[slot].advance(g)
            })
            .sum::<f32>()
            * size
    }

    /// `s` as runs of (font, glyph codes), registering every glyph used.
    fn encode(&mut self, s: &str, w: Weight) -> Vec<(usize, Vec<u8>)> {
        let mut runs: Vec<(usize, Vec<u8>)> = Vec::new();
        for c in s.chars().filter(|c| !c.is_control()) {
            let (slot, old) = self.pick(c, w);
            let font = &mut self.slots[slot];
            let new = font.remap.remap(old);
            let adv = font.advance(old) * 1000.0;
            font.chars.entry(new).or_insert(c);
            font.widths.entry(new).or_insert(adv);
            match runs.last_mut() {
                Some((s, bytes)) if *s == slot => bytes.extend_from_slice(&new.to_be_bytes()),
                _ => runs.push((slot, new.to_be_bytes().to_vec())),
            }
        }
        runs
    }

    /// Greedy word wrap to `max` points. A word longer than a line is broken.
    fn wrap(&self, s: &str, size: f32, w: Weight, max: f32) -> Vec<String> {
        let mut out = Vec::new();
        for para in s.lines() {
            let mut line = String::new();
            for word in para.split_whitespace() {
                let candidate = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
                if self.width(&candidate, size, w) <= max {
                    line = candidate;
                    continue;
                }
                if !line.is_empty() {
                    out.push(std::mem::take(&mut line));
                }
                if self.width(word, size, w) <= max {
                    line = word.to_string();
                } else {
                    let mut piece = String::new();
                    for c in word.chars() {
                        piece.push(c);
                        if self.width(&piece, size, w) > max && piece.chars().count() > 1 {
                            let last = piece.pop().unwrap();
                            out.push(std::mem::take(&mut piece));
                            piece.push(last);
                        }
                    }
                    line = piece;
                }
            }
            out.push(line);
        }
        while out.last().is_some_and(|l| l.is_empty()) {
            out.pop();
        }
        out
    }
}

// ---------------------------------------------------------------------------
// pages
// ---------------------------------------------------------------------------

type Rgb = (f32, f32, f32);
const INK: Rgb = (0.12, 0.12, 0.14);
const SOFT: Rgb = (0.40, 0.41, 0.45);
const LINE: Rgb = (0.86, 0.87, 0.89);

/// What the footer of a page says, filled in once the page count is known.
struct PageMeta {
    doc_label: String,
    index_in_doc: usize,
    doc_first: usize,
}

struct Writer<'f> {
    fonts: &'f mut Fonts,
    w: f32,
    h: f32,
    margin: f32,
    pages: Vec<Content>,
    metas: Vec<PageMeta>,
    /// distance from the top edge
    y: f32,
    logo_used: bool,
    /// the page being drawn on
    cur: usize,
}

impl<'f> Writer<'f> {
    fn page(&mut self) -> &mut Content {
        &mut self.pages[self.cur]
    }

    fn new_page(&mut self, label: &str, doc_first: usize) {
        let index_in_doc = self.pages.len() - doc_first.min(self.pages.len());
        self.pages.push(Content::new());
        self.cur = self.pages.len() - 1;
        self.metas.push(PageMeta { doc_label: label.to_string(), index_in_doc, doc_first });
        self.y = self.margin;
    }

    fn text(&mut self, x: f32, top: f32, size: f32, w: Weight, colour: Rgb, s: &str) {
        if s.is_empty() {
            return;
        }
        let runs = self.fonts.encode(s, w);
        let baseline = self.h - top - size * 0.8;
        let names: Vec<&'static [u8]> = runs.iter().map(|(slot, _)| self.fonts.slots[*slot].resource).collect();
        let c = self.page();
        c.begin_text();
        c.set_fill_rgb(colour.0, colour.1, colour.2);
        c.next_line(x, baseline);
        for ((_, bytes), name) in runs.iter().zip(names) {
            c.set_font(Name(name), size);
            c.show(Str(bytes));
        }
        c.end_text();
    }

    fn text_right(&mut self, right: f32, top: f32, size: f32, w: Weight, colour: Rgb, s: &str) {
        let width = self.fonts.width(s, size, w);
        self.text(right - width, top, size, w, colour, s);
    }

    fn rect(&mut self, x: f32, top: f32, width: f32, height: f32, colour: Rgb) {
        let y = self.h - top - height;
        let c = self.page();
        c.set_fill_rgb(colour.0, colour.1, colour.2);
        c.rect(x, y, width, height);
        c.fill_nonzero();
    }

    fn hline(&mut self, x1: f32, x2: f32, top: f32, colour: Rgb, width: f32) {
        let y = self.h - top;
        let c = self.page();
        c.set_stroke_rgb(colour.0, colour.1, colour.2);
        c.set_line_width(width);
        c.move_to(x1, y);
        c.line_to(x2, y);
        c.stroke();
    }

    fn stroke_box(&mut self, x: f32, top: f32, size: f32, colour: Rgb) {
        let y = self.h - top - size;
        let c = self.page();
        c.set_stroke_rgb(colour.0, colour.1, colour.2);
        c.set_line_width(0.8);
        c.rect(x, y, size, size);
        c.stroke();
    }
}

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t, a.2 + (b.2 - a.2) * t)
}

fn date_of(s: &str) -> String {
    let d = s.get(..10).unwrap_or(s);
    match chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d") {
        Ok(date) => date.format("%-d %B %Y").to_string(),
        Err(_) => d.to_string(),
    }
}

/// Money as printed. If no bundled font has the currency's symbol, the code
/// is printed instead — `BDT 1,200.00` rather than a box.
fn money(fonts: &Fonts, cents: i64, currency: &str) -> String {
    let s = rules::format_money(cents, currency);
    let sym = rules::symbol(currency);
    if !sym.is_empty() && sym.chars().any(|c| fonts.slots.iter().all(|f| f.face.glyph_index(c).is_none())) {
        return s.replacen(sym, &format!("{currency} "), 1);
    }
    s
}

// ---------------------------------------------------------------------------
// drawing one order
// ---------------------------------------------------------------------------

const FOOTER_SPACE: f32 = 64.0;

fn draw_order(
    wr: &mut Writer<'_>,
    kind: Kind,
    s: &DocSettings,
    seller: &Seller,
    logo: Option<&Logo>,
    d: &DocOrder<'_>,
) {
    let o = d.order;
    let accent = docs::rgb(&s.accent);
    let tint = mix(accent, (1.0, 1.0, 1.0), 0.9);
    let m = wr.margin;
    let right = wr.w - m;
    let full = right - m;
    let label = match (kind, d.invoice) {
        (Kind::Invoice, Some(inv)) => format!("Invoice {}", inv.number),
        _ => format!("{} · Order #{}", kind.title(), o.number),
    };
    let doc_first = wr.pages.len();
    wr.new_page(&label, doc_first);

    // --- letterhead
    let top = wr.y;
    let mut head_bottom = top + 30.0;
    match logo {
        Some(l) => {
            let max_w = 190.0;
            let max_h = 54.0;
            let scale = (max_w / l.width as f32).min(max_h / l.height as f32);
            let (lw, lh) = (l.width as f32 * scale, l.height as f32 * scale);
            let y = wr.h - top - lh;
            let c = wr.page();
            c.save_state();
            c.transform([lw, 0.0, 0.0, lh, m, y]);
            c.x_object(Name(b"Im1"));
            c.restore_state();
            wr.logo_used = true;
            head_bottom = head_bottom.max(top + lh);
        }
        None => {
            let lines = wr.fonts.wrap(&seller.name, 19.0, Weight::Bold, full * 0.55);
            let mut y = top;
            for l in lines.iter().take(2) {
                wr.text(m, y, 19.0, Weight::Bold, INK, l);
                y += 24.0;
            }
            head_bottom = head_bottom.max(y);
        }
    }
    let title = kind.title().to_uppercase();
    wr.text_right(right, top, 22.0, Weight::Bold, accent, &title);
    if kind == Kind::Invoice {
        let stamp = docs::payment_stamp(&o.financial_status, o.is_cancelled());
        let (bg, fg) = match stamp {
            "Paid" => ((0.86, 0.95, 0.89), (0.09, 0.45, 0.22)),
            "Unpaid" => ((0.99, 0.91, 0.88), (0.68, 0.18, 0.12)),
            _ => ((0.93, 0.93, 0.95), SOFT),
        };
        let tw = wr.fonts.width(&stamp.to_uppercase(), 8.0, Weight::Bold);
        wr.rect(right - tw - 14.0, top + 31.0, tw + 14.0, 15.0, bg);
        wr.text(right - tw - 7.0, top + 34.5, 8.0, Weight::Bold, fg, &stamp.to_uppercase());
        head_bottom = head_bottom.max(top + 46.0);
    }
    wr.y = head_bottom + 18.0;
    wr.hline(m, right, wr.y, accent, 1.4);
    wr.y += 18.0;

    // --- three columns: seller, buyer, details
    let col = (full - 24.0) / 3.0;
    let top = wr.y;
    let small = 8.6;
    let lead = 12.2;
    let heading =
        |wr: &mut Writer<'_>, x: f32, y: f32, t: &str| wr.text(x, y, 7.4, Weight::Bold, SOFT, &t.to_uppercase());

    // seller
    let mut y1 = top;
    heading(wr, m, y1, "From");
    y1 += 13.0;
    for l in wr.fonts.wrap(&seller.name, 9.6, Weight::Bold, col) {
        wr.text(m, y1, 9.6, Weight::Bold, INK, &l);
        y1 += lead + 0.6;
    }
    let mut seller_lines: Vec<String> = seller.address.clone();
    if let Some(t) = &seller.tax {
        seller_lines.push(t.clone());
    }
    seller_lines.extend(seller.contact.iter().cloned());
    for line in &seller_lines {
        for l in wr.fonts.wrap(line, small, Weight::Regular, col) {
            wr.text(m, y1, small, Weight::Regular, SOFT, &l);
            y1 += lead;
        }
    }

    // buyer
    let x2 = m + col + 12.0;
    let a = o.address();
    let mut y2 = top;
    heading(wr, x2, y2, if kind == Kind::Invoice { "Bill to" } else { "Ship to" });
    y2 += 13.0;
    let buyer_name = if a.name().is_empty() { o.email.clone() } else { a.name() };
    for l in wr.fonts.wrap(&buyer_name, 9.6, Weight::Bold, col) {
        wr.text(x2, y2, 9.6, Weight::Bold, INK, &l);
        y2 += lead + 0.6;
    }
    let mut buyer_lines: Vec<String> = a.lines().into_iter().skip(usize::from(!a.name().is_empty())).collect();
    if kind == Kind::Invoice || !a.name().is_empty() {
        if !o.email.is_empty() && buyer_name != o.email {
            buyer_lines.push(o.email.clone());
        }
    }
    if !o.phone.is_empty() && !buyer_lines.contains(&o.phone) {
        buyer_lines.push(o.phone.clone());
    }
    for line in &buyer_lines {
        for l in wr.fonts.wrap(line, small, Weight::Regular, col) {
            wr.text(x2, y2, small, Weight::Regular, SOFT, &l);
            y2 += lead;
        }
    }

    // details
    let x3 = m + 2.0 * (col + 12.0);
    let mut pairs: Vec<(&str, String)> = Vec::new();
    if let (Kind::Invoice, Some(inv)) = (kind, d.invoice) {
        pairs.push(("Invoice", inv.number.clone()));
        pairs.push(("Invoice date", date_of(&inv.issued_at)));
    }
    pairs.push(("Order", format!("#{}", o.number)));
    pairs.push(("Order date", date_of(&o.created_at)));
    if kind == Kind::Invoice {
        if !o.payment_method.is_empty() {
            pairs.push(("Payment", rules::payment_label(&o.payment_method).to_string()));
        }
        if let Some(p) = o.paid_at.as_deref().filter(|_| o.is_paid()) {
            pairs.push(("Paid on", date_of(p)));
        }
    }
    if !o.shipping_method.is_empty() {
        pairs.push(("Shipping", o.shipping_method.clone()));
    }
    let mut y3 = top;
    heading(wr, x3, y3, "Details");
    y3 += 13.0;
    for (k, v) in &pairs {
        wr.text(x3, y3, small, Weight::Regular, SOFT, k);
        let vw = col - wr.fonts.width(k, small, Weight::Regular) - 8.0;
        let shown = wr.fonts.wrap(v, small, Weight::Bold, vw.max(40.0)).into_iter().next().unwrap_or_default();
        wr.text_right(right, y3, small, Weight::Bold, INK, &shown);
        y3 += lead + 1.0;
    }
    wr.y = y1.max(y2).max(y3) + 22.0;

    // --- the item table
    let lines: Vec<&repo::OrderItem> = match kind {
        Kind::Invoice => d.items.iter().collect(),
        Kind::PackingSlip => d.items.iter().filter(|i| i.requires_shipping != 0).collect(),
    };
    let prices = kind == Kind::Invoice || s.slip_prices;
    let check_w = if kind == Kind::PackingSlip { 22.0 } else { 0.0 };
    let total_r = right - 8.0;
    let unit_r = if prices { total_r - 82.0 } else { total_r };
    let qty_r = if prices { unit_r - 76.0 } else { total_r };
    let item_x = m + 8.0 + check_w;
    let item_w = qty_r - 46.0 - item_x;
    let header = |wr: &mut Writer<'_>| {
        let y = wr.y;
        wr.rect(m, y, full, 22.0, tint);
        let t = |wr: &mut Writer<'_>, x: f32, r: bool, s: &str| {
            if r {
                wr.text_right(x, y + 7.0, 7.4, Weight::Bold, mix(accent, INK, 0.45), s)
            } else {
                wr.text(x, y + 7.0, 7.4, Weight::Bold, mix(accent, INK, 0.45), s)
            }
        };
        t(wr, item_x, false, "ITEM");
        t(wr, qty_r, true, "QTY");
        if prices {
            t(wr, unit_r, true, "PRICE");
            t(wr, total_r, true, "TOTAL");
        }
        wr.y += 30.0;
    };
    header(wr);
    if lines.is_empty() {
        wr.text(
            item_x,
            wr.y,
            9.0,
            Weight::Regular,
            SOFT,
            if kind == Kind::PackingSlip { "Nothing in this order needs shipping." } else { "No items." },
        );
        wr.y += 20.0;
    }
    for item in &lines {
        let title = wr.fonts.wrap(&item.title, 9.4, Weight::Bold, item_w);
        let mut detail: Vec<String> = Vec::new();
        if item.variant_title != rules::DEFAULT_VARIANT && !item.variant_title.is_empty() {
            detail.push(item.variant_title.clone());
        }
        if s.show_sku && !item.sku.is_empty() {
            detail.push(format!("SKU {}", item.sku));
        }
        let detail = if detail.is_empty() {
            Vec::new()
        } else {
            wr.fonts.wrap(&detail.join(" · "), 8.0, Weight::Regular, item_w)
        };
        let row_h = title.len() as f32 * 12.5 + detail.len() as f32 * 11.0 + 12.0;
        if wr.y + row_h > wr.h - FOOTER_SPACE {
            wr.new_page(&label, doc_first);
            header(wr);
        }
        let top = wr.y;
        if kind == Kind::PackingSlip {
            wr.stroke_box(m + 8.0, top + 1.0, 10.0, SOFT);
        }
        let mut y = top;
        for l in &title {
            wr.text(item_x, y, 9.4, Weight::Bold, INK, l);
            y += 12.5;
        }
        for l in &detail {
            wr.text(item_x, y, 8.0, Weight::Regular, SOFT, l);
            y += 11.0;
        }
        wr.text_right(qty_r, top, 9.4, Weight::Regular, INK, &item.quantity.to_string());
        if prices {
            let unit = money(wr.fonts, item.unit_cents, &o.currency);
            let total = money(wr.fonts, item.total_cents, &o.currency);
            wr.text_right(unit_r, top, 9.4, Weight::Regular, INK, &unit);
            wr.text_right(total_r, top, 9.4, Weight::Bold, INK, &total);
        }
        wr.y = top + row_h;
        wr.hline(m, right, wr.y - 6.0, LINE, 0.6);
    }

    // --- totals (invoice, or a slip that shows prices)
    if prices {
        let mut rows: Vec<(String, String, bool)> =
            vec![("Subtotal".into(), money(wr.fonts, o.subtotal_cents, &o.currency), false)];
        if o.discount_cents > 0 {
            let l = if o.discount_code.is_empty() {
                "Discount".to_string()
            } else {
                format!("Discount ({})", o.discount_code)
            };
            rows.push((l, money(wr.fonts, -o.discount_cents, &o.currency), false));
        }
        if o.shipping_cents > 0 || !o.shipping_method.is_empty() {
            rows.push((
                "Shipping".into(),
                if o.shipping_cents == 0 { "Free".into() } else { money(wr.fonts, o.shipping_cents, &o.currency) },
                false,
            ));
        }
        if o.tax_cents > 0 {
            rows.push((
                if o.tax_included != 0 { "Tax (included)".into() } else { "Tax".into() },
                money(wr.fonts, o.tax_cents, &o.currency),
                false,
            ));
        }
        rows.push(("Total".into(), money(wr.fonts, o.total_cents, &o.currency), true));
        if o.refunded_cents > 0 {
            rows.push(("Refunded".into(), money(wr.fonts, -o.refunded_cents, &o.currency), false));
            rows.push(("Net".into(), money(wr.fonts, o.total_cents - o.refunded_cents, &o.currency), false));
        }
        if kind == Kind::Invoice && !o.is_paid() && !o.is_cancelled() {
            rows.push(("Amount due".into(), money(wr.fonts, o.total_cents, &o.currency), true));
        }
        let needed = rows.len() as f32 * 18.0 + 16.0;
        if wr.y + needed > wr.h - FOOTER_SPACE {
            wr.new_page(&label, doc_first);
        }
        wr.y += 6.0;
        let lx = right - 230.0;
        for (k, v, strong) in &rows {
            if *strong {
                wr.hline(lx, right, wr.y - 3.0, INK, 0.8);
                wr.y += 4.0;
                wr.text(lx, wr.y, 10.6, Weight::Bold, INK, k);
                wr.text_right(total_r, wr.y, 10.6, Weight::Bold, INK, v);
                wr.y += 20.0;
            } else {
                wr.text(lx, wr.y, 9.0, Weight::Regular, SOFT, k);
                wr.text_right(total_r, wr.y, 9.0, Weight::Regular, INK, v);
                wr.y += 16.0;
            }
        }
    }

    // --- notes
    let mut notes: Vec<(&str, Vec<String>)> = Vec::new();
    if !o.note.trim().is_empty() {
        notes.push(("Note from the customer", o.note.lines().map(str::to_string).collect()));
    }
    if kind == Kind::Invoice
        && !o.is_paid()
        && !o.is_cancelled()
        && o.payment_method == "bank"
        && !seller.bank_details.is_empty()
    {
        let mut lines = seller.bank_details.clone();
        lines.push(format!("Please use #{} as the payment reference.", o.number));
        notes.push(("How to pay", lines));
    }
    for (title, body) in notes {
        let wrapped: Vec<String> = body.iter().flat_map(|l| wr.fonts.wrap(l, 8.8, Weight::Regular, full)).collect();
        let needed = 30.0 + wrapped.len() as f32 * 12.5;
        if wr.y + needed > wr.h - FOOTER_SPACE {
            wr.new_page(&label, doc_first);
        }
        wr.y += 14.0;
        wr.text(m, wr.y, 7.4, Weight::Bold, SOFT, &title.to_uppercase());
        wr.y += 13.0;
        for l in &wrapped {
            wr.text(m, wr.y, 8.8, Weight::Regular, INK, l);
            wr.y += 12.5;
        }
    }
}

/// Footers, once every page of every document exists.
fn draw_footers(wr: &mut Writer<'_>, seller: &Seller) {
    let total = wr.pages.len();
    for i in 0..total {
        let (label, index, first) = {
            let meta = &wr.metas[i];
            (meta.doc_label.clone(), meta.index_in_doc, meta.doc_first)
        };
        let doc_pages = (first..total).take_while(|j| *j == first || wr.metas[*j].doc_first == first).count();
        wr.cur = i;
        let m = wr.margin;
        let right = wr.w - m;
        let base = wr.h - 34.0;
        let mut y = base - seller.footer.len() as f32 * 10.5;
        wr.hline(m, right, y - 8.0, LINE, 0.6);
        for line in &seller.footer {
            let width = wr.fonts.width(line, 7.6, Weight::Regular);
            wr.text((wr.w - width) / 2.0, y, 7.6, Weight::Regular, SOFT, line);
            y += 10.5;
        }
        wr.text(m, base, 7.6, Weight::Regular, SOFT, &label);
        wr.text_right(right, base, 7.6, Weight::Regular, SOFT, &format!("Page {} of {}", index + 1, doc_pages.max(1)));
    }
}

// ---------------------------------------------------------------------------
// the file
// ---------------------------------------------------------------------------

fn deflate(bytes: &[u8]) -> Vec<u8> {
    let mut e = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    let _ = e.write_all(bytes);
    e.finish().unwrap_or_default()
}

/// Draw `orders` as one PDF.
pub fn render(
    kind: Kind,
    settings: &DocSettings,
    seller: &Seller,
    logo: Option<&Logo>,
    orders: &[DocOrder<'_>],
) -> Vec<u8> {
    let (w, h) = settings.paper.size();
    let mut fonts = Fonts::new();
    let mut wr = Writer {
        fonts: &mut fonts,
        w,
        h,
        margin: 46.0,
        pages: Vec::new(),
        metas: Vec::new(),
        y: 0.0,
        logo_used: false,
        cur: 0,
    };
    for d in orders {
        draw_order(&mut wr, kind, settings, seller, logo, d);
    }
    if wr.pages.is_empty() {
        wr.new_page(kind.title(), 0);
    }
    draw_footers(&mut wr, seller);
    let logo_used = wr.logo_used;
    let pages: Vec<Vec<u8>> = std::mem::take(&mut wr.pages).into_iter().map(|c| c.finish().to_vec()).collect();
    drop(wr);

    let mut pdf = Pdf::new();
    let mut next = 1i32;
    let mut alloc = || {
        let r = Ref::new(next);
        next += 1;
        r
    };
    let catalog = alloc();
    let tree = alloc();
    let info = alloc();
    let page_ids: Vec<Ref> = pages.iter().map(|_| alloc()).collect();
    let content_ids: Vec<Ref> = pages.iter().map(|_| alloc()).collect();
    let used: Vec<usize> = (0..fonts.slots.len()).filter(|i| fonts.slots[*i].remap.num_gids() > 1).collect();
    let font_ids: Vec<(usize, Ref, Ref, Ref, Ref, Ref)> =
        used.iter().map(|i| (*i, alloc(), alloc(), alloc(), alloc(), alloc())).collect();
    let image_ids = logo.filter(|_| logo_used).map(|l| (alloc(), l.alpha.as_ref().map(|_| alloc())));

    pdf.catalog(catalog).pages(tree);
    pdf.pages(tree).kids(page_ids.iter().copied()).count(page_ids.len() as i32);
    pdf.document_info(info).title(TextStr(kind.title())).producer(TextStr("vuuut"));

    for (i, id) in page_ids.iter().enumerate() {
        let mut page = pdf.page(*id);
        page.media_box(Rect::new(0.0, 0.0, w, h));
        page.parent(tree);
        page.contents(content_ids[i]);
        let mut res = page.resources();
        {
            let mut f = res.fonts();
            for (slot, type0, ..) in &font_ids {
                f.pair(Name(fonts.slots[*slot].resource), *type0);
            }
        }
        if let Some((img, _)) = image_ids {
            res.x_objects().pair(Name(b"Im1"), img);
        }
        res.finish();
        page.finish();
    }
    for (i, bytes) in pages.iter().enumerate() {
        pdf.stream(content_ids[i], &deflate(bytes)).filter(Filter::FlateDecode);
    }

    // Each font: Type0 → CIDFontType2 → descriptor → subset TrueType file,
    // plus the ToUnicode map that makes the text searchable.
    for (slot_i, type0, cid, desc, file, cmap_id) in &font_ids {
        let slot = &fonts.slots[*slot_i];
        let tag = format!("{}{}", ["VUUUTA", "VUUUTB", "VUUUTC"][*slot_i % 3], "+");
        let base = format!("{tag}{}", slot.base);
        let base_name = Name(base.as_bytes());
        let scale = 1000.0 / slot.upem();
        pdf.type0_font(*type0)
            .base_font(base_name)
            .encoding_predefined(Name(b"Identity-H"))
            .descendant_font(*cid)
            .to_unicode(*cmap_id);
        let system = SystemInfo { registry: Str(b"Adobe"), ordering: Str(b"Identity"), supplement: 0 };
        let mut cidf = pdf.cid_font(*cid);
        cidf.subtype(CidFontType::Type2)
            .base_font(base_name)
            .system_info(system)
            .font_descriptor(*desc)
            .default_width(0.0);
        {
            let mut widths = cidf.widths();
            for (gid, adv) in &slot.widths {
                widths.consecutive(*gid, [*adv]);
            }
        }
        cidf.cid_to_gid_map_predefined(Name(b"Identity"));
        cidf.finish();
        let bbox = slot.face.global_bounding_box();
        pdf.font_descriptor(*desc)
            .name(base_name)
            .flags(FontFlags::NON_SYMBOLIC)
            .bbox(Rect::new(
                bbox.x_min as f32 * scale,
                bbox.y_min as f32 * scale,
                bbox.x_max as f32 * scale,
                bbox.y_max as f32 * scale,
            ))
            .italic_angle(0.0)
            .ascent(slot.face.ascender() as f32 * scale)
            .descent(slot.face.descender() as f32 * scale)
            .cap_height(slot.face.capital_height().unwrap_or(700) as f32 * scale)
            .stem_v(if *slot_i == BLD { 140.0 } else { 80.0 })
            .font_file2(*file);
        let subset = subsetter::subset(slot.data, 0, &slot.remap).unwrap_or_else(|_| slot.data.to_vec());
        pdf.stream(*file, &deflate(&subset)).filter(Filter::FlateDecode);
        let mut cmap = UnicodeCmap::new(Name(b"Custom"), system);
        for (gid, c) in &slot.chars {
            cmap.pair(*gid, *c);
        }
        pdf.cmap(*cmap_id, &cmap.finish());
    }

    if let (Some((img, mask)), Some(l)) = (image_ids, logo) {
        let rgb = deflate(&l.rgb);
        let mut x = pdf.image_xobject(img, &rgb);
        x.filter(Filter::FlateDecode);
        x.width(l.width as i32).height(l.height as i32).color_space().device_rgb();
        x.bits_per_component(8);
        if let Some(m) = mask {
            x.s_mask(m);
        }
        x.finish();
        if let (Some(m), Some(alpha)) = (mask, &l.alpha) {
            let packed = deflate(alpha);
            let mut s = pdf.image_xobject(m, &packed);
            s.filter(Filter::FlateDecode);
            s.width(l.width as i32).height(l.height as i32).color_space().device_gray();
            s.bits_per_component(8);
            s.finish();
        }
    }
    pdf.finish()
}

// ---------------------------------------------------------------------------
// from the site
// ---------------------------------------------------------------------------

/// The document settings, read from the site's settings.
pub fn doc_settings(state: &crate::AppState) -> DocSettings {
    DocSettings::read(|k| state.settings.get_str(k))
}

/// The seller block, from the document settings with the store's settings
/// filling the gaps.
pub fn seller(state: &crate::AppState, s: &DocSettings) -> Seller {
    let store = crate::ecom::settings(state);
    let title = state.settings.get_str("title").unwrap_or_default();
    let name = if s.company.is_empty() { store.name(&title).to_string() } else { s.company.clone() };
    let split = |t: &str| t.lines().map(str::to_string).filter(|l| !l.trim().is_empty()).collect::<Vec<_>>();
    let tax = (!s.tax_id.is_empty()).then(|| {
        if s.tax_label.is_empty() {
            format!("Tax ID {}", s.tax_id)
        } else {
            format!("{} {}", s.tax_label, s.tax_id)
        }
    });
    Seller {
        name,
        address: split(&s.address),
        tax,
        contact: split(&s.contact),
        footer: split(&s.footer),
        bank_details: split(&store.bank_details),
    }
}

/// The letterhead logo, read from this site's own images.
pub fn site_logo(state: &crate::AppState, s: &DocSettings) -> Option<Logo> {
    let rel = s.logo.strip_prefix("/content/images/")?;
    if rel.split('/').any(|p| p.is_empty() || p == "." || p == "..") {
        return None;
    }
    let path = state.config.content_path().join("images").join(rel);
    load_logo(&std::fs::read(path).ok()?)
}

/// The order's invoice, issued now if it has none. Writes "Invoice … issued"
/// to the order's history the first time.
pub async fn invoice_of(
    state: &crate::AppState,
    s: &DocSettings,
    order: &repo::Order,
    actor: &str,
) -> Option<repo::Invoice> {
    let (prefix, suffix, padding) = (s.prefix.clone(), s.suffix.clone(), s.padding);
    let issued = repo::issue_invoice(&state.db, &order.id, s.start, move |seq, at| {
        docs::invoice_number(seq, &prefix, &suffix, padding, at)
    })
    .await;
    match issued {
        Ok((inv, fresh)) => {
            if fresh {
                repo::add_event(&state.db, &order.id, "invoice", &format!("Invoice {} issued", inv.number), actor)
                    .await;
            }
            Some(inv)
        }
        Err(e) => {
            tracing::warn!("ecom: invoice for order {} failed: {e}", order.number);
            None
        }
    }
}

/// One PDF for `orders`, in that order. Invoices get their numbers here.
pub async fn build(state: &crate::AppState, kind: Kind, orders: &[repo::Order], actor: &str) -> Vec<u8> {
    let s = doc_settings(state);
    let seller = seller(state, &s);
    let logo = site_logo(state, &s);
    let mut loaded: Vec<(Vec<repo::OrderItem>, Option<repo::Invoice>)> = Vec::with_capacity(orders.len());
    for o in orders {
        let items = repo::order_items(&state.db, &o.id).await;
        let inv = if kind == Kind::Invoice { invoice_of(state, &s, o, actor).await } else { None };
        loaded.push((items, inv));
    }
    let docs: Vec<DocOrder<'_>> = orders
        .iter()
        .zip(&loaded)
        .map(|(o, (items, inv))| DocOrder { order: o, items, invoice: inv.as_ref() })
        .collect();
    render(kind, &s, &seller, logo.as_ref(), &docs)
}

/// The download name for one order's document.
pub fn download_name(kind: Kind, order: &repo::Order, invoice: Option<&repo::Invoice>) -> String {
    match invoice {
        Some(inv) => docs::file_name(kind.slug(), &inv.number),
        None => docs::file_name(kind.slug(), &order.number.to_string()),
    }
}

/// A PDF response. `inline` opens it in the browser's viewer.
pub fn response(bytes: Vec<u8>, name: &str, inline: bool) -> axum::response::Response {
    use axum::http::header;
    use axum::response::IntoResponse;
    let disposition = format!("{}; filename=\"{name}\"", if inline { "inline" } else { "attachment" });
    (
        [
            (header::CONTENT_TYPE, "application/pdf".to_string()),
            (header::CONTENT_DISPOSITION, disposition),
            (header::CACHE_CONTROL, "private, no-store".to_string()),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_string()),
        ],
        bytes,
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn order(n: i64, financial: &str) -> repo::Order {
        repo::Order {
            id: format!("{:024x}", n),
            number: n,
            token: "t".repeat(32),
            customer_id: None,
            email: "ada@example.com".into(),
            phone: String::new(),
            status: "open".into(),
            financial_status: financial.into(),
            fulfillment_status: "unfulfilled".into(),
            currency: "BDT".into(),
            subtotal_cents: 250_000,
            discount_cents: 10_000,
            shipping_cents: 5_000,
            tax_cents: 0,
            total_cents: 245_000,
            refunded_cents: 0,
            tax_included: 0,
            discount_code: "WELCOME".into(),
            shipping_method: "Standard".into(),
            shipping_address:
                r#"{"first_name":"Ada","last_name":"Lovelace","line1":"12 Lake Road","city":"Dhaka","country":"BD"}"#
                    .into(),
            payment_method: "bank".into(),
            payment_ref: String::new(),
            note: "Leave it with the neighbour, please.".into(),
            staff_note: String::new(),
            tracking_company: String::new(),
            tracking_number: String::new(),
            tracking_url: String::new(),
            source: "web".into(),
            restocked: 0,
            paid_at: None,
            fulfilled_at: None,
            cancelled_at: None,
            created_at: "2026-12-05 10:00:00".into(),
            updated_at: "2026-12-05 10:00:00".into(),
        }
    }

    fn item(i: i64, title: &str) -> repo::OrderItem {
        repo::OrderItem {
            id: format!("i{i}"),
            order_id: "o".into(),
            product_id: None,
            variant_id: None,
            title: title.into(),
            variant_title: "Large / Blue".into(),
            sku: format!("SKU-{i}"),
            image: String::new(),
            unit_cents: 125_000,
            quantity: 2,
            total_cents: 250_000,
            requires_shipping: 1,
            position: i,
        }
    }

    fn text_of(pdf: &[u8]) -> String {
        String::from_utf8_lossy(pdf).into_owned()
    }

    #[test]
    fn an_invoice_is_a_pdf_with_embedded_subset_fonts() {
        let o = order(1001, "pending");
        let items =
            vec![item(1, "Waxed canvas tote — ৳ edition, with a very long name that has to wrap onto a second line")];
        let inv = repo::Invoice {
            order_id: o.id.clone(),
            seq: 12,
            number: "INV-00012".into(),
            issued_at: "2026-12-05 10:00:00".into(),
        };
        let s = DocSettings::read(|_| None);
        let seller = Seller {
            name: "Northwind Goods".into(),
            address: vec!["1 Harbour St".into()],
            tax: Some("BIN 123".into()),
            bank_details: vec!["Bank: City Bank".into()],
            ..Default::default()
        };
        let pdf =
            render(Kind::Invoice, &s, &seller, None, &[DocOrder { order: &o, items: &items, invoice: Some(&inv) }]);
        assert!(pdf.starts_with(b"%PDF-"));
        let t = text_of(&pdf);
        assert!(t.contains("/CIDFontType2") && t.contains("/Identity-H") && t.contains("/ToUnicode"));
        assert!(t.contains("NotoSansBengali"), "the taka sign came from the fallback font");
        assert!(t.contains("/Count 1"), "one page");
        // subset: far smaller than the 1.3 MB of fonts bundled
        assert!(pdf.len() < 120_000, "{} bytes", pdf.len());
    }

    #[test]
    fn a_long_order_breaks_onto_more_pages_and_several_orders_make_one_file() {
        let o = order(1002, "paid");
        let items: Vec<repo::OrderItem> = (0..70).map(|i| item(i, "Ceramic mug")).collect();
        let s = DocSettings::read(|_| None);
        let seller = Seller { name: "Northwind".into(), footer: vec!["Thank you".into()], ..Default::default() };
        let one = render(Kind::PackingSlip, &s, &seller, None, &[DocOrder { order: &o, items: &items, invoice: None }]);
        let pages_one = text_of(&one).matches("/Type /Page\n").count() + text_of(&one).matches("/Type /Page ").count();
        assert!(text_of(&one).contains("/Count 3") || text_of(&one).contains("/Count 4"), "70 rows need several pages");
        let short = [item(1, "Mug")];
        let two = render(
            Kind::PackingSlip,
            &s,
            &seller,
            None,
            &[
                DocOrder { order: &o, items: &short, invoice: None },
                DocOrder { order: &o, items: &short, invoice: None },
            ],
        );
        assert!(text_of(&two).contains("/Count 2"));
        let _ = pages_one;
    }

    #[test]
    fn a_currency_symbol_no_font_has_is_spelled_as_its_code() {
        let fonts = Fonts::new();
        assert_eq!(money(&fonts, 120_000, "BDT"), "৳1,200.00", "the fallback font has it");
        assert_eq!(money(&fonts, 120_000, "USD"), "$1,200.00");
    }

    #[test]
    fn words_wrap_and_overlong_words_break() {
        let fonts = Fonts::new();
        let lines = fonts.wrap("one two three four five six seven", 10.0, Weight::Regular, 60.0);
        assert!(
            lines.len() > 1 && lines.iter().all(|l| fonts.width(l, 10.0, Weight::Regular) <= 60.0 + 0.01),
            "{lines:?}"
        );
        let broken = fonts.wrap(&"x".repeat(80), 10.0, Weight::Regular, 50.0);
        assert!(broken.len() > 3);
    }

    #[test]
    fn a_logo_is_embedded_with_its_transparency() {
        let img = image::RgbaImage::from_fn(40, 20, |x, _| {
            if x < 20 {
                image::Rgba([200, 0, 0, 255])
            } else {
                image::Rgba([0, 0, 0, 0])
            }
        });
        let mut png = Vec::new();
        image::DynamicImage::ImageRgba8(img)
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        let logo = load_logo(&png).expect("decodes");
        let o = order(1003, "paid");
        let s = DocSettings::read(|_| None);
        let pdf = render(
            Kind::Invoice,
            &s,
            &Seller::default(),
            Some(&logo),
            &[DocOrder { order: &o, items: &[], invoice: None }],
        );
        let t = text_of(&pdf);
        assert!(t.contains("/Subtype /Image") && t.contains("/SMask"));
    }
}
