//! Tools → Properties: IDX — syncing MLS feeds and sending listing alerts.
//!
//! * [`sync_feed`] — fetch a feed and bring its listings in. A RESO Web API
//!   feed is paged through `@odata.nextLink`; after the first full sync it
//!   asks only for what changed since the newest `ModificationTimestamp` it
//!   holds, and once a day it runs in full so listings the MLS dropped come
//!   down. JSON and CSV feeds are fetched whole each time. Every address
//!   the server fetches — the feed, each next page, each redirect — must be
//!   https on the public internet (`property_feeds::public_host`), and a
//!   response is read to at most 40 MB.
//! * [`send_alerts`] — email members the new listings that match their saved
//!   searches, as often as each asked, never the same listing twice.
//! * [`search`] — a public search as the catalogue, the map and the alerts
//!   all run it.
//! * [`spawn`] — once a minute: due feeds sync, then due alerts go out.

use crate::AppState;
use std::collections::HashSet;
use vuuut_core::properties::{Filters, Settings};
use vuuut_core::property_feeds::{self as idx, FeedKind, Frequency};
use vuuut_db::repos::properties as repo;
use vuuut_db::repos::property_feeds as feeds;
use vuuut_db::Db;

const MAX_BODY: usize = 40 * 1024 * 1024;

pub fn settings(state: &AppState) -> (Settings, idx::IdxSettings) {
    (Settings::read(|k| state.settings.get_str(k)), idx::IdxSettings::read(|k| state.settings.get_str(k)))
}

fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(90))
        .connect_timeout(std::time::Duration::from_secs(15))
        .user_agent(vuuut_core::user_agent("property feed"))
        .redirect(reqwest::redirect::Policy::custom(|a| {
            if a.previous().len() < 5 && idx::public_host(a.url().as_str()) {
                a.follow()
            } else {
                a.stop()
            }
        }))
        .build()
        .map_err(|e| format!("could not start the HTTP client: {e}"))
}

/// GET `url` (bearer `token` if any) and read the body, bounded.
async fn fetch(client: &reqwest::Client, url: &str, token: &str, accept: &str) -> Result<(u16, Vec<u8>), String> {
    if !idx::public_host(url) {
        return Err("the address is not a public https address".into());
    }
    let mut req = client.get(url).header("Accept", accept);
    if !token.is_empty() {
        req = req.bearer_auth(token);
    }
    let mut resp = req.send().await.map_err(|e| format!("could not reach the feed: {}", e.without_url()))?;
    let status = resp.status().as_u16();
    if resp.content_length().is_some_and(|n| n as usize > MAX_BODY) {
        return Err("the feed's response is larger than 40 MB".into());
    }
    let mut body: Vec<u8> = Vec::new();
    while let Some(chunk) =
        resp.chunk().await.map_err(|e| format!("the feed stopped answering: {}", e.without_url()))?
    {
        body.extend_from_slice(&chunk);
        if body.len() > MAX_BODY {
            return Err("the feed's response is larger than 40 MB".into());
        }
    }
    Ok((status, body))
}

fn http_error(status: u16, body: &[u8]) -> String {
    let detail: String = String::from_utf8_lossy(body).chars().filter(|c| !c.is_control()).take(200).collect();
    match status {
        401 | 403 => format!("the MLS refused the token (HTTP {status}) — check it has not expired"),
        404 => "the feed address was not found (HTTP 404) — check the URL and the resource name".into(),
        _ => format!("the feed answered HTTP {status}: {detail}"),
    }
}

