//! Tools → Properties: IDX — MLS listings on the site. The rules.
//!
//! IDX ("Internet Data Exchange") lets a broker show the whole MLS on their
//! own site, under the MLS's rules: every listing from another brokerage
//! names who listed it ("Listing courtesy of"), the MLS's disclaimer and
//! logo are shown, and so is when the data was last updated.
//!
//! What is here, all pure:
//!
//! * [`FeedInput`] — a feed connection from the admin form: the RESO Web
//!   API (OData with a bearer token), or a JSON or CSV export at an address.
//!   The address must be https and must not name this machine or a private
//!   network ([`public_host`]) — a feed is fetched by the server.
//! * [`map_record`] — one listing from any feed, read by its RESO Data
//!   Dictionary names (`ListPrice`, `BedroomsTotal`, `StandardStatus`,
//!   `Media`…) or the plain names exports use (`price`, `beds`, `photos`…),
//!   rebuilt into an [`IdxListing`]: numbers clamped, photos and tours
//!   https only, text bounded. A listing that is withdrawn, expired or
//!   cancelled maps to "take it down".
//! * [`to_input`] — an [`IdxListing`] as the [`PropertyInput`] the
//!   catalogue stores, so IDX listings and the agency's own look alike.
//! * [`reso_url`] — the OData query for a full or an incremental sync.
//! * [`parse_csv`], [`json_records`] — what the other two kinds send.
//! * [`disclaimer`], [`courtesy`] — the compliance lines.
//! * [`Frequency`] — how often a member's saved search emails new matches.

use crate::directory::{clean, clean_text, safe_url, slugify};
use crate::properties::{Market, PropertyInput, Purpose};
use serde_json::Value;

pub const SETTING_REGISTRATION: &str = "properties_idx_registration";
pub const SETTING_ALERTS: &str = "properties_idx_alerts";
pub const SETTING_MAP: &str = "properties_map";

/// Listings a feed may bring in, at most, per sync.
pub const MAX_PER_SYNC: usize = 5_000;
pub const PAGE_SIZE: usize = 200;

pub const DEFAULT_DISCLAIMER: &str = "The data relating to real estate for sale on this website comes in part from the Internet Data Exchange (IDX) program of {mls}. Listings held by brokerage firms other than {site} are marked as such and include the name of the listing brokerage. Information is deemed reliable but is not guaranteed and should be independently verified. Data last updated {updated}.";

#[derive(Debug, Clone, PartialEq)]
pub struct IdxSettings {
    /// Property pages a visitor may open before being asked to sign in; 0 = never.
    pub registration_after: i64,
    /// Members can save searches and be emailed new matches.
    pub alerts: bool,
    /// The map view of search results.
    pub map: bool,
}

impl IdxSettings {
    pub fn read(get: impl Fn(&str) -> Option<String>) -> IdxSettings {
        let raw = |k: &str| get(k).map(|v| v.trim().trim_matches('"').to_string());
        let flag = |k: &str, d: bool| match raw(k).as_deref() {
            Some("true") | Some("1") => true,
            Some("false") | Some("0") => false,
            _ => d,
        };
        IdxSettings {
            registration_after: raw(SETTING_REGISTRATION).and_then(|v| v.parse::<i64>().ok()).unwrap_or(0).clamp(0, 50),
            alerts: flag(SETTING_ALERTS, true),
            map: flag(SETTING_MAP, true),
        }
    }
}

// ---------------------------------------------------------------------------
// feeds
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeedKind {
    Reso,
    Json,
    Csv,
}

impl FeedKind {
    pub const ALL: [FeedKind; 3] = [FeedKind::Reso, FeedKind::Json, FeedKind::Csv];
    pub fn key(self) -> &'static str {
        match self {
            FeedKind::Reso => "reso",
            FeedKind::Json => "json",
            FeedKind::Csv => "csv",
        }
    }
    pub fn from_key(k: &str) -> FeedKind {
        match k.trim() {
            "json" => FeedKind::Json,
            "csv" => FeedKind::Csv,
            _ => FeedKind::Reso,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            FeedKind::Reso => "RESO Web API (OData)",
            FeedKind::Json => "JSON file or endpoint",
            FeedKind::Csv => "CSV export",
        }
    }
}

/// How often a feed syncs, in minutes; 0 = only when asked.
pub const SYNC_CHOICES: &[(i64, &str)] = &[
    (0, "Only when I press Sync"),
    (60, "Every hour"),
    (180, "Every 3 hours"),
    (360, "Every 6 hours"),
    (720, "Twice a day"),
    (1440, "Once a day"),
];

/// Is `url` an https address on the public internet? Feeds are fetched by
/// this server, so an address naming the machine itself or a private
/// network is refused (no reaching the admin, a database or cloud metadata
/// through a feed).
pub fn public_host(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    let Some(rest) = lower.strip_prefix("https://") else { return false };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.contains('@') || authority.is_empty() {
        return false;
    }
    let host = if let Some(v6) = authority.strip_prefix('[') {
        v6.split(']').next().unwrap_or("").to_string()
    } else {
        authority.rsplit_once(':').map(|(h, _)| h).unwrap_or(authority).to_string()
    };
    let host = host.trim_end_matches('.');
    if host.is_empty()
        || host == "localhost"
        || host.ends_with(".localhost")
        || host.ends_with(".local")
        || host.ends_with(".internal")
        || host.ends_with(".lan")
        || !host.contains(['.', ':'])
    {
        return false;
    }
    if let Ok(ip) = host.parse::<std::net::IpAddr>() {
        return match ip {
            std::net::IpAddr::V4(v4) => {
                !(v4.is_private()
                    || v4.is_loopback()
                    || v4.is_link_local()
                    || v4.is_unspecified()
                    || v4.is_broadcast()
                    || v4.is_documentation()
                    || v4.octets()[0] == 100 && (64..=127).contains(&v4.octets()[1])
                    || v4.octets()[0] == 0)
            }
            std::net::IpAddr::V6(v6) => {
                !(v6.is_loopback()
                    || v6.is_unspecified()
                    || (v6.segments()[0] & 0xfe00) == 0xfc00
                    || (v6.segments()[0] & 0xffc0) == 0xfe80
                    || v6.to_ipv4_mapped().is_some())
            }
        };
    }
    true
}

