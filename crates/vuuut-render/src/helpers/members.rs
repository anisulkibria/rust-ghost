//! Members-era helpers: search, sliders, polls, reviews, calendars, maps, mega menus, tables, comments, tiers, price, recommendations.

use super::*;

// ---------------------------------------------------------------------------
// members-era helpers
// ---------------------------------------------------------------------------

/// `{{search}}` — the button Ghost's search script binds to.
pub struct SearchHelper;
impl HelperDef for SearchHelper {
    fn call<'reg: 'rc, 'rc>(
        &self,
        _h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        _ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        write_out(rc, out, SEARCH_BUTTON, false)
    }
}

pub(crate) const SEARCH_BUTTON: &str = concat!(
    r#"<button class="gh-search-icon" aria-label="search" data-ghost-search "#,
    r#"style="display: inline-flex; justify-content: center; align-items: center; width: 32px; "#,
    r#"height: 32px; padding: 0; border: 0; color: inherit; background-color: transparent; "#,
    r#"cursor: pointer; outline: none;">"#,
    r#"<svg width="20" height="20" fill="none" viewBox="0 0 24 24">"#,
    r#"<path d="M14.949 14.949a1 1 0 0 1 1.414 0l6.344 6.344a1 1 0 0 1-1.414 1.414l-6.344-6.344a1 1 0 0 1 0-1.414Z" fill="currentColor"/>"#,
    r#"<path d="M10 3a7 7 0 1 0 0 14 7 7 0 0 0 0-14Zm-9 7a9 9 0 1 1 18 0 9 9 0 0 1-18 0Z" fill="currentColor"/>"#,
    r#"</svg></button>"#
);

/// `{{slider "spring-sale"}}` — a slider from Tools → Slider & Carousel,
/// named by its theme handle (or id). Writes only the placeholder
/// (`vuuut_core::sliders::placeholder`); the site swaps it for the slider as
/// it is now each time the page is served, and a draft or missing slider
/// leaves nothing behind. A malformed handle writes nothing at all.
pub struct SliderHelper;
impl HelperDef for SliderHelper {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        _ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let handle = h.param(0).map(|p| value_to_plain(p.value())).unwrap_or_default();
        match vuuut_core::sliders::placeholder(handle.trim()) {
            Some(html) => write_out(rc, out, &html, false),
            None => Ok(()),
        }
    }
}

/// `{{poll "favourite-topic"}}` — a poll from Tools → Polls, by its handle
/// (or id). Writes only the placeholder (`vuuut_core::polls::placeholder`);
/// the site swaps it for the poll as it is now, so its schedule, results and
/// edits show without touching the theme. A draft, a missing poll or a
/// malformed handle leaves nothing behind.
pub struct PollHelper;
impl HelperDef for PollHelper {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        _ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let handle = h.param(0).map(|p| value_to_plain(p.value())).unwrap_or_default();
        match vuuut_core::polls::placeholder(handle.trim()) {
            Some(html) => write_out(rc, out, &html, false),
            None => Ok(()),
        }
    }
}

/// `{{review_list "site" layout="carousel" limit=6 min=4 form=true}}` —
/// reviews from Tools → Reviews. The first parameter says which: `site` (the
/// business, the default), `featured`, `all`, a kind (`course`, `show`…) or
/// one thing (`course:<id>`). `layout` is grid, list, carousel, quote or
/// badge; `summary=false` hides the score; `form=true` lets visitors write
/// one. Writes only the placeholder; the site draws the reviews as they are
/// now, so approving one updates every page.
///
/// Named `review_list` rather than `reviews` because `{{reviews}}` is the
/// review count on an LMS course in themes that already exist.
pub struct ReviewListHelper;
impl HelperDef for ReviewListHelper {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        _ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let text = |k: &str| h.hash_get(k).map(|p| value_to_plain(p.value()));
        let flag = |k: &str, default: bool| match h.hash_get(k).map(|p| p.value()) {
            Some(Value::Bool(b)) => *b,
            Some(v) => matches!(value_to_plain(v).as_str(), "true" | "1" | "yes"),
            None => default,
        };
        let e = vuuut_core::reviews::Embed {
            of: h.param(0).map(|p| value_to_plain(p.value())).filter(|v| !v.trim().is_empty()).unwrap_or_else(|| "site".into()).trim().to_string(),
            layout: text("layout").unwrap_or_else(|| "grid".into()),
            limit: text("limit").and_then(|v| v.parse().ok()).unwrap_or(6),
            min: text("min").and_then(|v| v.parse().ok()).unwrap_or(0),
            summary: flag("summary", true),
            form: flag("form", false),
        };
        write_out(rc, out, &vuuut_core::reviews::placeholder(&e), false)
    }
}

