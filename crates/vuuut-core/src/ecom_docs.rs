//! Store documents: PDF invoices and packing slips — the rules.
//!
//! The drawing is `vuuut_api::ecom_pdf`; this file is what can be wrong
//! without a PDF in sight: what the settings mean when a row is missing, how
//! an invoice number is spelled, which paper, which colour, and when a buyer
//! may download their invoice.
//!
//! **Invoice numbers are their own sequence**, separate from order numbers,
//! because tax offices in much of the world require invoices numbered without
//! gaps from a starting point the business chooses, while order numbers are
//! also used by abandoned and cancelled orders. A number is given the first
//! time an order's invoice is made, kept forever (in `ecom_invoices`), and
//! written with the prefix and suffix in force at that moment — changing the
//! prefix later never renumbers an invoice somebody already has.

/// Settings keys.
pub const KEY_COMPANY: &str = "ecom_doc_company";
pub const KEY_ADDRESS: &str = "ecom_doc_address";
pub const KEY_TAX_LABEL: &str = "ecom_doc_tax_label";
pub const KEY_TAX_ID: &str = "ecom_doc_tax_id";
pub const KEY_CONTACT: &str = "ecom_doc_contact";
pub const KEY_LOGO: &str = "ecom_doc_logo";
pub const KEY_FOOTER: &str = "ecom_doc_footer";
pub const KEY_PREFIX: &str = "ecom_doc_prefix";
pub const KEY_SUFFIX: &str = "ecom_doc_suffix";
pub const KEY_PADDING: &str = "ecom_doc_padding";
pub const KEY_START: &str = "ecom_doc_start";
pub const KEY_PAPER: &str = "ecom_doc_paper";
pub const KEY_ACCENT: &str = "ecom_doc_accent";
pub const KEY_SHOW_SKU: &str = "ecom_doc_show_sku";
pub const KEY_SLIP_PRICES: &str = "ecom_doc_slip_prices";
pub const KEY_ATTACH: &str = "ecom_doc_attach";
pub const KEY_CUSTOMER: &str = "ecom_doc_customer";

/// Every key, for the settings form and the migration that creates rows.
pub const KEYS: &[&str] = &[
    KEY_COMPANY,
    KEY_ADDRESS,
    KEY_TAX_LABEL,
    KEY_TAX_ID,
    KEY_CONTACT,
    KEY_LOGO,
    KEY_FOOTER,
    KEY_PREFIX,
    KEY_SUFFIX,
    KEY_PADDING,
    KEY_START,
    KEY_PAPER,
    KEY_ACCENT,
    KEY_SHOW_SKU,
    KEY_SLIP_PRICES,
    KEY_ATTACH,
    KEY_CUSTOMER,
];

pub const DEFAULT_PREFIX: &str = "INV-";
pub const DEFAULT_PADDING: u32 = 5;
pub const MAX_PADDING: u32 = 10;
pub const DEFAULT_ACCENT: &str = "#984059";
/// Orders made before a site starts invoicing never need a number below this.
pub const DEFAULT_START: i64 = 1;
pub const MAX_START: i64 = 999_999_999;

/// Paper.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paper {
    A4,
    Letter,
}

impl Paper {
    /// Width and height in PostScript points.
    pub fn size(self) -> (f32, f32) {
        match self {
            Paper::A4 => (595.28, 841.89),
            Paper::Letter => (612.0, 792.0),
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Paper::A4 => "a4",
            Paper::Letter => "letter",
        }
    }
}

/// Settings → Store → Invoices & packing slips.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocSettings {
    /// The seller's legal name. Empty: the store's name.
    pub company: String,
    /// Postal address, one line per line.
    pub address: String,
    /// "VAT number", "GSTIN", "BIN", "ABN"… shown before `tax_id`.
    pub tax_label: String,
    pub tax_id: String,
    /// Email, phone or website, one per line.
    pub contact: String,
    /// A PNG, JPEG or WebP from this site's media library, or empty.
    pub logo: String,
    /// Small print at the foot of every page.
    pub footer: String,
    pub prefix: String,
    pub suffix: String,
    pub padding: u32,
    /// The first invoice number this site gives.
    pub start: i64,
    pub paper: Paper,
    /// `#rrggbb`.
    pub accent: String,
    pub show_sku: bool,
    /// Packing slips normally carry no prices — they travel in the parcel,
    /// which may be a gift. On for stores that want them.
    pub slip_prices: bool,
    /// Attach the invoice to the order confirmation email.
    pub attach: bool,
    /// Let the buyer download their invoice from their order page.
    pub customer: bool,
}

