//! "Load sample programme": four made-up affiliates (three active, one
//! applying), a month of visits, referrals of every kind and status, one
//! payout, two creatives and five cloaked links with clicks — so every
//! screen and the portal can be seen working. Every address is at
//! `example.com`, every member is new, and nobody is emailed.

use super::*;

/// What the loader made.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Loaded {
    pub affiliates: usize,
    pub links: usize,
}

/// name, email, code, status, website, promotion, own rate (percent; 0 = programme's).
const PEOPLE: &[(&str, &str, &str, &str, &str, &str, i64)] = &[
    (
        "Maya Patel",
        "maya@example.com",
        "maya",
        "active",
        "https://mayamakes.example.com",
        "A craft blog with 40k monthly readers and a weekly newsletter.",
        25,
    ),
    (
        "Leo Grant",
        "leo@example.com",
        "leo",
        "active",
        "https://youtube.example.com/@leogrant",
        "Gear reviews on YouTube (120k subscribers).",
        0,
    ),
    (
        "Sofia Reyes",
        "sofia@example.com",
        "sofia",
        "active",
        "https://sofiawrites.example.com",
        "Newsletter for small business owners.",
        0,
    ),
    (
        "Arjun Mehta",
        "arjun@example.com",
        "arjun",
        "pending",
        "https://arjun.example.com",
        "Instagram account about home offices, 18k followers.",
        0,
    ),
];

/// slug, title, destination, category, clicks over the month.
const LINKS: &[(&str, &str, &str, &str, i64)] = &[
    ("camera", "Fujifilm X100VI", "https://www.amazon.example.com/dp/B0CQ123?tag=vuuut-20", "Gear", 184),
    ("hosting", "Recommended web hosting", "https://partners.hosting.example.com/?aff=4821", "Software", 97),
    ("desk", "Standing desk I use", "https://shop.desks.example.com/products/oak-standing-desk?ref=vuuut", "Gear", 61),
    ("newsletter-tool", "Newsletter platform", "https://get.mail.example.com/vuuut", "Software", 38),
    ("course", "Photography course", "https://learn.example.com/photo-101?affiliate=vuuut", "Learning", 12),
];

pub(crate) async fn sample_load(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    match seed_sample_affiliates(&state.db, &state.settings).await {
        Ok(Loaded { affiliates: 0, .. }) => flash_to(BASE, "ok", "The sample programme is already here."),
        Ok(l) => flash_to(
            BASE,
            "ok",
            &format!(
                "Loaded a sample programme: {} affiliates and {} cloaked links, and switched it on.",
                l.affiliates, l.links
            ),
        ),
        Err(e) => {
            tracing::error!("affiliates: loading the sample failed: {}", e.message());
            flash_to(BASE, "error", "The sample could not be loaded.")
        }
    }
}

async fn member(db: &vuuut_db::Db, email: &str, name: &str) -> vuuut_core::Result<String> {
    if let Some(id) = sqlx::query_scalar::<_, String>("SELECT id FROM members WHERE email = ?")
        .bind(email)
        .fetch_optional(db)
        .await
        .ok()
        .flatten()
    {
        return Ok(id);
    }
    let id = vuuut_core::ids::new_id();
    let now = vuuut_core::dates::now_db();
    sqlx::query("INSERT INTO members (id, uuid, transient_id, email, name, status, created_at, updated_at) VALUES (?, ?, ?, ?, ?, 'free', ?, ?)")
        .bind(&id)
        .bind(vuuut_core::ids::uuid_v4())
        .bind(vuuut_core::ids::uuid_v4())
        .bind(email)
        .bind(name)
        .bind(&now)
        .bind(&now)
        .execute(db)
        .await
        .map_err(|e| vuuut_core::VuuutError::Db(e.to_string()))?;
    Ok(id)
}

fn days_ago(n: i64, hour: i64) -> String {
    vuuut_core::dates::to_db_string(&(chrono::Utc::now() - chrono::Duration::days(n) - chrono::Duration::hours(hour)))
}