/// `{{calendar "term-dates" view="list"}}` — a calendar from Tools →
/// Calendars, by its handle (or id). `view` is month, list or agenda (a short
/// "coming up"); without it the calendar's own default. Writes only the
/// placeholder, which the site swaps for the calendar as it is now.
pub struct CalendarHelper;
impl HelperDef for CalendarHelper {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        _ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let handle = h.param(0).map(|p| value_to_plain(p.value())).unwrap_or_default();
        let view = h.hash_get("view").map(|p| value_to_plain(p.value())).unwrap_or_default();
        match vuuut_core::calendars::placeholder(handle.trim(), view.trim()) {
            Some(html) => write_out(rc, out, &html, false),
            None => Ok(()),
        }
    }
}

/// `{{map "our-shops"}}` — a map from Tools → Maps, by its handle (or id).
/// `{{map lat=… lng=… title="…"}}` draws one point instead, in the site's
/// map style — what a theme uses for a listing or a venue whose coordinates
/// it has. Writes only the placeholder; the site draws the map.
pub struct MapHelper;
impl HelperDef for MapHelper {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        _ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let text = |k: &str| h.hash_get(k).map(|p| value_to_plain(p.value())).unwrap_or_default();
        if let Some((lat, lng)) = vuuut_core::maps::coords(&text("lat"), &text("lng")) {
            let zoom = text("zoom").parse::<i64>().unwrap_or(15);
            return write_out(rc, out, &vuuut_core::maps::point_placeholder(lat, lng, zoom, &text("title")), false);
        }
        // A bare `{{{map}}}` is the current item's own `map` field (a venue,
        // a listing, a property) — handlebars calls the helper whenever one
        // has the name, so without this it printed nothing.
        let Some(param) = h.param(0) else {
            let own = rc.evaluate(_ctx, "map").map(|v| v.as_json().clone()).unwrap_or(Value::Null);
            return match own.as_str() {
                Some(html) if html.contains("kg-map-card") => write_out(rc, out, html, false),
                _ => Ok(()),
            };
        };
        let handle = value_to_plain(param.value());
        match vuuut_core::maps::placeholder(handle.trim()) {
            Some(html) => write_out(rc, out, &html, false),
            None => Ok(()),
        }
    }
}

/// `{{mega_menu "main"}}` — a mega menu from Tools → Navigations & Menus,
/// by its handle (or id), anywhere in a theme. Like `{{slider}}` it writes
/// only the placeholder (`vuuut_core::menus::mega::placeholder`), which the site
/// swaps for the menu as it is now. With no handle it names the menu chosen
/// to replace the primary navigation, and writes nothing when there is none.
pub struct MegaMenuHelper;
impl HelperDef for MegaMenuHelper {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let mut handle = h.param(0).map(|p| value_to_plain(p.value())).unwrap_or_default();
        if handle.trim().is_empty() {
            handle = root_get(rc, ctx, "site.mega_menu").as_str().unwrap_or_default().to_string();
        }
        match vuuut_core::menus::mega::placeholder(handle.trim()) {
            Some(html) => write_out(rc, out, &html, false),
            None => Ok(()),
        }
    }
}

/// `{{table "price-list"}}` — a table from Tools → Tables, named by its theme
/// handle (or id). Like `{{slider}}`, it writes only the placeholder
/// (`vuuut_core::tables::placeholder`); the site swaps it for the table as it
/// is now each time the page is served. A draft, missing or malformed handle
/// leaves nothing behind.
pub struct TableHelper;
impl HelperDef for TableHelper {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        _ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let handle = h.param(0).map(|p| value_to_plain(p.value())).unwrap_or_default();
        match vuuut_core::tables::placeholder(handle.trim()) {
            Some(html) => write_out(rc, out, &html, false),
            None => Ok(()),
        }
    }
}

