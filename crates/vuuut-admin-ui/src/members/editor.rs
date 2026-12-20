//! One member's screen: the editor form, labels, activity, and a post's analytics page.

use super::*;

// --- member editor (Ghost's Members → <member>) ---

/// The posted member editor. Newsletter checkboxes repeat under one name, so
/// this needs the same hand-rolled parsing the editor's tags use — `Form`
/// would keep only the last one.
#[derive(Debug, Default)]
pub(crate) struct MemberEditForm {
    pub(crate) name: String,
    pub(crate) email: String,
    pub(crate) note: String,
    pub(crate) labels: String,
    pub(crate) status: String,
    pub(crate) newsletters: Vec<String>,
    /// Custom field values, as `key` → (`path` → value). The inputs are named
    /// `mf:<key>:<path>`, with an empty path for a scalar.
    pub(crate) metafields: HashMap<String, HashMap<String, String>>,
}

impl MemberEditForm {
    pub(crate) fn parse(body: &str) -> Self {
        let mut f = MemberEditForm::default();
        for (k, v) in form_urlencoded::parse(body.as_bytes()) {
            match k.as_ref() {
                "name" => f.name = v.into_owned(),
                "email" => f.email = v.into_owned(),
                "note" => f.note = v.into_owned(),
                "labels" => f.labels = v.into_owned(),
                "status" => f.status = v.into_owned(),
                "newsletters" => f.newsletters.push(v.into_owned()),
                other => {
                    // `mf:<key>:<path>` — split on the first two colons only,
                    // so a path is free to contain one.
                    if let Some(rest) = other.strip_prefix("mf:") {
                        if let Some((key, path)) = rest.split_once(':') {
                            f.metafields.entry(key.to_string()).or_default().insert(path.to_string(), v.into_owned());
                        }
                    }
                }
            }
        }
        f
    }
}

impl<S: Send + Sync> axum::extract::FromRequest<S> for MemberEditForm {
    type Rejection = Response;
    async fn from_request(req: axum::extract::Request, state: &S) -> Result<Self, Self::Rejection> {
        let bytes =
            axum::body::Bytes::from_request(req, state).await.map_err(axum::response::IntoResponse::into_response)?;
        Ok(MemberEditForm::parse(&String::from_utf8_lossy(&bytes)))
    }
}

pub(crate) fn member_edit_flash(id: &str, kind: &str, message: &str) -> Response {
    let encoded: String = form_urlencoded::Serializer::new(String::new()).append_pair(kind, message).finish();
    Redirect::to(&format!("/vuuut/members/{id}/?{encoded}")).into_response()
}

/// Labels attached to a member, as a comma-separated string for the form.
pub(crate) async fn member_labels(state: &AppState, member_id: &str) -> Vec<String> {
    sqlx::query_scalar::<_, String>(
        "SELECT l.name FROM labels l JOIN members_labels ml ON ml.label_id = l.id \
         WHERE ml.member_id = ? ORDER BY l.name",
    )
    .bind(member_id)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default()
}

