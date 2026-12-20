//! IDX / MLS: the feeds that bring MLS listings onto the site, what each
//! sync did, the IDX options for visitors (sign-in after N listings, saved
//! searches and alerts, the map), and the leads members leave — saved
//! searches and favourites.
//!
//! Administrator only: a feed holds an MLS token, and a sync can add or take
//! down thousands of listings. The token is write-only here: the form never
//! shows it back, and a blank token field keeps the stored one. A feed's
//! address must be https on the public internet; the rules are
//! `vuuut_core::property_feeds`, the fetching `vuuut_api::property_feeds`.

use super::*;
use vuuut_core::property_feeds::{self as idx, FeedKind, IdxSettings};
use vuuut_db::repos::property_feeds as feeds;

const IDX: &str = "/vuuut/properties/idx/";

fn when(t: Option<&str>) -> String {
    t.and_then(vuuut_core::dates::from_db_string)
        .map(|d| vuuut_core::community::ago(d, chrono::Utc::now()))
        .unwrap_or_else(|| "never".into())
}

fn status_dot(f: &feeds::Feed) -> String {
    let (class, label) = match (f.status.as_str(), f.last_status.as_str()) {
        ("paused", _) => ("paused", "Paused"),
        (_, "error") => ("err", "Last sync failed"),
        (_, "ok") => ("ok", "Syncing"),
        _ => ("", "Not synced yet"),
    };
    format!(r#"<span class="idx-feed-status"><i class="idx-dot {class}"></i>{label}</span>"#)
}

pub(crate) async fn idx_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Administrator, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = property_settings(&state);
    let is = IdxSettings::read(|k| state.settings.get_str(k));
    let list = feeds::feeds(&state.db).await;
    let mut rows = String::new();
    for f in &list {
        let (total, live) = feeds::listing_count(&state.db, &f.id).await;
        rows.push_str(&format!(
            r#"<div class="row dr-listing"><span class="ic tint-green">{ic}</span><div class="body"><span class="title"><a href="{IDX}{id}/">{name}</a> <span class="chip tonal">{kind}</span></span>
<span class="detail">{dot} · {live} live of {total} · synced {last} · {every}</span>{msg}</div>
<div class="trailing dr-actions"><form method="post" action="{IDX}{id}/sync/"><button class="btn tonal small" type="submit">{sync} Sync now</button></form><a class="icon-btn" href="{IDX}{id}/" title="Edit">{edit}</a></div></div>"#,
            ic = svg("import"),
            id = esc(&f.id),
            name = esc(&f.name),
            kind = esc(FeedKind::from_key(&f.kind).label()),
            dot = status_dot(f),
            last = esc(&when(f.last_sync_at.as_deref())),
            every = esc(idx::SYNC_CHOICES.iter().find(|(m, _)| *m == f.sync_minutes).map(|(_, l)| *l).unwrap_or("")),
            msg = if f.last_message.is_empty() { String::new() } else { format!(r#"<span class="detail{e}">{}</span>"#, esc(&f.last_message), e = if f.last_status == "error" { " error-text" } else { "" }) },
            sync = svg("repeat"),
            edit = svg("edit"),
        ));
    }
    let (searches, alerting, favs) = feeds::lead_counts(&state.db).await;
    let recent = feeds::recent_searches(&state.db, 12).await;
    let leads: String = recent.iter().map(|(sv, email, name)| format!(
        r#"<div class="row dr-listing"><div class="body"><span class="title">{n} <span class="muted">{who}</span></span><span class="detail">{freq} · saved {when} · <a href="{u}" target="_blank" rel="noopener">See the matches</a></span></div></div>"#,
        n = esc(&sv.name),
        who = esc(&if name.is_empty() { email.clone() } else { format!("{name} · {email}") }),
        freq = esc(idx::Frequency::from_key(&sv.frequency).label()),
        when = esc(&when(Some(&sv.created_at))),
        u = esc(&format!("{}?{}", public_href(&s, "/properties/"), sv.query)),
    )).collect();
    let reg_opts: String = [0, 1, 2, 3, 5, 10]
        .iter()
        .map(|n| {
            format!(
                r#"<option value="{n}"{s}>{l}</option>"#,
                s = if *n == is.registration_after { " selected" } else { "" },
                l = if *n == 0 {
                    "Never — anyone can browse".to_string()
                } else {
                    format!("After {n} {}", if *n == 1 { "listing" } else { "listings" })
                }
            )
        })
        .collect();
    let toggle = |name: &str, on: bool| {
        format!(
            r#"<label class="switch"><input type="checkbox" name="{name}" value="1"{c}><span class="track"><span class="thumb"></span></span></label>"#,
            c = if on { " checked" } else { "" }
        )
    };
    page_for_role(
        actor.role,
        "IDX & MLS feeds",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}
<p class="muted dr-lead rise" style="--i:2">Bring the MLS's listings onto your site next to your own. Connect the RESO Web API your MLS (or its vendor — Bridge, Trestle, Spark, MLS Grid…) gives you, or a JSON or CSV export. Listings sync on a schedule, carry “Listing courtesy of”, and show the MLS's disclaimer, logo and the time of the last update, as IDX rules require.</p>
<div class="section">Feeds</div>
<div class="rise" style="--i:3">{feeds}</div>
<div class="section">For visitors</div>
<form method="post" action="{IDX}settings/" class="card rows rise" style="--i:3">
<div class="row" style="align-items:center"><span class="ic tint-purple">{lock}</span><div class="body"><span class="title">Ask visitors to sign in</span><span class="detail">After viewing this many listings, a visitor is asked to sign up or sign in to keep browsing — your lead capture. Members are never asked.</span></div>
<div class="trailing dr-control"><label class="field fixed" style="margin:0;min-width:220px"><select name="{reg_k}">{reg_opts}</select>{SELECT_CARET}</label></div></div>
<div class="row" style="align-items:center"><span class="ic tint-amber">{bell}</span><div class="body"><span class="title">Saved searches &amp; listing alerts</span><span class="detail">Members save a search and are emailed new matches — instantly, daily or weekly.</span></div><div class="trailing dr-control">{alerts}</div></div>
<div class="row" style="align-items:center"><span class="ic tint-red">{pin}</span><div class="body"><span class="title">Map search</span><span class="detail">A map of the results beside the list, with a pin per property.</span></div><div class="trailing dr-control">{map}</div></div>
<div class="row"><div class="body"></div><div class="trailing"><button class="btn tonal" type="submit">{check} Save</button></div></div></form>
<div class="section">Leads · {searches} saved {sw} ({alerting} sending alerts) · {favs} {fw}</div>
<div class="rise" style="--i:4">{leads}</div>"#,
            head = crate::tools::tool_head_back("properties", BASE, None, &format!(r#"<a class="btn" href="{IDX}new/">{} Add a feed</a>"#, svg("add"))),
            tabs = tabs_for(&state, "idx", &actor).await,
            banner = flash_banner(&q),
            feeds = if rows.is_empty() { format!(r#"<div class="card padded"><p class="muted" style="margin:0 0 12px">No feeds yet. You'll need the feed address and an access token from your MLS — most give them to members' sites through an IDX agreement.</p><a class="btn" href="{IDX}new/">{} Add a feed</a></div>"#, svg("add")) } else { format!(r#"<div class="card rows">{rows}</div>"#) },
            lock = svg("lock"),
            reg_k = idx::SETTING_REGISTRATION,
            bell = svg("mail"),
            alerts = toggle(idx::SETTING_ALERTS, is.alerts),
            pin = svg("place"),
            map = toggle(idx::SETTING_MAP, is.map),
            check = svg("check"),
            sw = if searches == 1 { "search" } else { "searches" },
            fw = if favs == 1 { "favourite" } else { "favourites" },
            leads = if leads.is_empty() { r#"<div class="card padded"><p class="muted" style="margin:0">No saved searches yet. Members save one from the search results.</p></div>"#.to_string() } else { format!(r#"<div class="card rows">{leads}</div>"#) },
        ),
        true,
    )
    .into_response()
}

pub(crate) async fn idx_settings_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    let reg = form.get(idx::SETTING_REGISTRATION).and_then(|v| v.parse::<i64>().ok()).unwrap_or(0).clamp(0, 50);
    let flag = |k: &str| form.get(k).is_some_and(|v| v == "1");
    let writes = [
        (idx::SETTING_REGISTRATION, serde_json::json!(reg.to_string())),
        (idx::SETTING_ALERTS, serde_json::json!(flag(idx::SETTING_ALERTS))),
        (idx::SETTING_MAP, serde_json::json!(flag(idx::SETTING_MAP))),
    ];
    if state.settings.set_many(&state.db, &writes).await.is_err() {
        return flash_to(IDX, "error", "Saving failed. Check the logs.");
    }
    crate::tools::tool_saved(&state, IDX, "Saved.")
}

pub(crate) async fn feed_new(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Administrator, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    feed_editor(&state, &actor, None, &q).await
}

pub(crate) async fn feed_edit(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Administrator, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(f) = (if vuuut_core::ids::is_objectid(&id) { feeds::find_feed(&state.db, &id).await } else { None })
    else {
        return not_found_page_for(actor.role, &actor.user, "That feed could not be found.");
    };
    feed_editor(&state, &actor, Some(f), &q).await
}

fn field(name: &str, label: &str, value: &str, extra: &str) -> String {
    format!(
        r#"<label class="field"><input name="{name}" value="{v}" placeholder=" "{extra}><span>{l}</span></label>"#,
        v = esc(value),
        l = esc(label)
    )
}

async fn feed_editor(state: &AppState, actor: &Actor, f: Option<feeds::Feed>, q: &HashMap<String, String>) -> Response {
    let val = |g: fn(&feeds::Feed) -> &str| f.as_ref().map(g).unwrap_or("").to_string();
    let kind = FeedKind::from_key(&f.as_ref().map(|f| f.kind.clone()).unwrap_or_default());
    let kinds: String = FeedKind::ALL
        .iter()
        .map(|k| {
            format!(
                r#"<option value="{}"{}>{}</option>"#,
                k.key(),
                if *k == kind { " selected" } else { "" },
                esc(k.label())
            )
        })
        .collect();
    let minutes = f.as_ref().map(|f| f.sync_minutes).unwrap_or(360);
    let syncs: String = idx::SYNC_CHOICES
        .iter()
        .map(|(m, l)| {
            format!(r#"<option value="{m}"{}>{}</option>"#, if *m == minutes { " selected" } else { "" }, esc(l))
        })
        .collect();
    let action = match &f {
        Some(f) => format!("{IDX}{}/", esc(&f.id)),
        None => format!("{IDX}new/"),
    };
    let has_token = f.as_ref().is_some_and(|f| !f.token.is_empty());
    let (runs, counts) = match &f {
        Some(f) => (feeds::runs(&state.db, &f.id, 15).await, Some(feeds::listing_count(&state.db, &f.id).await)),
        None => (Vec::new(), None),
    };
    let log: String = runs.iter().map(|r| format!(
        r#"<tr><td>{when}</td><td>{kind}</td><td>{a}</td><td>{u}</td><td>{d}</td><td>{sk}</td><td><span class="idx-feed-status"><i class="idx-dot {c}"></i>{msg}</span></td></tr>"#,
        when = esc(&when(Some(&r.started_at))),
        kind = if r.full_sync != 0 { "Full" } else { "Changes" },
        a = r.added, u = r.updated, d = r.removed, sk = r.skipped,
        c = match r.status.as_str() { "ok" => "ok", "error" => "err", _ => "paused" },
        msg = esc(if r.status == "running" { "Running…" } else { &r.message }),
    )).collect();
    let heading = f.as_ref().map(|f| f.name.clone()).unwrap_or_else(|| "Add an MLS feed".into());
    let side = match (&f, counts) {
        (Some(feed), Some((total, live))) => format!(
            r#"<div class="card padded"><b>{dot}</b><p class="muted" style="margin:8px 0 12px">{live} listings live, {total} in all. Last sync {last}; last full sync {full}.</p>
<div class="pr-form-actions"><form method="post" action="{IDX}{id}/sync/"><input type="hidden" name="full" value="1"><button class="btn" type="submit">{sync} Sync now</button></form>
<form method="post" action="{IDX}{id}/test/"><button class="btn tonal" type="submit">Test connection</button></form></div></div>
<div class="card padded" style="margin-top:12px"><b>What happens on a sync</b><p class="muted">New listings are added {publish}; changed ones are updated — keeping what you set by hand (featured, the agent, SEO); withdrawn, expired and cancelled ones come down{closed}. A full sync runs at least daily and also takes down listings the MLS no longer sends.</p></div>
<form method="post" action="{IDX}{id}/delete/" data-confirm="Delete {name}?|Its {total} listings are taken off the site and deleted. Members' favourites of them go too." style="margin-top:12px"><button class="btn text danger" type="submit">{del} Delete feed and its listings</button></form>"#,
            dot = status_dot(feed),
            last = esc(&when(feed.last_sync_at.as_deref())),
            full = esc(&when(feed.last_full_at.as_deref())),
            id = esc(&feed.id),
            sync = svg("repeat"),
            publish = if feed.auto_publish != 0 { "and published" } else { "as drafts for you to publish" },
            closed = if feed.include_closed != 0 { "; sold and leased ones stay, marked Sold or Let" } else { ", and so do sold and leased ones" },
            name = esc(&feed.name),
            del = svg("delete"),
        ),
        _ => r#"<div class="card padded"><b>Where to get these</b><p class="muted">Ask your MLS for IDX access through the RESO Web API. You'll get a service address (like <code>https://api.bridgedataoutput.com/api/v2/OData/yourmls</code>) and a server token. Any feed in the RESO Data Dictionary works; JSON and CSV exports may use RESO names or plain ones (price, beds, baths, sqft, address, city, photos).</p></div>"#.to_string(),
    };
    let reference = r#"<details class="ec-more" style="margin-top:12px"><summary>Which fields are read</summary><div class="idx-map-grid" style="margin-top:10px">
<span>Key · MLS number</span><code>ListingKey · ListingId</code><span>Status</span><code>StandardStatus (Active, Pending, Closed…)</code>
<span>Price</span><code>ListPrice</code><span>Type · sale or rent</span><code>PropertyType · PropertySubType</code>
<span>Bedrooms · baths</span><code>BedroomsTotal · BathroomsFull/Half/TotalInteger</code><span>Sizes</span><code>LivingArea · LotSizeSquareFeet/Acres</code>
<span>Address</span><code>UnparsedAddress or StreetNumber/Name/Suffix, UnitNumber, City, StateOrProvince, PostalCode</code><span>Pin</span><code>Latitude · Longitude</code>
<span>Photos</span><code>Media[].MediaURL by Order</code><span>Description</span><code>PublicRemarks</code>
<span>Courtesy</span><code>ListOfficeName · ListAgentFullName</code><span>Features</span><code>PoolPrivateYN, GarageYN, FireplaceYN, Cooling, Heating, View, WaterfrontYN…</code>
<span>Updates</span><code>ModificationTimestamp</code><span>Tour · taxes · HOA</span><code>VirtualTourURLUnbranded · TaxAnnualAmount · AssociationFee</code></div></details>"#;
    page_for_role(
        actor.role,
        &heading,
        "tools",
        Some(&actor.user),
        &format!(
            r#"<header class="page-head rise"><a class="icon-btn" style="transform:rotate(180deg)" href="{IDX}" title="Back to IDX">{back}</a><div><h1>{h}</h1><p class="sub">MLS listings on your site, kept up to date.</p></div>
<div class="actions"><button class="btn" type="submit" form="idx-feed">{check} {save}</button></div></header>{banner}
<div class="dr-split rise" style="--i:2"><div><form id="idx-feed" class="card padded" method="post" action="{action}">
<div class="ec-grid2">{name}<label class="field fixed"><select name="kind">{kinds}</select><span>Kind</span>{SELECT_CARET}</label></div>
{url}
<label class="field"><input name="token" type="password" value="" placeholder=" " autocomplete="new-password" maxlength="2000"><span>{token_label}</span></label>{keep}
<div class="ec-grid2">{resource}{office}</div>
{filter}
<div class="ec-sublabel">The MLS's rules</div>
<div class="ec-grid2">{mls}{logo}</div>
<label class="field"><textarea name="disclaimer" rows="4" placeholder=" " maxlength="3000">{disc}</textarea><span>Disclaimer — blank uses the standard IDX wording; {{mls}}, {{site}} and {{updated}} are filled in</span></label>
<div class="ec-sublabel">Syncing</div>
<div class="ec-grid2"><label class="field fixed"><select name="sync_minutes">{syncs}</select><span>How often</span>{SELECT_CARET}</label>
<label class="field fixed"><select name="status"><option value="active"{act}>Active</option><option value="paused"{pau}>Paused — keep the listings, stop syncing</option></select><span>Status</span>{SELECT_CARET}</label></div>
<label class="ec-check"><input type="checkbox" name="auto_publish" value="1"{ap}> Publish new listings straight away</label>
<label class="ec-check"><input type="checkbox" name="include_closed" value="1"{ic}> Keep sold and leased listings (shown as Sold / Let)</label>
{reference}</form>
{log}</div><div>{side}</div></div>"#,
            back = svg("chevron"),
            h = esc(&heading),
            check = svg("check"),
            save = if f.is_some() { "Save" } else { "Add feed" },
            banner = flash_banner(q),
            name = field("name", "Name — e.g. Maine Listings MLS", &val(|f| &f.name), r#" required maxlength="120""#),
            url = field("url", "Feed address (https://…)", &val(|f| &f.url), r#" required maxlength="500" type="url""#),
            token_label = if has_token { "Access token — saved; leave blank to keep it" } else { "Access token (bearer) — if the feed needs one" },
            keep = if has_token { r#"<input type="hidden" name="keep_token" value="1">"# } else { "" },
            resource = field("resource", "RESO resource", &{ let r = val(|f| &f.resource); if r.is_empty() { "Property".into() } else { r } }, r#" maxlength="40""#),
            office = field("office_id", "Only this office's listings (office MLS ID, optional)", &val(|f| &f.office_id), r#" maxlength="60""#),
            filter = field("odata_filter", "Extra filter, RESO only — e.g. City eq 'Portland' or ListPrice ge 300000", &val(|f| &f.odata_filter), r#" maxlength="1000""#),
            mls = field("mls_name", "MLS name, as the disclaimer should say it", &val(|f| &f.mls_name), r#" maxlength="120""#),
            logo = field("mls_logo", "MLS logo (image address, optional)", &val(|f| &f.mls_logo), r#" maxlength="500""#),
            disc = esc(&val(|f| &f.disclaimer)),
            act = if f.as_ref().is_none_or(|f| f.active()) { " selected" } else { "" },
            pau = if f.as_ref().is_some_and(|f| !f.active()) { " selected" } else { "" },
            ap = if f.as_ref().is_none_or(|f| f.auto_publish != 0) { " checked" } else { "" },
            ic = if f.as_ref().is_some_and(|f| f.include_closed != 0) { " checked" } else { "" },
            log = if log.is_empty() { String::new() } else { format!(r#"<div class="section">Recent syncs</div><div class="card padded" style="overflow-x:auto"><table class="idx-log" style="width:100%;border-collapse:collapse"><tr><th>When</th><th>Kind</th><th>New</th><th>Updated</th><th>Down</th><th>Skipped</th><th>Result</th></tr>{log}</table></div>"#) },
        ),
        true,
    )
    .into_response()
}

fn read(form: &HashMap<String, String>) -> Result<idx::FeedInput, String> {
    idx::FeedInput::from_form(|k| form.get(k).cloned())
}

pub(crate) async fn feed_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    match read(&form) {
        Ok(input) => match feeds::save_feed(&state.db, None, &input).await {
            Ok(id) => flash_to(&format!("{IDX}{id}/"), "ok", "Feed added. Test the connection, then sync."),
            Err(_) => flash_to(&format!("{IDX}new/"), "error", "The feed could not be saved."),
        },
        Err(m) => flash_to(&format!("{IDX}new/"), "error", &m),
    }
}

pub(crate) async fn feed_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) || feeds::find_feed(&state.db, &id).await.is_none() {
        return flash_to(IDX, "error", "That feed could not be found.");
    }
    match read(&form) {
        Ok(input) => match feeds::save_feed(&state.db, Some(&id), &input).await {
            Ok(_) => flash_to(&format!("{IDX}{id}/"), "ok", "Saved."),
            Err(_) => flash_to(&format!("{IDX}{id}/"), "error", "The feed could not be saved."),
        },
        Err(m) => flash_to(&format!("{IDX}{id}/"), "error", &m),
    }
}

pub(crate) async fn feed_delete(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(IDX, "error", "That feed could not be found.");
    }
    match feeds::delete_feed(&state.db, &id).await {
        Ok(n) => flash_to(IDX, "ok", &format!("Feed deleted, with its {n} listings.")),
        Err(_) => flash_to(IDX, "error", "That could not be deleted."),
    }
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(crate) struct SyncForm {
    full: String,
}

/// Start a sync in the background and come straight back.
pub(crate) async fn feed_sync(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<SyncForm>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    let Some(feed) = (if vuuut_core::ids::is_objectid(&id) { feeds::find_feed(&state.db, &id).await } else { None })
    else {
        return flash_to(IDX, "error", "That feed could not be found.");
    };
    let running = feeds::runs(&state.db, &feed.id, 1).await.first().is_some_and(|r| r.status == "running");
    if running {
        return flash_to(&format!("{IDX}{id}/"), "error", "A sync of this feed is already running.");
    }
    let db = state.db.clone();
    let full = f.full == "1";
    tokio::spawn(async move {
        let _ = vuuut_api::property_feeds::sync_feed(&db, &feed, full).await;
    });
    flash_to(&format!("{IDX}{id}/"), "ok", "Sync started. Reload in a moment to see what it did.")
}

pub(crate) async fn feed_test(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    let Some(feed) = (if vuuut_core::ids::is_objectid(&id) { feeds::find_feed(&state.db, &id).await } else { None })
    else {
        return flash_to(IDX, "error", "That feed could not be found.");
    };
    let back = format!("{IDX}{id}/");
    match vuuut_api::property_feeds::test_feed(&feed).await {
        Ok((0, _)) => {
            flash_to(&back, "error", "Connected, but the feed sent no listings. Check the resource and filter.")
        }
        Ok((n, Some(l))) => flash_to(
            &back,
            "ok",
            &format!(
                "Connected: {n} listings on the first page. The first reads as “{}”, {}.",
                idx::title_for(&l),
                if l.price_cents > 0 {
                    vuuut_core::properties::amount(l.price_cents, &property_settings(&state).currency)
                } else {
                    "no price".into()
                }
            ),
        ),
        Ok((n, None)) => flash_to(
            &back,
            "error",
            &format!("Connected and got {n} records, but none had a listing key. Is this a listings feed?"),
        ),
        Err(m) => flash_to(&back, "error", &format!("Could not read the feed: {m}.")),
    }
}