/// `{{comment_count}}` — the placeholder Ghost's comment-counts script fills.
pub struct CommentCount;
impl HelperDef for CommentCount {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let this = current_value(rc, ctx);
        let id = this.get("id").and_then(|v| v.as_str()).unwrap_or_default();
        let empty = hash_str(h, "empty").unwrap_or_default();
        let singular = hash_str(h, "singular").unwrap_or_else(|| "comment".into());
        let plural = hash_str(h, "plural").unwrap_or_else(|| "comments".into());
        let autowrap = hash_str(h, "autowrap").as_deref() != Some("false");
        let tag = if autowrap {
            hash_str(h, "autowrap").unwrap_or_else(|| "span".into())
        } else {
            "script".into()
        };
        let class_name = hash_str(h, "class").unwrap_or_default();
        let html = format!(
            concat!(
                r#"<script data-ghost-comment-count="{id}" data-ghost-comment-count-empty="{empty}" "#,
                r#"data-ghost-comment-count-singular="{singular}" data-ghost-comment-count-plural="{plural}" "#,
                r#"data-ghost-comment-count-tag="{tag}" data-ghost-comment-count-class-name="{class_name}" "#,
                r#"data-ghost-comment-count-autowrap="{autowrap}"></script>"#,
            ),
            id = html_escape(id),
            empty = html_escape(&empty),
            singular = html_escape(&singular),
            plural = html_escape(&plural),
            tag = html_escape(&tag),
            class_name = html_escape(&class_name),
            autowrap = autowrap,
        );
        write_out(rc, out, &html, false)
    }
}

/// `{{comments}}` — the script tag that mounts Ghost's comments widget.
///
/// The widget itself is `comments-ui`, served from `/public/apps/` like Portal and
/// Sodo Search. It inserts a `<div id="ghost-comments-root">` immediately
/// before its own script tag and renders the thread into it, reading every
/// setting it needs off the `data-*` attributes here. Which means this
/// helper's whole job is to emit those attributes correctly: the widget talks
/// to `/members/api/comments/*` on the site origin and to
/// `/vuuut/api/admin/comments/*` through the auth frame, and it finds both
/// from `data-ghost-comments` and `data-admin`.
///
/// Three gates, all Ghost's:
///
/// * only on a post — `comment_id` is the marker, since a page has none;
/// * only when `comments_enabled` is not `off`;
/// * only when the visitor has access to the post, so the form is not
///   offered next to a paywall.
///
/// Options are `{{comments mode="dark" saturation=40 count=false
/// title="Discussion"}}`. `title` is deliberately the *string* `"null"` when
/// unset — the widget tests for exactly that to decide between its own
/// default heading and a theme-supplied one, so an omitted attribute would
/// mean something different.
pub struct CommentsHelper;
impl HelperDef for CommentsHelper {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let this = current_value(rc, ctx);
        let post = this.get("post").filter(|p| p.is_object()).unwrap_or(&this);

        // Ghost keys "is this a post?" off `comment_id` rather than the
        // context, because the helper can be called from a partial that has
        // no idea what it is rendering inside.
        let has_comment_id = post
            .get("comment_id")
            .and_then(|v| v.as_str())
            .map(|s| !s.is_empty())
            .unwrap_or(false);
        if !has_comment_id {
            return Ok(());
        }
        // A gated post renders its upgrade CTA instead; offering a comment
        // box under it would invite writing a comment that cannot be posted.
        if post.get("access") == Some(&Value::Bool(false)) {
            return Ok(());
        }

        let site = root_get(rc, ctx, "site");
        let enabled = site.get("comments_enabled").and_then(|v| v.as_str()).unwrap_or("off");
        if enabled == "off" {
            return Ok(());
        }
        // Tools → Comments can keep the thread for members, or paid members.
        let member = root_get(rc, ctx, "member");
        let status = member.get("status").and_then(|v| v.as_str());
        let visibility = site.get("comments_visibility").and_then(|v| v.as_str()).unwrap_or("everyone");
        if !vuuut_core::comments::may_read(visibility, status) {
            return Ok(());
        }