/// How one post did: read on the web, received in the inbox, and the members
/// it brought in.
///
/// Ghost puts this behind every post in the list, and it is the screen the
/// per-post figures exist for. The numbers come from the same function the
/// `/stats/posts/{id}/stats` endpoint serves, so the page and the API cannot
/// drift apart.
pub(crate) async fn post_analytics_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    let (user, actor_role) = match require_role(&state, &headers, Role::Author).await {
        Ok(a) => (a.user, a.role),
        Err(r) => return r,
    };
    let Ok(Some(post)) = repos::posts::find_by_id(&state.db, &id).await else {
        return page_for_role(
            actor_role,
            "Not found",
            "posts",
            Some(&user),
            "<div class='banner error'>That post no longer exists.</div>",
            true,
        )
        .into_response();
    };
    let Some(stats) = vuuut_api::stats::post_stats_value(&state, &id).await else {
        return page_for_role(
            actor_role,
            "Not found",
            "posts",
            Some(&user),
            "<div class='banner error'>That post no longer exists.</div>",
            true,
        )
        .into_response();
    };

    let figure = |n: i64| n.to_string();
    let tile = |label: &str, value: String, note: &str| {
        format!(
            r#"<div class="tile"><div class="label">{}</div><div class="value">{}</div><div class="delta">{}</div></div>"#,
            esc(label),
            esc(&value),
            esc(note)
        )
    };
    let views = stats["views"].as_i64().unwrap_or(0);
    let visitors = stats["visitors"].as_i64().unwrap_or(0);
    let free = stats["free_members"].as_i64().unwrap_or(0);
    let paid = stats["paid_members"].as_i64().unwrap_or(0);

    // The email card only appears for a post that was emailed; a web-only
    // post has no open rate, and a zero would read as a bad one.
    let email_card = match stats["email"].as_object() {
        None => String::new(),
        Some(email) => {
            let number = |key: &str| email.get(key).and_then(serde_json::Value::as_i64).unwrap_or(0);
            let rate = |key: &str| match email.get(key).and_then(serde_json::Value::as_i64) {
                Some(value) => format!("{value}%"),
                // Null rather than zero: nothing delivered yet means the
                // rate is not known, which is not the same as none.
                None => "—".to_string(),
            };
            let status = email.get("status").and_then(serde_json::Value::as_str).unwrap_or("");
            let failed = number("failed");
            format!(
                r#"<div class="section">Email</div>
<div class="tiles rise" style="--i:3">
{sent}{delivered}{opened}{clicked}
</div>
<div class="card rows rise" style="--i:4">
<div class="row"><span class="ic tint-blue">{send_ic}</span>
<div class="body"><span class="title">Delivery</span><span class="detail">{status_note}</span></div>
<div class="trailing"><span class="chip {chip}">{status}</span></div></div>
{failures}
</div>"#,
                sent = tile("Sent", figure(number("sent")), "recipients"),
                delivered = tile("Delivered", figure(number("delivered")), "accepted by their provider"),
                opened = tile("Open rate", rate("open_rate"), &format!("{} opened", number("opened"))),
                clicked = tile("Click rate", rate("click_rate"), &format!("{} clicked a link", number("clicked"))),
                send_ic = svg("send"),
                status = esc(status),
                chip = if status == "submitted" {
                    "published"
                } else if status == "failed" {
                    "draft"
                } else {
                    "scheduled"
                },
                status_note = if status == "submitting" {
                    "This send is still going out."
                } else if status == "failed" {
                    "This send did not finish. Retrying addresses only the recipients it missed."
                } else {
                    "This send finished."
                },
                failures = if failed == 0 {
                    String::new()
                } else {
                    format!(
                        r#"<div class="row"><span class="ic tint-red">{icon}</span>
<div class="body"><span class="title">{failed} could not be delivered</span><span class="detail">Bounced or refused by the recipient's provider.</span></div></div>"#,
                        icon = svg("delete"),
                    )
                },
            )
        }
    };

    // Every per-post figure is asked across the set of paths the post is
    // reachable at, read once here rather than per section.
    let paths = post_paths_for(&state, &post).await;
    {
        if let Ok(Some(_)) = vuuut_api::click::connection(&state).await {
            return click::post_analytics(
                &state,
                actor_role,
                &user,
                &id,
                &post.title.clone().unwrap_or_else(|| "Untitled".into()),
                &paths,
                free,
                paid,
                &email_card,
            )
            .await;
        }
    }
    let click_post_report =
        if actor_role >= Role::Administrator { click::post_report_link(&state, &paths).await } else { String::new() };

    // The shape of its readership over its first 30 days, or the last 30 if
    // it is older — a post's traffic is a curve, and four totals do not show
    // whether it is still being read.
    let since: String = sqlx::query_scalar(vuuut_db::dialect::sql("SELECT datetime('now', '-29 days')"))
        .fetch_one(&state.db)
        .await
        .unwrap_or_default();
    let daily = analytics::daily_for_paths(&state.db, &paths, &since).await;
    let seen: HashMap<String, i64> = daily.into_iter().collect();
    let mut post_days: Vec<DayViews> = Vec::new();
    for back in (0..30).rev() {
        // Worked out here rather than asked of the database: `date('now', ?)`
        // takes its offset as a bound parameter, which MySQL cannot express,
        // and the answer never depended on the server anyway.
        let day: String = (chrono::Utc::now() - chrono::Duration::days(back)).format("%Y-%m-%d").to_string();
        post_days.push(DayViews { views: seen.get(&day).copied().unwrap_or(0), day });
    }

    let post_locations = analytics::locations_for_paths(&state.db, &paths, 20).await;
    let post_placed = post_locations.iter().any(|(code, _, _)| code.is_some());
    let post_campaigns = analytics::campaigns_for_paths(&state.db, &paths, "campaign", 10).await;
    let campaign_rows: Vec<(String, String, i64, i64)> =
        post_campaigns.into_iter().map(|(name, visitors, views)| (String::new(), name, visitors, views)).collect();

    // Where the readers came from. Direct traffic is a real answer, so it is
    // named rather than left blank.
    let mut referrers: Vec<(String, i64, i64)> = Vec::new();
    for path in &paths {
        let rows = sqlx::query_as::<_, (Option<String>, i64, i64)>(
            "SELECT COALESCE(referrer_source, referrer), COUNT(*), COUNT(DISTINCT viewer) \
             FROM page_views WHERE path = ? GROUP BY 1 ORDER BY COUNT(*) DESC",
        )
        .bind(path)
        .fetch_all(&state.db)
        .await
        .unwrap_or_default();
        for (source, views, visitors) in rows {
            referrers.push((source.unwrap_or_else(|| "Direct".into()), views, visitors));
        }
    }
    referrers.sort_by_key(|(_, views, _)| -views);
    referrers.truncate(10);
    let referrer_rows: String = referrers
        .iter()
        .map(|(source, views, _)| {
            analytics_row(&svg("send"), "purple", source, &format!("{views} views"), &figure(*views), None)
        })
        .collect();

    let title = post.title.clone().unwrap_or_else(|| "Untitled".into());
    page_for_role(
        actor_role,
        "Post analytics",
        "posts",
        Some(&user),
        &format!(
            r#"<header class="page-head rise"><a class="icon-btn" style="transform:rotate(180deg)" href="/vuuut/posts/" title="Back to posts">{back}</a>
<div><h1>{title}</h1><p class="sub">{status} · {published}</p></div>
<div class="actions"><a class="btn tonal" href="/vuuut/posts/{id}/">Edit</a></div></header>
{click_post_report}
<div class="section">Web</div>
<div class="tiles rise" style="--i:1">
{views_tile}{visitors_tile}{free_tile}{paid_tile}
</div>
<div class="section">Unique visitors per day · last 30 days</div>
<div class="card padded rise" style="--i:2">{chart}</div>
<div class="section">Sources</div>
<div class="card rows rise" style="--i:3">{referrer_rows}</div>
<div class="section">Locations</div>
{locations}
<div class="section">Campaigns</div>
{campaigns}
{email_card}
<p class="muted" style="margin:18px 0 0">Members are counted where a signup or a subscription was attributed to this post, not where a member happened to be reading when they joined.</p>
<script src="{assets}/analytics-map.js" defer></script>"#,
            back = svg("chevron"),
            title = esc(&title),
            status = esc(&post.status),
            published = esc(post.published_at.as_deref().unwrap_or("not published").get(..10).unwrap_or("")),
            id = esc(&id),
            views_tile = tile("Views", figure(views), "page loads"),
            visitors_tile = tile("Visitors", figure(visitors), "unique, counted daily"),
            free_tile = tile("Free signups", figure(free), "attributed to this post"),
            paid_tile = tile("Paid conversions", figure(paid), "attributed to this post"),
            chart = views_chart(&post_days),
            referrer_rows = analytics_rows(referrer_rows, "No traffic recorded for this post yet."),
            locations = analytics::locations_card(&post_locations, ASSETS, !post_placed),
            campaigns = analytics::breakdown_card(
                "Campaign",
                &campaign_rows,
                "No reader arrived at this post on a link tagged with a campaign.",
                6,
            ),
            email_card = email_card,
            assets = ASSETS,
        ),
        true,
    )
    .into_response()
}