/// A feed from the admin's form. `token` is `None` when the form left it
/// blank on an existing feed: the stored one is kept.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FeedInput {
    pub name: String,
    pub kind: String,
    pub url: String,
    pub token: Option<String>,
    pub resource: String,
    pub odata_filter: String,
    pub office_id: String,
    pub mls_name: String,
    pub mls_logo: String,
    pub disclaimer: String,
    pub auto_publish: bool,
    pub include_closed: bool,
    pub sync_minutes: i64,
    pub status: String,
}

impl FeedInput {
    pub fn from_form(get: impl Fn(&str) -> Option<String>) -> Result<FeedInput, String> {
        let g = |k: &str| get(k).unwrap_or_default();
        let on = |k: &str| matches!(g(k).as_str(), "1" | "on" | "true");
        let name = clean(&g("name"), 120);
        if name.chars().count() < 2 {
            return Err("Give the feed a name, such as the MLS's.".into());
        }
        let kind = FeedKind::from_key(&g("kind"));
        let url = clean(&g("url"), 500);
        if !public_host(&url) || safe_url(&url).is_none_or(|u| u.is_empty()) {
            return Err("The feed address must be an https:// address on the internet.".into());
        }
        let resource = clean(&g("resource"), 40);
        let resource = if resource.is_empty() { "Property".to_string() } else { resource };
        if !resource.chars().all(|c| c.is_ascii_alphanumeric()) {
            return Err("The resource is a single word, such as Property.".into());
        }
        let odata_filter = clean(&g("odata_filter"), 1000);
        if odata_filter.chars().any(|c| matches!(c, '&' | '#' | '?' | '\\')) {
            return Err("The filter can't contain &, #, ? or \\.".into());
        }
        let office_id = clean(&g("office_id"), 60);
        if !office_id.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')) {
            return Err("The office ID is letters, numbers, dots, dashes and underscores.".into());
        }
        let token = clean(&g("token"), 2000);
        let mls_logo = crate::directory::safe_image(&g("mls_logo"))
            .ok_or("The MLS logo must be an https:// or /content/images/ address.")?;
        let minutes = g("sync_minutes")
            .trim()
            .parse::<i64>()
            .ok()
            .filter(|m| SYNC_CHOICES.iter().any(|(x, _)| x == m))
            .unwrap_or(360);
        Ok(FeedInput {
            name,
            kind: kind.key().into(),
            url,
            token: if token.is_empty() && g("keep_token") == "1" { None } else { Some(token) },
            resource,
            odata_filter,
            office_id,
            mls_name: clean(&g("mls_name"), 120),
            mls_logo,
            disclaimer: clean_text(&g("disclaimer"), 3000),
            auto_publish: on("auto_publish"),
            include_closed: on("include_closed"),
            sync_minutes: minutes,
            status: if g("status") == "paused" { "paused".into() } else { "active".into() },
        })
    }
}