        // Without a Content API key the widget loads but every request it
        // makes 401s, so emit nothing rather than a tag that cannot work —
        // the same call `ghost_head` makes about Portal.
        let frontend_key = root_get(rc, ctx, "frontendKey").as_str().unwrap_or("").to_string();
        if frontend_key.is_empty() {
            return Ok(());
        }

        let origin = site.get("url").and_then(|v| v.as_str()).unwrap_or("").trim_end_matches('/').to_string();
        let subdir = vuuut_core::url::subdir();

        let mode = hash_str(h, "mode").unwrap_or_default();
        let color_scheme = match mode.as_str() {
            "dark" | "light" => mode,
            _ => "auto".to_string(),
        };
        // `parseInt` of a non-number is NaN in Ghost, which falls back to 60.
        let saturation = hash_value(h, "saturation")
            .and_then(|v| match v {
                Value::Number(n) => n.as_i64(),
                Value::String(s) => s.trim().parse::<i64>().ok(),
                _ => None,
            })
            .unwrap_or(60);
        // Only an explicit `count=false` turns the header count off.
        let count = hash_value(h, "count") != Some(Value::Bool(false));
        let title = match hash_value(h, "title") {
            Some(Value::String(t)) => t,
            _ => "null".to_string(),
        };

        let attrs = data_attributes_keep_empty(&[
            ("locale", site.get("locale").and_then(|v| v.as_str()).unwrap_or("en").to_string()),
            ("ghost-comments", format!("{origin}{subdir}/")),
            ("api", format!("{origin}{subdir}/vuuut/api/content/")),
            ("admin", format!("{}/", site["admin_url"].as_str().unwrap_or(&format!("{origin}{subdir}/vuuut")).trim_end_matches('/'))),
            ("key", frontend_key),
            ("title", title),
            ("count", count.to_string()),
            ("post-id", post.get("id").and_then(|v| v.as_str()).unwrap_or_default().to_string()),
            ("color-scheme", color_scheme),
            ("avatar-saturation", saturation.to_string()),
            ("accent-color", site.get("accent_color").and_then(|v| v.as_str()).unwrap_or("").to_string()),
            ("comments-enabled", enabled.to_string()),
            ("publication", site.get("title").and_then(|v| v.as_str()).unwrap_or("").to_string()),
        ]);

        // Ghost's own whitespace: the helper returns a template literal that
        // opens with a newline and closes with one.
        let html = format!(
            "\n        <script defer src=\"{}\" {attrs} crossorigin=\"anonymous\"></script>\n    ",
            crate::apps::comments_script_url()
        );
        write_out(rc, out, &html, false)
    }
}

/// `data_attributes`, but keeping empty values.
///
/// Ghost's `getDataAttributes` only skips `undefined`, so an unset accent
/// colour still emits `data-accent-color=""` — and `data-title="null"` is
/// load-bearing rather than noise. Unlike Ghost this escapes the values:
/// Ghost interpolates them into the attribute raw, which puts the
/// publication title one quote mark away from breaking out of it. The
/// browser decodes `dataset` either way, so the widget reads the same string.
pub(crate) fn data_attributes_keep_empty(pairs: &[(&str, String)]) -> String {
    pairs
        .iter()
        .map(|(k, v)| format!(r#"data-{}="{}""#, k, html_escape(v)))
        .collect::<Vec<_>>()
        .join(" ")
}

/// `{{tiers}}` — the names of the tiers a post is available to.
pub struct TiersHelper;
impl HelperDef for TiersHelper {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let this = current_value(rc, ctx);
        let names: Vec<String> = this
            .get("tiers")
            .and_then(|t| t.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|t| t.get("name").and_then(|n| n.as_str()))
                    .map(escape_expression)
                    .collect()
            })
            .unwrap_or_default();
        if names.is_empty() {
            return Ok(());
        }

        let separator = hash_str(h, "separator").unwrap_or_else(|| ", ".into());
        let last_separator = hash_str(h, "lastSeparator").unwrap_or_else(|| " and ".into());
        let prefix = hash_str(h, "prefix").unwrap_or_default();

        // the default suffix carries the singular/plural word
        let (body, default_suffix) = if names.len() == 1 {
            (names[0].clone(), " tier")
        } else {
            let (firsts, last) = names.split_at(names.len() - 1);
            (format!("{}{last_separator}{}", firsts.join(&separator), last[0]), " tiers")
        };
        let suffix = hash_str(h, "suffix").unwrap_or_else(|| default_suffix.to_string());
        write_out(rc, out, &format!("{prefix}{body}{suffix}"), false)
    }
}

