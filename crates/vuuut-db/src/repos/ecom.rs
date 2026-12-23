//! Tools → E-commerce & Online Stores: every query.
//!
//! Nothing else reads or writes the `ecom_*` tables. Every value is bound;
//! search words go into `LIKE ?` placeholders. Flags and counters are read
//! as `i64`, and totals are added up in Rust rather than with `SUM()`,
//! which MySQL returns as a DECIMAL the `Any` driver cannot decode.
//!
//! Writes that change what the storefront shows call `content::touch()` so
//! the page cache empties.

use super::dberr;
use crate::types::Text;
use crate::Db;
use std::collections::HashMap;
use vuuut_core::ecom::{self as rules, Address, CartLine, ProductOption};
use vuuut_core::{dates, ids, Result, VuuutError};

mod carts;
mod downloads;
mod orders;
mod products;
pub use carts::*;
pub use downloads::*;
pub use orders::*;
pub use products::*;

fn flag(b: bool) -> i64 {
    if b {
        1
    } else {
        0
    }
}

/// `?,?,?` for an `IN (…)`.
fn marks(n: usize) -> String {
    vec!["?"; n.max(1)].join(",")
}

/// 32 lowercase hex characters: a cart or order token.
pub fn new_token() -> String {
    ids::uuid_v4().replace('-', "").to_lowercase().chars().take(32).collect()
}

// ---------------------------------------------------------------------------
// products as theme data
// ---------------------------------------------------------------------------

/// A product as a theme sees it: what `{{#get "products"}}` returns and what
/// the store hands its `shop/*.hbs` templates. `url` is the product's public
/// address (the caller knows the store's paths).
///
/// Tags written `key:value` are gathered into `meta` (`niche:Magazine` →
/// `meta.niche`) and left out of `tags`; the first link in the description
/// whose text mentions "demo" becomes `demo_url` when the product has no
/// demo link of its own.
pub fn card_json(p: &Product, vs: &[Variant], s: &rules::Settings, url: &str) -> serde_json::Value {
    use serde_json::{json, Map, Value};
    let cheapest = vs.iter().min_by_key(|v| v.price_cents);
    let min = cheapest.map(|v| v.price_cents).unwrap_or(0);
    let max = vs.iter().map(|v| v.price_cents).max().unwrap_or(0);
    let compare = cheapest.map(|v| v.compare_at_cents).unwrap_or(0);
    let amount = if min == 0 { "Free".to_string() } else { rules::format_money(min, &s.currency) };
    let price = if max > min { format!("From {amount}") } else { amount };
    let tags = p.tag_list();
    let mut meta = Map::new();
    for t in &tags {
        if let Some((k, v)) = t.split_once(':') {
            let (k, v) = (k.trim().to_ascii_lowercase(), v.trim());
            if !k.is_empty() && !v.is_empty() && !meta.contains_key(&k) {
                meta.insert(k, json!(v));
            }
        }
    }
    let plain: Vec<&String> = tags.iter().filter(|t| !t.contains(':')).collect();
    let images = p.image_list();
    // the values of a "Color"/"Colour" option, for swatches on a card
    let colors: Vec<String> = p
        .option_list()
        .into_iter()
        .find(|o| matches!(o.name.trim().to_ascii_lowercase().as_str(), "color" | "colour" | "finish"))
        .map(|o| o.values)
        .unwrap_or_default();
    // the values of a "Size" option, for size filters and pills on a card
    let options = p.option_list();
    let size_at = options.iter().position(|o| o.name.trim().eq_ignore_ascii_case("size"));
    let colour_at = options
        .iter()
        .position(|o| matches!(o.name.trim().to_ascii_lowercase().as_str(), "color" | "colour" | "finish"));
    let sizes: Vec<String> = size_at.map(|i| options[i].values.clone()).unwrap_or_default();
    let value = |v: &Variant, i: usize| v.values().get(i).cloned().unwrap_or_default();
    // Colourways: each colour with its own picture (its first variant's,
    // else the product's) and a variant to show, so a card can swap photos.
    let colorways: Vec<serde_json::Value> = match colour_at {
        Some(ci) => options[ci]
            .values
            .iter()
            .filter_map(|c| {
                let of_colour: Vec<&Variant> = vs.iter().filter(|v| value(v, ci) == *c).collect();
                let first = of_colour.iter().find(|v| v.available(1)).or(of_colour.first())?;
                let image = of_colour.iter().map(|v| v.image.as_str()).find(|i| !i.is_empty()).map(str::to_string).or_else(|| images.first().cloned()).unwrap_or_default();
                Some(json!({ "name": c, "image": image, "variant": first.id, "available": of_colour.iter().any(|v| v.available(1)) }))
            })
            .collect(),
        None => Vec::new(),
    };
    // The size run of the card's colour (the first one): each size with the
    // variant to add, its price and whether it can be bought, for "add a size"
    // on cards.
    let size_run: Vec<serde_json::Value> = match size_at {
        Some(si) => {
            let lead = colour_at.and_then(|ci| options[ci].values.first().cloned().map(|c| (ci, c)));
            options[si]
                .values
                .iter()
                .filter_map(|size| {
                    let v = vs
                        .iter()
                        .find(|v| value(v, si) == *size && lead.as_ref().is_none_or(|(ci, c)| value(v, *ci) == *c))?;
                    Some(json!({
                        "size": size,
                        "variant": v.id,
                        "available": v.available(1),
                        "price": rules::format_money(v.price_cents, &s.currency),
                        "price_cents": v.price_cents,
                    }))
                })
                .collect()
        }
        None => Vec::new(),
    };
    json!({
        "id": p.id,
        "title": p.title,
        "slug": p.handle,
        "handle": p.handle,
        "url": url,
        "excerpt": p.excerpt,
        "vendor": p.vendor,
        "product_type": p.product_type,
        "tags": plain,
        "meta": meta,
        // Ghost's name for a lead image; gscan refuses a bare `image`
        "feature_image": images.first(),
        "image": images.first(),
        "images": images,
        "price": price,
        "price_cents": min,
        "compare_at": if compare > min { json!(rules::format_money(compare, &s.currency)) } else { Value::Null },
        "on_sale": compare > min,
        "free": max == 0,
        "sold_out": !vs.is_empty() && vs.iter().all(|v| !v.available(1)),
        "featured": p.featured != 0,
        // the product's own field first; older products named it with a
        // link in the description
        "demo_url": if p.demo_url.is_empty() { demo_link(&p.description_html) } else { Some(p.demo_url.clone()) },
        "purchase_url": if p.purchase_url.is_empty() { Value::Null } else { json!(p.purchase_url) },
        "published_at": p.published_at,
        "save_percent": if compare > min && compare > 0 { json!(((compare - min) * 100 + compare / 2) / compare) } else { Value::Null },
        "colors": colors,
        "sizes": sizes,
        "colorways": colorways,
        "size_run": size_run,
        "variant_count": vs.len(),
        // one variant to add straight from a card: only when there is
        // nothing to choose and it can be bought
        "quick_add": if vs.len() == 1 && vs[0].available(1) { json!(vs[0].id) } else { Value::Null },
    })
}