fn enc(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'(' | b')' | b'\'' | b',' | b':' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// The first page of a RESO Web API query. `since` (an ISO timestamp) makes
/// it incremental: only what changed since then, closed listings included so
/// they can be taken down. A full sync asks for live listings only, unless
/// closed ones are kept.
pub fn reso_url(
    base: &str,
    resource: &str,
    extra_filter: &str,
    office_id: &str,
    since: Option<&str>,
    include_closed: bool,
) -> String {
    let base = base.trim().trim_end_matches('/');
    let mut filters: Vec<String> = Vec::new();
    if !extra_filter.trim().is_empty() {
        filters.push(format!("({})", extra_filter.trim()));
    }
    if !office_id.is_empty() {
        filters.push(format!("ListOfficeMlsId eq '{}'", office_id.replace('\'', "''")));
    }
    match since {
        Some(t) => filters.push(format!("ModificationTimestamp gt {t}")),
        None if !include_closed => filters.push("(StandardStatus eq 'Active' or StandardStatus eq 'ActiveUnderContract' or StandardStatus eq 'Pending' or StandardStatus eq 'ComingSoon')".into()),
        None => {}
    }
    let mut q = format!("$top={PAGE_SIZE}&$expand=Media&$orderby=ModificationTimestamp%20asc");
    if !filters.is_empty() {
        q.push_str(&format!("&$filter={}", enc(&filters.join(" and "))));
    }
    if base.contains('?') {
        format!("{base}&{q}")
    } else {
        format!("{base}/{resource}?{q}")
    }
}

/// The records in a JSON feed: a list, or a list under `value` (OData),
/// `listings`, `data`, `results`, `properties` or `bundle`.
pub fn json_records(v: &Value) -> Vec<Value> {
    if let Some(a) = v.as_array() {
        return a.clone();
    }
    for k in ["value", "listings", "data", "results", "properties", "bundle"] {
        if let Some(a) = v.get(k).and_then(Value::as_array) {
            return a.clone();
        }
    }
    Vec::new()
}

/// RFC 4180 CSV: quoted fields, doubled quotes, line breaks inside quotes.
pub fn parse_csv(text: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = text.trim_start_matches('\u{feff}').chars().peekable();
    while let Some(c) = chars.next() {
        if quoted {
            match c {
                '"' if chars.peek() == Some(&'"') => {
                    field.push('"');
                    chars.next();
                }
                '"' => quoted = false,
                _ => field.push(c),
            }
            continue;
        }
        match c {
            '"' if field.is_empty() => quoted = true,
            ',' => row.push(std::mem::take(&mut field)),
            '\r' => {}
            '\n' => {
                row.push(std::mem::take(&mut field));
                if row.iter().any(|f| !f.trim().is_empty()) {
                    rows.push(std::mem::take(&mut row));
                } else {
                    row.clear();
                }
            }
            _ => field.push(c),
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        if row.iter().any(|f| !f.trim().is_empty()) {
            rows.push(row);
        }
    }
    rows
}

/// A CSV export as JSON objects keyed by its header row.
pub fn csv_records(text: &str) -> Vec<Value> {
    let rows = parse_csv(text);
    let Some((head, body)) = rows.split_first() else { return Vec::new() };
    body.iter()
        .map(|r| {
            Value::Object(
                head.iter()
                    .enumerate()
                    .map(|(i, h)| (h.trim().to_string(), Value::String(r.get(i).cloned().unwrap_or_default())))
                    .collect(),
            )
        })
        .collect()
}

// ---------------------------------------------------------------------------
// one listing
// ---------------------------------------------------------------------------

/// A listing as a feed described it, rebuilt.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct IdxListing {
    pub key: String,
    pub mls_number: String,
    /// `None`: withdrawn, expired, cancelled… — take it down.
    pub market: Option<Market>,
    pub purpose: String,
    pub type_name: String,
    pub price_cents: i64,
    pub bedrooms: i64,
    pub bathrooms: i64,
    pub half_baths: i64,
    pub area: i64,
    pub lot_area: i64,
    pub year_built: i64,
    pub parking: i64,
    pub floors: i64,
    pub tax_cents: i64,
    pub hoa_cents: i64,
    pub address: String,
    pub city: String,
    pub region: String,
    pub postal_code: String,
    pub country: String,
    pub neighborhood: String,
    pub latitude: String,
    pub longitude: String,
    pub remarks: String,
    pub photos: Vec<String>,
    pub tour_url: String,
    pub features: Vec<String>,
    pub list_office: String,
    pub list_office_id: String,
    pub list_agent: String,
    pub list_date: String,
    pub modified: String,
}

fn pick<'a>(v: &'a Value, keys: &[&str]) -> Option<&'a Value> {
    let obj = v.as_object()?;
    for k in keys {
        if let Some(x) = obj.get(*k).filter(|x| !x.is_null() && x.as_str().is_none_or(|s| !s.trim().is_empty())) {
            return Some(x);
        }
    }
    // Exports are not always careful with case.
    for k in keys {
        if let Some((_, x)) = obj.iter().find(|(name, x)| name.eq_ignore_ascii_case(k) && !x.is_null()) {
            return Some(x);
        }
    }
    None
}

fn text(v: &Value, keys: &[&str], max: usize) -> String {
    match pick(v, keys) {
        Some(Value::String(s)) => clean(s, max),
        Some(Value::Number(n)) => clean(&n.to_string(), max),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Array(a)) => clean(&a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(", "), max),
        _ => String::new(),
    }
}

fn number(v: &Value, keys: &[&str]) -> Option<f64> {
    match pick(v, keys)? {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().trim_start_matches(['$', '£', '€']).replace([',', ' '], "").parse::<f64>().ok(),
        _ => None,
    }
    .filter(|n| n.is_finite())
}

fn count(v: &Value, keys: &[&str], hi: i64) -> i64 {
    number(v, keys).map(|n| (n.round() as i64).clamp(0, hi)).unwrap_or(0)
}

fn yes(v: &Value, keys: &[&str]) -> bool {
    match pick(v, keys) {
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) => matches!(s.trim().to_ascii_lowercase().as_str(), "true" | "yes" | "y" | "1"),
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x > 0.0),
        _ => false,
    }
}

/// "Closed", "Active Under Contract", "active_under_contract" → `closedactiveundercontract`-free keys.
fn squash(s: &str) -> String {
    s.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_lowercase()
}

/// RESO `StandardStatus` (or an export's status) → where it is in the market.
pub fn market_for(status: &str, purpose: Purpose) -> Option<Market> {
    match squash(status).as_str() {
        "" | "active" | "comingsoon" | "new" | "forsale" | "forrent" | "available" | "backonmarket" | "priceChange" => {
            Some(Market::Available)
        }
        "activeundercontract"
        | "pending"
        | "undercontract"
        | "contingent"
        | "underoffer"
        | "sold stc"
        | "soldstc"
        | "letagreed" => Some(Market::UnderOffer),
        "closed" | "sold" | "leased" | "rented" | "let" => {
            Some(if purpose == Purpose::Rent { Market::Let } else { Market::Sold })
        }
        _ => None,
    }
}

