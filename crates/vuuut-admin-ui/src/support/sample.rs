//! A sample inbox: a handful of conversations in every state, canned
//! replies and help articles, so the tool can be tried before a real
//! visitor writes. Loaded from the Overview or with `vuuut seed-support`.
//! Switches the widget on. Does nothing if there are conversations already.

use super::*;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Loaded {
    pub conversations: usize,
    pub canned: usize,
    pub articles: usize,
}

/// (name, email, page, user agent, status, labels, rating, minutes ago, messages: (who, text) — v visitor, a agent, n note)
type Thread = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    i64,
    i64,
    &'static [(char, &'static str)],
);

const MAC: &str =
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0 Safari/537.36";
const IPHONE: &str = "Mozilla/5.0 (iPhone; CPU iPhone OS 18_1 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.1 Mobile/15E148 Safari/604.1";
const WIN: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:133.0) Gecko/20100101 Firefox/133.0";

const THREADS: &[Thread] = &[
    ("Priya Sharma", "priya@example.com", "/pricing/", MAC, "open", "billing", 0, 3, &[
        ('v', "Hi! Does the annual plan include the newsletter archive?"),
        ('v', "Also — can I switch from monthly halfway through the month?"),
    ]),
    ("", "", "/", IPHONE, "open", "", 0, 11, &[
        ('v', "hello, is anyone there?"),
    ]),
    ("Marcus Webb", "marcus@example.com", "/shop/", WIN, "open", "orders,shipping", 0, 42, &[
        ('v', "My order #1043 still says processing. It's been 4 days."),
        ('a', "Hi Marcus — sorry for the wait! Let me check that order for you."),
        ('n', "Warehouse says it ships tomorrow; tracking number goes out automatically."),
        ('a', "Good news: it ships tomorrow morning and you'll get a tracking email as soon as it's on the way."),
        ('v', "Great, thanks. Can I still change the address?"),
    ]),
    ("Elena Rossi", "elena@example.com", "/membership/", MAC, "pending", "account", 0, 190, &[
        ('v', "I can't sign in — the magic link says it expired."),
        ('a', "Hi Elena! Links last 24 hours and only work once. I've just sent you a fresh one — could you try it and let me know?"),
    ]),
    ("Tom Becker", "tom@example.com", "/blog/getting-started/", WIN, "resolved", "how-to", 1, 1500, &[
        ('v', "How do I embed a signup form on my own site?"),
        ('a', "Hi Tom! Go to Tools → Forms, open the form and copy the embed code from the Share tab. Full guide: https://example.com/help/embed-forms"),
        ('v', "Perfect, works. Thanks!"),
    ]),
    ("Aisha Khan", "aisha@example.com", "/contact/", IPHONE, "resolved", "billing", -1, 4200, &[
        ('v', "I was charged twice this month."),
        ('a', "Hi Aisha — I'm sorry about that. I can see the duplicate charge and have refunded it; it can take 5–10 days to appear."),
        ('v', "ok"),
    ]),
];

const CANNED: &[(&str, &str, &str)] = &[
    ("hello", "Greeting", "Hi {name}! Thanks for reaching out — I'm {agent}. How can I help today?"),
    ("thanks", "Closing", "Glad I could help, {name}! Anything else, just message us here any time."),
    ("refund", "Refund policy", "We refund any purchase within 30 days, no questions asked. I've started the refund — it can take 5–10 working days to show on your statement."),
    ("shipping", "Shipping times", "Orders ship within 1–2 working days. Delivery takes 2–4 days in the country and 5–10 days abroad. You'll get a tracking link by email."),
    ("magic-link", "Sign-in link", "Sign-in links last 24 hours and work once. I've sent you a new one — check your spam folder if it doesn't arrive within a minute."),
];

const ARTICLES: &[(&str, &str, &str)] = &[
    ("How do I sign in?", "Account", "Click Sign in at the top of any page and enter your email. We'll email you a link — click it and you're in. No password needed.\n\nLinks last 24 hours and work once. If yours expired, just ask for another."),
    ("How do I change my email address?", "Account", "Sign in, open your account from the menu, and choose Edit next to your email. We'll send a confirmation to the new address."),
    ("How do I cancel or change my plan?", "Billing", "Open your account and choose Manage under Plan. You can switch between monthly and yearly, or cancel — you keep access until the end of the period you paid for."),
    ("Do you offer refunds?", "Billing", "Yes. Any purchase can be refunded within 30 days. Message us here with your order number and we'll take care of it."),
    ("How long does shipping take?", "Orders", "Orders ship within 1–2 working days. Delivery takes 2–4 days in the country and 5–10 days internationally. Every order gets a tracking link by email."),
    ("Can I change my delivery address?", "Orders", "Yes, until your order ships. Message us with the order number and the new address as soon as you can."),
];