/// The site paths a post is reachable at, for matching page views.
pub(crate) async fn post_paths_for(state: &AppState, post: &vuuut_core::models::Post) -> Vec<String> {
    // Where the post really is, prefix included: a Bengali post's views
    // were recorded at /bn/…, and would never match the neutral path.
    let path = vuuut_api::locales::entry_path(state, post).await;
    let bare = path.trim_end_matches('/').to_string();
    if bare.is_empty() {
        vec!["/".into()]
    } else {
        vec![format!("{bare}/"), bare]
    }
}

/// A member's activity, as the rows of a card.
///
/// One line per event, newest first, in the member's own words rather than
/// the event table's: "Opened Issue 14" rather than `email_opened_event`.
pub(crate) async fn member_activity_card(state: &AppState, member_id: &str) -> String {
    let events = vuuut_api::members::events::events_for_member(state, member_id, 30).await;
    if events.is_empty() {
        return String::new();
    }
    let rows: String = events
        .iter()
        .map(|event| {
            let kind = event["type"].as_str().unwrap_or("");
            let data = &event["data"];
            let extra = &data["extra"];
            let post_title = extra["post"]["title"].as_str().unwrap_or("");
            let email_title = extra["email"]["title"].as_str().unwrap_or("");
            let (icon, tint, title, detail) = match kind {
                "signup_event" => ("ghost", "blue", "Signed up".to_string(), String::new()),
                "login_event" => ("ghost", "blue", "Signed in".to_string(), String::new()),
                "subscription_event" => {
                    let kind = extra["type"].as_str().unwrap_or("started");
                    let delta = extra["mrr_delta"].as_i64().unwrap_or(0);
                    (
                        "tags",
                        "amber",
                        format!("Subscription {kind}"),
                        if delta == 0 {
                            String::new()
                        } else {
                            format!("{} MRR", money(delta, extra["currency"].as_str()))
                        },
                    )
                }
                "cancel_event" => ("tags", "red", "Cancelled their subscription".to_string(), String::new()),
                "payment_event" => (
                    "tags",
                    "green",
                    format!("Paid {}", money(extra["amount"].as_i64().unwrap_or(0), extra["currency"].as_str())),
                    String::new(),
                ),
                "newsletter_event" => {
                    ("mail", "green", "Changed their newsletter preferences".to_string(), String::new())
                }
                "email_change_event" => ("mail", "blue", "Changed their email address".to_string(), String::new()),
                "comment_event" => ("comment", "purple", "Commented".to_string(), post_title.to_string()),
                "click_event" => (
                    "send",
                    "purple",
                    "Clicked a link in an email".to_string(),
                    extra["link"]["to"].as_str().unwrap_or("").to_string(),
                ),
                "feedback_event" => (
                    "send",
                    "purple",
                    if extra["score"].as_i64() == Some(1) {
                        "More like this".to_string()
                    } else {
                        "Less like this".to_string()
                    },
                    post_title.to_string(),
                ),
                "email_sent_event" => ("send", "blue", "Was sent an email".to_string(), email_title.to_string()),
                "email_delivered_event" => ("send", "green", "Received an email".to_string(), email_title.to_string()),
                "email_opened_event" => ("send", "green", "Opened an email".to_string(), email_title.to_string()),
                "email_failed_event" => {
                    ("send", "red", "An email could not be delivered".to_string(), email_title.to_string())
                }
                other => ("ghost", "blue", other.replace('_', " "), String::new()),
            };
            let at = data["created_at"].as_str().unwrap_or("");
            analytics_row(
                &svg(icon),
                tint,
                &title,
                &if detail.is_empty() {
                    esc(&at[..10.min(at.len())])
                } else {
                    format!("{} · {}", esc(&detail), esc(&at[..10.min(at.len())]))
                },
                "",
                None,
            )
        })
        .collect();
    format!(
        r#"<div class="section">Activity</div>
<div class="card rows rise" style="--i:6">{rows}</div>"#
    )
}