/// `vuuut seed-affiliates` and the Overview button: the sample, once.
pub async fn seed_sample_affiliates(
    db: &vuuut_db::Db,
    settings: &vuuut_db::SettingsCache,
) -> vuuut_core::Result<Loaded> {
    if repo::by_code(db, "maya").await.is_some() {
        return Ok(Loaded::default());
    }
    let s = Settings::read(|k| settings.get_str(k));
    let currency = s.currency.clone();
    let err = |e: sqlx::Error| vuuut_core::VuuutError::Db(e.to_string());
    let mut ids = Vec::new();
    for (i, (name, email, code, status, web, promo, own)) in PEOPLE.iter().enumerate() {
        let member_id = member(db, email, name).await?;
        let id = repo::insert(
            db,
            &member_id,
            &rules::AffiliateInput {
                name: name.to_string(),
                email: email.to_string(),
                code: code.to_string(),
                status: status.to_string(),
                rate: (*own > 0).then_some(rules::Rate { kind: rules::RateType::Percentage, value: own * 100 }),
                payment_email: email.to_string(),
                website: web.to_string(),
                promotion: promo.to_string(),
                notes: String::new(),
            },
        )
        .await?;
        // Joined over the last couple of months.
        sqlx::query("UPDATE affiliates SET created_at = ? WHERE id = ?")
            .bind(days_ago(60 - i as i64 * 15, 0))
            .bind(&id)
            .execute(db)
            .await
            .map_err(err)?;
        ids.push(id);
    }
    // A month of visits: the busier affiliates more, with a weekly rhythm.
    let pages = ["/", "/shop/", "/shop/linen-tote-bag/", "/blog/how-we-make-it/", "/pricing/", "/shop/ceramic-mug/"];
    let referrers = [
        "https://mayamakes.example.com/best-tools",
        "https://www.youtube.com/",
        "https://sofiawrites.example.com/issue-42",
        "",
        "https://t.co/",
    ];
    let mut visit_ids: Vec<Vec<String>> = vec![Vec::new(); 3];
    for day in 0..30i64 {
        for (a, weight) in [(0usize, 9i64), (1, 6), (2, 3)] {
            let n = (weight + (day * 7 + a as i64 * 3) % 5 - if day % 7 == 5 { 3 } else { 0 }).max(0);
            for k in 0..n {
                let id = vuuut_core::ids::new_id();
                sqlx::query("INSERT INTO affiliate_visits (id, affiliate_id, url, referrer, campaign, ip_hash, referral_id, created_at) VALUES (?,?,?,?,?,?,NULL,?)")
                    .bind(&id)
                    .bind(&ids[a])
                    .bind(pages[((day + k) as usize + a) % pages.len()])
                    .bind(referrers[(a + k as usize) % referrers.len()])
                    .bind(if a == 2 && k == 0 { "newsletter" } else { "" })
                    .bind(format!("{:032x}", (day * 100 + k) as u128 * 7919 + a as u128))
                    .bind(days_ago(day, k % 20))
                    .execute(db)
                    .await
                    .map_err(err)?;
                visit_ids[a].push(id);
            }
        }
    }
    // Referrals: sales, signups and a subscription, in every status.
    let refs: &[(usize, &str, &str, i64, &str, i64)] = &[
        (0, "sale", "Order #1042 — linen tote and mug", 8_600, "paid", 40),
        (0, "sale", "Order #1051 — ceramic set", 12_400, "paid", 33),
        (0, "sale", "Order #1063 — linen tote bag", 4_800, "unpaid", 19),
        (0, "signup", "New member signup", 0, "unpaid", 15),
        (0, "sale", "Order #1077 — gift box", 15_900, "unpaid", 8),
        (0, "sale", "Order #1084 — ceramic mug", 2_600, "pending", 2),
        (1, "sale", "Order #1049 — studio lamp", 18_900, "paid", 35),
        (1, "subscription", "Member payment — $8.00", 800, "unpaid", 12),
        (1, "sale", "Order #1070 — tote and print", 7_300, "unpaid", 10),
        (1, "sale", "Order #1086 — gift card", 5_000, "pending", 1),
        (2, "sale", "Order #1059 — notebook set", 3_900, "unpaid", 21),
        (2, "sale", "Order #1066 — refunded", 6_200, "rejected", 16),
        (2, "signup", "New member signup", 0, "pending", 3),
    ];
    let mut paid_by: std::collections::HashMap<usize, Vec<String>> = std::collections::HashMap::new();
    for (n, (a, kind, desc, amount, status, ago)) in refs.iter().enumerate() {
        let rate = if *a == 0 { rules::Rate { kind: rules::RateType::Percentage, value: 2500 } } else { s.rate };
        let commission = if *kind == "signup" { 500 } else { rules::commission(*amount, rate) };
        let visit = visit_ids[*a].get(n * 3).cloned();
        let id = repo::insert_referral(
            db,
            &repo::NewReferral {
                affiliate_id: &ids[*a],
                visit_id: visit.as_deref(),
                kind,
                reference: &format!("sample-{n}"),
                description: desc,
                amount_cents: *amount,
                commission_cents: commission,
                currency: &currency,
                status: if *status == "paid" { "unpaid" } else { status },
            },
        )
        .await?
        .unwrap_or_default();
        sqlx::query("UPDATE affiliate_referrals SET created_at = ? WHERE id = ?")
            .bind(days_ago(*ago, 3))
            .bind(&id)
            .execute(db)
            .await
            .map_err(err)?;
        if *status == "paid" {
            paid_by.entry(*a).or_default().push(id);
        }
    }
    // One payout covering the "paid" ones. Hold the rest back first so the
    // payout takes only those.
    for (a, paid) in &paid_by {
        sqlx::query("UPDATE affiliate_referrals SET status = 'pending' WHERE affiliate_id = ? AND status = 'unpaid' AND id NOT IN (?, ?)")
            .bind(&ids[*a]).bind(paid.first().cloned().unwrap_or_default()).bind(paid.get(1).cloned().unwrap_or_default())
            .execute(db).await.map_err(err)?;
        let payout =
            repo::create_payout(db, &ids[*a], "paypal", "PAYPAL-SAMPLE", "October commissions", &currency).await?;
        if let Some(p) = payout {
            sqlx::query("UPDATE affiliate_payouts SET created_at = ? WHERE id = ?")
                .bind(days_ago(14, 0))
                .bind(&p)
                .execute(db)
                .await
                .map_err(err)?;
        }
        // Put back what was held.
        for (n, (ra, _, _, _, status, _)) in refs.iter().enumerate() {
            if ra == a && *status == "unpaid" {
                sqlx::query("UPDATE affiliate_referrals SET status = 'unpaid' WHERE reference = ?")
                    .bind(format!("sample-{n}"))
                    .execute(db)
                    .await
                    .map_err(err)?;
            }
        }
    }
    // Creatives.
    repo::save_creative(
        db,
        None,
        &rules::CreativeInput {
            name: "Shop banner 728×90".into(),
            kind: "image".into(),
            image: "https://images.unsplash.com/photo-1441986300917-64674bd600d8?w=728&h=90&fit=crop&q=80".into(),
            text: String::new(),
            url: "/shop/".into(),
            status: "active".into(),
        },
    )
    .await?;
    repo::save_creative(
        db,
        None,
        &rules::CreativeInput {
            name: "Square 300×300".into(),
            kind: "image".into(),
            image: "https://images.unsplash.com/photo-1523275335684-37898b6baf30?w=300&h=300&fit=crop&q=80".into(),
            text: String::new(),
            url: "/".into(),
            status: "active".into(),
        },
    )
    .await?;
    repo::save_creative(
        db,
        None,
        &rules::CreativeInput {
            name: "Text link".into(),
            kind: "text".into(),
            image: String::new(),
            text: "Handmade goods for everyday use — see the shop".into(),
            url: "/shop/".into(),
            status: "active".into(),
        },
    )
    .await?;
    // Cloaked links with a month of clicks.
    for (slug, title, target, cat, total) in LINKS {
        let id = repo::save_link(
            db,
            None,
            &rules::LinkInput {
                slug: slug.to_string(),
                title: title.to_string(),
                target_url: target.to_string(),
                redirect: 307,
                nofollow: true,
                sponsored: true,
                forward_params: false,
                category: cat.to_string(),
                notes: String::new(),
                status: "active".into(),
            },
        )
        .await?;
        let mut left = *total;
        for day in 0..30i64 {
            let n = (total / 30 + (day * 13 % 5) - 2).max(0).min(left);
            if n == 0 {
                continue;
            }
            left -= n;
            let d = (chrono::Utc::now() - chrono::Duration::days(day)).format("%Y-%m-%d").to_string();
            sqlx::query("INSERT INTO affiliate_link_clicks (link_id, day, clicks) VALUES (?, ?, ?)")
                .bind(&id)
                .bind(&d)
                .bind(n)
                .execute(db)
                .await
                .map_err(err)?;
        }
        sqlx::query("UPDATE affiliate_links SET clicks = ?, last_click_at = ? WHERE id = ?")
            .bind(total - left)
            .bind(days_ago(0, 2))
            .bind(&id)
            .execute(db)
            .await
            .map_err(err)?;
    }
    settings
        .set_many(db, &[
            (rules::SETTING_ENABLED, serde_json::json!(true)),
            (rules::SETTING_TITLE, serde_json::json!("Partner programme")),
            (rules::SETTING_INTRO, serde_json::json!("Love what we make? Share it and earn 20% of every order you send our way — plus $5 for every new member.")),
            (rules::SETTING_SIGNUP, serde_json::json!("5.00")),
            (rules::SETTING_TERMS, serde_json::json!("Commission is paid on orders that are not refunded within 30 days.\n\nYou may not bid on our brand name in search ads, or buy from your own link.\n\nWe pay by PayPal once your approved earnings reach $50.")),
        ])
        .await?;
    Ok(Loaded { affiliates: PEOPLE.len(), links: LINKS.len() })
}
