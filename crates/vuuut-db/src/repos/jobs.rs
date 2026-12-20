//! Job Boards & Recruitment: categories, companies, jobs, the applications
//! candidates send, and job alerts.
//!
//! Every value is bound; the few fragments written into SQL (sort orders,
//! the `IN (…)` marks) come from fixed lists here, never from a request.
//! Long text is MEDIUMTEXT on MySQL and read through COALESCE. Writes that
//! change what the public board shows call `content::touch()` so the page
//! cache empties. Counters are recounted with `COUNT(*)` rather than summed,
//! because `SUM()` comes back as DECIMAL on MySQL. The rules for every
//! column are `vuuut_core::jobs`.

use super::dberr;
use crate::types::Text;
use crate::Db;
use std::collections::HashMap;
use vuuut_core::jobs::{self as rules, AlertInput, ApplicationInput, CompanyInput, JobInput};
use vuuut_core::{dates, ids, Result};

fn touch() {
    crate::content::touch();
}

/// A bound value of either kind, so numeric filters compare as numbers on
/// both engines.
#[derive(Debug, Clone)]
enum Bind {
    S(String),
    I(i64),
}

fn today() -> String {
    dates::now_db().get(..10).unwrap_or_default().to_string()
}

// ---------------------------------------------------------------------------
// categories
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub slug: String,
    #[sqlx(try_from = "Text")]
    pub description: String,
    pub tint: String,
    pub sort_order: i64,
}

const CATEGORY_COLS: &str = "id, name, slug, description, tint, sort_order";