/// An amount in a currency's smallest unit, as money.
pub(crate) fn money(amount: i64, currency: Option<&str>) -> String {
    let code = currency.unwrap_or("usd").to_uppercase();
    vuuut_core::ecom::format_money(amount, &code)
}

/// Everything the member form holds: details, newsletters, custom fields and
/// access, as one `<form id="member-form">` posting to `action`.
///
/// Shared by the editor and the new-member page so creating a member offers
/// the same fields as editing one. "New member" used to be a popover in the
/// page header with three inputs — name, email, note — which meant a member's
/// labels, newsletters, custom fields and complimentary access could only be
/// set by saving them once and then opening them again.
///
/// `subscribed` is `None` for a member who does not exist yet: there is
/// nothing to read, so the newsletters that new signups get are pre-ticked,
/// which is what signing up would have done.
pub(crate) async fn member_form(
    state: &AppState,
    action: &str,
    name: &str,
    email: &str,
    note: &str,
    labels: &str,
    status: &str,
    subscribed: Option<&[String]>,
    held: &HashMap<String, HashMap<String, String>>,
) -> String {
    let newsletters = sqlx::query_as::<_, (String, String, Option<String>, i64)>(
        "SELECT id, name, description, subscribe_on_signup FROM newsletters \
         WHERE status = 'active' ORDER BY sort_order ASC",
    )
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let newsletter_rows: String = if newsletters.is_empty() {
        r#"<p class="muted" style="margin:0">No active newsletters.</p>"#.into()
    } else {
        newsletters
            .iter()
            .map(|(nid, nname, ndesc, on_signup)| {
                let on = match subscribed {
                    Some(ids) => ids.iter().any(|s| s == nid),
                    None => *on_signup != 0,
                };
                format!(
                    r#"<label class="fchip" title="{desc}"><input type="checkbox" name="newsletters" value="{nid}" {checked}><span class="ck">{check}</span>{nname}</label>"#,
                    nid = esc(nid),
                    checked = if on { "checked" } else { "" },
                    nname = esc(nname),
                    check = svg("check"),
                    desc = esc(ndesc.as_deref().unwrap_or("")),
                )
            })
            .collect()
    };

    // --- the member's custom fields -----------------------------------------
    //
    // Staff see every field whatever its member access, which is what that
    // setting is for: `none` means the member cannot see it, not that nobody
    // can. Archived fields show only when this member still holds a value, so
    // a retired field's data stays visible without inviting new entries.
    let definitions = repos::metafields::list_definitions(&state.db).await.unwrap_or_default();
    let mut metafield_rows = String::new();
    for def in &definitions {
        let values = held.get(&def.key);
        if !def.is_active() && values.map(|v| v.is_empty()).unwrap_or(true) {
            continue;
        }
        let at = |path: &str| values.and_then(|v| v.get(path)).map(String::as_str).unwrap_or_default().to_string();
        // Inputs are named `mf:<key>:<path>` so one flat form carries every
        // field and part without the names colliding with the member's own.
        let body = match def.parts() {
            Some(parts) => {
                let inputs: String = parts
                    .iter()
                    .map(|(path, label, part_type)| {
                        let max = match *part_type {
                            "postal_code" => vuuut_core::metafields::MAX_POSTAL_CODE_CHARS,
                            "country_code" => 2,
                            _ => vuuut_core::metafields::MAX_SHORT_TEXT_CHARS,
                        };
                        format!(
                            r#"<label class="field" style="margin:0"><input name="mf:{key}:{path}" value="{v}" placeholder=" " maxlength="{max}"><span>{label}</span></label>"#,
                            key = esc(&def.key),
                            path = esc(path),
                            v = esc(&at(path)),
                            max = max,
                            label = esc(label),
                        )
                    })
                    .collect();
                format!(r#"<div class="grid2" style="gap:12px">{inputs}</div>"#)
            }
            None if def.field_type == "long_text" => format!(
                r#"<label class="field" style="margin:0"><textarea name="mf:{key}:" rows="3" placeholder=" ">{v}</textarea><span>{name}</span></label>"#,
                key = esc(&def.key),
                v = esc(&at("")),
                name = esc(&def.name),
            ),
            None => format!(
                r#"<label class="field" style="margin:0"><input name="mf:{key}:" value="{v}" placeholder=" " maxlength="{max}"><span>{name}</span></label>"#,
                key = esc(&def.key),
                v = esc(&at("")),
                max = vuuut_core::metafields::MAX_SHORT_TEXT_CHARS,
                name = esc(&def.name),
            ),
        };
        metafield_rows.push_str(&format!(
            r#"<div class="row" style="align-items:flex-start"><span class="ic tint-purple">{ic}</span>
<div class="body" style="width:100%">{heading}{body}</div></div>"#,
            ic = svg("notes"),
            // The inputs below float their own label into their top border, so
            // a heading needs clearance or the two overlap.
            heading = if def.parts().is_some() {
                format!(
                    r#"<span class="title" style="display:block;margin:0 0 14px">{}{}</span>"#,
                    esc(&def.name),
                    if def.is_active() { "" } else { " · archived" }
                )
            } else if def.is_active() {
                String::new()
            } else {
                r#"<span class="detail" style="display:block;margin:0 0 14px">archived</span>"#.to_string()
            },
            body = body,
        ));
    }
    let metafields_card = if metafield_rows.is_empty() {
        String::new()
    } else {
        format!(
            r#"<div class="section">Custom fields</div>
<div class="card rows rise" style="--i:3">{metafield_rows}</div>"#
        )
    };

    format!(
        r#"<form method="post" action="{action}" id="member-form">
<div class="section">Details</div>
<div class="card rows rise" style="--i:2">
<div class="row" style="align-items:flex-start"><span class="ic tint-blue">{ghost_ic}</span>
<div class="body" style="width:100%"><div class="grid2" style="gap:12px">
<label class="field" style="margin:0"><input name="name" value="{name_v}" placeholder=" "><span>Name</span></label>
<label class="field" style="margin:0"><input name="email" type="email" value="{email_v}" placeholder=" " required><span>Email</span></label>
</div>
<label class="field" style="margin:12px 0 0"><textarea name="note" rows="2" placeholder=" " maxlength="2000">{note}</textarea><span>Note · staff only, never shown to the member</span></label>
<label class="field" style="margin:12px 0 0"><input name="labels" value="{labels}" placeholder=" "><span>Labels · comma separated</span></label>
<p class="muted" style="margin:10px 0 0">Labels group members for filtering and segmentation. New names are created as you type them.</p>
</div></div>
</div>
<div class="section">Newsletters</div>
<div class="card rows rise" style="--i:3">
<div class="row" style="align-items:flex-start"><span class="ic tint-green">{mail}</span>
<div class="body" style="width:100%"><div class="chips">{newsletter_rows}</div>
<p class="muted" style="margin:10px 0 0">Unticking every newsletter unsubscribes the member from email entirely.</p>
</div></div>
</div>
{metafields_card}
<div class="section">Access</div>
<div class="card rows rise" style="--i:4">
<div class="row" style="align-items:center"><span class="ic tint-amber">{tags_ic}</span>
<div class="body"><label class="field fixed" style="margin:0"><select name="status">{status_opts}</select><span>Status</span>{car}</label>
<p class="muted" style="margin:6px 0 0">{status_note}</p></div></div>
</div>
</form>"#,
        action = esc(action),
        name_v = esc(name),
        email_v = esc(email),
        note = esc(note),
        labels = esc(labels),
        ghost_ic = svg("ghost"),
        mail = svg("mail"),
        tags_ic = svg("tags"),
        car = SELECT_CARET,
        newsletter_rows = newsletter_rows,
        metafields_card = metafields_card,
        status_opts = select_options(&[("free", "Free"), ("comped", "Complimentary — paid access, no charge")], status),
        status_note = if status == "paid" {
            "This member has a paid subscription. Changing it here does not touch billing, so the list is limited to the states this port can honour."
        } else {
            "Complimentary grants paid-tier access without Stripe. Real paid subscriptions are not managed here."
        },
    )
}

/// Members → New member. The editor's own form on a blank member, rather than
/// the three-field popover this used to be.
///
/// Fields prefill from the query string, so the error round-trip a rejected
/// email takes (duplicate, malformed) comes back with the typing intact.
/// Newsletters and custom fields do not survive that trip — they are lists,
/// and a URL is the wrong place to rebuild one.
pub(crate) async fn member_new_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let (user, actor_role) = match require_role(&state, &headers, Role::Administrator).await {
        Ok(a) => (a.user, a.role),
        Err(r) => return r,
    };
    let was = |key: &str| q.get(key).map(String::as_str).unwrap_or("").to_string();
    let status = match was("status").as_str() {
        "comped" => "comped",
        _ => "free",
    };
    page_for_role(
        actor_role,
        "New member",
        "members",
        Some(&user),
        &format!(
            r#"<header class="page-head rise"><a class="icon-btn" style="transform:rotate(180deg)" href="/vuuut/members/" title="Back to members">{back}</a>
<div><h1>New member</h1><p class="sub">Added by hand, not by signup</p></div>
<div class="actions"><button class="btn" type="submit" form="member-form">{check} Add member</button></div></header>
{banner}
{form}"#,
            back = svg("chevron"),
            check = svg("check"),
            banner = flash_banner(&q),
            form = member_form(
                &state,
                "/vuuut/members/new/",
                &was("name"),
                &was("email"),
                &was("note"),
                &was("labels"),
                status,
                None,
                &HashMap::new(),
            )
            .await,
        ),
        true,
    )
    .into_response()
}