/// The first `http(s)` link in `html` whose text says "demo".
pub fn demo_link(html: &str) -> Option<String> {
    let lower = html.to_ascii_lowercase();
    let mut from = 0;
    while let Some(i) = lower[from..].find("<a").map(|i| i + from) {
        from = i + 2;
        if !lower[from..].starts_with(|c: char| c.is_ascii_whitespace()) {
            continue;
        }
        let Some(tag_end) = lower[from..].find('>').map(|e| e + from) else { break };
        let Some(close) = lower[tag_end..].find("</a>").map(|e| e + tag_end) else { break };
        let attrs = &html[from..tag_end];
        let text = &lower[tag_end + 1..close];
        from = close;
        if !text.contains("demo") {
            continue;
        }
        let la = attrs.to_ascii_lowercase();
        let Some(h) = la.find("href") else { continue };
        let rest = attrs[h + 4..].trim_start();
        let Some(rest) = rest.strip_prefix('=') else { continue };
        let rest = rest.trim_start();
        let Some(q) = rest.chars().next().filter(|c| *c == '"' || *c == '\'') else { continue };
        let Some(end) = rest[1..].find(q) else { continue };
        let href = rest[1..1 + end].replace("&amp;", "&");
        let hl = href.to_ascii_lowercase();
        if (hl.starts_with("https://") || hl.starts_with("http://")) && !href.contains(char::is_whitespace) {
            return Some(href);
        }
    }
    None
}

#[cfg(test)]
mod card_tests {
    use super::demo_link;

    #[test]
    fn a_demo_link_is_found_by_its_text() {
        let html = r#"<p>See <a href="https://x.test/docs">the docs</a> or the <a class="b" href="https://demo.test/?a=1&amp;b=2">Live <b>demo</b></a>.</p>"#;
        assert_eq!(demo_link(html).as_deref(), Some("https://demo.test/?a=1&b=2"));
        assert_eq!(demo_link(r#"<a href="javascript:demo()">demo</a>"#), None);
        assert_eq!(demo_link(r#"<abbr>demo</abbr><a href='http://d.test'>Demo</a>"#).as_deref(), Some("http://d.test"));
        assert_eq!(demo_link("<p>no links</p>"), None);
    }
}
