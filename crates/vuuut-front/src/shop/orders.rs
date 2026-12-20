//! After checkout: order status, invoices, policies and digital downloads.

use super::*;

// ---------------------------------------------------------------------------
// order status
// ---------------------------------------------------------------------------

pub(crate) async fn continue_hosted_payment(state: &AppState, order: &repo::Order) -> Response {
    match vuuut_api::payments::hosted_checkout(state, order).await {
        Ok(url) => Redirect::to(&url).into_response(),
        Err(error) => {
            tracing::warn!("could not open hosted checkout for order {}: {error}", order.id);
            Redirect::to(&link(&format!("/shop/orders/{}/?payment_error=1", order.token))).into_response()
        }
    }
}

pub(crate) async fn order_pay(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(token): Path<String>,
) -> Response {
    if !same_origin(&state, &headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    if !rules::is_order_token(&token) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let Some(order) = repo::order_by_token(&state.db, &token).await else {
        return StatusCode::NOT_FOUND.into_response();
    };
    if order.financial_status != "pending" || order.is_cancelled() {
        return Redirect::to(&link(&format!("/shop/orders/{token}/"))).into_response();
    }
    continue_hosted_payment(&state, &order).await
}

pub(crate) async fn order_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(token): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let s = settings(&state);
    let path = format!("/shop/orders/{token}/");
    if !rules::is_order_token(&token) {
        return not_found(&state, &path, headers).await;
    }
    let Some(o) = repo::order_by_token(&state.db, &token).await else {
        return not_found(&state, &path, headers).await;
    };
    let items = repo::order_items(&state.db, &o.id).await;
    let m = |c: i64| esc(&rules::format_money(c, &o.currency));
    let step = |on: bool, label: &str, when: Option<&str>| {
        format!(
            r#"<li class="{c}"><b>{label}</b>{w}</li>"#,
            c = if on { "on" } else { "" },
            w = when.map(|w| format!("<small>{}</small>", esc(w.get(..10).unwrap_or(w)))).unwrap_or_default()
        )
    };
    let status = if o.is_cancelled() {
        r#"<p class="vs-notice vs-notice-err">This order was cancelled.</p>"#.to_string()
    } else {
        format!(
            r#"<ol class="vs-progress">{}{}{}</ol>"#,
            step(true, "Order placed", Some(&o.created_at)),
            step(o.is_paid(), "Paid", o.paid_at.as_deref()),
            step(o.fulfillment_status == "fulfilled", "Shipped", o.fulfilled_at.as_deref()),
        )
    };
    let pay_box = if o.is_paid() || o.is_cancelled() {
        String::new()
    } else {
        match o.payment_method.as_str() {
            "bank" => format!(r#"<div class="vs-notice"><p><b>Please pay by bank transfer</b></p><p>{}</p><p>Use <b>#{}</b> as the payment reference. We will ship once it arrives.</p></div>"#, esc(&s.bank_details).replace('\n', "<br>"), o.number),
            "manual" => r#"<div class="vs-notice"><p>You will pay when your order is delivered.</p></div>"#.to_string(),
            "stripe" => r#"<div class="vs-notice"><p>We have not received your card payment yet. If you just paid, this page will update in a moment.</p></div>"#.to_string(),
            "polar" | "gumroad" if o.financial_status == "pending" => {
                let provider = rules::payment_label(&o.payment_method);
                let href = link(&format!("/shop/orders/{token}/pay/"));
                let message = if q.contains_key("payment_error") {
                    "The payment provider could not open checkout. Please retry or contact the store."
                } else {
                    "Waiting for the payment provider to confirm payment. If you have paid, check back shortly."
                };
                format!(r#"<div class="vs-notice"><p>{message}</p><form method="post" action="{href}"><button class="vs-btn" type="submit">Continue to {provider}</button></form></div>"#)
            }
            _ => String::new(),
        }
    };
    let tracking = if o.fulfillment_status == "fulfilled"
        && (!o.tracking_number.is_empty() || !o.tracking_url.is_empty())
    {
        format!(
            r#"<div class="vs-notice"><p><b>On its way</b> — {c} {n}</p>{l}</div>"#,
            c = esc(&o.tracking_company),
            n = esc(&o.tracking_number),
            l = if o.tracking_url.is_empty() {
                String::new()
            } else {
                format!(
                    r#"<p><a class="vs-btn" href="{}" rel="noopener nofollow" target="_blank">Track package</a></p>"#,
                    esc(&o.tracking_url)
                )
            }
        )
    } else {
        String::new()
    };
    let rows: String = items
        .iter()
        .map(|i| {
            format!(
                r#"<div class="vs-line"><span class="vs-line-img">{img}</span><div class="vs-line-body"><b>{t}</b>{v}<span class="vs-line-unit">{u}</span></div><span class="vs-line-qty">× {q}</span><span class="vs-line-total">{tot}</span></div>"#,
                img = if i.image.is_empty() { r#"<span class="vs-noimg"></span>"#.to_string() } else { format!(r#"<img src="{}" alt="">"#, esc(&i.image)) },
                t = esc(&i.title),
                v = if i.variant_title.is_empty() || i.variant_title == rules::DEFAULT_VARIANT { String::new() } else { format!(r#"<span class="vs-line-variant">{}</span>"#, esc(&i.variant_title)) },
                u = m(i.unit_cents),
                q = i.quantity,
                tot = m(i.total_cents),
            )
        })
        .collect();
    let addr = o.address();
    let downloads = order_downloads(&state, &headers, &o, q.get("sent").is_some()).await;
    let invoice = if vuuut_api::ecom_pdf::doc_settings(&state).customer
        && vuuut_core::ecom_docs::buyer_may_download(&o.status, &o.financial_status)
    {
        format!(
            r#"<p class="vs-note"><a href="{}" target="_blank" rel="noopener">Download invoice (PDF)</a></p>"#,
            link(&format!("/shop/orders/{token}/invoice.pdf"))
        )
    } else {
        String::new()
    };
    let body = format!(
        r#"<header class="vs-hero"><div><p class="vs-vendor">Order #{n}</p><h1>{headline}</h1><p>{sub}</p></div></header>
{status}{pay_box}{tracking}{downloads}
<div class="vs-order">
<div class="vs-lines">{rows}</div>
<aside class="vs-summary"><dl><dt>Subtotal</dt><dd>{subt}</dd>{disc}<dt>Shipping</dt><dd>{ship}</dd>{tax}{refund}<dt class="vs-total">Total</dt><dd class="vs-total">{total}</dd></dl>
{addr_html}<p class="vs-note">Payment: {pay}</p>{invoice}</aside></div>
<p><a class="vs-btn vs-btn-tonal" href="{home}">Continue shopping</a></p>"#,
        n = o.number,
        headline = if q.contains_key("placed") { "Thank you!" } else { "Your order" },
        sub = esc(&format!("A confirmation goes to {}.", o.email)),
        subt = m(o.subtotal_cents),
        disc = if o.discount_cents > 0 {
            format!("<dt>Discount {}</dt><dd>−{}</dd>", esc(&o.discount_code), m(o.discount_cents))
        } else {
            String::new()
        },
        ship = if o.shipping_cents == 0 { "Free".to_string() } else { m(o.shipping_cents) },
        tax = if o.tax_cents > 0 {
            format!("<dt>{}</dt><dd>{}</dd>", if o.tax_included != 0 { "Includes tax" } else { "Tax" }, m(o.tax_cents))
        } else {
            String::new()
        },
        refund = if o.refunded_cents > 0 {
            format!("<dt>Refunded</dt><dd>−{}</dd>", m(o.refunded_cents))
        } else {
            String::new()
        },
        total = m(o.total_cents),
        addr_html = if addr.is_empty() {
            String::new()
        } else {
            format!(
                r#"<h3>Shipping to</h3><p class="vs-addr">{}</p>"#,
                addr.lines().iter().map(|l| esc(l)).collect::<Vec<_>>().join("<br>")
            )
        },
        pay = esc(rules::payment_label(&o.payment_method)),
        home = link(BASE),
    );
    let mut res = page(&state, &headers, &path, &format!("Order #{}", o.number), "", body, None).await;
    res.headers_mut().insert(header::HeaderName::from_static("x-robots-tag"), HeaderValue::from_static("noindex"));
    res
}

/// The buyer's invoice as a PDF: reachable with the order's secret token,
/// when the store lets buyers download invoices and the order is paid.
pub(crate) async fn order_invoice(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(token): Path<String>,
) -> Response {
    let path = format!("/shop/orders/{token}/invoice.pdf");
    if !rules::is_order_token(&token) {
        return not_found(&state, &path, headers).await;
    }
    let Some(o) = repo::order_by_token(&state.db, &token).await else {
        return not_found(&state, &path, headers).await;
    };
    let docs = vuuut_api::ecom_pdf::doc_settings(&state);
    if !docs.customer || !vuuut_core::ecom_docs::buyer_may_download(&o.status, &o.financial_status) {
        return not_found(&state, &path, headers).await;
    }
    use vuuut_api::ecom_pdf::{self as pdf, Kind};
    let bytes = pdf::build(&state, Kind::Invoice, std::slice::from_ref(&o), "customer").await;
    let inv = repo::invoice_for(&state.db, &o.id).await;
    let mut res = pdf::response(bytes, &pdf::download_name(Kind::Invoice, &o, inv.as_ref()), false);
    res.headers_mut().insert(header::HeaderName::from_static("x-robots-tag"), HeaderValue::from_static("noindex"));
    res
}

pub(crate) async fn policy(State(state): State<AppState>, headers: HeaderMap, Path(which): Path<String>) -> Response {
    let s = settings(&state);
    let path = format!("/shop/policies/{which}/");
    let (title, text) = match which.as_str() {
        "refund" => ("Refund policy", s.policy_refund.clone()),
        "shipping" => ("Shipping policy", s.policy_shipping.clone()),
        _ => ("", String::new()),
    };
    if !s.enabled || text.is_empty() {
        return not_found(&state, &path, headers).await;
    }
    let body = format!(
        r#"<header class="vs-hero"><div><h1>{}</h1></div></header><div class="vs-desc">{}</div>"#,
        esc(title),
        rules::paragraphs(&text)
    );
    page(&state, &headers, &path, title, "", body, None).await
}

// ---------------------------------------------------------------------------
// digital downloads
// ---------------------------------------------------------------------------

/// Sign-in links one address can be sent per hour, and per connection.
pub(crate) const LINK_PER_EMAIL: vuuut_api::brute::Budget =
    vuuut_api::brute::Budget { free_retries: 4, min_wait: 600_000, max_wait: 3_600_000, lifetime: 3600 };
pub(crate) const LINK_PER_IP: vuuut_api::brute::Budget =
    vuuut_api::brute::Budget { free_retries: 10, min_wait: 600_000, max_wait: 3_600_000, lifetime: 3600 };

/// One grant's files as rows: a Download button each, or why not.
pub(crate) fn grant_rows(g: &repo::Grant, files: &[repo::EcomFile], unlocked: bool, now: &str) -> String {
    let allowed = if unlocked {
        rules::download_allowed(g.download_count, g.download_limit, g.expires_at.as_deref(), g.revoked != 0, now)
    } else {
        Err("Waiting for payment.")
    };
    let meta = {
        let mut m = Vec::new();
        if g.download_limit > 0 {
            m.push(format!("{} of {} downloads left", (g.download_limit - g.download_count).max(0), g.download_limit));
        }
        if let Some(e) = &g.expires_at {
            m.push(format!("available until {}", e.get(..10).unwrap_or(e)));
        }
        m.join(" · ")
    };
    let rows: String = files
        .iter()
        .map(|f| {
            let action = match allowed {
                Ok(()) => format!(r#"<a class="vs-btn" href="{}" rel="nofollow">Download</a>"#, link(&format!("/shop/downloads/{}/{}/", g.id, f.id))),
                Err(why) => format!(r#"<span class="vs-note">{}</span>"#, esc(why)),
            };
            format!(r#"<div class="vs-file"><span class="vs-file-ic" aria-hidden="true">{ext}</span><div><b>{n}</b><small>{fname} · {size}</small></div>{action}</div>"#,
                ext = esc(&f.filename.rsplit('.').next().filter(|e| e.len() <= 4 && *e != f.filename).unwrap_or("file").to_uppercase()),
                n = esc(&f.name),
                fname = esc(&f.filename),
                size = esc(&rules::format_bytes(f.size_bytes.max(0) as u64)))
        })
        .collect();
    format!(
        r#"<section class="vs-dl"><header><h3>{t}</h3>{meta}</header>{rows}</section>"#,
        t = esc(&g.title),
        meta = if meta.is_empty() { String::new() } else { format!(r#"<p class="vs-note">{}</p>"#, esc(&meta)) },
        rows = if files.is_empty() {
            r#"<p class="vs-note">The files for this product are being updated. Check back soon.</p>"#.to_string()
        } else {
            rows
        },
    )
}

/// The Downloads block on an order's status page. The page is reachable by
/// its token alone, so it never links a file to anyone but the signed-in
/// owner; everyone else is offered a sign-in link sent to the order's email.
pub(crate) async fn order_downloads(state: &AppState, headers: &HeaderMap, o: &repo::Order, sent: bool) -> String {
    let grants = repo::grants_for_order(&state.db, &o.id).await;
    let items = repo::order_items(&state.db, &o.id).await;
    let pids: Vec<String> = items.iter().filter_map(|i| i.product_id.clone()).collect();
    let digital = !repo::digital_ids(&state.db, &pids).await.is_empty() || !grants.is_empty();
    if !digital || o.is_cancelled() {
        return String::new();
    }
    if !rules::order_unlocks_downloads(&o.status, &o.financial_status) {
        return r#"<div class="vs-notice"><p><b>Your downloads</b></p><p>Your files unlock as soon as payment arrives. We will email you a link.</p></div>"#.to_string();
    }
    let member = vuuut_api::members::current_member(state, headers).await;
    if member.as_ref().is_some_and(|m| m.email.eq_ignore_ascii_case(&o.email)) {
        let files = repo::files_for(&state.db, &grants.iter().map(|g| g.product_id.clone()).collect::<Vec<_>>()).await;
        let now = vuuut_core::dates::now_db();
        return format!(
            r#"<div class="vs-downloads"><h2>Your downloads</h2>{}<p class="vs-note">Always available in <a href="{}">My products</a>.</p></div>"#,
            grants
                .iter()
                .map(|g| grant_rows(g, files.get(&g.product_id).map(Vec::as_slice).unwrap_or(&[]), true, &now))
                .collect::<String>(),
            link("/shop/dashboard/#downloads"),
        );
    }
    format!(
        r#"<div class="vs-notice vs-dl-locked"><p><b>Your downloads are ready</b></p>
<p>They are kept in the member account for <b>{email}</b>. We emailed a button that signs you in and opens them.</p>{sent}
<form method="post" action="{action}"><button class="vs-btn vs-btn-tonal" type="submit">Email me a sign-in link</button></form></div>"#,
        email = esc(&o.email),
        sent = if sent { r#"<p><b>Sent.</b> Check your inbox.</p>"# } else { "" },
        action = link(&format!("/shop/orders/{}/send-link/", o.token)),
    )
}

pub(crate) async fn order_send_link(
    State(state): State<AppState>,
    headers: HeaderMap,
    vuuut_api::brute::ClientAddr(peer): vuuut_api::brute::ClientAddr,
    Path(token): Path<String>,
) -> Response {
    if !same_origin(&state, &headers) {
        return (StatusCode::FORBIDDEN, "This request did not come from the store.").into_response();
    }
    let Some(o) = rules::is_order_token(&token).then_some(()).and(repo::order_by_token(&state.db, &token).await) else {
        return Redirect::to(&link("/shop/")).into_response();
    };
    let ip = vuuut_api::brute::client_ip_for(&state, &headers, peer);
    let ok = vuuut_api::brute::check(&state.db, &format!("shop_dl_email:{}", o.email), &LINK_PER_EMAIL).await.is_ok()
        && vuuut_api::brute::check(&state.db, &format!("shop_dl_ip:{ip}"), &LINK_PER_IP).await.is_ok();
    if ok && rules::order_unlocks_downloads(&o.status, &o.financial_status) {
        vuuut_api::ecom::send_download_email(&state, &o).await;
    }
    Redirect::to(&link(&format!("/shop/orders/{}/?sent=1", o.token))).into_response()
}

/// `/shop/downloads/` and `/shop/account/` were the first homes of what is
/// now My products; links to them (in emails already sent) land there.
pub(crate) async fn to_dashboard(Query(q): Query<HashMap<String, String>>) -> Response {
    let mut target = link("/shop/dashboard/");
    let kept: Vec<String> = q
        .iter()
        .filter(|(k, _)| matches!(k.as_str(), "sent" | "error" | "action" | "success"))
        .map(|(k, v)| format!("{k}={}", vuuut_core::social_media::encode(v)))
        .collect();
    if !kept.is_empty() {
        target = format!("{target}?{}", kept.join("&"));
    }
    Redirect::to(&target).into_response()
}

pub(crate) fn dashboard_error(code: &str) -> &'static str {
    match code {
        "limit" => "You have used all the downloads for that purchase.",
        "expired" => "That download has expired.",
        "revoked" => "That download is no longer available.",
        "unpaid" => "That order is not paid yet.",
        _ => "That download is not available.",
    }
}

/// My products. Signed out: a sign-in form, centred. Signed in: everything
/// this member has bought — a summary, a Downloads section with the files
/// (each link served only to them, see [`download_file`]) and every order,
/// shipped or digital, with its state and a link to its page.
pub(crate) async fn dashboard(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let s = settings(&state);
    let path = "/shop/dashboard/";
    if !s.enabled {
        return not_found(&state, path, headers).await;
    }
    let error = q
        .get("error")
        .map(|e| format!(r#"<div class="vs-notice vs-notice-err"><p>{}</p></div>"#, esc(dashboard_error(e))))
        .unwrap_or_default();
    let body = match vuuut_api::members::current_member(&state, &headers).await {
        None => format!(
            r##"<div class="vs-signin-wrap"><div class="vs-signin">
<span class="vs-signin-ic" aria-hidden="true"><svg viewBox="0 0 24 24" width="26" height="26" fill="currentColor"><path d="M18 6h-2c0-2.21-1.79-4-4-4S8 3.79 8 6H6c-1.1 0-2 .9-2 2v12c0 1.1.9 2 2 2h12c1.1 0 2-.9 2-2V8c0-1.1-.9-2-2-2zm-6-2c1.1 0 2 .9 2 2h-4c0-1.1.9-2 2-2zm6 16H6V8h2v2c0 .55.45 1 1 1s1-.45 1-1V8h4v2c0 .55.45 1 1 1s1-.45 1-1V8h2v12z"/></svg></span>
<h1>My products</h1>
<p class="vs-signin-lead">Your orders and downloads live in your member account. Enter the email you bought with and we will send you a sign-in link.</p>
{sent}{error}
<form method="post" action="{action}"><label class="vs-field"><span>Email</span><input type="email" name="email" required maxlength="191" autocomplete="email" placeholder="you@example.com"></label>
<input type="text" name="website_url" value="" tabindex="-1" autocomplete="off" class="vs-hp" aria-hidden="true">
<button class="vs-btn vs-btn-big vs-wide" type="submit">Email me a sign-in link</button></form>
<p class="vs-note">Already a member? <a href="#/portal/signin" data-portal="signin">Sign in</a></p></div></div>"##,
            sent = if q.get("sent").is_some() {
                r#"<div class="vs-notice"><p><b>Check your inbox.</b> If that email has purchases or an account here, a sign-in link is on its way.</p></div>"#
            } else {
                ""
            },
            action = link("/shop/downloads/signin/"),
        ),
        Some(m) => {
            let (orders, _) = repo::browse_orders(
                &state.db,
                &repo::OrderBrowse { email: Some(&m.email), view: "all", limit: 200, ..Default::default() },
            )
            .await;
            let grants = repo::grants_for_email(&state.db, &m.email).await;
            let files =
                repo::files_for(&state.db, &grants.iter().map(|g| g.product_id.clone()).collect::<Vec<_>>()).await;
            let by_id: HashMap<&str, &repo::Order> = orders.iter().map(|o| (o.id.as_str(), o)).collect();
            let now = vuuut_core::dates::now_db();
            let live: Vec<&repo::Order> = orders.iter().filter(|o| !o.is_cancelled()).collect();
            let mut spending = std::collections::BTreeMap::<&str, i64>::new();
            for order in live.iter().filter(|order| order.is_paid()) {
                *spending.entry(&order.currency).or_default() += order.net();
            }
            let spent = if spending.is_empty() {
                rules::format_money(0, &s.currency)
            } else {
                spending
                    .iter()
                    .map(|(currency, amount)| {
                        let formatted = rules::format_money(*amount, currency);
                        if spending.len() == 1 || rules::symbol(currency).is_empty() {
                            formatted
                        } else {
                            format!("{formatted} {currency}")
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" · ")
            };
            let file_count: usize = grants
                .iter()
                .filter(|g| by_id.get(g.order_id.as_str()).is_some_and(|o| !o.is_cancelled()))
                .map(|g| files.get(&g.product_id).map(Vec::len).unwrap_or(0))
                .sum();

            let downloads: String = grants
                .iter()
                .filter_map(|g| by_id.get(g.order_id.as_str()).map(|o| (g, *o)))
                .filter(|(_, o)| !o.is_cancelled())
                .map(|(g, o)| {
                    format!(
                        r#"{}<p class="vs-note vs-dl-order">From <a href="{}">order #{}</a> · {}</p>"#,
                        grant_rows(
                            g,
                            files.get(&g.product_id).map(Vec::as_slice).unwrap_or(&[]),
                            rules::order_unlocks_downloads(&o.status, &o.financial_status),
                            &now
                        ),
                        link(&format!("/shop/orders/{}/", o.token)),
                        o.number,
                        esc(o.created_at.get(..10).unwrap_or(&o.created_at)),
                    )
                })
                .collect();

            let mut order_cards = String::new();
            for o in &orders {
                let items = repo::order_items(&state.db, &o.id).await;
                let m = |c: i64| esc(&rules::format_money(c, &o.currency));
                let state_chip = if o.is_cancelled() {
                    r#"<span class="vs-chip-s vs-chip-off">Cancelled</span>"#.to_string()
                } else {
                    format!(
                        r#"<span class="vs-chip-s{p}">{pl}</span><span class="vs-chip-s{f}">{fl}</span>"#,
                        p = if o.is_paid() { " vs-chip-ok" } else { " vs-chip-wait" },
                        pl = rules::financial_label(&o.financial_status),
                        f = if o.fulfillment_status == "fulfilled" { " vs-chip-ok" } else { "" },
                        fl = if items.iter().all(|i| i.requires_shipping == 0) {
                            if rules::order_unlocks_downloads(&o.status, &o.financial_status) {
                                "Delivered"
                            } else {
                                "Awaiting payment"
                            }
                        } else if o.fulfillment_status == "fulfilled" {
                            "Shipped"
                        } else {
                            "Not shipped yet"
                        },
                    )
                };
                let lines: String = items
                    .iter()
                    .map(|i| {
                        format!(
                            r#"<li><span class="vs-mini-img">{img}</span><span class="vs-mini-t"><b>{t}</b>{v}</span><span class="vs-mini-q">× {q}</span><span class="vs-mini-p">{p}</span></li>"#,
                            img = if i.image.is_empty() { r#"<span class="vs-noimg"></span>"#.to_string() } else { format!(r#"<img src="{}" alt="" loading="lazy">"#, esc(&i.image)) },
                            t = esc(&i.title),
                            v = if i.variant_title.is_empty() || i.variant_title == rules::DEFAULT_VARIANT { String::new() } else { format!("<small>{}</small>", esc(&i.variant_title)) },
                            q = i.quantity,
                            p = m(i.total_cents),
                        )
                    })
                    .collect();
                let track = if !o.tracking_url.is_empty() {
                    format!(
                        r#"<a href="{}" rel="noopener nofollow" target="_blank">Track package</a>"#,
                        esc(&o.tracking_url)
                    )
                } else {
                    String::new()
                };
                order_cards.push_str(&format!(
                    r#"<article class="vs-ocard{cancel}"><header><div><b>Order #{n}</b><span>{d}</span></div><div class="vs-ocard-chips">{state_chip}</div></header>
<ul class="vs-mini">{lines}</ul>
<footer><span>Total <b>{total}</b>{refund}</span><span class="vs-ocard-links">{track}<a href="{href}">View order</a></span></footer></article>"#,
                    cancel = if o.is_cancelled() { " vs-ocard-off" } else { "" },
                    n = o.number,
                    d = esc(o.created_at.get(..10).unwrap_or(&o.created_at)),
                    total = m(o.total_cents),
                    refund = if o.refunded_cents > 0 { format!(" · refunded {}", m(o.refunded_cents)) } else { String::new() },
                    href = link(&format!("/shop/orders/{}/", o.token)),
                ));
            }
            let first_name = m.name.as_deref().and_then(|n| n.split_whitespace().next()).map(str::to_string);
            format!(
                r##"<header class="vs-hero vs-dash-head"><div><h1>My products</h1><p>{hello} Signed in as {email} · <a href="#/portal/account" data-portal="account">Account</a></p></div></header>
{error}
<div class="vs-stats"><div><b>{orders}</b><span>{orders_l}</span></div><div><b>{spent}</b><span>Spent</span></div><div><b>{files}</b><span>{files_l}</span></div></div>
<section class="vs-dash-sec" id="downloads"><h2>Downloads</h2>{downloads}</section>
<section class="vs-dash-sec" id="orders"><h2>Orders</h2>{orders_html}</section>"##,
                hello = first_name.map(|n| format!("Hi {},", esc(&n))).unwrap_or_default(),
                email = esc(&m.email),
                orders = live.len(),
                orders_l = if live.len() == 1 { "Order" } else { "Orders" },
                spent = esc(&spent),
                files = file_count,
                files_l = if file_count == 1 { "File to download" } else { "Files to download" },
                downloads = if downloads.is_empty() {
                    r#"<p class="vs-empty-line">No downloadable products yet. Digital products you buy appear here, ready to download.</p>"#.to_string()
                } else {
                    format!(r#"<div class="vs-downloads">{downloads}</div>"#)
                },
                orders_html = if order_cards.is_empty() {
                    format!(
                        r#"<div class="vs-empty-cart"><p>No orders yet.</p><a class="vs-btn" href="{}">Browse the store</a></div>"#,
                        link(BASE)
                    )
                } else {
                    format!(r#"<div class="vs-ocards">{order_cards}</div>"#)
                },
            )
        }
    };
    let mut res = page(&state, &headers, path, "My products", "", body, None).await;
    res.headers_mut().insert(header::HeaderName::from_static("x-robots-tag"), HeaderValue::from_static("noindex"));
    res
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(crate) struct SigninForm {
    pub(crate) email: String,
    pub(crate) website_url: String,
}

/// Email a sign-in link that opens Downloads. The answer is the same
/// whether or not the address has anything here, so it cannot be used to
/// learn who bought what; mail goes only to an address with purchases or
/// a member account.
pub(crate) async fn downloads_signin(
    State(state): State<AppState>,
    headers: HeaderMap,
    vuuut_api::brute::ClientAddr(peer): vuuut_api::brute::ClientAddr,
    Form(f): Form<SigninForm>,
) -> Response {
    let done = Redirect::to(&link("/shop/dashboard/?sent=1")).into_response();
    if !settings(&state).enabled {
        return StatusCode::NOT_FOUND.into_response();
    }
    if !same_origin(&state, &headers) {
        return (StatusCode::FORBIDDEN, "This request did not come from the store.").into_response();
    }
    let email = f.email.trim().to_lowercase();
    if !f.website_url.is_empty() || !rules::is_email(&email) {
        return done;
    }
    let ip = vuuut_api::brute::client_ip_for(&state, &headers, peer);
    if vuuut_api::brute::check(&state.db, &format!("shop_dl_email:{email}"), &LINK_PER_EMAIL).await.is_err()
        || vuuut_api::brute::check(&state.db, &format!("shop_dl_ip:{ip}"), &LINK_PER_IP).await.is_err()
    {
        return done;
    }
    let has_grants = !repo::grants_for_email(&state.db, &email).await.is_empty();
    let is_member: bool = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM members WHERE lower(email) = ?")
        .bind(&email)
        .fetch_one(&state.db)
        .await
        .unwrap_or(0)
        > 0;
    if has_grants || is_member {
        if let Some(link) =
            vuuut_api::members::magic_link_for(&state, &email, "signin", &public("/shop/dashboard/")).await
        {
            let (bg, to) = (state.clone(), email.clone());
            tokio::spawn(async move {
                if let Err(e) = vuuut_api::members::send_signin_email(&bg, &to, &link).await {
                    tracing::warn!("shop: downloads sign-in email to {to} failed: {}", e.message());
                }
            });
        }
    }
    done
}

/// Stream one file to its owner.
///
/// Every condition is checked on every request: a signed-in member, whose
/// email is the grant's, on a paid and uncancelled order, with the grant
/// unrevoked, unexpired and under its limit, for a file of the granted
/// product. The path comes from the file's row, never from the request.
pub(crate) async fn download_file(
    State(state): State<AppState>,
    headers: HeaderMap,
    vuuut_api::brute::ClientAddr(peer): vuuut_api::brute::ClientAddr,
    Path((grant_id, file_id)): Path<(String, String)>,
) -> Response {
    let fail = |code: &str| Redirect::to(&link(&format!("/shop/dashboard/?error={code}#downloads"))).into_response();
    if !vuuut_core::ids::is_objectid(&grant_id) || !vuuut_core::ids::is_objectid(&file_id) {
        return fail("missing");
    }
    let Some(member) = vuuut_api::members::current_member(&state, &headers).await else {
        // Not signed in: to the page that offers a sign-in link.
        return Redirect::to(&link("/shop/dashboard/")).into_response();
    };
    let Some(g) = repo::find_grant(&state.db, &grant_id).await.filter(|g| g.email.eq_ignore_ascii_case(&member.email))
    else {
        return fail("missing");
    };
    let Some(o) = repo::find_order(&state.db, &g.order_id).await else { return fail("missing") };
    if !rules::order_unlocks_downloads(&o.status, &o.financial_status) {
        return fail("unpaid");
    }
    if let Err(why) = rules::download_allowed(
        g.download_count,
        g.download_limit,
        g.expires_at.as_deref(),
        g.revoked != 0,
        &vuuut_core::dates::now_db(),
    ) {
        return fail(if why.contains("expired") {
            "expired"
        } else if why.contains("used all") {
            "limit"
        } else {
            "revoked"
        });
    }
    let Some(f) = repo::find_file(&state.db, &file_id).await.filter(|f| f.product_id == g.product_id) else {
        return fail("missing");
    };
    let Some(path) = vuuut_api::ecom::stored_path(&state, &f.stored_name) else { return fail("missing") };
    let file = match tokio::fs::File::open(&path).await {
        Ok(file) => file,
        Err(e) => {
            tracing::error!("shop: download {} is missing on disk: {e}", f.id);
            return fail("missing");
        }
    };
    let size = file.metadata().await.map(|m| m.len()).unwrap_or(0);
    let ip = vuuut_api::brute::client_ip_for(&state, &headers, peer);
    let ua = headers.get(header::USER_AGENT).and_then(|v| v.to_str().ok()).unwrap_or("");
    if !repo::record_download(&state.db, &g, &f.id, &member.id, &ip, ua).await {
        return fail("limit");
    }
    use tokio::io::AsyncReadExt;
    let stream = futures::stream::unfold(file, |mut file| async move {
        let mut buf = vec![0u8; 64 * 1024];
        match file.read(&mut buf).await {
            Ok(0) => None,
            Ok(n) => {
                buf.truncate(n);
                Some((Ok::<_, std::io::Error>(axum::body::Bytes::from(buf)), file))
            }
            Err(e) => Some((Err(e), file)),
        }
    });
    let mut res = axum::body::Body::from_stream(stream).into_response();
    let h = res.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static("application/octet-stream"));
    if let Ok(v) = HeaderValue::from_str(&rules::content_disposition(&f.filename)) {
        h.insert(header::CONTENT_DISPOSITION, v);
    }
    h.insert(header::CONTENT_LENGTH, HeaderValue::from(size));
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("private, no-store"));
    h.insert(header::HeaderName::from_static("x-content-type-options"), HeaderValue::from_static("nosniff"));
    h.insert(header::HeaderName::from_static("x-robots-tag"), HeaderValue::from_static("noindex"));
    res
}