pub(crate) async fn member_edit_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let (user, actor_role) = match require_role(&state, &headers, Role::Administrator).await {
        Ok(a) => (a.user, a.role),
        Err(r) => return r,
    };
    let row = sqlx::query_as::<
        _,
        (String, Option<String>, String, String, Option<String>, String, Option<String>, Option<String>),
    >(
        "SELECT id, name, email, status, note, created_at, uuid, commenting FROM members WHERE id = ? LIMIT 1"
    )
    .bind(&id)
    .fetch_optional(&state.db)
    .await
    .ok()
    .flatten();
    let Some((mid, name, email, status, note, created, _uuid, commenting)) = row else {
        return not_found_page(&user, "That member could not be found.");
    };

    // Commenting is per-member state a moderator acts on from here: a
    // suspension is aimed at a person, not at a comment, so it belongs on
    // their profile rather than on the moderation queue.
    let commenting = vuuut_api::comments::Commenting::parse(commenting.as_deref());
    let comment_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM comments WHERE member_id = ? AND status <> 'deleted'")
            .bind(&mid)
            .fetch_one(&state.db)
            .await
            .unwrap_or(0);

    let labels = member_labels(&state, &mid).await;
    let subscribed: Vec<String> =
        sqlx::query_scalar::<_, String>("SELECT newsletter_id FROM members_newsletters WHERE member_id = ?")
            .bind(&mid)
            .fetch_all(&state.db)
            .await
            .unwrap_or_default();

    let held = repos::metafields::values_for_member(&state.db, &mid).await.unwrap_or_default();

    let initial = name.as_deref().unwrap_or(&email).chars().next().unwrap_or('?').to_uppercase().to_string();
    page_for_role(actor_role,
        "Member",
        "members",
        Some(&user),
        &format!(
            r#"<header class="page-head rise"><a class="icon-btn" style="transform:rotate(180deg)" href="/vuuut/members/" title="Back to members">{back}</a>
<div><h1>{title}</h1><p class="sub">Member since {created}</p></div>
<div class="actions"><button class="btn" type="submit" form="member-form">{check} Save</button></div></header>
{banner}
<div class="card padded rise" style="--i:1;display:flex;align-items:center;gap:16px;flex-wrap:wrap">
<span class="avatar lg">{initial}</span>
<div style="min-width:0"><b style="font-size:17px;display:block">{title}</b><span class="muted">{email}</span></div>
<div class="trailing"><span class="chip {chip}">{status}</span></div>
</div>
{form}
{commenting_card}
{activity_card}
<div class="section">Danger zone</div>
<div class="card rows rise" style="--i:5">
<div class="row"><span class="ic tint-red">{del}</span>
<div class="body"><span class="title">Delete this member</span><span class="detail">Removes the account, its subscriptions and its labels. This cannot be undone.</span></div>
<div class="trailing">
<form method="post" action="/vuuut/members/{id}/delete/" data-confirm="Delete member|&#8220;{title}&#8221; will be permanently removed.">
<button class="btn tonal small danger" type="submit">Delete</button></form></div></div>
</div>"#,
            back = svg("chevron"),
            check = svg("check"),
            banner = flash_banner(&q),
            id = esc(&mid),
            initial = esc(&initial),
            title = esc(name.as_deref().filter(|n| !n.is_empty()).unwrap_or(&email)),
            email = esc(&email),
            created = esc(&created[..10.min(created.len())]),
            chip = if status == "free" { "draft" } else { "published" },
            status = esc(&status),
            del = svg("delete"),
            commenting_card = comments::member_commenting_card(&mid, &commenting, comment_count),
            activity_card = member_activity_card(&state, &mid).await,
            form = member_form(
                &state,
                &format!("/vuuut/members/{mid}/"),
                name.as_deref().unwrap_or(""),
                &email,
                note.as_deref().unwrap_or(""),
                &labels.join(", "),
                &status,
                Some(&subscribed),
                &held,
            )
            .await,
        ),
        true,
    )
    .into_response()
}