/// The records of a feed, page by page. Returns them and whether the list is
/// complete (a full sync may only take listings down when it is).
async fn records(
    client: &reqwest::Client,
    feed: &feeds::Feed,
    since: Option<&str>,
) -> Result<(Vec<serde_json::Value>, bool), String> {
    match FeedKind::from_key(&feed.kind) {
        FeedKind::Csv => {
            let (status, body) = fetch(client, &feed.url, &feed.token, "text/csv, text/plain, */*").await?;
            if status >= 400 {
                return Err(http_error(status, &body));
            }
            let mut recs = idx::csv_records(&String::from_utf8_lossy(&body));
            let complete = recs.len() <= idx::MAX_PER_SYNC;
            recs.truncate(idx::MAX_PER_SYNC);
            Ok((recs, complete))
        }
        FeedKind::Json => {
            let (status, body) = fetch(client, &feed.url, &feed.token, "application/json").await?;
            if status >= 400 {
                return Err(http_error(status, &body));
            }
            let v: serde_json::Value =
                serde_json::from_slice(&body).map_err(|_| "the feed did not send JSON".to_string())?;
            let mut recs = idx::json_records(&v);
            let complete = recs.len() <= idx::MAX_PER_SYNC;
            recs.truncate(idx::MAX_PER_SYNC);
            Ok((recs, complete))
        }
        FeedKind::Reso => {
            let mut url = idx::reso_url(
                &feed.url,
                &feed.resource,
                &feed.odata_filter,
                &feed.office_id,
                since,
                feed.include_closed != 0,
            );
            let mut out = Vec::new();
            let mut first = true;
            for _ in 0..(idx::MAX_PER_SYNC / idx::PAGE_SIZE + 1) {
                let (mut status, mut body) = fetch(client, &url, &feed.token, "application/json").await?;
                // Not every server can expand Media; ask again without it.
                if first && status == 400 && url.contains("$expand=Media") {
                    url = url.replace("&$expand=Media", "");
                    (status, body) = fetch(client, &url, &feed.token, "application/json").await?;
                }
                first = false;
                if status >= 400 {
                    return Err(http_error(status, &body));
                }
                let v: serde_json::Value = serde_json::from_slice(&body)
                    .map_err(|_| "the feed did not send JSON (is this a RESO Web API address?)".to_string())?;
                let page = idx::json_records(&v);
                let n = page.len();
                out.extend(page);
                match v.get("@odata.nextLink").and_then(|x| x.as_str()) {
                    Some(next) if n > 0 && out.len() < idx::MAX_PER_SYNC => url = next.to_string(),
                    _ => return Ok((out, true)),
                }
            }
            Ok((out, false))
        }
    }
}

/// Sync one feed now. `full` forces a full sync.
pub async fn sync_feed(db: &Db, feed: &feeds::Feed, full: bool) -> Result<feeds::Tally, String> {
    let now = chrono::Utc::now();
    let full = full || feed.full_due(now) || FeedKind::from_key(&feed.kind) != FeedKind::Reso;
    let run = feeds::start_run(db, &feed.id, full).await.map_err(|e| e.message())?;
    let result = async {
        let client = client()?;
        let since = if full { None } else { feeds::high_water(db, &feed.id).await };
        let (recs, complete) = records(&client, feed, since.as_deref()).await?;
        let mut t = feeds::Tally::default();
        let mut seen: HashSet<String> = HashSet::new();
        let fref = feeds::props_feed::FeedRef {
            id: &feed.id,
            auto_publish: feed.auto_publish != 0,
            include_closed: feed.include_closed != 0,
        };
        for r in &recs {
            let Ok(l) = idx::map_record(r) else {
                t.skipped += 1;
                continue;
            };
            // JSON and CSV feeds are filtered by office here; RESO asks the server.
            if !feed.office_id.is_empty()
                && FeedKind::from_key(&feed.kind) != FeedKind::Reso
                && !l.list_office_id.eq_ignore_ascii_case(&feed.office_id)
            {
                t.skipped += 1;
                continue;
            }
            seen.insert(l.key.clone());
            match feeds::upsert_listing(db, &fref, &l).await {
                Ok(feeds::Upsert::Added) => t.added += 1,
                Ok(feeds::Upsert::Updated) => t.updated += 1,
                Ok(feeds::Upsert::Removed) => t.removed += 1,
                Ok(feeds::Upsert::Unchanged) => {}
                Ok(feeds::Upsert::Skipped) => t.skipped += 1,
                Err(e) => {
                    tracing::warn!("idx: listing {} from {} could not be saved: {}", l.key, feed.name, e.message());
                    t.skipped += 1;
                }
            }
        }
        // A complete full sync takes down what the MLS no longer sends. An
        // empty answer is treated as a fault, not as "everything sold".
        if full && complete && !seen.is_empty() {
            t.removed += feeds::remove_missing(db, &feed.id, &seen).await.map_err(|e| e.message())?;
        }
        Ok::<feeds::Tally, String>(t)
    }
    .await;
    match &result {
        Ok(t) => {
            let _ = feeds::finish_run(db, &run, &feed.id, full, *t, None).await;
            tracing::info!("idx: {} synced — {} new, {} updated, {} removed", feed.name, t.added, t.updated, t.removed);
        }
        Err(e) => {
            let _ = feeds::finish_run(db, &run, &feed.id, full, feeds::Tally::default(), Some(e)).await;
            tracing::warn!("idx: {} failed: {e}", feed.name);
        }
    }
    result
}