/// RESO `PropertyType` / `PropertySubType` → one of the catalogue's types.
pub fn type_name(property_type: &str, sub_type: &str) -> &'static str {
    let s = format!("{} {}", sub_type.to_ascii_lowercase(), property_type.to_ascii_lowercase());
    if s.contains("condo")
        || s.contains("apartment")
        || s.contains("flat")
        || s.contains("co-op")
        || s.contains("cooperative")
    {
        "Apartment"
    } else if s.contains("townho") || s.contains("row") || s.contains("duplex") || s.contains("attached") {
        "Townhouse"
    } else if s.contains("multi") || s.contains("income") || s.contains("triplex") || s.contains("quadruplex") {
        "Multi-family"
    } else if s.contains("land") || s.contains("lot") || s.contains("farm") || s.contains("ranch") {
        "Land"
    } else if s.contains("commercial")
        || s.contains("business")
        || s.contains("office")
        || s.contains("retail")
        || s.contains("industrial")
    {
        "Commercial"
    } else if s.contains("mobile") || s.contains("manufactured") {
        "Manufactured home"
    } else {
        "House"
    }
}

/// One feed record → a listing, or why it was skipped.
pub fn map_record(v: &Value) -> Result<IdxListing, &'static str> {
    let key = text(
        v,
        &["ListingKey", "ListingKeyNumeric", "listing_key", "key", "id", "ID", "ListingId", "mls_number", "mls", "MLS"],
        120,
    );
    if key.is_empty() {
        return Err("no listing key");
    }
    let property_type = text(v, &["PropertyType", "property_type", "type", "Type"], 80);
    let sub_type = text(v, &["PropertySubType", "property_sub_type", "subtype", "style"], 80);
    let purpose = {
        let p =
            format!("{} {} {}", property_type, sub_type, text(v, &["purpose", "TransactionType", "listing_type"], 40))
                .to_ascii_lowercase();
        if p.contains("lease") || p.contains("rent") || p.contains("letting") {
            Purpose::Rent
        } else {
            Purpose::Sale
        }
    };
    let status = text(v, &["StandardStatus", "MlsStatus", "status", "Status", "market"], 40);
    let market = market_for(&status, purpose);
    let price = number(v, &["ListPrice", "price", "Price", "list_price", "LeasePrice", "rent", "ClosePrice"])
        .filter(|p| *p > 0.0 && *p < 1e11)
        .map(|p| (p * 100.0).round() as i64)
        .unwrap_or(0);
    let full = count(v, &["BathroomsFull", "bathrooms_full", "full_baths"], 99);
    let total_baths = number(
        v,
        &["BathroomsTotalInteger", "BathroomsTotalDecimal", "BathroomsTotal", "bathrooms", "baths", "Bathrooms"],
    )
    .unwrap_or(0.0)
    .clamp(0.0, 99.0);
    let half = count(v, &["BathroomsHalf", "bathrooms_half", "half_baths"], 20);
    let (bathrooms, half_baths) = if full > 0 {
        (full, half)
    } else {
        (
            total_baths.floor() as i64,
            if half > 0 {
                half
            } else if total_baths.fract() >= 0.5 {
                1
            } else {
                0
            },
        )
    };
    let lot = number(v, &["LotSizeSquareFeet", "lot_sqft", "lot_area", "lot_size"])
        .or_else(|| number(v, &["LotSizeAcres", "lot_acres"]).map(|a| a * 43_560.0))
        .unwrap_or(0.0);
    let address = {
        let unparsed = text(v, &["UnparsedAddress", "address", "Address", "street_address"], 160);
        if !unparsed.is_empty() {
            unparsed
        } else {
            let parts = [
                text(v, &["StreetNumber"], 20),
                text(v, &["StreetDirPrefix"], 10),
                text(v, &["StreetName"], 80),
                text(v, &["StreetSuffix"], 20),
                text(v, &["StreetDirSuffix"], 10),
            ];
            let mut line = parts.iter().filter(|p| !p.is_empty()).cloned().collect::<Vec<_>>().join(" ");
            let unit = text(v, &["UnitNumber"], 20);
            if !unit.is_empty() {
                line.push_str(&format!(", Unit {unit}"));
            }
            line
        }
    };
    let coordinate = |keys: &[&str], limit: f64| {
        number(v, keys)
            .filter(|n| n.abs() <= limit && *n != 0.0)
            .map(|n| format!("{n:.6}").trim_end_matches('0').trim_end_matches('.').to_string())
            .unwrap_or_default()
    };
    // Photos: RESO Media (ordered), or a list / a separated string.
    let mut photos: Vec<(i64, String)> = Vec::new();
    if let Some(Value::Array(media)) = pick(v, &["Media", "media"]) {
        for (i, m) in media.iter().enumerate() {
            let category = text(m, &["MediaCategory"], 40).to_ascii_lowercase();
            if !category.is_empty() && !category.contains("photo") && !category.contains("image") {
                continue;
            }
            let url = text(m, &["MediaURL", "url", "Uri"], 600);
            let order = number(m, &["Order", "order"]).map(|o| o as i64).unwrap_or(i as i64);
            photos.push((order, url));
        }
    } else if let Some(p) = pick(v, &["photos", "Photos", "images", "image_urls", "PhotoURLs"]) {
        let list: Vec<String> = match p {
            Value::Array(a) => a
                .iter()
                .filter_map(|x| {
                    x.as_str().map(str::to_string).or_else(|| x.get("url").and_then(Value::as_str).map(str::to_string))
                })
                .collect(),
            Value::String(s) => s.split(['|', '\n', ' ', ';']).map(str::to_string).collect(),
            _ => Vec::new(),
        };
        photos = list.into_iter().enumerate().map(|(i, u)| (i as i64, u)).collect();
    }
    photos.sort_by_key(|(o, _)| *o);
    let mut seen: Vec<String> = Vec::new();
    for (_, u) in photos {
        if let Some(u) = safe_url(u.trim()).filter(|u| u.to_ascii_lowercase().starts_with("https://")) {
            if !seen.contains(&u) {
                seen.push(u);
            }
        }
        if seen.len() >= crate::properties::MAX_IMAGES {
            break;
        }
    }
    // Features the catalogue knows, from RESO's yes/no fields and lists.
    let mut features: Vec<&str> = Vec::new();
    let has = |keys: &[&str], words: &[&str]| -> bool {
        let t = text(v, keys, 2000).to_ascii_lowercase();
        !t.is_empty() && !t.starts_with("none") && (words.is_empty() || words.iter().any(|w| t.contains(w)))
    };
    let mut add = |on: bool, key: &'static str| {
        if on && !features.contains(&key) {
            features.push(key);
        }
    };
    add(yes(v, &["PoolPrivateYN", "pool"]) || has(&["PoolFeatures"], &["in ground", "heated", "pool"]), "pool");
    add(yes(v, &["GarageYN", "garage"]) || number(v, &["GarageSpaces"]).is_some_and(|g| g > 0.0), "garage");
    add(yes(v, &["FireplaceYN", "fireplace"]) || number(v, &["FireplacesTotal"]).is_some_and(|f| f > 0.0), "fireplace");
    add(yes(v, &["CoolingYN"]) || has(&["Cooling"], &["central", "air", "split", "heat pump"]), "air_conditioning");
    add(has(&["Heating"], &["forced", "radiant", "baseboard", "heat pump", "hot water", "central"]), "central_heating");
    add(yes(v, &["WaterfrontYN", "waterfront"]), "waterfront");
    add(has(&["View"], &["ocean", "sea", "bay", "harbor", "harbour", "water"]), "sea_view");
    add(has(&["View"], &["city", "skyline"]), "city_view");
    add(has(&["View"], &["mountain"]), "mountain_view");
    add(yes(v, &["AssociationYN"]) && has(&["AssociationAmenities"], &["fitness", "gym", "exercise"]), "gym");
    add(has(&["AssociationAmenities", "BuildingFeatures"], &["elevator"]), "elevator");
    add(has(&["Flooring"], &["hardwood", "wood"]), "hardwood_floors");
    add(has(&["Appliances"], &["dishwasher"]), "dishwasher");
    add(has(&["LaundryFeatures"], &["in unit", "laundry room", "washer"]), "laundry");
    add(has(&["PetsAllowed"], &["yes", "cats", "dogs"]), "pets");
    add(
        has(&["PatioAndPorchFeatures"], &["deck", "patio", "porch"]) && has(&["PatioAndPorchFeatures"], &["roof"]),
        "terrace",
    );
    add(has(&["ExteriorFeatures", "LotFeatures"], &["garden"]), "garden");
    add(
        yes(v, &["Furnished"]) || has(&["Furnished"], &["furnished"]) && !has(&["Furnished"], &["unfurnished"]),
        "furnished",
    );
    add(has(&["GreenEnergyGeneration"], &["solar"]), "solar");
    let tour = text(v, &["VirtualTourURLUnbranded", "VirtualTourURLBranded", "virtual_tour", "tour_url"], 500);
    let list_date = text(v, &["OnMarketDate", "ListingContractDate", "list_date", "listed"], 30);
    let list_date = list_date.get(..10).filter(|d| crate::properties::valid_date(d)).unwrap_or("").to_string();
    let money = |keys: &[&str]| {
        number(v, keys).filter(|n| *n > 0.0 && *n < 1e10).map(|n| (n * 100.0).round() as i64).unwrap_or(0)
    };
    let year = count(v, &["YearBuilt", "year_built", "built"], 2100);
    Ok(IdxListing {
        mls_number: {
            let m = text(v, &["ListingId", "mls_number", "MLSNumber", "mls"], 60);
            if m.is_empty() {
                key.clone()
            } else {
                m
            }
        },
        key,
        market,
        purpose: purpose.key().into(),
        type_name: type_name(&property_type, &sub_type).into(),
        price_cents: price,
        bedrooms: count(v, &["BedroomsTotal", "bedrooms", "beds", "Bedrooms"], 99),
        bathrooms,
        half_baths,
        area: count(v, &["LivingArea", "BuildingAreaTotal", "sqft", "area", "living_area", "square_feet"], 100_000_000),
        lot_area: (lot.round() as i64).clamp(0, 1_000_000_000),
        year_built: if (1000..=2100).contains(&year) { year } else { 0 },
        parking: count(v, &["ParkingTotal", "GarageSpaces", "parking"], 999),
        floors: count(v, &["StoriesTotal", "Stories", "Levels", "stories"], 200),
        tax_cents: money(&["TaxAnnualAmount", "taxes", "tax"]),
        hoa_cents: money(&["AssociationFee", "hoa", "hoa_fee"]),
        address,
        city: text(v, &["City", "city"], 80),
        region: text(v, &["StateOrProvince", "state", "region", "State"], 80),
        postal_code: text(v, &["PostalCode", "zip", "postal_code", "zipcode", "Zip"], 20),
        country: {
            let c = text(v, &["Country", "country"], 60);
            match c.as_str() {
                "US" | "USA" => "United States".into(),
                "CA" => "Canada".into(),
                _ => c,
            }
        },
        neighborhood: text(v, &["SubdivisionName", "MLSAreaMajor", "neighborhood", "Neighborhood"], 80),
        latitude: coordinate(&["Latitude", "latitude", "lat"], 90.0),
        longitude: coordinate(&["Longitude", "longitude", "lng", "lon"], 180.0),
        remarks: match pick(v, &["PublicRemarks", "remarks", "description", "Description"]) {
            Some(Value::String(s)) => clean_text(s, crate::properties::MAX_PLAIN),
            _ => String::new(),
        },
        photos: seen,
        tour_url: safe_url(&tour).filter(|u| u.starts_with("https://")).unwrap_or_default(),
        features: features.into_iter().map(str::to_string).collect(),
        list_office: text(v, &["ListOfficeName", "list_office", "office", "brokerage"], 160),
        list_office_id: text(v, &["ListOfficeMlsId", "ListOfficeKey", "office_id"], 60),
        list_agent: text(v, &["ListAgentFullName", "list_agent", "agent"], 160),
        list_date,
        modified: text(v, &["ModificationTimestamp", "modified", "updated_at", "last_modified"], 40),
    })
}

