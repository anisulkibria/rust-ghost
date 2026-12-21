//! The cart and checkout.

use super::*;

// ---------------------------------------------------------------------------
// cart
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub(crate) struct Line {
    pub(crate) variant: repo::Variant,
    pub(crate) product: repo::Product,
    pub(crate) qty: i64,
}

/// What a cart costs right now, from the database.
pub(crate) struct Priced {
    pub(crate) lines: Vec<Line>,
    /// Lines that were removed or reduced, said to the buyer.
    pub(crate) notes: Vec<String>,
    pub(crate) subtotal: i64,
    pub(crate) taxable: i64,
    pub(crate) needs_shipping: bool,
    pub(crate) discount: Option<repo::Discount>,
    pub(crate) discount_error: Option<String>,
}

pub(crate) async fn price_cart(state: &AppState, s: &Settings, lines: &[CartLine], code: &str, email: &str) -> Priced {
    let ids: Vec<String> = lines.iter().map(|l| l.variant_id.clone()).collect();
    let vs = repo::variants_by_ids(&state.db, &ids).await;
    let pids: Vec<String> = vs.iter().map(|v| v.product_id.clone()).collect();
    let ps = repo::products_by_ids(&state.db, &pids).await;
    let mut out = Priced {
        lines: Vec::new(),
        notes: Vec::new(),
        subtotal: 0,
        taxable: 0,
        needs_shipping: false,
        discount: None,
        discount_error: None,
    };
    for l in lines {
        let Some(v) = vs.iter().find(|v| v.id == l.variant_id) else {
            out.notes.push("An item in your cart is no longer available and was removed.".into());
            continue;
        };
        let Some(p) = ps.iter().find(|p| p.id == v.product_id && p.is_active()) else {
            out.notes.push("An item in your cart is no longer available and was removed.".into());
            continue;
        };
        let mut qty = l.qty;
        if !v.available(qty) {
            if v.available(1) {
                qty = v.inventory.max(1);
                out.notes.push(format!("Only {} of “{}” left — your cart was updated.", qty, p.title));
            } else {
                out.notes.push(format!("“{}” sold out and was removed.", p.title));
                continue;
            }
        }
        out.subtotal += v.price_cents * qty;
        if p.taxable != 0 {
            out.taxable += v.price_cents * qty;
        }
        if p.requires_shipping != 0 {
            out.needs_shipping = true;
        }
        out.lines.push(Line { variant: v.clone(), product: p.clone(), qty });
    }
    let code = rules::normalise_code(code);
    if !code.is_empty() {
        match repo::discount_by_code(&state.db, &code).await {
            None => out.discount_error = Some("That discount code does not exist.".into()),
            Some(d) => {
                let used_by_buyer = d.once_per_customer != 0
                    && !email.is_empty()
                    && repo::code_used_by(&state.db, &d.code, email).await;
                let view = rules::DiscountView {
                    kind: rules::DiscountKind::from_key(&d.kind),
                    value: d.value,
                    min_subtotal: d.min_subtotal_cents,
                    usage_limit: d.usage_limit,
                    used: d.used_count,
                    active: d.active != 0,
                    starts_at: d.starts_at.as_deref(),
                    ends_at: d.ends_at.as_deref(),
                    used_by_buyer,
                };
                match rules::discount_applies(&view, out.subtotal, &vuuut_core::dates::now_db(), &s.currency) {
                    Ok(()) => out.discount = Some(d),
                    Err(e) => out.discount_error = Some(e),
                }
            }
        }
    }
    out
}

impl Priced {
    fn totals(&self, s: &Settings, shipping: i64) -> rules::Totals {
        let (item_off, ship_off) = self
            .discount
            .as_ref()
            .map(|d| rules::discount_amount(rules::DiscountKind::from_key(&d.kind), d.value, self.subtotal, shipping))
            .unwrap_or((0, 0));
        rules::totals(
            self.subtotal,
            self.taxable,
            item_off,
            shipping,
            ship_off,
            s.tax_rate_bp,
            s.tax_included,
            s.tax_shipping,
        )
    }
    fn as_cart(&self) -> Vec<CartLine> {
        self.lines.iter().map(|l| CartLine { variant_id: l.variant.id.clone(), qty: l.qty }).collect()
    }
}

#[derive(serde::Deserialize)]
pub(crate) struct AddForm {
    #[serde(default)]
    pub(crate) variant_id: String,
    #[serde(default)]
    pub(crate) qty: Option<String>,
    #[serde(default)]
    pub(crate) back: Option<String>,
    /// `1`: add only when the variant is not in the cart yet — one of a
    /// course is all anybody needs.
    #[serde(default)]
    pub(crate) once: Option<String>,
}