/// Try a feed without saving anything: how many listings it sends and the
/// first one, as the admin's "Test connection" shows it.
pub async fn test_feed(feed: &feeds::Feed) -> Result<(usize, Option<idx::IdxListing>), String> {
    let client = client()?;
    let mut probe = feed.clone();
    if FeedKind::from_key(&probe.kind) == FeedKind::Reso {
        probe.include_closed = 1;
    }
    let (recs, _) = records(&client, &probe, None).await?;
    let first = recs.iter().find_map(|r| idx::map_record(r).ok());
    Ok((recs.len(), first))
}

// ---------------------------------------------------------------------------
// searches
// ---------------------------------------------------------------------------

/// A public search: the catalogue page, the map and the alerts.
pub async fn search(
    db: &Db,
    s: &Settings,
    f: &Filters,
    limit: i64,
    offset: i64,
    since: Option<&str>,
    with_pin: bool,
) -> (Vec<repo::Property>, i64) {
    let types = repo::types(db).await;
    let type_id = types.iter().find(|t| t.slug == f.type_slug).map(|t| t.id.clone());
    if !f.type_slug.is_empty() && type_id.is_none() {
        return (Vec::new(), 0);
    }
    let terms: Vec<String> = f.q.to_lowercase().split_whitespace().take(6).map(str::to_string).collect();
    let b = repo::Browse {
        terms: &terms,
        purpose: f.purpose,
        type_id: type_id.as_deref(),
        city: Some(f.city.as_str()).filter(|c| !c.is_empty()),
        min_price: f.min_price,
        max_price: f.max_price,
        beds: f.beds,
        baths: f.baths,
        min_area: f.min_area,
        features: &f.features,
        public: true,
        show_sold: s.show_sold,
        since,
        with_pin,
        sort: if since.is_some() { "newest" } else { f.sort },
        limit,
        offset,
        ..Default::default()
    };
    repo::browse(db, &b).await.unwrap_or_default()
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Email due saved-search alerts. Returns how many emails went out.
pub async fn send_alerts(state: &AppState) -> usize {
    let (s, is) = settings(state);
    if !s.enabled || !is.alerts {
        return 0;
    }
    let now = chrono::Utc::now();
    let site_title = state.settings.get_str("title").unwrap_or_default();
    let site = state.site_url();
    let mut sent = 0;
    for saved in feeds::alerting_searches(&state.db).await {
        let freq = Frequency::from_key(&saved.frequency);
        if !freq.due(saved.last_sent_at.as_deref().and_then(vuuut_core::dates::from_db_string), now) {
            continue;
        }
        let pairs: std::collections::HashMap<String, String> =
            form_urlencoded::parse(saved.query.as_bytes()).into_owned().collect();
        let f = Filters::from_query(|k| pairs.get(k).cloned()).into_alert();
        let since = saved.last_checked_at.clone().unwrap_or_else(|| saved.created_at.clone());
        let (found, _) = search(&state.db, &s, &f, 30, 0, Some(&since), false).await;
        let ids: Vec<String> = found.iter().map(|p| p.id.clone()).collect();
        let fresh = feeds::unsent(&state.db, &saved.id, &ids).await;
        if fresh.is_empty() {
            let _ = feeds::mark_sent(&state.db, &saved.id, &[], false).await;
            continue;
        }
        let Some((email, name, _uuid)) = feeds::member_contact(&state.db, &saved.member_id).await else { continue };
        let listings: Vec<&repo::Property> = found.iter().filter(|p| fresh.contains(&p.id)).take(10).collect();
        let link = |p: &str| vuuut_core::url::absolute(&site, &vuuut_core::url::base(&s.paths.public_path(p)));
        let cards: String = listings.iter().map(|p| format!(
            r#"<tr><td style="padding:12px 0;border-top:1px solid #eee;width:132px;vertical-align:top">{img}</td><td style="padding:12px 0 12px 14px;border-top:1px solid #eee;vertical-align:top"><a href="{u}" style="color:#1b1f1d;font-weight:700;text-decoration:none">{t}</a><br><span style="color:#1f3d5c;font-weight:700">{price}</span><br><span style="color:#6b6b6b;font-size:14px">{specs}{loc}</span></td></tr>"#,
            img = if p.image.is_empty() { String::new() } else { format!(r#"<img src="{}" width="120" height="84" style="border-radius:8px;object-fit:cover;display:block" alt="">"#, esc(&p.image)) },
            u = esc(&link(&format!("/properties/{}/", p.slug))),
            t = esc(&p.title),
            price = esc(&p.price_label(&s.currency)),
            specs = esc(&[if p.bedrooms > 0 { format!("{} bd", p.bedrooms) } else { String::new() }, if p.bathrooms > 0 { format!("{} ba", p.baths_label()) } else { String::new() }].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · ")),
            loc = if p.short_location().is_empty() { String::new() } else { format!(" · {}", esc(&p.short_location())) },
        )).collect();
        let more = if fresh.len() > listings.len() {
            format!("<p>…and {} more.</p>", fresh.len() - listings.len())
        } else {
            String::new()
        };
        let results = link(&format!("/properties/?{}", saved.query));
        let manage = link("/properties/searches/");
        let n = fresh.len();
        let html = format!(
            r#"<!doctype html><html><body style="margin:0;background:#f4f2ee;font-family:-apple-system,Segoe UI,Roboto,Helvetica,Arial,sans-serif;color:#1b1f1d">
<div style="max-width:560px;margin:28px auto;background:#fff;border-radius:16px;padding:28px;border:1px solid #e7e2d9">
<p style="margin:0 0 4px;font-weight:700">{site}</p><h1 style="font-size:21px;margin:0 0 6px">{n} new {homes} for “{name}”</h1>
<p style="margin:0 0 14px;color:#6b6b6b">Hi {who}, here is what's new since we last wrote.</p>
<table style="width:100%;border-collapse:collapse">{cards}</table>{more}
<p style="margin:18px 0"><a href="{results}" style="display:inline-block;background:#1f3d5c;color:#fff;text-decoration:none;padding:12px 22px;border-radius:999px;font-weight:600">See all matches</a></p>
<p style="color:#888;font-size:13px;margin:0">You saved this search on {site}. <a href="{manage}" style="color:#888">Change how often you hear about it, or stop</a>.</p></div></body></html>"#,
            site = esc(&site_title),
            homes = if n == 1 { "home" } else { "homes" },
            name = esc(&saved.name),
            who = esc(if name.is_empty() { "there" } else { name.split_whitespace().next().unwrap_or("there") }),
            results = esc(&results),
            manage = esc(&manage),
        );
        let text = format!(
            "{n} new for \"{}\":\n\n{}\n\nSee all: {results}\nManage alerts: {manage}\n",
            saved.name,
            listings
                .iter()
                .map(|p| format!(
                    "- {} — {} — {}",
                    p.title,
                    p.price_label(&s.currency),
                    link(&format!("/properties/{}/", p.slug))
                ))
                .collect::<Vec<_>>()
                .join("\n")
        );
        let _ = feeds::mark_sent(&state.db, &saved.id, &fresh, true).await;
        if email.ends_with("@example.com") {
            continue;
        }
        let cfg = vuuut_mail::MailConfig::from_settings(&state.settings, &site_title, &site);
        let msg = vuuut_mail::Message {
            to: email,
            subject: format!("{n} new {} for “{}”", if n == 1 { "home" } else { "homes" }, saved.name),
            html,
            text,
        };
        tokio::spawn(async move {
            if let Err(e) = vuuut_mail::send(&cfg, &msg).await {
                tracing::warn!("idx: alert email failed: {}", e.message());
            }
        });
        sent += 1;
    }
    sent
}

/// Filters for an alert: the newest first, whatever sort the search had.
trait AlertFilters {
    fn into_alert(self) -> Filters;
}
impl AlertFilters for Filters {
    fn into_alert(mut self) -> Filters {
        self.sort = "newest";
        self.page = 1;
        self
    }
}

/// Once a minute: sync the feeds that are due, one at a time, then send
/// the alerts that are due.
pub fn spawn(state: AppState) {
    tokio::spawn(async move {
        feeds::close_stale_runs(&state.db).await;
        tokio::time::sleep(std::time::Duration::from_secs(20)).await;
        loop {
            let now = chrono::Utc::now();
            for feed in feeds::feeds(&state.db).await.into_iter().filter(|f| f.due(now)) {
                let _ = sync_feed(&state.db, &feed, false).await;
            }
            send_alerts(&state).await;
            tokio::time::sleep(std::time::Duration::from_secs(60)).await;
        }
    });
}