/// A short title for an IDX listing: its address, or "3-bed house in Portland".
pub fn title_for(l: &IdxListing) -> String {
    let street = l.address.split(',').next().unwrap_or("").trim();
    if !street.is_empty() {
        return if l.city.is_empty() { clean(street, 160) } else { clean(&format!("{street}, {}", l.city), 160) };
    }
    let what = l.type_name.to_lowercase();
    let beds = if l.bedrooms > 0 { format!("{}-bed ", l.bedrooms) } else { String::new() };
    let place = if l.city.is_empty() { String::new() } else { format!(" in {}", l.city) };
    let t = format!("{beds}{what}{place}");
    let mut c = t.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => format!("Listing {}", l.mls_number),
    }
}

/// The first sentence or so of the remarks, for cards.
pub fn summary_for(remarks: &str) -> String {
    let flat = remarks.split_whitespace().collect::<Vec<_>>().join(" ");
    let cut = flat
        .char_indices()
        .find(|(i, c)| *i > 20 && matches!(c, '.' | '!' | '?'))
        .map(|(i, _)| i + 1)
        .unwrap_or(flat.len());
    let s: String = flat[..cut].chars().take(crate::properties::MAX_SUMMARY).collect();
    s.trim().to_string()
}

/// An IDX listing as the catalogue stores it.
pub fn to_input(l: &IdxListing, type_id: Option<String>, publish: bool) -> PropertyInput {
    let mut photos = l.photos.clone();
    let image = if photos.is_empty() { String::new() } else { photos.remove(0) };
    let title = title_for(l);
    PropertyInput {
        slug: slugify(&format!("{title} {}", l.mls_number)),
        title,
        status: if publish { "published".into() } else { "draft".into() },
        purpose: l.purpose.clone(),
        market: l.market.unwrap_or(Market::Available).key().into(),
        type_id,
        agent_id: None,
        reference: l.mls_number.clone(),
        price_cents: l.price_cents,
        price_poa: l.price_cents == 0,
        price_prefix: String::new(),
        rent_period: if l.purpose == "rent" { "month".into() } else { String::new() },
        deposit_cents: 0,
        service_charge_cents: l.hoa_cents,
        tax_cents: l.tax_cents,
        summary: summary_for(&l.remarks),
        description: l.remarks.clone(),
        description_lexical: String::new(),
        description_html: String::new(),
        image,
        gallery: photos,
        bedrooms: l.bedrooms,
        bathrooms: l.bathrooms,
        half_baths: l.half_baths,
        rooms: 0,
        parking: l.parking,
        area: l.area,
        lot_area: l.lot_area,
        year_built: l.year_built,
        floors: l.floors,
        energy_rating: String::new(),
        available_from: String::new(),
        address: l.address.clone(),
        neighborhood: l.neighborhood.clone(),
        city: l.city.clone(),
        region: l.region.clone(),
        postal_code: l.postal_code.clone(),
        country: l.country.clone(),
        latitude: l.latitude.clone(),
        longitude: l.longitude.clone(),
        hide_address: false,
        features: l.features.clone(),
        extra_features: String::new(),
        floor_plans: Vec::new(),
        open_houses: Vec::new(),
        video_url: String::new(),
        tour_url: l.tour_url.clone(),
        brochure_url: String::new(),
        featured: false,
        keywords: l.mls_number.clone(),
        seo_title: String::new(),
        seo_description: String::new(),
    }
}