/// `{{price 2100 currency="USD"}}` — an amount in the currency's major unit.
pub struct PriceHelper;
impl HelperDef for PriceHelper {
    fn call_inner<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        _ctx: &'rc Context,
        _rc: &mut RenderContext<'reg, 'rc>,
    ) -> Result<handlebars::ScopedJson<'rc>, handlebars::RenderError> {
        let arg = h.param(0).map(|p| p.value().clone()).unwrap_or(Value::Null);
        // either a bare amount or a plan/tier object carrying one
        let (amount, currency) = match &arg {
            Value::Number(n) => (n.as_f64(), hash_str(h, "currency")),
            Value::Object(_) => (
                arg.get("amount").and_then(|a| a.as_f64()),
                arg.get("currency")
                    .and_then(|c| c.as_str())
                    .map(str::to_string)
                    .or_else(|| hash_str(h, "currency")),
            ),
            _ => (None, hash_str(h, "currency")),
        };
        let unit = match hash_str(h, "currencyFormat").as_deref() {
            Some("code") => currency.clone().unwrap_or_default(),
            Some("name") => currency
                .as_deref()
                .map(|c| {
                    let name = currency_name(c);
                    if name.is_empty() { c.to_string() } else { name.to_string() }
                })
                .unwrap_or_default(),
            // Intl's default is the symbol
            _ => currency.as_deref().map(currency_symbol).unwrap_or_default().to_string(),
        };

        let Some(amount) = amount else {
            // `{{price currency="USD"}}` with no amount is how a theme asks
            // for just the unit; Ghost formats zero and strips the digits out.
            if currency.is_some() {
                return Ok(handlebars::ScopedJson::Derived(json!(unit.trim().to_string())));
            }
            tracing::warn!("attribute is required e.g. {{{{price plan.amount}}}}");
            return Ok(handlebars::ScopedJson::Derived(json!("")));
        };

        // amounts are stored in the currency's minor unit
        let major = amount / 100.0;
        // `numberFormat="long"` is Intl's default precision; "short" drops the
        // decimals from a whole amount
        let decimals = if hash_str(h, "numberFormat").as_deref() == Some("long") {
            2
        } else if major.fract().abs() < f64::EPSILON {
            0
        } else {
            2
        };
        let number = group_digits(major, decimals);
        // a symbol sits against the number, a code or name reads as a word
        let formatted = match unit.as_str() {
            "" => number,
            u if u.chars().next().is_some_and(char::is_alphabetic) => format!("{} {number}", u.trim()),
            u => format!("{u}{number}"),
        };
        Ok(handlebars::ScopedJson::Derived(json!(formatted)))
    }
}

/// Render a number the way `Intl.NumberFormat` does for an English locale:
/// comma-grouped thousands and a dot before the decimals.
///
/// Ghost formats prices through `Intl`, which groups; without this a yearly
/// plan of 120000 minor units printed as `$1200` instead of `$1,200`.
pub(crate) fn group_digits(value: f64, decimals: usize) -> String {
    let rendered = format!("{:.*}", decimals, value.abs());
    let (whole, fraction) = match rendered.split_once('.') {
        Some((w, f)) => (w, Some(f)),
        None => (rendered.as_str(), None),
    };
    let mut grouped = String::with_capacity(whole.len() + whole.len() / 3 + 4);
    for (i, ch) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(ch);
    }
    if let Some(f) = fraction {
        grouped.push('.');
        grouped.push_str(f);
    }
    if value.is_sign_negative() && value != 0.0 {
        grouped.insert(0, '-');
    }
    grouped
}

