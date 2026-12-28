//! Loads one of the personal portfolio samples (`maker`, `lens`). A sample is
//! only data; this puts it in the Portfolio app. Portfolios that already have
//! projects are left alone.

use super::*;

pub(super) const IMG: &str = "https://images.unsplash.com/photo-";

fn img(id: &str) -> String {
    format!("{IMG}{id}?w=2000&q=80&auto=format&fit=crop")
}

pub(super) struct Case {
    pub title: &'static str,
    pub subtitle: &'static str,
    pub summary: &'static str,
    pub client: usize,
    pub year: i64,
    pub duration: &'static str,
    pub role: &'static str,
    pub tools: &'static str,
    pub cats: &'static [usize],
    pub services: &'static [usize],
    /// The name of the theme's pictures, and the photos for other themes.
    pub art: &'static str,
    pub photos: &'static [&'static str],
    /// The problem, the work, what changed.
    pub story: [&'static [&'static str]; 3],
    pub results: &'static [(&'static str, &'static str)],
    pub featured: bool,
}

/// `(name, icon, summary, price from in cents, time, deliverables, picture, photo)`.
pub(super) type Service =
    (&'static str, &'static str, &'static str, i64, &'static str, &'static str, &'static str, &'static str);
/// `(kind, title, organisation, place, from, to, current, description)`.
pub(super) type Entry =
    (&'static str, &'static str, &'static str, &'static str, &'static str, &'static str, bool, &'static str);

pub(super) struct Sample {
    /// The theme whose own pictures are used while it is active.
    pub theme: &'static str,
    pub cats: &'static [(&'static str, &'static str, &'static str)],
    pub services: &'static [Service],
    /// The description every service shares.
    pub how: &'static str,
    /// `(name, industry)`.
    pub clients: &'static [(&'static str, &'static str)],
    pub cases: &'static [Case],
    /// The headings of the three parts of a story.
    pub parts: [&'static str; 3],
    /// `(quote, author, role, client, photo)`.
    pub reviews: &'static [(&'static str, &'static str, &'static str, usize, &'static str)],
    pub entries: &'static [Entry],
    pub skills: &'static [(&'static str, &'static str, i64)],
    /// `(name, email, company, budget, message, service, status)`.
    pub enquiries:
        &'static [(&'static str, &'static str, &'static str, &'static str, &'static str, usize, &'static str)],
    pub socials: &'static [(&'static str, &'static str)],
    /// The other settings of the app: name, texts, portrait, contact.
    pub settings: &'static [(&'static str, &'static str)],
}

pub(super) async fn seed(
    db: &vuuut_db::Db,
    settings: &vuuut_db::SettingsCache,
    s: &Sample,
) -> vuuut_core::Result<usize> {
    let (existing, _) = repo::projects(db, &repo::ProjectQuery { limit: 1, ..Default::default() }).await;
    if !existing.is_empty() {
        return Ok(0);
    }
    let mut cats = Vec::new();
    for (i, (n, t, d)) in s.cats.iter().enumerate() {
        cats.push(repo::save_category(db, None, n, &vuuut_core::directory::slugify(n), d, t, i as i64).await?);
    }
    // A theme can bring its own pictures. Other themes get photos.
    let themed =
        settings.get("active_theme").and_then(|v| v.as_str().map(|t| !t.is_empty() && t == s.theme)).unwrap_or(false);
    let own = |name: &str| format!("/assets/images/work/{name}.webp");
    let mut services = Vec::new();
    for (i, (n, icon, sum, price, note, del, art, photo)) in s.services.iter().enumerate() {
        services.push(
            repo::save_service(
                db,
                None,
                &rules::ServiceInput {
                    name: n.to_string(),
                    slug: String::new(),
                    summary: sum.to_string(),
                    description: s.how.into(),
                    icon: icon.to_string(),
                    image: if themed { own(art) } else { img(photo) },
                    price_from: *price,
                    price_note: note.to_string(),
                    deliverables: del.lines().map(str::to_string).collect(),
                    status: "active".into(),
                    featured: true,
                    sort_order: i as i64,
                },
            )
            .await?,
        );
    }
    let mut clients = Vec::new();
    for (i, (n, ind)) in s.clients.iter().enumerate() {
        let input = rules::ClientInput {
            name: n.to_string(),
            industry: ind.to_string(),
            featured: true,
            sort_order: i as i64,
            ..Default::default()
        };
        clients.push(repo::save_client(db, None, &input).await?);
    }
    let mut ids = Vec::new();
    for (i, c) in s.cases.iter().enumerate() {
        let p = |ps: &[&str]| ps.iter().map(|b| format!("<p>{}</p>", esc(b))).collect::<String>();
        let [problem, work, after] = c.story;
        let part = |n: usize, ps: &[&str]| {
            if ps.is_empty() {
                return String::new();
            }
            format!(r#"<h2 id="{}">{}</h2>{}"#, vuuut_core::directory::slugify(s.parts[n]), esc(s.parts[n]), p(ps))
        };
        let body_html = format!("{}{}{}", part(0, problem), part(1, work), part(2, after));
        let gallery = if themed {
            ["site", "detail", "tall"].iter().map(|v| own(&format!("{}-{v}", c.art))).collect()
        } else {
            c.photos[1..].iter().map(|x| img(x)).collect()
        };
        let input = rules::ProjectInput {
            title: c.title.into(),
            subtitle: c.subtitle.into(),
            summary: c.summary.into(),
            body: c.story.concat().join("\n\n"),
            body_html,
            cover: if themed { own(&format!("{}-cover", c.art)) } else { img(c.photos[0]) },
            gallery,
            client_id: clients.get(c.client).cloned(),
            client_name: s.clients.get(c.client).map(|x| x.0.to_string()).unwrap_or_default(),
            year: c.year,
            duration: c.duration.into(),
            role: c.role.into(),
            industry: s.clients.get(c.client).map(|x| x.1.to_string()).unwrap_or_default(),
            tools: rules::list(c.tools, 30, 40),
            metrics: c
                .results
                .iter()
                .map(|(v, l)| rules::Metric { value: v.to_string(), label: l.to_string() })
                .collect(),
            category_ids: c.cats.iter().filter_map(|x| cats.get(*x).cloned()).collect(),
            service_ids: c.services.iter().filter_map(|x| services.get(*x).cloned()).collect(),
            layout: "case_study".into(),
            featured: c.featured,
            status: "published".into(),
            sort_order: i as i64,
            ..Default::default()
        };
        let id = repo::save_project(db, None, &input).await?;
        let _ = sqlx::query("UPDATE portfolio_projects SET views = ? WHERE id = ?")
            .bind(((s.cases.len() - i) * 118 + 47) as i64)
            .bind(&id)
            .execute(db)
            .await;
        ids.push(id);
    }
    for (i, (q, a, r, client, photo)) in s.reviews.iter().enumerate() {
        let project = s.cases.iter().position(|c| c.client == *client).and_then(|n| ids.get(n));
        let tid = repo::save_testimonial(
            db,
            None,
            &rules::TestimonialInput {
                quote: q.to_string(),
                author: a.to_string(),
                role: r.to_string(),
                company: s.clients[*client].0.to_string(),
                photo: format!("{IMG}{photo}?w=900&h=1100&q=80&fit=crop&crop=faces"),
                rating: 5,
                project_id: project.cloned(),
                featured: true,
                sort_order: i as i64,
            },
        )
        .await?;
        if let Some(pid) = project {
            let _ = sqlx::query("UPDATE portfolio_projects SET testimonial_id = ? WHERE id = ?")
                .bind(&tid)
                .bind(pid)
                .execute(db)
                .await;
        }
    }
    for (kind, title, org, place, from, to, current, text) in s.entries {
        let input = rules::EntryInput {
            kind: kind.to_string(),
            title: title.to_string(),
            organisation: org.to_string(),
            location: place.to_string(),
            start: from.to_string(),
            end: to.to_string(),
            current: *current,
            description: text.to_string(),
            ..Default::default()
        };
        repo::save_entry(db, None, &input).await?;
    }
    for (i, (n, g, level)) in s.skills.iter().enumerate() {
        let input =
            rules::SkillInput { name: n.to_string(), group: g.to_string(), level: *level, sort_order: i as i64 };
        repo::save_skill(db, None, &input).await?;
    }
    for (n, e, co, budget, msg, svc, status) in s.enquiries.iter().copied() {
        let input = rules::EnquiryInput {
            name: n.into(),
            email: e.into(),
            company: co.into(),
            budget: budget.into(),
            message: msg.into(),
            services: vec![s.services[svc].0.to_string()],
            ..Default::default()
        };
        let id = repo::insert_enquiry(db, &input).await?;
        repo::update_enquiry(db, &id, status, "").await?;
    }
    let socials: Vec<(String, String)> = s.socials.iter().map(|(k, u)| (k.to_string(), u.to_string())).collect();
    let mut values = vec![
        (rules::SETTING_ENABLED, serde_json::json!(true)),
        (rules::SETTING_MODE, serde_json::json!("personal")),
        (rules::SETTING_AVAILABILITY, serde_json::json!("available")),
        (rules::SETTING_ENQUIRIES, serde_json::json!(true)),
        (rules::SETTING_SOCIALS, serde_json::json!(rules::socials_json(&socials))),
    ];
    values.extend(s.settings.iter().map(|(k, v)| (*k, serde_json::json!(v))));
    settings.set_many(db, &values).await?;
    Ok(s.cases.len())
}