pub(crate) async fn member_edit_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    form: MemberEditForm,
) -> Response {
    if let Err(r) = require_role(&state, &headers, Role::Administrator).await {
        return r;
    }
    let email = form.email.trim().to_lowercase();
    if email.is_empty() || !email.contains('@') {
        return member_edit_flash(&id, "error", "A valid email is required.");
    }
    // Email identifies a member at signin, so a collision would let one
    // person's magic link land on another's account.
    let clash: Option<String> = sqlx::query_scalar("SELECT id FROM members WHERE lower(email) = ? AND id != ?")
        .bind(&email)
        .bind(&id)
        .fetch_optional(&state.db)
        .await
        .ok()
        .flatten();
    if clash.is_some() {
        return member_edit_flash(&id, "error", "Another member already uses that email.");
    }

    let status = match form.status.as_str() {
        "comped" => "comped",
        "paid" => "paid",
        _ => "free",
    };
    let now = vuuut_core::dates::now_db();
    let updated =
        sqlx::query("UPDATE members SET name = ?, email = ?, note = ?, status = ?, updated_at = ? WHERE id = ?")
            .bind(form.name.trim())
            .bind(&email)
            .bind(form.note.trim())
            .bind(status)
            .bind(&now)
            .bind(&id)
            .execute(&state.db)
            .await;
    if let Err(e) = updated {
        return member_edit_flash(&id, "error", &format!("Could not save: {e}"));
    }

    // Newsletters: the posted set replaces whatever was stored, so an
    // unticked box really does unsubscribe.
    let _ = sqlx::query("DELETE FROM members_newsletters WHERE member_id = ?").bind(&id).execute(&state.db).await;
    for nid in &form.newsletters {
        let _ = sqlx::query(
            "INSERT INTO members_newsletters (id, member_id, newsletter_id, status) VALUES (?, ?, ?, 'confirmed')",
        )
        .bind(vuuut_core::ids::new_id())
        .bind(&id)
        .bind(nid)
        .execute(&state.db)
        .await;
    }

    sync_member_labels(&state, &id, &form.labels).await;

    // Custom fields. A rejected value is reported rather than swallowed: the
    // rest of the member has already saved, so the message says what did not.
    if !form.metafields.is_empty() {
        let actor = match require_session(&state, &headers).await {
            Ok(u) => u.id,
            Err(_) => String::new(),
        };
        let writer = repos::metafields::Writer::staff(&actor);
        if let Err(e) = repos::metafields::write_values(&state.db, &id, &form.metafields, &writer).await {
            return member_edit_flash(
                &id,
                "error",
                &format!("Member saved, but a custom field was not — {}", e.message()),
            );
        }
    }

    fire_member_webhook(&state, "member.edited", &id, &email, form.name.trim());
    member_edit_flash(&id, "ok", "Member saved.")
}