/// Currency names for `{{price plan currencyFormat="name"}}`, covering the
/// currencies Stripe settles in that Ghost sites actually price with.
/// Anything else falls back to its code, which is what a reader needs anyway.
pub(crate) fn currency_name(code: &str) -> &str {
    match code.to_ascii_uppercase().as_str() {
        "USD" => "US dollars",
        "EUR" => "euros",
        "GBP" => "British pounds",
        "AUD" => "Australian dollars",
        "CAD" => "Canadian dollars",
        "NZD" => "New Zealand dollars",
        "SGD" => "Singapore dollars",
        "HKD" => "Hong Kong dollars",
        "JPY" => "Japanese yen",
        "CNY" => "Chinese yuan",
        "INR" => "Indian rupees",
        "BRL" => "Brazilian reais",
        "MXN" => "Mexican pesos",
        "KRW" => "South Korean won",
        "RUB" => "Russian rubles",
        "SEK" => "Swedish kronor",
        "NOK" => "Norwegian kroner",
        "DKK" => "Danish kroner",
        "CHF" => "Swiss francs",
        _ => "",
    }
}

pub(crate) fn currency_symbol(code: &str) -> &'static str {
    match code.to_ascii_uppercase().as_str() {
        "USD" | "AUD" | "CAD" | "NZD" | "SGD" | "HKD" | "MXN" => "$",
        "EUR" => "€",
        "GBP" => "£",
        "JPY" | "CNY" => "¥",
        "INR" => "₹",
        "BRL" => "R$",
        "KRW" => "₩",
        "RUB" => "₽",
        "SEK" | "NOK" | "DKK" => "kr",
        "CHF" => "CHF ",
        _ => "",
    }
}

/// `{{total_members}}` / `{{total_paid_members}}` — Ghost rounds these so a
/// site never advertises an exact member count.
pub struct TotalMembers {
    pub paid: bool,
}
impl HelperDef for TotalMembers {
    fn call<'reg: 'rc, 'rc>(
        &self,
        _h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let key = if self.paid { "paid_members" } else { "total_members" };
        let total = root_get(rc, ctx, &format!("site.{key}")).as_i64().unwrap_or(0);
        write_out(rc, out, &member_count_rounding(total), false)
    }
}

/// Ghost's `memberCountRounding`: exact below 1,000, then rounded down to a
/// readable figure.
pub(crate) fn member_count_rounding(count: i64) -> String {
    match count {
        c if c < 1_000 => c.to_string(),
        c if c < 10_000 => format!("{:.1}k", (c as f64 / 100.0).floor() / 10.0),
        c if c < 1_000_000 => format!("{}k", c / 1_000),
        c => format!("{:.1}m", (c as f64 / 100_000.0).floor() / 10.0),
    }
}

/// `{{content_api_url}}` / `{{content_api_key}}`.
pub struct ContentApi {
    pub is_url: bool,
    pub key: String,
}
impl HelperDef for ContentApi {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        if !self.is_url {
            return write_out(rc, out, &self.key, false);
        }
        // the Content API URL is absolute unless the theme says otherwise
        let relative = h.hash_get("absolute").is_some() && !hash_flag(h, "absolute");
        let path = "/vuuut/api/content/";
        if relative {
            return write_out(rc, out, path, false);
        }
        let origin = root_get(rc, ctx, "site.url").as_str().unwrap_or_default().to_string();
        write_out(rc, out, &format!("{}{path}", origin.trim_end_matches('/')), false)
    }
}

/// `{{cancel_link}}` — the subscription cancel/continue toggle.
pub struct CancelLink;
impl HelperDef for CancelLink {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let this = current_value(rc, ctx);
        let mut data = Map::new();
        data.insert("id".into(), this.get("id").cloned().unwrap_or(Value::Null));
        data.insert(
            "cancel_at_period_end".into(),
            this.get("cancel_at_period_end").cloned().unwrap_or(Value::Bool(false)),
        );
        data.insert("class".into(), json!(hash_str(h, "class").unwrap_or_else(|| "gh-cancel-link".into())));
        data.insert("errorClass".into(), json!(hash_str(h, "errorClass").unwrap_or_else(|| "gh-error".into())));
        data.insert(
            "cancelLabel".into(),
            json!(hash_str(h, "cancelLabel").unwrap_or_else(|| "Cancel subscription".into())),
        );
        data.insert(
            "continueLabel".into(),
            json!(hash_str(h, "continueLabel").unwrap_or_else(|| "Continue subscription".into())),
        );