// ---------------------------------------------------------------------------
// compliance
// ---------------------------------------------------------------------------

/// "Listing courtesy of Jane Doe, Coastal Realty".
pub fn courtesy(office: &str, agent: &str) -> String {
    match (agent.trim(), office.trim()) {
        ("", "") => String::new(),
        ("", o) => format!("Listing courtesy of {o}"),
        (a, "") => format!("Listing courtesy of {a}"),
        (a, o) => format!("Listing courtesy of {a}, {o}"),
    }
}

/// The MLS's disclaimer with its blanks filled: `{mls}`, `{site}`, `{updated}`.
pub fn disclaimer(template: &str, mls: &str, site: &str, updated: &str) -> String {
    let t = if template.trim().is_empty() { DEFAULT_DISCLAIMER } else { template };
    t.replace("{mls}", if mls.is_empty() { "the MLS" } else { mls })
        .replace("{site}", site)
        .replace("{updated}", updated)
}

/// Days since `list_date` (YYYY-MM-DD), if known.
pub fn days_on_market(list_date: &str, today: chrono::NaiveDate) -> Option<i64> {
    let d = chrono::NaiveDate::parse_from_str(list_date, "%Y-%m-%d").ok()?;
    Some((today - d).num_days().max(0))
}

// ---------------------------------------------------------------------------
// saved searches
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Frequency {
    Instant,
    Daily,
    Weekly,
    Off,
}