fn one_line(s: &str, max: usize) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(max).collect()
}

/// Multiline text with each line trimmed, blank lines removed, bounded.
pub fn lines_of(s: &str, max_lines: usize, max_len: usize) -> String {
    s.lines().map(|l| one_line(l, max_len)).filter(|l| !l.is_empty()).take(max_lines).collect::<Vec<_>>().join("\n")
}

/// `#abc` / `#aabbcc`, lower-cased, or `None`.
pub fn clean_hex(s: &str) -> Option<String> {
    let t = s.trim().trim_start_matches('#').to_ascii_lowercase();
    let full = match t.len() {
        3 if t.chars().all(|c| c.is_ascii_hexdigit()) => t.chars().flat_map(|c| [c, c]).collect::<String>(),
        6 if t.chars().all(|c| c.is_ascii_hexdigit()) => t,
        _ => return None,
    };
    Some(format!("#{full}"))
}

/// `#rrggbb` as PDF colour components, 0–1.
pub fn rgb(hex: &str) -> (f32, f32, f32) {
    let h = clean_hex(hex).unwrap_or_else(|| DEFAULT_ACCENT.to_string());
    let v = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0) as f32 / 255.0;
    (v(1), v(3), v(5))
}

/// A logo path is only ever this site's own media: a stored image URL, never
/// an address on another server (which the server would otherwise fetch).
pub fn clean_logo(s: &str) -> String {
    let t = s.trim();
    let ok = t.starts_with("/content/images/")
        && !t.contains("..")
        && !t.contains(['\\', '?', '#', '"', '<', '>', ' '])
        && [".png", ".jpg", ".jpeg", ".webp"].iter().any(|e| t.to_ascii_lowercase().ends_with(e));
    if ok {
        t.to_string()
    } else {
        String::new()
    }
}

impl DocSettings {
    pub fn read(get: impl Fn(&str) -> Option<String>) -> DocSettings {
        let flag = |k: &str, d: bool| match get(k).as_deref().map(str::trim) {
            Some("true") | Some("1") => true,
            Some("false") | Some("0") => false,
            _ => d,
        };
        let text = |k: &str, max: usize| one_line(&get(k).unwrap_or_default(), max);
        let num = |k: &str| get(k).and_then(|v| v.trim().trim_matches('"').parse::<i64>().ok());
        DocSettings {
            company: text(KEY_COMPANY, 120),
            address: lines_of(&get(KEY_ADDRESS).unwrap_or_default(), 8, 120),
            tax_label: text(KEY_TAX_LABEL, 40),
            tax_id: text(KEY_TAX_ID, 60),
            contact: lines_of(&get(KEY_CONTACT).unwrap_or_default(), 4, 120),
            logo: clean_logo(&get(KEY_LOGO).unwrap_or_default()),
            footer: lines_of(&get(KEY_FOOTER).unwrap_or_default(), 4, 200),
            // A missing row is the default; a saved empty prefix is a choice.
            prefix: get(KEY_PREFIX).map(|p| one_line(&p, 20)).unwrap_or_else(|| DEFAULT_PREFIX.to_string()),
            suffix: text(KEY_SUFFIX, 20),
            padding: num(KEY_PADDING).map(|n| n.clamp(0, MAX_PADDING as i64) as u32).unwrap_or(DEFAULT_PADDING),
            start: num(KEY_START).map(|n| n.clamp(1, MAX_START)).unwrap_or(DEFAULT_START),
            paper: match get(KEY_PAPER).as_deref().map(str::trim) {
                Some("letter") => Paper::Letter,
                _ => Paper::A4,
            },
            accent: get(KEY_ACCENT).and_then(|a| clean_hex(&a)).unwrap_or_else(|| DEFAULT_ACCENT.to_string()),
            show_sku: flag(KEY_SHOW_SKU, true),
            slip_prices: flag(KEY_SLIP_PRICES, false),
            attach: flag(KEY_ATTACH, false),
            customer: flag(KEY_CUSTOMER, true),
        }
    }
}

/// `{year}`, `{month}` and `{day}` in a prefix or suffix, from the date the
/// invoice was issued (`YYYY-MM-DD…`).
fn fill_date(s: &str, issued: &str) -> String {
    let part = |a: usize, b: usize| issued.get(a..b).filter(|p| p.bytes().all(|c| c.is_ascii_digit())).unwrap_or("");
    s.replace("{year}", part(0, 4)).replace("{month}", part(5, 7)).replace("{day}", part(8, 10))
}