pub(crate) async fn sample_load(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    match seed_sample_support(&state.db, &state.settings).await {
        Ok(Loaded { conversations: 0, .. }) => flash_to(BASE, "ok", "The inbox already has conversations, so no sample was added."),
        Ok(l) => crate::tools::tool_saved(&state, BASE, &format!("Loaded a sample inbox: {} conversations, {} canned replies and {} help articles — and switched the widget on.", l.conversations, l.canned, l.articles)),
        Err(e) => {
            tracing::error!("support: loading the sample failed: {}", e.message());
            flash_to(BASE, "error", "The sample could not be loaded.")
        }
    }
}

fn at(minutes_ago: i64) -> String {
    vuuut_core::dates::to_db_string(&(chrono::Utc::now() - chrono::Duration::minutes(minutes_ago)))
}

pub async fn seed_sample_support(db: &vuuut_db::Db, settings: &vuuut_db::SettingsCache) -> vuuut_core::Result<Loaded> {
    let existing: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM support_conversations").fetch_one(db).await.unwrap_or(0);
    if existing > 0 {
        return Ok(Loaded::default());
    }
    // The first staff member answers.
    let agent: Option<(String, String)> = sqlx::query_as("SELECT id, name FROM users ORDER BY created_at LIMIT 1")
        .fetch_optional(db)
        .await
        .ok()
        .flatten();
    let (agent_id, agent_name) = agent.unwrap_or_else(|| ("1".into(), "Support".into()));
    let mut loaded = Loaded::default();
    for (i, (name, email, page, ua, status, labels, rating, ago_min, msgs)) in THREADS.iter().enumerate() {
        let token = vuuut_core::support::new_token();
        let input = vuuut_core::support::VisitorInput { name: name.to_string(), email: email.to_string() };
        let v = repo::create_visitor(
            db,
            &repo::NewVisitor {
                token_hash: &vuuut_core::support::token_hash(&token),
                input: &input,
                member_id: None,
                ip_hash: &format!("sample-{i}"),
                user_agent: ua,
                page,
            },
        )
        .await?;
        let id = repo::create(db, &v.id, "chat", page, if i % 2 == 0 { "https://www.google.com/" } else { "" }).await?;
        let n = msgs.len() as i64;
        for (j, (who, text)) in msgs.iter().enumerate() {
            let author = match who {
                'a' => repo::Author::Agent { user_id: &agent_id, name: &agent_name },
                'n' => repo::Author::Note { user_id: &agent_id, name: &agent_name },
                _ => repo::Author::Visitor,
            };
            let m = repo::add_message(db, &id, author, text).await?;
            // Spread the thread out over the minutes before `ago_min`.
            let when = at(ago_min + (n - 1 - j as i64) * 2);
            sqlx::query("UPDATE support_messages SET created_at = ? WHERE id = ?")
                .bind(&when)
                .bind(&m.id)
                .execute(db)
                .await
                .map_err(|e| vuuut_core::VuuutError::Db(e.to_string()))?;
        }
        let start = at(ago_min + (n - 1) * 2);
        let last = at(*ago_min);
        let first_reply = msgs.iter().position(|(w, _)| *w == 'a').map(|j| at(ago_min + (n - 1 - j as i64) * 2));
        let resolved = (*status == "resolved").then(|| last.clone());
        let assignee = msgs.iter().any(|(w, _)| *w == 'a').then_some(agent_id.as_str());
        sqlx::query("UPDATE support_conversations SET status = ?, labels = ?, rating = ?, created_at = ?, last_message_at = ?, updated_at = ?, first_response_at = ?, resolved_at = ?, assignee_id = ?, visitor_seen_at = ? WHERE id = ?")
            .bind(status).bind(labels).bind(rating).bind(&start).bind(&last).bind(&last).bind(first_reply).bind(resolved).bind(assignee).bind(&last).bind(&id)
            .execute(db).await.map_err(|e| vuuut_core::VuuutError::Db(e.to_string()))?;
        if *status == "resolved" {
            sqlx::query("UPDATE support_conversations SET unread_agent = 0 WHERE id = ?")
                .bind(&id)
                .execute(db)
                .await
                .map_err(|e| vuuut_core::VuuutError::Db(e.to_string()))?;
        }
        sqlx::query("UPDATE support_visitors SET first_seen_at = ?, last_seen_at = ? WHERE id = ?")
            .bind(&start)
            .bind(&last)
            .bind(&v.id)
            .execute(db)
            .await
            .map_err(|e| vuuut_core::VuuutError::Db(e.to_string()))?;
        loaded.conversations += 1;
    }
    for (s, t, b) in CANNED {
        if let Ok(c) = vuuut_core::support::CannedInput::from(s, t, b) {
            if repo::save_canned(db, None, &c).await?.is_some() {
                loaded.canned += 1;
            }
        }
    }
    if repo::articles(db, false).await.is_empty() {
        for (t, c, b) in ARTICLES {
            if let Ok(a) = vuuut_core::support::ArticleInput::from(t, b, c, true) {
                repo::save_article(db, None, &a).await?;
                loaded.articles += 1;
            }
        }
    }
    settings.set_many(db, &[(vuuut_core::support::SETTING_ENABLED, serde_json::json!(true))]).await?;
    Ok(loaded)
}