impl Frequency {
    pub const ALL: [Frequency; 4] = [Frequency::Instant, Frequency::Daily, Frequency::Weekly, Frequency::Off];
    pub fn key(self) -> &'static str {
        match self {
            Frequency::Instant => "instant",
            Frequency::Daily => "daily",
            Frequency::Weekly => "weekly",
            Frequency::Off => "off",
        }
    }
    pub fn from_key(k: &str) -> Frequency {
        Frequency::ALL.into_iter().find(|f| f.key() == k.trim()).unwrap_or(Frequency::Daily)
    }
    pub fn label(self) -> &'static str {
        match self {
            Frequency::Instant => "As soon as they're listed",
            Frequency::Daily => "Once a day",
            Frequency::Weekly => "Once a week",
            Frequency::Off => "Never — just keep the search",
        }
    }
    /// Is an alert due, given when one was last sent?
    pub fn due(self, last_sent: Option<chrono::DateTime<chrono::Utc>>, now: chrono::DateTime<chrono::Utc>) -> bool {
        let gap = match self {
            Frequency::Off => return false,
            Frequency::Instant => chrono::Duration::minutes(55),
            Frequency::Daily => chrono::Duration::hours(23),
            Frequency::Weekly => chrono::Duration::days(7) - chrono::Duration::hours(1),
        };
        last_sent.is_none_or(|t| now - t >= gap)
    }
}