/// Find or create the label row for `name`, returning its id.
///
/// `labels.name` is unique, so an existing row is reused rather than
/// duplicated — the same rule the member editor's picker follows.
pub(crate) async fn ensure_label(state: &AppState, name: &str) -> Option<String> {
    let existing: Option<String> = sqlx::query_scalar("SELECT id FROM labels WHERE name = ?")
        .bind(name)
        .fetch_optional(&state.db)
        .await
        .ok()
        .flatten();
    if let Some(lid) = existing {
        return Some(lid);
    }
    let lid = vuuut_core::ids::new_id();
    let now = vuuut_core::dates::now_db();
    sqlx::query("INSERT INTO labels (id, name, created_at, updated_at) VALUES (?, ?, ?, ?)")
        .bind(&lid)
        .bind(name)
        .bind(&now)
        .bind(&now)
        .execute(&state.db)
        .await
        .ok()?;
    Some(lid)
}

/// Replace a member's labels with the comma-separated list, creating any
/// label that does not exist yet (Ghost does the same from its label picker).
pub(crate) async fn sync_member_labels(state: &AppState, member_id: &str, csv: &str) {
    let _ = sqlx::query("DELETE FROM members_labels WHERE member_id = ?").bind(member_id).execute(&state.db).await;
    let mut seen: Vec<String> = Vec::new();
    for raw in csv.split(',') {
        let name = raw.trim();
        if name.is_empty() || seen.iter().any(|s| s.eq_ignore_ascii_case(name)) {
            continue;
        }
        seen.push(name.to_string());
        let Some(label_id) = ensure_label(state, name).await else {
            continue;
        };
        let _ = sqlx::query("INSERT INTO members_labels (id, member_id, label_id, sort_order) VALUES (?, ?, ?, 0)")
            .bind(vuuut_core::ids::new_id())
            .bind(member_id)
            .bind(&label_id)
            .execute(&state.db)
            .await;
    }
}