pub async fn categories(pool: &Db) -> Vec<Category> {
    sqlx::query_as::<_, Category>(&format!(
        "SELECT {CATEGORY_COLS} FROM categories WHERE app = 'jobs' ORDER BY sort_order, name"
    ))
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

pub async fn category_by_slug(pool: &Db, slug: &str) -> Option<Category> {
    sqlx::query_as::<_, Category>(&format!("SELECT {CATEGORY_COLS} FROM categories WHERE app = 'jobs' AND slug = ?"))
        .bind(slug)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn category_slug_taken(pool: &Db, slug: &str, except: Option<&str>) -> bool {
    sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM categories WHERE app = 'jobs' AND slug = ? AND id <> ?")
        .bind(slug)
        .bind(except.unwrap_or(""))
        .fetch_one(pool)
        .await
        .unwrap_or(0)
        > 0
}

pub async fn save_category(
    pool: &Db,
    id: Option<&str>,
    name: &str,
    slug: &str,
    description: &str,
    tint: &str,
    sort: i64,
) -> Result<String> {
    touch();
    let now = dates::now_db();
    match id {
        Some(id) => {
            sqlx::query("UPDATE categories SET name = ?, slug = ?, description = ?, tint = ?, sort_order = ?, updated_at = ? WHERE app = 'jobs' AND id = ?")
                .bind(name).bind(slug).bind(description).bind(tint).bind(sort).bind(&now).bind(id).execute(pool).await.map_err(dberr)?;
            Ok(id.into())
        }
        None => {
            let id = ids::new_id();
            sqlx::query("INSERT INTO categories (app, id, name, slug, description, tint, sort_order, created_at, updated_at) VALUES ('jobs', ?,?,?,?,?,?,?,?)")
                .bind(&id).bind(name).bind(slug).bind(description).bind(tint).bind(sort).bind(&now).bind(&now).execute(pool).await.map_err(dberr)?;
            Ok(id)
        }
    }
}

/// The category goes; its jobs stay, uncategorised, and alerts for it
/// widen to every category.
pub async fn delete_category(pool: &Db, id: &str) -> Result<()> {
    touch();
    sqlx::query("UPDATE jobs SET category_id = NULL WHERE category_id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    sqlx::query("UPDATE job_alerts SET category_id = NULL WHERE category_id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    sqlx::query("DELETE FROM categories WHERE app = 'jobs' AND id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

/// Jobs per category: all of them, or only those on the board today.
pub async fn category_counts(pool: &Db, public: bool) -> HashMap<String, i64> {
    let rows = if public {
        sqlx::query_as::<_, (String, i64)>("SELECT category_id, COUNT(*) FROM jobs WHERE status = 'published' AND (expires_at = '' OR expires_at >= ?) AND category_id IS NOT NULL GROUP BY category_id")
            .bind(today())
            .fetch_all(pool)
            .await
    } else {
        sqlx::query_as::<_, (String, i64)>(
            "SELECT category_id, COUNT(*) FROM jobs WHERE category_id IS NOT NULL GROUP BY category_id",
        )
        .fetch_all(pool)
        .await
    };
    rows.unwrap_or_default().into_iter().collect()
}

// ---------------------------------------------------------------------------
// companies
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Company {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub tagline: String,
    #[sqlx(try_from = "Text")]
    pub description: String,
    pub logo: String,
    pub website: String,
    pub email: String,
    pub phone: String,
    pub industry: String,
    pub size: String,
    pub location: String,
    pub linkedin: String,
    pub twitter: String,
    pub featured: i64,
    pub status: String,
}

impl Company {
    pub fn is_active(&self) -> bool {
        self.status == "active"
    }
    pub fn initials(&self) -> String {
        self.name
            .split_whitespace()
            .filter_map(|w| w.chars().find(|c| c.is_alphanumeric()))
            .take(2)
            .collect::<String>()
            .to_uppercase()
    }
}

const COMPANY_COLS: &str = "id, name, slug, tagline, COALESCE(description, '') AS description, logo, website, email, phone, industry, size, location, linkedin, twitter, featured, status";

/// Every company, or only those shown on the site.
pub async fn companies(pool: &Db, active_only: bool) -> Vec<Company> {
    let filter = if active_only { " WHERE status = 'active'" } else { "" };
    sqlx::query_as::<_, Company>(&format!(
        "SELECT {COMPANY_COLS} FROM job_companies{filter} ORDER BY featured DESC, name"
    ))
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

pub async fn find_company(pool: &Db, id: &str) -> Option<Company> {
    sqlx::query_as::<_, Company>(&format!("SELECT {COMPANY_COLS} FROM job_companies WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn company_by_slug(pool: &Db, slug: &str) -> Option<Company> {
    sqlx::query_as::<_, Company>(&format!("SELECT {COMPANY_COLS} FROM job_companies WHERE slug = ?"))
        .bind(slug)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

async fn unique_company_slug(pool: &Db, wanted: &str, except: Option<&str>) -> String {
    let base = if wanted.is_empty() { "company".to_string() } else { wanted.to_string() };
    let mut candidate = base.clone();
    for n in 2..500 {
        let taken: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM job_companies WHERE slug = ? AND id <> ?")
            .bind(&candidate)
            .bind(except.unwrap_or(""))
            .fetch_one(pool)
            .await
            .unwrap_or(0);
        if taken == 0 {
            return candidate;
        }
        candidate = format!("{base}-{n}");
    }
    format!("{base}-{}", ids::new_id())
}

pub async fn save_company(pool: &Db, id: Option<&str>, c: &CompanyInput) -> Result<String> {
    touch();
    let now = dates::now_db();
    let slug = unique_company_slug(pool, &c.slug, id).await;
    match id {
        Some(id) => {
            sqlx::query("UPDATE job_companies SET name = ?, slug = ?, tagline = ?, description = ?, logo = ?, website = ?, email = ?, phone = ?, industry = ?, size = ?, location = ?, linkedin = ?, twitter = ?, featured = ?, status = ?, updated_at = ? WHERE id = ?")
                .bind(&c.name).bind(&slug).bind(&c.tagline).bind(&c.description).bind(&c.logo).bind(&c.website).bind(&c.email).bind(&c.phone).bind(&c.industry).bind(&c.size).bind(&c.location).bind(&c.linkedin).bind(&c.twitter).bind(i64::from(c.featured)).bind(&c.status).bind(&now).bind(id)
                .execute(pool).await.map_err(dberr)?;
            Ok(id.into())
        }
        None => {
            let id = ids::new_id();
            sqlx::query("INSERT INTO job_companies (id, name, slug, tagline, description, logo, website, email, phone, industry, size, location, linkedin, twitter, featured, status, created_at, updated_at) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)")
                .bind(&id).bind(&c.name).bind(&slug).bind(&c.tagline).bind(&c.description).bind(&c.logo).bind(&c.website).bind(&c.email).bind(&c.phone).bind(&c.industry).bind(&c.size).bind(&c.location).bind(&c.linkedin).bind(&c.twitter).bind(i64::from(c.featured)).bind(&c.status).bind(&now).bind(&now)
                .execute(pool).await.map_err(dberr)?;
            Ok(id)
        }
    }
}

pub async fn set_company_status(pool: &Db, id: &str, status: &str) -> Result<()> {
    touch();
    sqlx::query("UPDATE job_companies SET status = ?, updated_at = ? WHERE id = ?")
        .bind(status)
        .bind(dates::now_db())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

/// The company goes; its jobs and applications stay, with no company.
pub async fn delete_company(pool: &Db, id: &str) -> Result<()> {
    touch();
    sqlx::query("UPDATE jobs SET company_id = NULL WHERE company_id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    sqlx::query("UPDATE job_applications SET company_id = NULL WHERE company_id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    sqlx::query("DELETE FROM job_companies WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

/// Jobs per company: all of them, or only those on the board today.
pub async fn company_counts(pool: &Db, public: bool) -> HashMap<String, i64> {
    let rows = if public {
        sqlx::query_as::<_, (String, i64)>("SELECT company_id, COUNT(*) FROM jobs WHERE status = 'published' AND (expires_at = '' OR expires_at >= ?) AND company_id IS NOT NULL GROUP BY company_id")
            .bind(today())
            .fetch_all(pool)
            .await
    } else {
        sqlx::query_as::<_, (String, i64)>(
            "SELECT company_id, COUNT(*) FROM jobs WHERE company_id IS NOT NULL GROUP BY company_id",
        )
        .fetch_all(pool)
        .await
    };
    rows.unwrap_or_default().into_iter().collect()
}

// ---------------------------------------------------------------------------
// jobs
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Job {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub status: String,
    pub company_id: Option<String>,
    pub category_id: Option<String>,
    pub job_types: String,
    pub workplace: String,
    pub city: String,
    pub region: String,
    pub country: String,
    pub remote_region: String,
    pub salary_min_cents: i64,
    pub salary_max_cents: i64,
    pub salary_period: String,
    pub salary_hidden: i64,
    pub experience: String,
    pub positions: i64,
    pub summary: String,
    #[sqlx(try_from = "Text")]
    pub description: String,
    #[sqlx(try_from = "Text")]
    pub description_lexical: String,
    #[sqlx(try_from = "Text")]
    pub description_html: String,
    pub skills: String,
    #[sqlx(try_from = "Text")]
    pub benefits: String,
    #[sqlx(try_from = "Text")]
    pub questions: String,
    pub apply_method: String,
    pub apply_email: String,
    pub apply_url: String,
    pub deadline: String,
    pub expires_at: String,
    pub featured: i64,
    pub filled: i64,
    pub views: i64,
    pub applications: i64,
    pub submitter_name: String,
    pub submitter_email: String,
    pub keywords: String,
    pub seo_title: String,
    pub seo_description: String,
    pub published_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl Job {
    pub fn is_published(&self) -> bool {
        self.status == "published"
    }
    pub fn is_featured(&self) -> bool {
        self.featured != 0
    }
    pub fn is_filled(&self) -> bool {
        self.filled != 0
    }
    pub fn is_expired(&self, today: &str) -> bool {
        rules::expired(&self.expires_at, today)
    }
    /// On the board today: published and not expired.
    pub fn is_live(&self, today: &str) -> bool {
        self.is_published() && !self.is_expired(today)
    }
    /// Taking applications today.
    pub fn is_open(&self, today: &str) -> bool {
        self.is_live(today) && !self.is_filled() && !rules::past_deadline(&self.deadline, today)
    }
    pub fn workplace(&self) -> rules::Workplace {
        rules::Workplace::from_key(&self.workplace)
    }
    pub fn apply_method(&self) -> rules::ApplyMethod {
        rules::ApplyMethod::from_key(&self.apply_method)
    }
    pub fn type_keys(&self) -> Vec<&'static str> {
        rules::job_type_keys(&self.job_types)
    }
    pub fn type_labels(&self) -> Vec<&'static str> {
        self.type_keys().into_iter().filter_map(rules::job_type_label).collect()
    }
    pub fn skill_list(&self) -> Vec<String> {
        rules::skill_list(&self.skills)
    }
    pub fn benefit_list(&self) -> Vec<String> {
        self.benefits.lines().map(str::trim).filter(|l| !l.is_empty()).map(str::to_string).collect()
    }
    pub fn question_list(&self) -> Vec<String> {
        rules::question_list(&self.questions)
    }
    /// The salary, or empty when none was given or it is hidden.
    pub fn salary_label(&self, currency: &str) -> String {
        if self.salary_hidden != 0 {
            return String::new();
        }
        rules::salary_label(self.salary_min_cents, self.salary_max_cents, &self.salary_period, currency)
    }
    pub fn salary_short(&self, currency: &str) -> String {
        if self.salary_hidden != 0 {
            return String::new();
        }
        rules::salary_short(self.salary_min_cents, self.salary_max_cents, &self.salary_period, currency)
    }
    /// "Berlin, Germany", "Remote (Europe)", "Hybrid · London".
    pub fn location_label(&self) -> String {
        let place = [&self.city, &self.region, &self.country]
            .iter()
            .filter(|p| !p.is_empty())
            .map(|s| s.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        match self.workplace() {
            rules::Workplace::Remote if self.remote_region.is_empty() => {
                if place.is_empty() {
                    "Remote".into()
                } else {
                    format!("Remote · {place}")
                }
            }
            rules::Workplace::Remote => format!("Remote ({})", self.remote_region),
            rules::Workplace::Hybrid => {
                if place.is_empty() {
                    "Hybrid".into()
                } else {
                    format!("Hybrid · {place}")
                }
            }
            rules::Workplace::Onsite => place,
        }
    }
    pub fn description_markup(&self) -> String {
        if self.description_html.trim().is_empty() {
            vuuut_core::directory::paragraphs(&self.description)
        } else {
            self.description_html.clone()
        }
    }
}

const COLS: &str = "id, slug, title, status, company_id, category_id, job_types, workplace, city, region, country, remote_region, \
salary_min_cents, salary_max_cents, salary_period, salary_hidden, experience, positions, summary, COALESCE(description, '') AS description, \
COALESCE(description_lexical, '') AS description_lexical, COALESCE(description_html, '') AS description_html, skills, \
COALESCE(benefits, '') AS benefits, COALESCE(questions, '') AS questions, apply_method, apply_email, apply_url, deadline, expires_at, \
featured, filled, views, applications, submitter_name, submitter_email, keywords, seo_title, seo_description, published_at, created_at, updated_at";

pub async fn find(pool: &Db, id: &str) -> Option<Job> {
    sqlx::query_as::<_, Job>(&format!("SELECT {COLS} FROM jobs WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn by_slug(pool: &Db, slug: &str) -> Option<Job> {
    sqlx::query_as::<_, Job>(&format!("SELECT {COLS} FROM jobs WHERE slug = ?"))
        .bind(slug)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

/// A slug no other job has: `designer`, then `designer-2`…
pub async fn unique_slug(pool: &Db, wanted: &str, except: Option<&str>) -> String {
    let base = match wanted {
        "" => "job".to_string(),
        w if rules::RESERVED_SLUGS.contains(&w) => format!("{w}-job"),
        w => w.to_string(),
    };
    let mut candidate = base.clone();
    for n in 2..500 {
        let taken: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM jobs WHERE slug = ? AND id <> ?")
            .bind(&candidate)
            .bind(except.unwrap_or(""))
            .fetch_one(pool)
            .await
            .unwrap_or(0);
        if taken == 0 {
            return candidate;
        }
        candidate = format!("{base}-{n}");
    }
    format!("{base}-{}", ids::new_id())
}

/// Create a job. Returns its id.
pub async fn insert(pool: &Db, i: &JobInput) -> Result<String> {
    touch();
    let id = ids::new_id();
    let now = dates::now_db();
    let slug = unique_slug(pool, &i.slug, None).await;
    let published = (i.status == "published").then(|| now.clone());
    sqlx::query(
        "INSERT INTO jobs (id, slug, title, status, company_id, category_id, job_types, workplace, city, region, country, remote_region, \
         salary_min_cents, salary_max_cents, salary_period, salary_hidden, experience, positions, summary, description, description_lexical, \
         description_html, skills, benefits, questions, apply_method, apply_email, apply_url, deadline, expires_at, featured, filled, views, \
         applications, submitter_name, submitter_email, keywords, seo_title, seo_description, published_at, created_at, updated_at) \
         VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,0,0,?,?,?,?,?,?,?,?)",
    )
    .bind(&id).bind(&slug).bind(&i.title).bind(&i.status).bind(i.company_id.clone()).bind(i.category_id.clone()).bind(i.job_types.join(","))
    .bind(&i.workplace).bind(&i.city).bind(&i.region).bind(&i.country).bind(&i.remote_region).bind(i.salary_min_cents).bind(i.salary_max_cents)
    .bind(&i.salary_period).bind(i64::from(i.salary_hidden)).bind(&i.experience).bind(i.positions).bind(&i.summary).bind(&i.description)
    .bind(&i.description_lexical).bind(&i.description_html).bind(i.skills.join(", ")).bind(&i.benefits).bind(i.questions.join("\n"))
    .bind(&i.apply_method).bind(&i.apply_email).bind(&i.apply_url).bind(&i.deadline).bind(&i.expires_at).bind(i64::from(i.featured))
    .bind(i64::from(i.filled)).bind(&i.submitter_name).bind(&i.submitter_email).bind(&i.keywords).bind(&i.seo_title).bind(&i.seo_description)
    .bind(published).bind(&now).bind(&now)
    .execute(pool)
    .await
    .map_err(dberr)?;
    Ok(id)
}

/// Save a job. The first time it is published, `published_at` is set.
pub async fn update(pool: &Db, id: &str, i: &JobInput) -> Result<()> {
    touch();
    let now = dates::now_db();
    let slug = unique_slug(pool, &i.slug, Some(id)).await;
    sqlx::query(
        "UPDATE jobs SET slug = ?, title = ?, status = ?, company_id = ?, category_id = ?, job_types = ?, workplace = ?, city = ?, region = ?, \
         country = ?, remote_region = ?, salary_min_cents = ?, salary_max_cents = ?, salary_period = ?, salary_hidden = ?, experience = ?, \
         positions = ?, summary = ?, description = ?, description_lexical = ?, description_html = ?, skills = ?, benefits = ?, questions = ?, \
         apply_method = ?, apply_email = ?, apply_url = ?, deadline = ?, expires_at = ?, featured = ?, filled = ?, submitter_name = ?, \
         submitter_email = ?, keywords = ?, seo_title = ?, seo_description = ?, \
         published_at = CASE WHEN ? = 'published' AND published_at IS NULL THEN ? ELSE published_at END, updated_at = ? WHERE id = ?",
    )
    .bind(&slug).bind(&i.title).bind(&i.status).bind(i.company_id.clone()).bind(i.category_id.clone()).bind(i.job_types.join(","))
    .bind(&i.workplace).bind(&i.city).bind(&i.region).bind(&i.country).bind(&i.remote_region).bind(i.salary_min_cents).bind(i.salary_max_cents)
    .bind(&i.salary_period).bind(i64::from(i.salary_hidden)).bind(&i.experience).bind(i.positions).bind(&i.summary).bind(&i.description)
    .bind(&i.description_lexical).bind(&i.description_html).bind(i.skills.join(", ")).bind(&i.benefits).bind(i.questions.join("\n"))
    .bind(&i.apply_method).bind(&i.apply_email).bind(&i.apply_url).bind(&i.deadline).bind(&i.expires_at).bind(i64::from(i.featured))
    .bind(i64::from(i.filled)).bind(&i.submitter_name).bind(&i.submitter_email).bind(&i.keywords).bind(&i.seo_title).bind(&i.seo_description)
    .bind(&i.status).bind(&now).bind(&now).bind(id)
    .execute(pool)
    .await
    .map_err(dberr)?;
    Ok(())
}

/// The form a stored job would submit — for duplicating and for one-field
/// changes from the list.
pub fn input_of(j: &Job) -> JobInput {
    JobInput {
        title: j.title.clone(),
        slug: j.slug.clone(),
        status: j.status.clone(),
        company_id: j.company_id.clone(),
        category_id: j.category_id.clone(),
        job_types: j.type_keys().into_iter().map(str::to_string).collect(),
        workplace: j.workplace.clone(),
        city: j.city.clone(),
        region: j.region.clone(),
        country: j.country.clone(),
        remote_region: j.remote_region.clone(),
        salary_min_cents: j.salary_min_cents,
        salary_max_cents: j.salary_max_cents,
        salary_period: j.salary_period.clone(),
        salary_hidden: j.salary_hidden != 0,
        experience: j.experience.clone(),
        positions: j.positions,
        summary: j.summary.clone(),
        description: j.description.clone(),
        description_lexical: j.description_lexical.clone(),
        description_html: j.description_html.clone(),
        skills: j.skill_list(),
        benefits: j.benefits.clone(),
        questions: j.question_list(),
        apply_method: j.apply_method.clone(),
        apply_email: j.apply_email.clone(),
        apply_url: j.apply_url.clone(),
        deadline: j.deadline.clone(),
        expires_at: j.expires_at.clone(),
        featured: j.featured != 0,
        filled: j.filled != 0,
        submitter_name: j.submitter_name.clone(),
        submitter_email: j.submitter_email.clone(),
        keywords: j.keywords.clone(),
        seo_title: j.seo_title.clone(),
        seo_description: j.seo_description.clone(),
    }
}

/// A copy as a draft, "(copy)" in the title, no views or applications, and
/// a fresh listing period from today.
pub async fn duplicate(pool: &Db, id: &str, duration_days: i64) -> Result<Option<String>> {
    let Some(j) = find(pool, id).await else { return Ok(None) };
    let mut i = input_of(&j);
    i.title = format!("{} (copy)", j.title).chars().take(rules::MAX_TITLE).collect();
    i.slug = vuuut_core::directory::slugify(&i.title);
    i.status = "draft".into();
    i.featured = false;
    i.filled = false;
    i.deadline = String::new();
    i.expires_at = rules::date_after(&today(), duration_days);
    insert(pool, &i).await.map(Some)
}

/// One-field changes from the list and the review queue: publish, close,
/// mark filled, renew. Approving a job sent in from the site also shows
/// its (new) company.
pub async fn set_state(
    pool: &Db,
    id: &str,
    status: Option<&str>,
    filled: Option<bool>,
    renew_days: Option<i64>,
) -> Result<()> {
    let Some(j) = find(pool, id).await else { return Ok(()) };
    let mut i = input_of(&j);
    if let Some(s) = status {
        i.status = rules::Status::from_key(s).key().into();
    }
    if let Some(f) = filled {
        i.filled = f;
    }
    if let Some(days) = renew_days {
        i.expires_at = rules::date_after(&today(), days.max(1));
    }
    update(pool, id, &i).await?;
    if i.status == "published" {
        if let Some(c) = &j.company_id {
            sqlx::query("UPDATE job_companies SET status = 'active' WHERE id = ? AND status = 'pending'")
                .bind(c)
                .execute(pool)
                .await
                .map_err(dberr)?;
        }
    }
    Ok(())
}

/// The job goes; its applications stay (they are somebody's CV), marked
/// with no job.
pub async fn delete(pool: &Db, id: &str) -> Result<()> {
    touch();
    sqlx::query("UPDATE job_applications SET job_id = NULL WHERE job_id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    sqlx::query("DELETE FROM jobs WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

/// Jobs sent in from the site by one address since `since` — the daily cap.
pub async fn submissions_since(pool: &Db, email: &str, since: &str) -> i64 {
    sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM jobs WHERE LOWER(submitter_email) = ? AND created_at >= ?")
        .bind(email.to_lowercase())
        .bind(since)
        .fetch_one(pool)
        .await
        .unwrap_or(0)
}

pub async fn add_view(pool: &Db, id: &str) {
    let _ = sqlx::query("UPDATE jobs SET views = views + 1 WHERE id = ?").bind(id).execute(pool).await;
}

/// A search over jobs. `public` limits it to what visitors may see today.
#[derive(Debug, Clone, Default)]
pub struct Browse<'a> {
    pub terms: &'a [String],
    pub status: Option<&'a str>,
    pub company_id: Option<&'a str>,
    pub category_id: Option<&'a str>,
    pub job_type: Option<&'a str>,
    pub workplace: Option<&'a str>,
    pub experience: Option<&'a str>,
    /// Free text matched against the city, region, country and remote region.
    pub location: Option<&'a str>,
    /// Lowest acceptable top of the range, cents a year.
    pub min_salary: i64,
    pub featured_only: bool,
    /// Published since (`YYYY-MM-DD HH:MM:SS`) — new matches for alerts.
    pub since: Option<&'a str>,
    /// Only expired ones (staff list filter).
    pub expired_only: bool,
    /// Published, not expired, and not filled when `hide_filled`.
    pub public: bool,
    pub hide_filled: bool,
    /// One of `vuuut_core::jobs::SORTS`, or `title`/`updated`/`views` for staff.
    pub sort: &'a str,
    pub limit: i64,
    pub offset: i64,
}

/// The top of a job's range (or its floor when it has no top), per year.
const YEARLY: &str = "(CASE WHEN salary_max_cents > 0 THEN salary_max_cents ELSE salary_min_cents END) * \
(CASE salary_period WHEN 'month' THEN 12 WHEN 'week' THEN 52 WHEN 'day' THEN 260 WHEN 'hour' THEN 2080 ELSE 1 END)";

fn where_clause(b: &Browse) -> (String, Vec<Bind>) {
    let mut sql = String::from(" WHERE 1 = 1");
    let mut binds: Vec<Bind> = Vec::new();
    let today = today();
    for t in b.terms {
        let like = format!("%{}%", t.replace(['%', '_'], ""));
        sql.push_str(" AND (LOWER(title) LIKE ? OR LOWER(summary) LIKE ? OR LOWER(skills) LIKE ? OR LOWER(keywords) LIKE ? OR LOWER(city) LIKE ? OR company_id IN (SELECT id FROM job_companies WHERE LOWER(name) LIKE ?))");
        for _ in 0..6 {
            binds.push(Bind::S(like.clone()));
        }
    }
    if b.public {
        sql.push_str(" AND status = 'published' AND (expires_at = '' OR expires_at >= ?)");
        binds.push(Bind::S(today.clone()));
        if b.hide_filled {
            sql.push_str(" AND filled = 0");
        }
    } else if let Some(s) = b.status {
        sql.push_str(" AND status = ?");
        binds.push(Bind::S(s.into()));
    }
    if b.expired_only {
        sql.push_str(" AND expires_at <> '' AND expires_at < ?");
        binds.push(Bind::S(today));
    }
    for (col, v) in [
        ("company_id", b.company_id),
        ("category_id", b.category_id),
        ("workplace", b.workplace),
        ("experience", b.experience),
    ] {
        if let Some(v) = v {
            sql.push_str(&format!(" AND {col} = ?"));
            binds.push(Bind::S(v.into()));
        }
    }
    if let Some(t) = b.job_type {
        // Whole keys only; spelt out because `||` is not MySQL's operator.
        sql.push_str(" AND (job_types = ? OR job_types LIKE ? OR job_types LIKE ? OR job_types LIKE ?)");
        for pattern in [t.to_string(), format!("{t},%"), format!("%,{t}"), format!("%,{t},%")] {
            binds.push(Bind::S(pattern));
        }
    }
    if let Some(l) = b.location.map(str::trim).filter(|l| !l.is_empty()) {
        let like = format!("%{}%", l.to_lowercase().replace(['%', '_'], ""));
        sql.push_str(
            " AND (LOWER(city) LIKE ? OR LOWER(region) LIKE ? OR LOWER(country) LIKE ? OR LOWER(remote_region) LIKE ?",
        );
        for _ in 0..4 {
            binds.push(Bind::S(like.clone()));
        }
        // "remote" as a place finds remote jobs too.
        if l.eq_ignore_ascii_case("remote") || l.eq_ignore_ascii_case("anywhere") {
            sql.push_str(" OR workplace = 'remote'");
        }
        sql.push(')');
    }
    if b.min_salary > 0 {
        sql.push_str(&format!(" AND salary_hidden = 0 AND {YEARLY} >= ?"));
        binds.push(Bind::I(b.min_salary));
    }
    if b.featured_only {
        sql.push_str(" AND featured = 1");
    }
    if let Some(t) = b.since {
        sql.push_str(" AND published_at IS NOT NULL AND published_at >= ?");
        binds.push(Bind::S(t.into()));
    }
    (sql, binds)
}

fn order_by(sort: &str) -> String {
    match sort {
        "newest" => "COALESCE(published_at, created_at) DESC, id DESC".into(),
        "salary" => format!("salary_hidden ASC, {YEARLY} DESC, id DESC"),
        // Jobs with no closing date last.
        "closing" => "CASE WHEN deadline = '' THEN 1 ELSE 0 END, deadline ASC, id DESC".into(),
        "title" => "title ASC, id ASC".into(),
        "updated" => "updated_at DESC, id DESC".into(),
        "views" => "views DESC, id DESC".into(),
        "applications" => "applications DESC, id DESC".into(),
        // Open before filled, featured first, newest.
        _ => "filled ASC, featured DESC, COALESCE(published_at, created_at) DESC, id DESC".into(),
    }
}

/// One page of matches and the total.
pub async fn browse(pool: &Db, b: &Browse<'_>) -> Result<(Vec<Job>, i64)> {
    let (clause, binds) = where_clause(b);
    let count_sql = format!("SELECT COUNT(*) FROM jobs{clause}");
    let mut count = sqlx::query_scalar::<_, i64>(&count_sql);
    for v in &binds {
        count = match v {
            Bind::S(s) => count.bind(s.clone()),
            Bind::I(n) => count.bind(*n),
        };
    }
    let total = count.fetch_one(pool).await.map_err(dberr)?;
    let sql = format!("SELECT {COLS} FROM jobs{clause} ORDER BY {} LIMIT ? OFFSET ?", order_by(b.sort));
    let mut q = sqlx::query_as::<_, Job>(&sql);
    for v in &binds {
        q = match v {
            Bind::S(s) => q.bind(s.clone()),
            Bind::I(n) => q.bind(*n),
        };
    }
    let rows = q.bind(b.limit.clamp(1, 1000)).bind(b.offset.max(0)).fetch_all(pool).await.map_err(dberr)?;
    Ok((rows, total))
}

/// Places with jobs on the board, and how many — the location suggestions.
pub async fn locations(pool: &Db) -> Vec<(String, i64)> {
    sqlx::query_as::<_, (String, i64)>("SELECT city, COUNT(*) FROM jobs WHERE status = 'published' AND (expires_at = '' OR expires_at >= ?) AND city <> '' GROUP BY city ORDER BY COUNT(*) DESC, city LIMIT 200")
        .bind(today())
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

/// `status:…`, `live`, `expired`, `filled`, `featured` → how many.
pub async fn counts(pool: &Db) -> HashMap<String, i64> {
    let mut out = HashMap::new();
    for (k, n) in sqlx::query_as::<_, (String, i64)>("SELECT status, COUNT(*) FROM jobs GROUP BY status")
        .fetch_all(pool)
        .await
        .unwrap_or_default()
    {
        out.insert(format!("status:{k}"), n);
    }
    let t = today();
    let one = |sql: &'static str| {
        let t = t.clone();
        async move { sqlx::query_scalar::<_, i64>(sql).bind(t).fetch_one(pool).await.unwrap_or(0) }
    };
    out.insert(
        "live".into(),
        one("SELECT COUNT(*) FROM jobs WHERE status = 'published' AND (expires_at = '' OR expires_at >= ?)").await,
    );
    out.insert("open".into(), one("SELECT COUNT(*) FROM jobs WHERE status = 'published' AND filled = 0 AND (expires_at = '' OR expires_at >= ?)").await);
    out.insert(
        "expired".into(),
        one("SELECT COUNT(*) FROM jobs WHERE status = 'published' AND expires_at <> '' AND expires_at < ?").await,
    );
    out.insert(
        "filled".into(),
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM jobs WHERE filled = 1").fetch_one(pool).await.unwrap_or(0),
    );
    out
}

/// Live jobs expiring within `days` days (today included), soonest first.
pub async fn expiring(pool: &Db, days: i64, limit: i64) -> Vec<Job> {
    let t = today();
    let until = rules::date_after(&t, days.max(1));
    sqlx::query_as::<_, Job>(&format!("SELECT {COLS} FROM jobs WHERE status = 'published' AND expires_at <> '' AND expires_at >= ? AND expires_at <= ? ORDER BY expires_at, id LIMIT ?"))
        .bind(t)
        .bind(until)
        .bind(limit)
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

pub async fn total_views(pool: &Db) -> i64 {
    // Summed in Rust: SUM() is DECIMAL on MySQL.
    sqlx::query_scalar::<_, i64>("SELECT views FROM jobs").fetch_all(pool).await.unwrap_or_default().into_iter().sum()
}

// ---------------------------------------------------------------------------
// applications
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Application {
    pub id: String,
    pub job_id: Option<String>,
    pub company_id: Option<String>,
    pub status: String,
    pub name: String,
    pub email: String,
    pub phone: String,
    pub location: String,
    pub linkedin: String,
    pub portfolio: String,
    #[sqlx(try_from = "Text")]
    pub cover_letter: String,
    #[sqlx(try_from = "Text")]
    pub answers: String,
    pub resume_path: String,
    pub resume_name: String,
    pub resume_type: String,
    pub resume_size: i64,
    pub rating: i64,
    #[sqlx(try_from = "Text")]
    pub note: String,
    pub created_at: String,
    pub updated_at: String,
    /// The job's title, or empty when it has been deleted.
    pub job_title: String,
    pub job_slug: String,
}

impl Application {
    pub fn answer_list(&self) -> Vec<rules::Answer> {
        rules::answers_from_json(&self.answers)
    }
    pub fn has_resume(&self) -> bool {
        rules::valid_resume_path(&self.resume_path)
    }
}

/// A stored CV: where it is under `content/data/job-resumes/`, what it was
/// called, its type and size.
#[derive(Debug, Clone, Default)]
pub struct Resume {
    pub path: String,
    pub name: String,
    pub mime: String,
    pub size: i64,
}

const APPLICATION_COLS: &str = "a.id, a.job_id, a.company_id, a.status, a.name, a.email, a.phone, a.location, a.linkedin, a.portfolio, \
COALESCE(a.cover_letter, '') AS cover_letter, COALESCE(a.answers, '') AS answers, a.resume_path, a.resume_name, a.resume_type, a.resume_size, \
a.rating, COALESCE(a.note, '') AS note, a.created_at, a.updated_at, COALESCE(j.title, '') AS job_title, COALESCE(j.slug, '') AS job_slug";

/// Store an application and recount its job's applications. Returns its id.
pub async fn insert_application(pool: &Db, job: &Job, a: &ApplicationInput, resume: Option<&Resume>) -> Result<String> {
    let id = ids::new_id();
    let now = dates::now_db();
    let r = resume.cloned().unwrap_or_default();
    sqlx::query("INSERT INTO job_applications (id, job_id, company_id, status, name, email, phone, location, linkedin, portfolio, cover_letter, answers, resume_path, resume_name, resume_type, resume_size, rating, note, created_at, updated_at) VALUES (?,?,?,'new',?,?,?,?,?,?,?,?,?,?,?,?,0,'',?,?)")
        .bind(&id).bind(&job.id).bind(job.company_id.clone()).bind(&a.name).bind(&a.email).bind(&a.phone).bind(&a.location).bind(&a.linkedin)
        .bind(&a.portfolio).bind(&a.cover_letter).bind(serde_json::to_string(&a.answers).unwrap_or_else(|_| "[]".into()))
        .bind(&r.path).bind(&r.name).bind(&r.mime).bind(r.size).bind(&now).bind(&now)
        .execute(pool).await.map_err(dberr)?;
    recount(pool, &job.id).await?;
    Ok(id)
}

async fn recount(pool: &Db, job_id: &str) -> Result<()> {
    sqlx::query("UPDATE jobs SET applications = (SELECT COUNT(*) FROM job_applications WHERE job_id = ?) WHERE id = ?")
        .bind(job_id)
        .bind(job_id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

#[derive(Debug, Clone, Default)]
pub struct ApplicationQuery<'a> {
    pub status: Option<&'a str>,
    pub job_id: Option<&'a str>,
    pub company_id: Option<&'a str>,
    /// Name or email contains.
    pub q: Option<&'a str>,
    pub min_rating: i64,
    pub limit: i64,
    pub offset: i64,
}

pub async fn browse_applications(pool: &Db, q: &ApplicationQuery<'_>) -> (Vec<Application>, i64) {
    let mut clause = String::from(" WHERE 1 = 1");
    let mut binds: Vec<Bind> = Vec::new();
    if let Some(s) = q.status {
        clause.push_str(" AND a.status = ?");
        binds.push(Bind::S(s.into()));
    }
    if let Some(j) = q.job_id {
        clause.push_str(" AND a.job_id = ?");
        binds.push(Bind::S(j.into()));
    }
    if let Some(c) = q.company_id {
        clause.push_str(" AND a.company_id = ?");
        binds.push(Bind::S(c.into()));
    }
    if let Some(text) = q.q.map(str::trim).filter(|t| !t.is_empty()) {
        let like = format!("%{}%", text.to_lowercase().replace(['%', '_'], ""));
        clause.push_str(" AND (LOWER(a.name) LIKE ? OR LOWER(a.email) LIKE ?)");
        binds.push(Bind::S(like.clone()));
        binds.push(Bind::S(like));
    }
    if q.min_rating > 0 {
        clause.push_str(" AND a.rating >= ?");
        binds.push(Bind::I(q.min_rating));
    }
    let count_sql = format!("SELECT COUNT(*) FROM job_applications a{clause}");
    let mut count = sqlx::query_scalar::<_, i64>(&count_sql);
    for b in &binds {
        count = match b {
            Bind::S(s) => count.bind(s.clone()),
            Bind::I(n) => count.bind(*n),
        };
    }
    let total = count.fetch_one(pool).await.unwrap_or(0);
    let sql = format!("SELECT {APPLICATION_COLS} FROM job_applications a LEFT JOIN jobs j ON j.id = a.job_id{clause} ORDER BY a.created_at DESC, a.id DESC LIMIT ? OFFSET ?");
    let mut rows = sqlx::query_as::<_, Application>(&sql);
    for b in &binds {
        rows = match b {
            Bind::S(s) => rows.bind(s.clone()),
            Bind::I(n) => rows.bind(*n),
        };
    }
    let rows = rows.bind(q.limit.clamp(1, 5000)).bind(q.offset.max(0)).fetch_all(pool).await.unwrap_or_default();
    (rows, total)
}

pub async fn find_application(pool: &Db, id: &str) -> Option<Application> {
    sqlx::query_as::<_, Application>(&format!(
        "SELECT {APPLICATION_COLS} FROM job_applications a LEFT JOIN jobs j ON j.id = a.job_id WHERE a.id = ?"
    ))
    .bind(id)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()
}

pub async fn save_application(pool: &Db, id: &str, status: &str, rating: i64, note: &str) -> Result<()> {
    sqlx::query("UPDATE job_applications SET status = ?, rating = ?, note = ?, updated_at = ? WHERE id = ?")
        .bind(rules::stage(status))
        .bind(rating.clamp(0, 5))
        .bind(note)
        .bind(dates::now_db())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn set_stage(pool: &Db, id: &str, status: &str) -> Result<()> {
    sqlx::query("UPDATE job_applications SET status = ?, updated_at = ? WHERE id = ?")
        .bind(rules::stage(status))
        .bind(dates::now_db())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

/// Delete an application. Returns its CV's stored path (if any) so the
/// caller can remove the file.
pub async fn delete_application(pool: &Db, id: &str) -> Result<Option<String>> {
    let found = find_application(pool, id).await;
    sqlx::query("DELETE FROM job_applications WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    if let Some(job) = found.as_ref().and_then(|a| a.job_id.clone()) {
        recount(pool, &job).await?;
    }
    Ok(found.map(|a| a.resume_path).filter(|p| !p.is_empty()))
}

/// `status` → how many.
pub async fn application_counts(pool: &Db, job_id: Option<&str>) -> HashMap<String, i64> {
    let rows = match job_id {
        Some(j) => {
            sqlx::query_as::<_, (String, i64)>(
                "SELECT status, COUNT(*) FROM job_applications WHERE job_id = ? GROUP BY status",
            )
            .bind(j)
            .fetch_all(pool)
            .await
        }
        None => {
            sqlx::query_as::<_, (String, i64)>("SELECT status, COUNT(*) FROM job_applications GROUP BY status")
                .fetch_all(pool)
                .await
        }
    };
    rows.unwrap_or_default().into_iter().collect()
}

/// Applications from one address since `since` — the daily cap.
pub async fn applications_since(pool: &Db, email: &str, since: &str) -> i64 {
    sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM job_applications WHERE LOWER(email) = ? AND created_at >= ?")
        .bind(email.to_lowercase())
        .bind(since)
        .fetch_one(pool)
        .await
        .unwrap_or(0)
}

/// Has this address already applied for this job?
pub async fn already_applied(pool: &Db, job_id: &str, email: &str) -> bool {
    sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM job_applications WHERE job_id = ? AND LOWER(email) = ?")
        .bind(job_id)
        .bind(email.to_lowercase())
        .fetch_one(pool)
        .await
        .unwrap_or(0)
        > 0
}

/// Applications per day since `since` (`YYYY-MM-DD`, n).
pub async fn applications_per_day(pool: &Db, since: &str) -> Vec<(String, i64)> {
    sqlx::query_as::<_, (String, i64)>("SELECT SUBSTR(created_at, 1, 10) AS d, COUNT(*) FROM job_applications WHERE created_at >= ? GROUP BY SUBSTR(created_at, 1, 10)")
        .bind(since)
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

/// Every stored CV path — for the sample remover and tests.
pub async fn resume_paths(pool: &Db) -> Vec<String> {
    sqlx::query_scalar::<_, String>("SELECT resume_path FROM job_applications WHERE resume_path <> ''")
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

// ---------------------------------------------------------------------------
// alerts
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Alert {
    pub id: String,
    pub email: String,
    pub keywords: String,
    pub category_id: Option<String>,
    pub job_type: String,
    pub workplace: String,
    pub location: String,
    pub frequency: String,
    pub status: String,
    pub token: String,
    pub last_sent_at: Option<String>,
    pub created_at: String,
}

impl Alert {
    pub fn input(&self) -> AlertInput {
        AlertInput {
            email: self.email.clone(),
            keywords: self.keywords.clone(),
            category_id: self.category_id.clone(),
            job_type: self.job_type.clone(),
            workplace: self.workplace.clone(),
            location: self.location.clone(),
            frequency: self.frequency.clone(),
        }
    }
}

const ALERT_COLS: &str = "id, email, keywords, category_id, job_type, workplace, location, frequency, status, token, last_sent_at, created_at";

/// Store an alert waiting for confirmation and return it. The same address
/// asking for the same search again gets the existing one back (with a new
/// token if it was never confirmed), so the form cannot be used to pile up
/// rows — or confirmation emails — for one person.
pub async fn upsert_alert(pool: &Db, a: &AlertInput) -> Result<Alert> {
    let existing = sqlx::query_as::<_, Alert>(&format!(
        "SELECT {ALERT_COLS} FROM job_alerts WHERE LOWER(email) = ? AND keywords = ? AND COALESCE(category_id, '') = ? AND job_type = ? AND workplace = ? AND location = ?"
    ))
    .bind(a.email.to_lowercase())
    .bind(&a.keywords)
    .bind(a.category_id.clone().unwrap_or_default())
    .bind(&a.job_type)
    .bind(&a.workplace)
    .bind(&a.location)
    .fetch_optional(pool)
    .await
    .map_err(dberr)?;
    let now = dates::now_db();
    if let Some(mut e) = existing {
        sqlx::query("UPDATE job_alerts SET frequency = ?, updated_at = ? WHERE id = ?")
            .bind(&a.frequency)
            .bind(&now)
            .bind(&e.id)
            .execute(pool)
            .await
            .map_err(dberr)?;
        e.frequency = a.frequency.clone();
        return Ok(e);
    }
    let id = ids::new_id();
    let token = ids::random_hex(24);
    sqlx::query("INSERT INTO job_alerts (id, email, keywords, category_id, job_type, workplace, location, frequency, status, token, last_sent_at, created_at, updated_at) VALUES (?,?,?,?,?,?,?,?,'pending',?,NULL,?,?)")
        .bind(&id).bind(a.email.to_lowercase()).bind(&a.keywords).bind(a.category_id.clone()).bind(&a.job_type).bind(&a.workplace).bind(&a.location).bind(&a.frequency).bind(&token).bind(&now).bind(&now)
        .execute(pool).await.map_err(dberr)?;
    sqlx::query_as::<_, Alert>(&format!("SELECT {ALERT_COLS} FROM job_alerts WHERE id = ?"))
        .bind(&id)
        .fetch_one(pool)
        .await
        .map_err(dberr)
}

pub async fn alert_by_token(pool: &Db, token: &str) -> Option<Alert> {
    if token.len() != 48 || !token.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    sqlx::query_as::<_, Alert>(&format!("SELECT {ALERT_COLS} FROM job_alerts WHERE token = ?"))
        .bind(token)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

/// Confirm an alert. Its first email covers jobs posted from now on, not
/// the whole board.
pub async fn confirm_alert(pool: &Db, id: &str) -> Result<()> {
    let now = dates::now_db();
    sqlx::query("UPDATE job_alerts SET status = 'active', last_sent_at = COALESCE(last_sent_at, ?), updated_at = ? WHERE id = ?").bind(&now).bind(&now).bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

pub async fn delete_alert(pool: &Db, id: &str) -> Result<()> {
    sqlx::query("DELETE FROM job_alerts WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

pub async fn alerts(pool: &Db, limit: i64) -> Vec<Alert> {
    sqlx::query_as::<_, Alert>(&format!(
        "SELECT {ALERT_COLS} FROM job_alerts ORDER BY created_at DESC, id DESC LIMIT ?"
    ))
    .bind(limit)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

pub async fn active_alerts(pool: &Db) -> Vec<Alert> {
    sqlx::query_as::<_, Alert>(&format!(
        "SELECT {ALERT_COLS} FROM job_alerts WHERE status = 'active' ORDER BY last_sent_at, id"
    ))
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

/// `pending` / `active` → how many.
pub async fn alert_counts(pool: &Db) -> HashMap<String, i64> {
    sqlx::query_as::<_, (String, i64)>("SELECT status, COUNT(*) FROM job_alerts GROUP BY status")
        .fetch_all(pool)
        .await
        .unwrap_or_default()
        .into_iter()
        .collect()
}

pub async fn mark_alert_sent(pool: &Db, id: &str, at: &str) -> Result<()> {
    sqlx::query("UPDATE job_alerts SET last_sent_at = ? WHERE id = ?")
        .bind(at)
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

/// Unconfirmed alerts from one address since `since` — the sign-up cap.
pub async fn alerts_since(pool: &Db, email: &str, since: &str) -> i64 {
    sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM job_alerts WHERE LOWER(email) = ? AND created_at >= ?")
        .bind(email.to_lowercase())
        .bind(since)
        .fetch_one(pool)
        .await
        .unwrap_or(0)
}

// ---------------------------------------------------------------------------
// what themes see
// ---------------------------------------------------------------------------

/// A public address on the board, wherever Settings moved it.
fn link(s: &rules::Settings, internal: &str) -> String {
    vuuut_core::url::base(&s.paths.public_path(internal))
}

/// A colour (a hue, 0–359) for a company with no logo, picked from its name
/// so it stays the same everywhere.
pub fn name_hue(name: &str) -> u32 {
    name.bytes().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32)) % 360
}

/// A job category as themes see it. `count` is its open jobs.
pub fn category_json(s: &rules::Settings, c: &Category, count: i64) -> serde_json::Value {
    serde_json::json!({
        "id": c.id, "name": c.name, "slug": c.slug, "description": c.description, "tint": c.tint, "count": count,
        "url": link(s, &format!("/jobs/category/{}/", c.slug)),
    })
}

/// A company as themes see it. `open` is how many jobs it has on the board.
pub fn company_json(s: &rules::Settings, c: &Company, open: i64) -> serde_json::Value {
    let opt = |v: &str| if v.is_empty() { serde_json::Value::Null } else { serde_json::json!(v) };
    serde_json::json!({
        "id": c.id, "name": c.name, "slug": c.slug, "tagline": c.tagline,
        "description": c.description, "description_html": vuuut_core::directory::paragraphs(&c.description),
        "logo": opt(&c.logo), "initials": c.initials(), "hue": name_hue(&c.name),
        "website": opt(&c.website), "linkedin": opt(&c.linkedin), "twitter": opt(&c.twitter),
        "industry": c.industry, "size": c.size, "location": c.location, "featured": c.featured != 0,
        "open_jobs": open, "url": link(s, &format!("/jobs/company/{}/", c.slug)),
    })
}

/// A job as themes see it. Only a company that isn't pending is named, and
/// the salary only when Settings show salaries and the job doesn't hide it.
pub fn job_json(
    s: &rules::Settings,
    j: &Job,
    company: Option<&Company>,
    category: Option<&Category>,
    today: &str,
) -> serde_json::Value {
    let company = company.filter(|c| c.status != "pending");
    let fresh = j
        .published_at
        .as_deref()
        .and_then(dates::from_db_string)
        .is_some_and(|t| chrono::Utc::now() - t < chrono::Duration::days(3));
    let w = j.workplace();
    let salary = if s.show_salary { j.salary_label(&s.currency) } else { String::new() };
    let salary_short = if s.show_salary { j.salary_short(&s.currency) } else { String::new() };
    serde_json::json!({
        "id": j.id, "slug": j.slug, "title": j.title, "url": link(s, &format!("/jobs/{}/", j.slug)), "summary": j.summary,
        "company": company.map(|c| serde_json::json!({ "name": c.name, "slug": c.slug, "url": link(s, &format!("/jobs/company/{}/", c.slug)), "logo": if c.logo.is_empty() { serde_json::Value::Null } else { serde_json::json!(c.logo) }, "initials": c.initials(), "hue": name_hue(&c.name), "tagline": c.tagline })),
        "category": category.map(|c| serde_json::json!({ "name": c.name, "slug": c.slug, "tint": c.tint, "url": link(s, &format!("/jobs/category/{}/", c.slug)) })),
        "tint": category.map(|c| c.tint.as_str()).unwrap_or("blue"),
        "types": j.type_labels(), "type_keys": j.type_keys(),
        "workplace": w.key(), "workplace_label": w.label(),
        "remote": w == rules::Workplace::Remote, "hybrid": w == rules::Workplace::Hybrid, "onsite": w == rules::Workplace::Onsite,
        "location": j.location_label(), "city": j.city, "country": j.country,
        "salary": salary, "salary_short": salary_short,
        "level": rules::experience_label(&j.experience), "positions": j.positions,
        "featured": j.is_featured(), "filled": j.is_filled(), "new": fresh && !j.is_filled(), "open": j.is_open(today),
        "posted": j.published_at.as_deref().map(|p| rules::posted_ago(p, today)).unwrap_or_default(),
        "published_at": j.published_at, "deadline": j.deadline,
        "skills": j.skill_list(), "benefits": j.benefit_list(), "apply_method": j.apply_method,
    })
}