/// A name for a saved search from what it asks for.
pub fn search_name(f: &crate::properties::Filters, type_name: Option<&str>) -> String {
    let mut bits: Vec<String> = Vec::new();
    if f.beds > 0 {
        bits.push(format!("{}+ bed", f.beds));
    }
    bits.push(type_name.map(|t| t.to_lowercase()).unwrap_or_else(|| "homes".into()));
    if let Some(p) = f.purpose {
        bits.push(if p == "rent" { "to rent".into() } else { "for sale".into() });
    }
    if !f.city.is_empty() {
        bits.push(format!("in {}", f.city));
    }
    if f.max_price > 0 {
        bits.push(format!("under {}", f.max_price / 100));
    }
    if !f.q.is_empty() {
        bits.push(format!("“{}”", f.q));
    }
    let s = bits.join(" ");
    let mut c = s.chars();
    match c.next() {
        Some(x) => clean(&(x.to_uppercase().collect::<String>() + c.as_str()), 120),
        None => "My search".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn feeds_must_be_public_https() {
        assert!(public_host("https://api.bridgedataoutput.com/api/v2/OData/test"));
        for bad in [
            "http://api.example.com",
            "https://localhost/x",
            "https://127.0.0.1/x",
            "https://10.0.0.5/",
            "https://192.168.1.1",
            "https://169.254.169.254/latest",
            "https://[::1]/",
            "https://user@evil.com@10.0.0.1/",
            "https://intranet/x",
            "https://db.internal/",
            "https://100.64.0.1/",
            "https://[::ffff:127.0.0.1]/",
            "javascript:alert(1)",
        ] {
            assert!(!public_host(bad), "{bad}");
        }
        let form = |pairs: &[(&str, &str)]| {
            let m: std::collections::HashMap<String, String> =
                pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
            FeedInput::from_form(|k| m.get(k).cloned())
        };
        assert!(form(&[("name", "Maine MLS"), ("url", "https://10.1.1.1/odata")]).is_err());
        assert!(form(&[
            ("name", "Maine MLS"),
            ("url", "https://api.mls.test/odata"),
            ("odata_filter", "City eq 'X'&$top=1")
        ])
        .is_err());
        assert!(form(&[("name", "Maine MLS"), ("url", "https://api.mls.test/odata"), ("resource", "Property;drop")])
            .is_err());
        let f = form(&[
            ("name", "Maine MLS"),
            ("url", "https://api.mls.test/odata"),
            ("sync_minutes", "7"),
            ("kind", "csv"),
            ("keep_token", "1"),
        ])
        .unwrap();
        assert_eq!((f.kind.as_str(), f.sync_minutes, f.token, f.resource.as_str()), ("csv", 360, None, "Property"));
    }

    #[test]
    fn reso_queries_are_built_and_encoded() {
        let full = reso_url("https://api.mls.test/odata/", "Property", "City eq 'Portland'", "OFF1", None, false);
        assert!(full.starts_with("https://api.mls.test/odata/Property?$top=200&$expand=Media"), "{full}");
        assert!(
            full.contains("(City%20eq%20'Portland')%20and%20ListOfficeMlsId%20eq%20'OFF1'%20and%20(StandardStatus"),
            "{full}"
        );
        let inc = reso_url("https://api.mls.test/odata", "Property", "", "", Some("2026-11-01T00:00:00Z"), false);
        assert!(
            inc.contains("ModificationTimestamp%20gt%202026-11-01T00:00:00Z") && !inc.contains("StandardStatus"),
            "{inc}"
        );
        assert!(reso_url("https://x.test/feed?key=1", "Property", "", "", None, true)
            .starts_with("https://x.test/feed?key=1&$top="));
    }

    #[test]
    fn a_reso_record_maps_to_a_listing() {
        let rec = json!({
            "ListingKey": "abc123", "ListingId": "ME-1001", "StandardStatus": "ActiveUnderContract",
            "PropertyType": "Residential", "PropertySubType": "Condominium", "ListPrice": 450000,
            "BedroomsTotal": 3, "BathroomsTotalInteger": 2, "BathroomsHalf": 1, "BathroomsFull": 2,
            "LivingArea": 1850.0, "LotSizeAcres": 0.25, "YearBuilt": 1999, "StreetNumber": "12", "StreetName": "Main",
            "StreetSuffix": "St", "UnitNumber": "4", "City": "Portland", "StateOrProvince": "ME", "PostalCode": "04101",
            "Latitude": 43.65, "Longitude": -70.26, "PublicRemarks": "Bright condo near the water. Walk to everything.",
            "PoolPrivateYN": true, "View": ["Ocean"], "Cooling": "Central Air", "ListOfficeName": "Coastal Realty",
            "ListAgentFullName": "Jane Doe", "OnMarketDate": "2026-10-01", "ModificationTimestamp": "2026-11-20T10:00:00Z",
            "VirtualTourURLUnbranded": "javascript:alert(1)",
            "Media": [{"MediaURL": "https://cdn.test/2.jpg", "Order": 2}, {"MediaURL": "http://insecure.test/x.jpg", "Order": 0}, {"MediaURL": "https://cdn.test/1.jpg", "Order": 1}, {"MediaURL": "https://cdn.test/plan.pdf", "MediaCategory": "Document", "Order": 3}]
        });
        let l = map_record(&rec).unwrap();
        assert_eq!((l.key.as_str(), l.mls_number.as_str(), l.market), ("abc123", "ME-1001", Some(Market::UnderOffer)));
        assert_eq!((l.type_name.as_str(), l.purpose.as_str(), l.price_cents), ("Apartment", "sale", 45_000_000));
        assert_eq!((l.bedrooms, l.bathrooms, l.half_baths, l.area, l.lot_area), (3, 2, 1, 1850, 10_890));
        assert_eq!(l.address, "12 Main St, Unit 4");
        assert_eq!(
            l.photos,
            vec!["https://cdn.test/1.jpg", "https://cdn.test/2.jpg"],
            "ordered, https only, photos only"
        );
        assert!(
            l.features.contains(&"pool".to_string())
                && l.features.contains(&"sea_view".to_string())
                && l.features.contains(&"air_conditioning".to_string())
        );
        assert_eq!(l.tour_url, "");
        let input = to_input(&l, None, true);
        assert_eq!(
            (input.title.as_str(), input.slug.as_str(), input.summary.as_str()),
            ("12 Main St, Portland", "12-main-st-portland-me-1001", "Bright condo near the water.")
        );
        assert_eq!(
            (input.image.as_str(), input.gallery.len(), input.market.as_str()),
            ("https://cdn.test/1.jpg", 1, "under_offer")
        );
        // Withdrawn listings come down; a lease that closed is Let.
        assert_eq!(map_record(&json!({"ListingKey": "x", "StandardStatus": "Withdrawn"})).unwrap().market, None);
        assert_eq!(
            map_record(&json!({"ListingKey": "x", "StandardStatus": "Closed", "PropertyType": "ResidentialLease"}))
                .unwrap()
                .market,
            Some(Market::Let)
        );
        assert!(map_record(&json!({"ListPrice": 1})).is_err());
    }

    #[test]
    fn plain_exports_work_too() {
        let csv = "\u{feff}id,address,city,price,beds,baths,sqft,status,photos,remarks\n7,\"1 Shore Rd, Unit 2\",Falmouth,\"$1,200,000\",4,2.5,3000,Active,https://a.test/1.jpg|https://a.test/2.jpg,\"Big \"\"view\"\".\nNew roof.\"\n\n";
        let recs = csv_records(csv);
        assert_eq!(recs.len(), 1);
        let l = map_record(&recs[0]).unwrap();
        assert_eq!(
            (l.price_cents, l.bathrooms, l.half_baths, l.address.as_str()),
            (120_000_000, 2, 1, "1 Shore Rd, Unit 2")
        );
        assert_eq!(l.photos.len(), 2);
        assert_eq!(l.remarks, "Big \"view\".\nNew roof.");
        assert_eq!(json_records(&json!({"value": [{"a": 1}]})).len(), 1);
        assert_eq!(json_records(&json!({"listings": [1, 2]})).len(), 2);
        assert!(json_records(&json!({"nope": 1})).is_empty());
    }

    #[test]
    fn compliance_lines_and_alerts() {
        assert_eq!(courtesy("Coastal Realty", "Jane Doe"), "Listing courtesy of Jane Doe, Coastal Realty");
        assert_eq!(courtesy("", ""), "");
        let d = disclaimer("", "Maine Listings", "Harbor & Pine", "30 Nov 2026");
        assert!(d.contains("Maine Listings") && d.contains("Harbor & Pine") && d.contains("30 Nov 2026"));
        let now = chrono::Utc::now();
        assert!(Frequency::Daily.due(None, now) && !Frequency::Daily.due(Some(now - chrono::Duration::hours(2)), now));
        assert!(Frequency::Weekly.due(Some(now - chrono::Duration::days(8)), now) && !Frequency::Off.due(None, now));
        assert_eq!(days_on_market("2026-11-01", chrono::NaiveDate::from_ymd_opt(2026, 11, 30).unwrap()), Some(29));
        let f = crate::properties::Filters {
            beds: 3,
            purpose: Some("sale"),
            city: "Portland".into(),
            ..Default::default()
        };
        assert_eq!(search_name(&f, Some("House")), "3+ bed house for sale in Portland");
        assert_eq!(IdxSettings::read(|k| (k == SETTING_REGISTRATION).then(|| "999".into())).registration_after, 50);
    }
}