/// Create a member from the new-member page's form — the editor's form, so
/// every field it offers has to be saved, not just the three the old popover
/// had. Labels, newsletters and custom fields go through the same helpers the
/// editor's save uses, so the two cannot diverge in what a field means.
///
/// A rejected email comes back to the form with the typing in the query
/// string rather than to an emptied page.
pub(crate) async fn member_create(State(state): State<AppState>, headers: HeaderMap, form: MemberEditForm) -> Response {
    let (user, _actor_role) = match require_role(&state, &headers, Role::Administrator).await {
        Ok(a) => (a.user, a.role),
        Err(r) => return r,
    };
    // Back to the form, carrying what was typed.
    let retry = |message: &str| -> Response {
        let mut qs = form_urlencoded::Serializer::new(String::new());
        qs.append_pair("error", message)
            .append_pair("name", form.name.trim())
            .append_pair("email", form.email.trim())
            .append_pair("note", form.note.trim())
            .append_pair("labels", form.labels.trim())
            .append_pair("status", &form.status);
        Redirect::to(&format!("/vuuut/members/new/?{}", qs.finish())).into_response()
    };

    let email = form.email.trim().to_lowercase();
    if email.is_empty() || !email.contains('@') {
        return retry("A valid email is required.");
    }
    let name = form.name.trim();
    let status = match form.status.as_str() {
        "comped" => "comped",
        _ => "free",
    };
    let now = vuuut_core::dates::now_db();
    let id = vuuut_core::ids::new_id();
    let res = sqlx::query(
        "INSERT INTO members (id, uuid, transient_id, email, name, note, status, created_at, updated_at) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(uuid_v4())
    .bind(vuuut_core::ids::new_id())
    .bind(&email)
    .bind(Some(name).filter(|n| !n.is_empty()))
    .bind(Some(form.note.trim()).filter(|n| !n.is_empty()))
    .bind(status)
    .bind(&now)
    .bind(&now)
    .execute(&state.db)
    .await;
    if let Err(e) = res {
        return if e.to_string().contains("UNIQUE") {
            retry("A member with that email already exists.")
        } else {
            retry(&format!("Could not add member: {e}"))
        };
    }

    for nid in &form.newsletters {
        let _ = sqlx::query(
            "INSERT INTO members_newsletters (id, member_id, newsletter_id, status) VALUES (?, ?, ?, 'confirmed')",
        )
        .bind(vuuut_core::ids::new_id())
        .bind(&id)
        .bind(nid)
        .execute(&state.db)
        .await;
    }
    sync_member_labels(&state, &id, &form.labels).await;

    let _ = repos::actions::record(&state.db, "members", &id, &user.id, "added").await;
    fire_member_webhook(&state, "member.added", &id, &email, name);

    // The member exists either way, so a rejected custom field is reported on
    // their page rather than sending the whole form back.
    if !form.metafields.is_empty() {
        let writer = repos::metafields::Writer::staff(&user.id);
        if let Err(e) = repos::metafields::write_values(&state.db, &id, &form.metafields, &writer).await {
            return member_edit_flash(
                &id,
                "error",
                &format!("Member added, but a custom field was not — {}", e.message()),
            );
        }
    }
    member_edit_flash(&id, "ok", &format!("Member {email} added."))
}

/// Remove one member and everything pointing at them. Shared by the row's
/// own delete and the list's batch delete so the two can never diverge in
/// what a "deleted member" leaves behind.
pub(crate) async fn delete_member(state: &AppState, actor_id: &str, id: &str) -> bool {
    // Who they were, read before the row goes: a delete webhook carrying
    // only an id tells a CRM nothing it can act on.
    let gone: Option<(String, Option<String>)> = sqlx::query_as("SELECT email, name FROM members WHERE id = ?")
        .bind(id)
        .fetch_optional(&state.db)
        .await
        .ok()
        .flatten();

    // clear the join tables first — FKs point at members
    for table in
        ["members_products", "members_newsletters", "members_labels", "members_stripe_customers", "subscriptions"]
    {
        let _ = sqlx::query(&format!("DELETE FROM {table} WHERE member_id = ?")).bind(id).execute(&state.db).await;
    }
    let _ = sqlx::query("DELETE FROM members WHERE id = ?").bind(id).execute(&state.db).await;
    let _ = repos::actions::record(&state.db, "members", id, actor_id, "deleted").await;
    let existed = gone.is_some();
    if let Some((email, name)) = gone {
        fire_member_webhook(state, "member.deleted", id, &email, name.as_deref().unwrap_or(""));
    }
    existed
}

pub(crate) async fn member_delete(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Response {
    let (user, _actor_role) = match require_role(&state, &headers, Role::Administrator).await {
        Ok(a) => (a.user, a.role),
        Err(r) => return r,
    };
    delete_member(&state, &user.id, &id).await;
    members_flash("ok", "Member deleted.")
}