pub(crate) async fn cart_add(
    State(state): State<AppState>,
    headers: HeaderMap,
    vuuut_api::brute::ClientAddr(peer): vuuut_api::brute::ClientAddr,
    Form(f): Form<AddForm>,
) -> Response {
    let s = settings(&state);
    if !s.enabled {
        return StatusCode::NOT_FOUND.into_response();
    }
    if !same_origin(&state, &headers) {
        return (StatusCode::FORBIDDEN, "This request did not come from the store.").into_response();
    }
    let qty = f.qty.and_then(|q| q.trim().parse::<i64>().ok()).unwrap_or(1).clamp(1, rules::MAX_LINE_QTY);
    let Some(v) = (vuuut_core::ids::is_objectid(&f.variant_id))
        .then_some(())
        .and(repo::find_variant(&state.db, &f.variant_id).await)
    else {
        return Redirect::to(&link("/shop/cart/")).into_response();
    };
    let Some(p) = repo::find_product(&state.db, &v.product_id).await.ok().flatten().filter(|p| p.is_active()) else {
        return Redirect::to(&link("/shop/cart/")).into_response();
    };
    if !can_be_bought(&state, &s, &p, v.price_cents == 0).await {
        return Redirect::to(&link(&format!("/shop/products/{}/", p.handle))).into_response();
    }
    // Sold through Polar: no cart, no store checkout — straight to Polar.
    if let Some(polar_product) = polar_direct(&state, &p, &v).await {
        if let Some(response) = buy_on_polar(&state, &headers, peer, &s, &p, &v, polar_product).await {
            return response;
        }
    }
    let (token, fresh) = match current_cart(&state, &headers).await {
        Some(c) => (c.id, false),
        None => match repo::create_cart(&state.db).await {
            Ok(t) => (t, true),
            Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        },
    };
    let mut lines = repo::find_cart(&state.db, &token).await.map(|c| c.lines()).unwrap_or_default();
    if !(f.once.as_deref() == Some("1") && lines.iter().any(|l| l.variant_id == v.id)) {
        lines.push(CartLine { variant_id: v.id.clone(), qty });
    }
    let lines = rules::normalise_cart(lines);
    let _ = repo::save_cart_lines(&state.db, &token, &lines).await;
    let to = if f.back.as_deref() == Some("checkout") {
        link("/shop/checkout/")
    } else if f.back.as_deref() == Some("product") {
        link(&format!("/shop/products/{}/?variant={}&added=1", p.handle, v.id))
    } else {
        link("/shop/cart/")
    };
    let mut res = Redirect::to(&to).into_response();
    if fresh {
        res.headers_mut().insert(header::SET_COOKIE, cart_cookie(&state, &token));
    }
    res
}

pub(crate) async fn cart_update(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<Vec<(String, String)>>,
) -> Response {
    if !settings(&state).enabled {
        return StatusCode::NOT_FOUND.into_response();
    }
    if !same_origin(&state, &headers) {
        return (StatusCode::FORBIDDEN, "This request did not come from the store.").into_response();
    }
    let Some(cart) = current_cart(&state, &headers).await else {
        return Redirect::to(&link("/shop/cart/")).into_response();
    };
    let get = |k: &str| f.iter().find(|(x, _)| x == k).map(|(_, v)| v.clone());
    let mut lines = cart.lines();
    if let Some(rm) = get("remove") {
        lines.retain(|l| l.variant_id != rm);
    }
    for l in lines.iter_mut() {
        if let Some(q) = get(&format!("qty_{}", l.variant_id)).and_then(|q| q.trim().parse::<i64>().ok()) {
            l.qty = q.clamp(0, rules::MAX_LINE_QTY);
        }
    }
    // The − / + buttons: `id:-1` or `id:1`, applied after the typed quantity.
    if let Some((vid, delta)) = get("step").as_deref().and_then(|v| v.split_once(':')) {
        let delta: i64 = delta.parse().unwrap_or(0).clamp(-1, 1);
        if let Some(l) = lines.iter_mut().find(|l| l.variant_id == vid) {
            l.qty = (l.qty + delta).clamp(0, rules::MAX_LINE_QTY);
        }
    }
    let lines = rules::normalise_cart(lines);
    let _ = repo::save_cart_lines(&state.db, &cart.id, &lines).await;
    let mut to = link("/shop/cart/");
    if get("remove_code").is_some() {
        let _ = repo::set_cart_discount(&state.db, &cart.id, "").await;
    } else if let Some(code) = get("code").map(|c| rules::normalise_code(&c)).filter(|c| !c.is_empty()) {
        let _ = repo::set_cart_discount(&state.db, &cart.id, &code).await;
    }
    if get("checkout").is_some() {
        to = link("/shop/checkout/");
    } else if let Some(back) = get("back").filter(|b| b == "checkout") {
        to = link(&format!("/shop/{back}/"));
    }
    Redirect::to(&to).into_response()
}