/// The number as printed: prefix, the sequence padded with zeros, suffix.
pub fn invoice_number(seq: i64, prefix: &str, suffix: &str, padding: u32, issued: &str) -> String {
    format!("{}{:0width$}{}", fill_date(prefix, issued), seq, fill_date(suffix, issued), width = padding as usize)
}

/// Whether a buyer may download the invoice for an order: once it is paid —
/// before that it is a bill, which the order page already shows — and never
/// for a cancelled order.
pub fn buyer_may_download(status: &str, financial_status: &str) -> bool {
    status != "cancelled" && matches!(financial_status, "paid" | "partially_refunded" | "refunded")
}

/// What the status stamp on an invoice says.
pub fn payment_stamp(financial_status: &str, cancelled: bool) -> &'static str {
    if cancelled {
        return "Cancelled";
    }
    match financial_status {
        "paid" => "Paid",
        "partially_refunded" => "Partly refunded",
        "refunded" => "Refunded",
        _ => "Unpaid",
    }
}

/// A file name for a download: `invoice-INV-00012.pdf`. Only characters
/// every file system and every `Content-Disposition` reader accepts.
pub fn file_name(kind: &str, number: &str) -> String {
    let safe: String =
        number.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '-' }).collect();
    let mut out = String::new();
    for c in safe.chars() {
        if !(c == '-' && out.ends_with('-')) {
            out.push(c);
        }
    }
    format!("{kind}-{}.pdf", out.trim_matches('-'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_settings_read_as_sensible_defaults() {
        let s = DocSettings::read(|_| None);
        assert_eq!(s.prefix, "INV-");
        assert_eq!(s.padding, 5);
        assert_eq!(s.start, 1);
        assert_eq!(s.paper, Paper::A4);
        assert!(s.show_sku && s.customer && !s.attach && !s.slip_prices);
        assert_eq!(s.accent, DEFAULT_ACCENT);
    }

    #[test]
    fn a_saved_empty_prefix_is_respected_and_numbers_are_clamped() {
        let s = DocSettings::read(|k| match k {
            KEY_PREFIX => Some(String::new()),
            KEY_PADDING => Some("99".into()),
            KEY_START => Some("-4".into()),
            KEY_PAPER => Some("letter".into()),
            KEY_ACCENT => Some("0A7".into()),
            _ => None,
        });
        assert_eq!(s.prefix, "");
        assert_eq!(s.padding, MAX_PADDING);
        assert_eq!(s.start, 1);
        assert_eq!(s.paper, Paper::Letter);
        assert_eq!(s.accent, "#00aa77");
    }

    #[test]
    fn invoice_numbers_are_padded_and_dated() {
        assert_eq!(invoice_number(12, "INV-", "", 5, "2026-12-05 10:00:00"), "INV-00012");
        assert_eq!(invoice_number(7, "{year}/", "-{month}", 3, "2026-12-05T10:00:00Z"), "2026/007-12");
        assert_eq!(invoice_number(123456, "", "", 2, ""), "123456", "padding never truncates");
    }

    #[test]
    fn only_local_images_are_logos() {
        assert_eq!(clean_logo(" /content/images/2026/12/logo.png "), "/content/images/2026/12/logo.png");
        for bad in [
            "https://evil.test/logo.png",
            "/content/images/../data/x.png",
            "/content/images/a.svg",
            "file:///etc/passwd",
            "/content/images/a.png?x",
        ] {
            assert_eq!(clean_logo(bad), "", "{bad}");
        }
    }

    #[test]
    fn buyers_get_invoices_for_paid_orders_only() {
        assert!(buyer_may_download("open", "paid"));
        assert!(buyer_may_download("archived", "refunded"));
        assert!(!buyer_may_download("open", "pending"));
        assert!(!buyer_may_download("cancelled", "paid"));
        assert_eq!(payment_stamp("pending", false), "Unpaid");
        assert_eq!(payment_stamp("paid", true), "Cancelled");
    }

    #[test]
    fn file_names_are_plain() {
        assert_eq!(file_name("invoice", "INV-00012"), "invoice-INV-00012.pdf");
        assert_eq!(file_name("invoice", "2026/007 \"x\""), "invoice-2026-007-x.pdf");
        assert_eq!(rgb("#ff0000"), (1.0, 0.0, 0.0));
    }
}