        let mut block = handlebars::BlockContext::new();
        block.set_base_value(Value::Object(data));
        rc.push_block(block);
        let rendered = r.get_template("cancel_link").map(|tpl| tpl.render(r, ctx, rc, out));
        rc.pop_block();
        rendered.transpose()?;
        Ok(())
    }
}

/// `{{recommendations}}` — renders the recommendations partial.
///
/// Matches `core/frontend/helpers/recommendations.js`, including its
/// options: `limit` (default 5), `order` (default `created_at desc`), `filter`
/// and `page`. The helper runs its own browse rather than reading a fixed list
/// off the scope, which is what makes those options mean anything — before,
/// `{{recommendations limit=10}}` still rendered the route's five. The
/// prepared scope is still honoured when no option narrows the query, so a
/// route that already loaded the list does not pay for a second one.
pub struct Recommendations {
    deps: HelperDeps,
}

impl Recommendations {
    pub fn new(deps: HelperDeps) -> Self {
        Self { deps }
    }
}

impl HelperDef for Recommendations {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let this = current_value(rc, ctx);
        let hash_opt = |name: &str| h.hash_get(name).map(|v| v.value().clone());
        let queried = ["limit", "order", "filter", "page"].iter().any(|k| hash_opt(k).is_some());

        let (items, pagination) = if queried {
            let q = vuuut_db::repos::recommendations::BrowseRecommendations {
                filter: hash_opt("filter")
                    .as_ref()
                    .and_then(Value::as_str)
                    .filter(|f| !f.trim().is_empty())
                    .and_then(|f| vuuut_nql::parse(f).ok()),
                order: hash_opt("order").as_ref().and_then(Value::as_str).map(str::to_string),
                limit: hash_opt("limit")
                    .as_ref()
                    .map(|v| match v {
                        Value::String(s) if s.eq_ignore_ascii_case("all") => -1,
                        Value::String(s) => s.parse().unwrap_or(5),
                        Value::Number(n) => n.as_i64().unwrap_or(5),
                        _ => 5,
                    })
                    .unwrap_or(5),
                page: hash_opt("page")
                    .as_ref()
                    .map(|v| match v {
                        Value::String(s) => s.parse().unwrap_or(1),
                        Value::Number(n) => n.as_i64().unwrap_or(1),
                        _ => 1,
                    })
                    .unwrap_or(1),
            };
            let deps = self.deps.clone();
            let runtime = deps.runtime.clone();
            let query = q.clone();
            let result = runtime.block_on(async move {
                vuuut_db::repos::recommendations::browse(&deps.pool, &query).await
            });
            match result {
                Ok((items, total)) => {
                    let limit = if q.limit > 0 { q.limit } else { total.max(1) };
                    (
                        Value::Array(items),
                        vuuut_core::models::pagination_json(q.page, limit, total),
                    )
                }
                // Upstream logs and renders nothing when the browse fails.
                Err(_) => return Ok(()),
            }
        } else {
            let items = this
                .get("recommendations")
                .cloned()
                .or_else(|| Some(root_get(rc, ctx, "recommendations")))
                .filter(|v| v.is_array())
                .unwrap_or(Value::Array(vec![]));
            let total = items.as_array().map(|a| a.len() as i64).unwrap_or(0);
            (items, vuuut_core::models::pagination_json(1, total.max(1), total))
        };

        if items.as_array().is_some_and(|a| a.is_empty()) {
            return Ok(());
        }

        let mut data = Map::new();
        data.insert("recommendations".into(), items);
        data.insert("pagination".into(), pagination);
        for (k, v) in h.hash() {
            data.insert((*k).to_string(), v.value().clone());
        }
        let mut block = handlebars::BlockContext::new();
        block.set_base_value(Value::Object(data));
        rc.push_block(block);
        let rendered = r.get_template("recommendations").map(|tpl| tpl.render(r, ctx, rc, out));
        rc.pop_block();
        rendered.transpose()?;
        Ok(())
    }
}