pub(crate) fn line_row(l: &Line, s: &Settings, editable: bool) -> String {
    let img =
        if l.variant.image.is_empty() { l.product.first_image().unwrap_or_default() } else { l.variant.image.clone() };
    format!(
        r#"<div class="vs-line"><a class="vs-line-img" href="{href}">{img}</a>
<div class="vs-line-body"><a href="{href}"><b>{title}</b></a>{variant}<span class="vs-line-unit">{unit}</span></div>
{qty}<span class="vs-line-total">{total}</span></div>"#,
        href = link(&format!("/shop/products/{}/?variant={}", l.product.handle, l.variant.id)),
        img = if img.is_empty() {
            r#"<span class="vs-noimg"></span>"#.to_string()
        } else {
            format!(r#"<img src="{}" alt="" loading="lazy">"#, esc(&img))
        },
        title = esc(&l.product.title),
        variant = if l.variant.title == rules::DEFAULT_VARIANT {
            String::new()
        } else {
            format!(r#"<span class="vs-line-variant">{}</span>"#, esc(&l.variant.title))
        },
        unit = money(l.variant.price_cents, s),
        qty = if editable {
            format!(
                r#"<span class="vs-line-qty"><span class="vs-stepper"><button type="submit" name="step" value="{id}:-1" aria-label="One fewer">−</button><input type="number" name="qty_{id}" value="{q}" min="0" max="{max}" aria-label="Quantity" data-autosubmit><button type="submit" name="step" value="{id}:1" aria-label="One more">+</button></span><button class="vs-remove" type="submit" name="remove" value="{id}">Remove</button></span>"#,
                id = esc(&l.variant.id),
                q = l.qty,
                max = rules::MAX_LINE_QTY
            )
        } else {
            format!(r#"<span class="vs-line-qty">× {}</span>"#, l.qty)
        },
        total = money(l.variant.price_cents * l.qty, s),
    )
}

pub(crate) async fn cart_page(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let s = settings(&state);
    let path = "/shop/cart/";
    if !s.enabled {
        return not_found(&state, path, headers).await;
    }
    let cart = current_cart(&state, &headers).await;
    let lines = cart.as_ref().map(|c| c.lines()).unwrap_or_default();
    let priced = price_cart(
        &state,
        &s,
        &lines,
        cart.as_ref().map(|c| c.discount_code.as_str()).unwrap_or(""),
        cart.as_ref().map(|c| c.email.as_str()).unwrap_or(""),
    )
    .await;
    if let Some(c) = &cart {
        if priced.as_cart() != lines {
            let _ = repo::save_cart_lines(&state.db, &c.id, &priced.as_cart()).await;
        }
    }
    let body = if priced.lines.is_empty() {
        format!(
            r#"<header class="vs-hero"><div><h1>Your cart</h1></div></header>{notes}<div class="vs-empty-cart"><p>Your cart is empty.</p><a class="vs-btn" href="{home}">Continue shopping</a></div>"#,
            notes = notes_html(&priced.notes),
            home = link(BASE)
        )
    } else {
        let t = priced.totals(&s, 0);
        let code = cart.as_ref().map(|c| c.discount_code.clone()).unwrap_or_default();
        format!(
            r#"<header class="vs-hero"><div><h1>Your cart</h1></div></header>{notes}
<form class="vs-cart" method="post" action="{update}">
<div class="vs-lines">{rows}</div>
<aside class="vs-summary">
<div class="vs-code">{code_box}</div>
<dl><dt>Subtotal</dt><dd>{sub}</dd>{disc}</dl>
<p class="vs-note">{ship_note}</p>
<button class="vs-btn vs-btn-big vs-wide" type="submit" name="checkout" value="1">Check out</button>
<noscript><button class="vs-link vs-update" type="submit">Update cart</button></noscript>
<a class="vs-link" href="{home}">Continue shopping</a>
</aside></form>"#,
            notes = notes_html(&priced.notes),
            update = link("/shop/cart/update/"),
            rows = priced.lines.iter().map(|l| line_row(l, &s, true)).collect::<String>(),
            code_box = discount_box(&priced, &code),
            sub = money(t.subtotal, &s),
            disc = if t.discount > 0 {
                format!(r#"<dt>Discount</dt><dd>−{}</dd>"#, money(t.discount, &s))
            } else {
                String::new()
            },
            ship_note = if s.tax_rate_bp > 0 && !s.tax_included {
                "Shipping and taxes calculated at checkout."
            } else {
                "Shipping calculated at checkout."
            },
            home = link(BASE),
        )
    };
    page(&state, &headers, path, "Your cart", "", body, None).await
}

pub(crate) fn notes_html(notes: &[String]) -> String {
    if notes.is_empty() {
        return String::new();
    }
    format!(
        r#"<div class="vs-notice" role="status">{}</div>"#,
        notes.iter().map(|n| format!("<p>{}</p>", esc(n))).collect::<String>()
    )
}

pub(crate) fn discount_box(priced: &Priced, code: &str) -> String {
    match (&priced.discount, &priced.discount_error) {
        (Some(d), _) => format!(
            r#"<p class="vs-code-on"><b>{}</b> applied <button class="vs-link" type="submit" name="remove_code" value="1">Remove</button></p>"#,
            esc(&d.code)
        ),
        (None, err) => format!(
            r#"<label class="vs-code-in"><input name="code" value="{c}" placeholder="Discount code" maxlength="40" aria-label="Discount code"><button class="vs-btn vs-btn-tonal" type="submit">Apply</button></label>{e}"#,
            c = esc(code),
            e = err.as_ref().map(|e| format!(r#"<p class="vs-error">{}</p>"#, esc(e))).unwrap_or_default()
        ),
    }
}

// ---------------------------------------------------------------------------
// checkout
// ---------------------------------------------------------------------------

/// Shipping choices for this cart: the store's rates that fit, or a free
/// standard rate when the store has defined none.
pub(crate) async fn shipping_options(state: &AppState, country: &str, subtotal: i64) -> Vec<(String, String, i64)> {
    let rates = repo::shipping_rates(&state.db).await;
    if rates.is_empty() {
        return vec![("standard".into(), "Standard shipping".into(), 0)];
    }
    rates.into_iter().filter(|r| r.applies(country, subtotal)).map(|r| (r.id, r.name, r.price_cents)).collect()
}

/// Whether `p` can be bought here at all. Free products, shipped products
/// and products sold elsewhere (a purchase link) always can. A paid digital
/// product needs a way to pay that is not cash on delivery — nothing is
/// delivered, so there is no delivery to pay on: Stripe, bank transfer, or
/// Polar/Gumroad linked to this product. Without one the product page shows
/// no buy button and the cart refuses it.
pub(crate) async fn can_be_bought(state: &AppState, settings: &Settings, p: &repo::Product, free: bool) -> bool {
    if free || p.requires_shipping != 0 || !p.purchase_url.is_empty() {
        return true;
    }
    let methods = settings.payment_methods(vuuut_api::ecom::stripe(state).is_some());
    if methods.iter().any(|m| *m != PaymentMethod::Manual) {
        return true;
    }
    let polar = vuuut_api::payments::enabled(state, PaymentMethod::Polar);
    let gumroad = vuuut_api::payments::enabled(state, PaymentMethod::Gumroad);
    if !polar && !gumroad {
        return false;
    }
    let mapping = vuuut_db::repos::payments::mapping(&state.db, &p.id).await.unwrap_or_default();
    (polar && !mapping.polar_product.is_empty()) || (gumroad && !mapping.gumroad_product.is_empty())
}

/// The Polar product a "Buy now" of this variant goes straight to, when
/// Polar is on and sells it: a paid, unshipped product with one price, no
/// options and no external purchase link. Polar sells one product per
/// checkout, so these never enter the cart.
pub(crate) async fn polar_direct(state: &AppState, p: &repo::Product, v: &repo::Variant) -> Option<String> {
    if v.price_cents <= 0
        || p.requires_shipping != 0
        || !p.purchase_url.is_empty()
        || !p.option_list().is_empty()
        || !vuuut_api::payments::enabled(state, PaymentMethod::Polar)
    {
        return None;
    }
    let mapping = vuuut_db::repos::payments::mapping(&state.db, &p.id).await.ok()?;
    (!mapping.polar_product.is_empty()).then_some(mapping.polar_product)
}

/// Place a one-line pending order for `v` and send the buyer to Polar's
/// checkout, which collects the email; the webhook fills it in. A signed-in
/// member's email goes with it. Anything that would make the store's price
/// differ from Polar's (tax, an automatic discount) falls back to the cart:
/// `None`.
async fn buy_on_polar(
    state: &AppState,
    headers: &HeaderMap,
    peer: Option<std::net::IpAddr>,
    s: &Settings,
    p: &repo::Product,
    v: &repo::Variant,
    polar_product: String,
) -> Option<Response> {
    let product_page = link(&format!("/shop/products/{}/", p.handle));
    let ip = vuuut_api::brute::client_ip_for(state, headers, peer);
    if vuuut_api::brute::check(&state.db, &format!("shop_checkout:{ip}"), &CHECKOUT_PER_IP).await.is_err() {
        return Some(Redirect::to(&format!("{product_page}?payment_error=busy")).into_response());
    }
    let email = vuuut_api::members::current_member(state, headers)
        .await
        .map(|m| m.email.trim().to_lowercase())
        .filter(|e| rules::is_email(e))
        .unwrap_or_default();
    let line = CartLine { variant_id: v.id.clone(), qty: 1 };
    let priced = price_cart(state, s, std::slice::from_ref(&line), "", &email).await;
    let totals = priced.totals(s, 0);
    let [priced_line] = priced.lines.as_slice() else { return None };
    if totals.tax != 0 || totals.discount != 0 || totals.total != v.price_cents {
        return None;
    }
    let l = priced_line;
    let new = repo::NewOrder {
        email: email.clone(),
        phone: String::new(),
        first_name: String::new(),
        last_name: String::new(),
        accepts_marketing: false,
        currency: s.currency.clone(),
        lines: vec![repo::NewLine {
            product_id: l.product.id.clone(),
            variant_id: l.variant.id.clone(),
            title: l.product.title.clone(),
            variant_title: l.variant.title.clone(),
            sku: l.variant.sku.clone(),
            image: if l.variant.image.is_empty() {
                l.product.first_image().unwrap_or_default()
            } else {
                l.variant.image.clone()
            },
            unit_cents: l.variant.price_cents,
            quantity: 1,
            requires_shipping: false,
            track: l.variant.tracked(),
            backorder: l.variant.backorder(),
        }],
        totals,
        tax_included: s.tax_included,
        discount_code: String::new(),
        shipping_method: String::new(),
        address: Address::default(),
        payment_method: PaymentMethod::Polar.key().into(),
        provider_product: Some(polar_product),
        financial_status: "pending".into(),
        note: String::new(),
        source: "web".into(),
        cart_id: None,
        actor: if email.is_empty() { "Polar checkout".into() } else { email.clone() },
    };
    let order = match repo::place_order(&state.db, &new).await {
        Ok(order) => order,
        Err(error) => {
            tracing::warn!("could not place a Polar order for {}: {error}", p.handle);
            return Some(Redirect::to(&format!("{product_page}?payment_error=1")).into_response());
        }
    };
    vuuut_api::affiliates::attach_order(state, headers, &order.id, &order.email).await;
    repo::add_event(&state.db, &order.id, "payment", "Sent to Polar to pay.", "").await;
    Some(continue_hosted_payment(state, &order).await)
}

pub(crate) async fn checkout_methods(
    state: &AppState,
    settings: &Settings,
    priced: &Priced,
    totals: rules::Totals,
) -> (Vec<PaymentMethod>, vuuut_db::repos::payments::ProductMapping) {
    use vuuut_api::payments;

    let mut mapping = vuuut_db::repos::payments::ProductMapping::default();
    if totals.total == 0 {
        return (Vec::new(), mapping);
    }
    let mut methods = settings.payment_methods(vuuut_api::ecom::stripe(state).is_some());
    if !priced.needs_shipping {
        // Nothing is delivered, so there is no delivery to pay on.
        methods.retain(|m| *m != PaymentMethod::Manual);
    }
    let [line] = priced.lines.as_slice() else { return (methods, mapping) };
    if priced.needs_shipping
        || line.qty != 1
        || !line.product.option_list().is_empty()
        || totals.tax != 0
        || totals.discount != 0
    {
        return (methods, mapping);
    }
    let polar = payments::enabled(state, PaymentMethod::Polar);
    let gumroad = payments::enabled(state, PaymentMethod::Gumroad);
    if polar || gumroad {
        mapping = vuuut_db::repos::payments::mapping(&state.db, &line.product.id).await.unwrap_or_default();
        if polar && !mapping.polar_product.is_empty() {
            methods.push(PaymentMethod::Polar);
        }
        if gumroad && !mapping.gumroad_product.is_empty() {
            methods.push(PaymentMethod::Gumroad);
        }
    }
    (methods, mapping)
}

pub(crate) async fn checkout_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    checkout_view(&state, &headers, &q, &HashMap::new(), &[]).await
}

pub(crate) async fn checkout_view(
    state: &AppState,
    headers: &HeaderMap,
    q: &HashMap<String, String>,
    form: &HashMap<String, String>,
    errors: &[String],
) -> Response {
    let s = settings(state);
    let path = "/shop/checkout/";
    if !s.enabled {
        return not_found(state, path, headers.clone()).await;
    }
    let Some(cart) = current_cart(state, headers).await else {
        return Redirect::to(&link("/shop/cart/")).into_response();
    };
    let member = vuuut_api::members::current_member(state, headers).await;
    let customer = match (&member, form.get("email")) {
        (Some(m), None) => repo::customer_by_email(&state.db, &m.email).await,
        _ => None,
    };
    let saved = customer.as_ref().map(|c| c.address()).unwrap_or_default();
    let val = |k: &str| -> String {
        if let Some(v) = form.get(k) {
            return v.clone();
        }
        match k {
            "email" => {
                member.as_ref().map(|m| m.email.clone()).filter(|e| !e.is_empty()).unwrap_or_else(|| cart.email.clone())
            }
            "first_name" => saved.first_name.clone(),
            "last_name" => saved.last_name.clone(),
            "company" => saved.company.clone(),
            "line1" => saved.line1.clone(),
            "line2" => saved.line2.clone(),
            "city" => saved.city.clone(),
            "region" => saved.region.clone(),
            "postal" => saved.postal.clone(),
            "country" => {
                if saved.country.is_empty() || !s.ships_to(&saved.country) {
                    s.countries.first().cloned().unwrap_or_default()
                } else {
                    saved.country.clone()
                }
            }
            "phone" => saved.phone.clone(),
            _ => String::new(),
        }
    };
    let priced = price_cart(state, &s, &cart.lines(), &cart.discount_code, &val("email")).await;
    if priced.lines.is_empty() {
        return Redirect::to(&link("/shop/cart/")).into_response();
    }
    let country = val("country");
    let options = shipping_options(state, &country, priced.subtotal).await;
    // Unless the buyer chose, offer the cheapest rate that fits.
    let chosen_rate = form
        .get("shipping")
        .cloned()
        .filter(|r| options.iter().any(|o| &o.0 == r))
        .or_else(|| options.iter().min_by_key(|o| o.2).map(|o| o.0.clone()));
    let ship_cost = if priced.needs_shipping {
        options.iter().find(|o| Some(&o.0) == chosen_rate.as_ref()).map(|o| o.2).unwrap_or(0)
    } else {
        0
    };
    let t = priced.totals(&s, ship_cost);
    let free_order = t.total == 0;
    let (methods, _) = checkout_methods(state, &s, &priced, t).await;
    let chosen_pay = form
        .get("payment")
        .and_then(|p| PaymentMethod::from_key(p))
        .filter(|p| methods.contains(p))
        .or(methods.first().copied());

    let field = |name: &str, label: &str, kind: &str, req: bool, auto: &str| {
        format!(
            r#"<label class="vs-field"><span>{label}{star}</span><input type="{kind}" name="{name}" value="{v}" autocomplete="{auto}"{req} maxlength="120"></label>"#,
            v = esc(&val(name)),
            star = if req { "" } else { " <i>(optional)</i>" },
            req = if req { " required" } else { "" },
        )
    };
    let country_opts: String = {
        let mut list: Vec<(&str, &str)> = if s.countries.is_empty() {
            rules::COUNTRIES.to_vec()
        } else {
            s.countries.iter().map(|code| (code.as_str(), rules::country_name(code))).collect()
        };
        list.sort_by(|a, b| a.1.cmp(b.1));
        std::iter::once(r#"<option value="">Choose…</option>"#.to_string())
            .chain(list.iter().map(|(c, n)| {
                format!(
                    r#"<option value="{c}"{sel}>{n}</option>"#,
                    sel = if *c == country { " selected" } else { "" },
                    n = esc(n)
                )
            }))
            .collect()
    };
    let shipping_html = if priced.needs_shipping {
        let opts: String = if options.is_empty() {
            r#"<p class="vs-error">We do not ship to that country yet.</p>"#.to_string()
        } else {
            options
                .iter()
                .map(|(id, name, price)| {
                    format!(
                        r#"<label class="vs-radio"><input type="radio" name="shipping" value="{id}"{c} data-reprice><span>{name}</span><b>{p}</b></label>"#,
                        id = esc(id),
                        c = if Some(id) == chosen_rate.as_ref() { " checked" } else { "" },
                        name = esc(name),
                        p = if *price == 0 { "Free".to_string() } else { money(*price, &s) },
                    )
                })
                .collect()
        };
        format!(
            r#"<section class="vs-step"><h2>Delivery</h2>
<label class="vs-field"><span>Country</span><select name="country" required data-reprice>{country_opts}</select></label>
<div class="vs-two">{fname}{lname}</div>{company}{line1}{line2}
<div class="vs-three">{city}{region}{postal}</div>{phone}</section>
<section class="vs-step"><h2>Shipping method</h2>{opts}</section>"#,
            fname = field("first_name", "First name", "text", false, "given-name"),
            lname = field("last_name", "Last name", "text", true, "family-name"),
            company = field("company", "Company", "text", false, "organization"),
            line1 = field("line1", "Address", "text", true, "address-line1"),
            line2 = field("line2", "Apartment, suite, etc.", "text", false, "address-line2"),
            city = field("city", "City", "text", true, "address-level2"),
            region = field("region", "State / region", "text", false, "address-level1"),
            postal = field("postal", "Postal code", "text", false, "postal-code"),
            phone = field("phone", "Phone", "tel", s.require_phone, "tel"),
        )
    } else {
        String::new()
    };
    let pay_html = if free_order {
        r#"<p class="vs-note">Nothing to pay. Your order is confirmed as soon as you place it.</p>"#.to_string()
    } else if methods.is_empty() && !priced.needs_shipping && s.pay_manual {
        r#"<p class="vs-error">Cash on delivery is not available for digital goods, and this store takes no other payment right now.</p>"#.to_string()
    } else if methods.is_empty() {
        r#"<p class="vs-error">This store is not taking payments right now.</p>"#.to_string()
    } else {
        methods
            .iter()
            .map(|m| {
                let detail = match m {
                    PaymentMethod::Stripe => "You will be taken to Stripe's secure page to pay by card.".to_string(),
                    PaymentMethod::Polar | PaymentMethod::Gumroad => format!("Complete your payment on {}. The provider may collect applicable tax.", m.label()),
                    PaymentMethod::Bank => "Pay by bank transfer — the details are shown after you order.".to_string(),
                    PaymentMethod::Manual => "Pay when your order arrives.".to_string(),
                };
                format!(
                    r#"<label class="vs-radio vs-radio-tall"><input type="radio" name="payment" value="{k}"{c}><span>{l}<small>{d}</small></span></label>"#,
                    k = m.key(),
                    c = if Some(*m) == chosen_pay { " checked" } else { "" },
                    l = esc(m.label()),
                    d = esc(&detail)
                )
            })
            .collect()
    };
    let err_html = if errors.is_empty() {
        String::new()
    } else {
        format!(
            r#"<div class="vs-notice vs-notice-err" role="alert">{}</div>"#,
            errors.iter().map(|e| format!("<p>{}</p>", esc(e))).collect::<String>()
        )
    };
    let summary = format!(
        r#"<aside class="vs-summary vs-summary-sticky"><h2>Order summary</h2><div class="vs-lines vs-lines-small">{rows}</div>
<form method="post" action="{update}" class="vs-code"><input type="hidden" name="back" value="checkout">{code_box}</form>
<dl><dt>Subtotal</dt><dd>{sub}</dd>{disc}{ship}{tax}<dt class="vs-total">Total</dt><dd class="vs-total">{total} <small>{cur}</small></dd></dl></aside>"#,
        rows = priced.lines.iter().map(|l| line_row(l, &s, false)).collect::<String>(),
        update = link("/shop/cart/update/"),
        code_box = discount_box(&priced, &cart.discount_code),
        sub = money(t.subtotal, &s),
        disc = if t.discount > 0 {
            format!(
                r#"<dt>Discount{}</dt><dd>−{}</dd>"#,
                priced
                    .discount
                    .as_ref()
                    .map(|d| format!(" <span class=\"vs-pillcode\">{}</span>", esc(&d.code)))
                    .unwrap_or_default(),
                money(t.discount, &s)
            )
        } else {
            String::new()
        },
        ship = if priced.needs_shipping {
            format!(
                r#"<dt>Shipping</dt><dd>{}</dd>"#,
                if t.shipping == 0 { "Free".to_string() } else { money(t.shipping, &s) }
            )
        } else {
            String::new()
        },
        tax = if s.tax_rate_bp > 0 {
            format!(r#"<dt>{}</dt><dd>{}</dd>"#, if s.tax_included { "Includes tax" } else { "Tax" }, money(t.tax, &s))
        } else {
            String::new()
        },
        total = money(t.total, &s),
        cur = esc(&s.currency),
    );
    let body = format!(
        r#"<header class="vs-hero"><div><h1>Checkout</h1></div></header>{notes}{err_html}
<div class="vs-checkout">
<form class="vs-checkout-form" method="post" action="{action}" id="vs-checkout">
<section class="vs-step"><h2>Contact</h2>{signed}{digital_note}
<label class="vs-field"><span>Email</span><input type="email" name="email" value="{email}" required autocomplete="email" maxlength="191"></label>
<label class="vs-check"><input type="checkbox" name="marketing" value="1"{mk}> Email me with news and offers</label></section>
{shipping_html}
<section class="vs-step"><h2>Payment</h2>{pay_html}</section>
<section class="vs-step"><label class="vs-field"><span>Order note <i>(optional)</i></span><textarea name="note" rows="2" maxlength="1000">{note}</textarea></label></section>
<input type="text" name="website_url" value="" tabindex="-1" autocomplete="off" class="vs-hp" aria-hidden="true">
<button class="vs-btn vs-btn-big vs-wide" type="submit" name="place" value="1"{dis}>{place}</button>
{reprice}
<p class="vs-secure"><svg viewBox="0 0 24 24" width="14" height="14" fill="currentColor" aria-hidden="true"><path d="M18 8h-1V6c0-2.76-2.24-5-5-5S7 3.24 7 6v2H6c-1.1 0-2 .9-2 2v10c0 1.1.9 2 2 2h12c1.1 0 2-.9 2-2V10c0-1.1-.9-2-2-2zM9 6c0-1.66 1.34-3 3-3s3 1.34 3 3v2H9V6z"/></svg> Your details are only used for this order.</p>
{policies}
</form>
{summary}</div>"#,
        notes = notes_html(&priced.notes),
        action = link(path),
        signed = match &member {
            Some(m) => format!(
                r#"<p class="vs-note">Signed in as {}. <a href="{}">My products</a></p>"#,
                esc(&m.email),
                link("/shop/dashboard/")
            ),
            None => String::new(),
        },
        email = esc(&val("email")),
        digital_note = if repo::digital_ids(
            &state.db,
            &priced.lines.iter().map(|l| l.product.id.clone()).collect::<Vec<_>>()
        )
        .await
        .is_empty()
        {
            String::new()
        } else {
            r#"<p class="vs-note">Your downloads are kept in a member account for this email. We create it if you do not have one, and email you a link that signs you in.</p>"#.to_string()
        },
        mk = if form.get("marketing").is_some() { " checked" } else { "" },
        note = esc(&val("note")),
        dis = if (methods.is_empty() && !free_order) || (priced.needs_shipping && options.is_empty()) {
            " disabled"
        } else {
            ""
        },
        place = if free_order {
            "Get my download".to_string()
        } else if matches!(chosen_pay, Some(PaymentMethod::Stripe | PaymentMethod::Polar | PaymentMethod::Gumroad)) {
            format!("Pay {}", money(t.total, &s))
        } else {
            format!("Place order · {}", money(t.total, &s))
        },
        policies = policy_links(&s),
        reprice = if priced.needs_shipping {
            r#"<noscript><button class="vs-link" type="submit" name="reprice" value="1" formnovalidate>Update shipping and totals</button></noscript>"#
        } else {
            ""
        },
    );
    let _ = q;
    page(state, headers, path, "Checkout", "", body, None).await
}

pub(crate) async fn checkout_submit(
    State(state): State<AppState>,
    headers: HeaderMap,
    vuuut_api::brute::ClientAddr(peer): vuuut_api::brute::ClientAddr,
    Form(f): Form<Vec<(String, String)>>,
) -> Response {
    let s = settings(&state);
    if !s.enabled {
        return StatusCode::NOT_FOUND.into_response();
    }
    if !same_origin(&state, &headers) {
        return (StatusCode::FORBIDDEN, "This request did not come from the store.").into_response();
    }
    let form: HashMap<String, String> = f.into_iter().collect();
    let get = |k: &str| form.get(k).cloned().unwrap_or_default();
    let Some(cart) = current_cart(&state, &headers).await else {
        return Redirect::to(&link("/shop/cart/")).into_response();
    };
    let email = get("email").trim().to_lowercase();
    if rules::is_email(&email) && email != cart.email {
        let _ = repo::set_cart_email(&state.db, &cart.id, &email).await;
    }
    // "Update totals" just redraws with what was typed.
    if form.contains_key("reprice") || !form.contains_key("place") {
        return checkout_view(&state, &headers, &HashMap::new(), &form, &[]).await;
    }
    if !get("website_url").is_empty() {
        return Redirect::to(&link("/shop/cart/")).into_response();
    }
    let ip = vuuut_api::brute::client_ip_for(&state, &headers, peer);
    if vuuut_api::brute::check(&state.db, &format!("shop_checkout:{ip}"), &CHECKOUT_PER_IP).await.is_err() {
        return checkout_view(
            &state,
            &headers,
            &HashMap::new(),
            &form,
            &["Too many attempts from your connection. Please wait a little and try again.".into()],
        )
        .await;
    }

    let mut errors: Vec<String> = Vec::new();
    if !rules::is_email(&email) {
        errors.push("Enter a valid email address.".into());
    }
    let priced = price_cart(&state, &s, &cart.lines(), &cart.discount_code, &email).await;
    if priced.lines.is_empty() {
        return Redirect::to(&link("/shop/cart/")).into_response();
    }
    if !priced.notes.is_empty() {
        let _ = repo::save_cart_lines(&state.db, &cart.id, &priced.as_cart()).await;
        errors.extend(priced.notes.iter().cloned());
    }
    let address = Address::from_form(|k| form.get(k).cloned());
    let mut ship_name = String::new();
    let mut ship_cost = 0;
    if priced.needs_shipping {
        let missing = address.missing(s.require_phone);
        if !missing.is_empty() {
            errors.push(format!("Fill in your {}.", missing.join(", ")));
        }
        if !address.country.is_empty() && !s.ships_to(&address.country) {
            errors.push("We do not ship to that country.".into());
        }
        let options = shipping_options(&state, &address.country, priced.subtotal).await;
        match options.iter().find(|o| o.0 == get("shipping")).or(if options.len() == 1 {
            options.first()
        } else {
            None
        }) {
            Some((_, name, price)) => {
                ship_name = name.clone();
                ship_cost = *price;
            }
            None => errors.push("Choose a shipping method.".into()),
        }
    }
    let totals = priced.totals(&s, ship_cost);
    let free_order = totals.total == 0;
    let (methods, mapping) = checkout_methods(&state, &s, &priced, totals).await;
    let choice = get("payment");
    let method = if choice.is_empty() && methods.len() == 1 {
        methods.first().copied()
    } else {
        PaymentMethod::from_key(&choice).filter(|method| methods.contains(method))
    };
    if method.is_none() && !free_order {
        errors.push("Choose how to pay.".into());
        return checkout_view(&state, &headers, &HashMap::new(), &form, &errors).await;
    }
    if priced.discount_error.is_some() && !cart.discount_code.is_empty() {
        // A code that stopped applying is dropped, and said, not charged wrongly.
        let _ = repo::set_cart_discount(&state.db, &cart.id, "").await;
        errors.push(priced.discount_error.clone().unwrap_or_default());
    }
    if !errors.is_empty() {
        return checkout_view(&state, &headers, &HashMap::new(), &form, &errors).await;
    }
    let provider_product = match method {
        Some(PaymentMethod::Polar) => Some(mapping.polar_product),
        Some(PaymentMethod::Gumroad) => Some(mapping.gumroad_product),
        _ => None,
    };
    let new = repo::NewOrder {
        email: email.clone(),
        phone: address.phone.clone(),
        first_name: address.first_name.clone(),
        last_name: address.last_name.clone(),
        accepts_marketing: form.contains_key("marketing"),
        currency: s.currency.clone(),
        lines: priced
            .lines
            .iter()
            .map(|l| repo::NewLine {
                product_id: l.product.id.clone(),
                variant_id: l.variant.id.clone(),
                title: l.product.title.clone(),
                variant_title: l.variant.title.clone(),
                sku: l.variant.sku.clone(),
                image: if l.variant.image.is_empty() {
                    l.product.first_image().unwrap_or_default()
                } else {
                    l.variant.image.clone()
                },
                unit_cents: l.variant.price_cents,
                quantity: l.qty,
                requires_shipping: l.product.requires_shipping != 0,
                track: l.variant.tracked(),
                backorder: l.variant.backorder(),
            })
            .collect(),
        totals,
        tax_included: s.tax_included,
        discount_code: priced.discount.as_ref().map(|d| d.code.clone()).unwrap_or_default(),
        shipping_method: ship_name,
        address: if priced.needs_shipping { address } else { Address::default() },
        payment_method: if free_order { "free".into() } else { method.map(|m| m.key()).unwrap_or("manual").into() },
        provider_product,
        financial_status: if totals.total == 0 { "paid".into() } else { "pending".into() },
        note: rules::clean_multiline(&get("note"), 1000),
        source: "web".into(),
        cart_id: Some(cart.id.clone()),
        actor: email.clone(),
    };
    let order = match repo::place_order(&state.db, &new).await {
        Ok(o) => o,
        Err(e) => return checkout_view(&state, &headers, &HashMap::new(), &form, &[e.to_string()]).await,
    };
    // Tools → Affiliates: remember who referred it, until it is paid.
    vuuut_api::affiliates::attach_order(&state, &headers, &order.id, &order.email).await;
    if matches!(method, Some(PaymentMethod::Polar | PaymentMethod::Gumroad)) {
        return continue_hosted_payment(&state, &order).await;
    }
    if method == Some(PaymentMethod::Stripe) && order.total_cents > 0 {
        if let Some(cfg) = vuuut_api::ecom::stripe(&state) {
            let site = state.site_url();
            let back = |p: &str| vuuut_core::url::absolute(&site, &link(p));
            let success =
                format!("{}?order={}&session_id={{CHECKOUT_SESSION_ID}}", back("/shop/checkout/paid/"), order.token);
            let cancel = back(&format!("/shop/orders/{}/", order.token));
            let site_title = state.settings.get_str("title").unwrap_or_default();
            let label = format!("{} — order #{}", s.name(&site_title), order.number);
            match vuuut_api::ecom::start_card_payment(&cfg, &order, &label, &success, &cancel).await {
                Ok((session, url)) => {
                    let _ = repo::set_payment_ref(&state.db, &order.id, &session).await;
                    repo::add_event(&state.db, &order.id, "payment", "Sent to Stripe to pay by card.", "").await;
                    return Redirect::to(&url).into_response();
                }
                Err(e) => {
                    repo::add_event(
                        &state.db,
                        &order.id,
                        "payment",
                        &format!("Stripe could not start a payment: {e}"),
                        "",
                    )
                    .await;
                }
            }
        }
    }
    vuuut_api::ecom::receipt(&state, &order).await;
    vuuut_api::ecom::notify_staff(&state, &order).await;
    if order.is_paid() {
        // Free: the files unlock now.
        vuuut_api::ecom::on_paid(&state, &order).await;
    }
    Redirect::to(&link(&format!("/shop/orders/{}/?placed=1", order.token))).into_response()
}

pub(crate) const CHECKOUT_PER_IP: vuuut_api::brute::Budget =
    vuuut_api::brute::Budget { free_retries: 20, min_wait: 60_000, max_wait: 3_600_000, lifetime: 3600 };

pub(crate) async fn stripe_return(State(state): State<AppState>, Query(q): Query<HashMap<String, String>>) -> Response {
    let token = q.get("order").cloned().unwrap_or_default();
    let session = q.get("session_id").cloned().unwrap_or_default();
    if !rules::is_order_token(&token) {
        return Redirect::to(&link("/shop/")).into_response();
    }
    let Some(order) = repo::order_by_token(&state.db, &token).await else {
        return Redirect::to(&link("/shop/")).into_response();
    };
    let to = link(&format!("/shop/orders/{}/?placed=1", order.token));
    if order.is_paid() {
        return Redirect::to(&to).into_response();
    }
    let Some(cfg) = vuuut_api::ecom::stripe(&state) else { return Redirect::to(&to).into_response() };
    // Believe Stripe, not the address bar: the session must be the one this
    // order started, name this order, and be paid in full.
    if session != order.payment_ref {
        return Redirect::to(&to).into_response();
    }
    if let Some(reference) = vuuut_api::ecom::card_payment_settled(&cfg, &order, &session).await {
        if repo::mark_paid(&state.db, &order.id, &reference).await.is_ok() {
            repo::add_event(
                &state.db,
                &order.id,
                "paid",
                &format!("Paid {} by card through Stripe.", rules::format_money(order.total_cents, &order.currency)),
                "",
            )
            .await;
            if let Some(o) = repo::find_order(&state.db, &order.id).await {
                vuuut_api::ecom::receipt(&state, &o).await;
                vuuut_api::ecom::notify_staff(&state, &o).await;
                vuuut_api::ecom::on_paid(&state, &o).await;
            }
        }
    }
    Redirect::to(&to).into_response()
}
