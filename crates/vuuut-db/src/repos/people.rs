//! Team & People (Tools → Team & People): the one profile of each person the
//! apps show.
//!
//! The apps keep their own rows (`booking_staff`, `property_agents`,
//! `podcast_people`, `portfolio_team`, `ims_staff`) for what only they need,
//! linked by `person_id`, plus a copy of the profile columns. [`save`]
//! refreshes every copy ([`mirror`]), so the apps' pages, `{{#get}}`
//! resources and themes keep reading their own table.
//!
//! Every app's own save ends with [`ensure_for_app`]: a row saved by a demo
//! sample, an import or anything else that never heard of people gets a
//! person — the one with the same email or address, or a new one made from
//! the row — so nothing is ever left out of the team.

use super::dberr;
use crate::types::Text;
use crate::Db;
use std::collections::HashMap;
use vuuut_core::people::{self as rules, PersonInput, View};
use vuuut_core::{dates, ids, GhostError, Result};

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Person {
    pub id: String,
    pub slug: String,
    pub name: String,
    pub title: String,
    pub bio: String,
    pub photo: String,
    pub email: String,
    pub phone: String,
    pub website: String,
    pub links: String,
    pub status: String,
    pub sort_order: i64,
    pub created_at: String,
    pub updated_at: String,
}

impl Person {
    pub fn links(&self) -> Vec<String> {
        self.links.lines().map(str::trim).filter(|l| !l.is_empty()).map(str::to_string).collect()
    }
    pub fn initials(&self) -> String {
        rules::initials(&self.name)
    }
    pub fn is_active(&self) -> bool {
        self.status != "hidden"
    }
    pub fn view(&self, apps: Vec<String>) -> View {
        View {
            id: self.id.clone(),
            slug: self.slug.clone(),
            name: self.name.clone(),
            title: self.title.clone(),
            bio: self.bio.clone(),
            photo: self.photo.clone(),
            email: self.email.clone(),
            phone: self.phone.clone(),
            website: self.website.clone(),
            links: self.links(),
            apps,
        }
    }
}

const COLS: &str = "id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at";

/// Where each app keeps its people, and which of its columns hold the
/// profile: (app, table, title column, has email, has phone, has website,
/// has links).
struct AppTable {
    app: &'static str,
    table: &'static str,
    title: &'static str,
    email: bool,
    phone: bool,
    website: bool,
    links: bool,
}

const TABLES: &[AppTable] = &[
    AppTable { app: "booking", table: "booking_staff", title: "title", email: true, phone: true, website: false, links: false },
    AppTable { app: "properties", table: "property_agents", title: "title", email: true, phone: true, website: true, links: false },
    AppTable { app: "podcast", table: "podcast_people", title: "title", email: false, phone: false, website: true, links: true },
    AppTable { app: "portfolio", table: "portfolio_team", title: "role", email: true, phone: false, website: false, links: true },
    AppTable { app: "ims", table: "ims_staff", title: "designation", email: true, phone: true, website: false, links: false },
];

fn table(app: &str) -> Option<&'static AppTable> {
    TABLES.iter().find(|t| t.app == app)
}

pub async fn list(pool: &Db, include_hidden: bool) -> Vec<Person> {
    let f = if include_hidden { "" } else { " WHERE status = 'active'" };
    sqlx::query_as::<_, Person>(&format!("SELECT {COLS} FROM people{f} ORDER BY sort_order, name")).fetch_all(pool).await.unwrap_or_default()
}

pub async fn find(pool: &Db, id: &str) -> Option<Person> {
    sqlx::query_as::<_, Person>(&format!("SELECT {COLS} FROM people WHERE id = ?")).bind(id).fetch_optional(pool).await.ok().flatten()
}

pub async fn by_slug(pool: &Db, slug: &str) -> Option<Person> {
    sqlx::query_as::<_, Person>(&format!("SELECT {COLS} FROM people WHERE slug = ?")).bind(slug).fetch_optional(pool).await.ok().flatten()
}

pub async fn count(pool: &Db) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM people").fetch_one(pool).await.unwrap_or(0)
}

/// The apps a person is in, each with the app's own row id.
pub async fn memberships(pool: &Db, person_id: &str) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    for t in TABLES {
        let rows: Vec<String> = sqlx::query_scalar(&format!("SELECT id FROM {} WHERE person_id = ?", t.table)).bind(person_id).fetch_all(pool).await.unwrap_or_default();
        out.extend(rows.into_iter().map(|id| (t.app, id)));
    }
    out
}

/// Every person's apps, for the list.
pub async fn all_memberships(pool: &Db) -> HashMap<String, Vec<String>> {
    let mut out: HashMap<String, Vec<String>> = HashMap::new();
    for t in TABLES {
        let rows: Vec<String> = sqlx::query_scalar(&format!("SELECT person_id FROM {} WHERE person_id <> ''", t.table)).fetch_all(pool).await.unwrap_or_default();
        for p in rows {
            let apps = out.entry(p).or_default();
            if !apps.iter().any(|a| a == t.app) {
                apps.push(t.app.to_string());
            }
        }
    }
    out
}

/// The app's row for this person, if they are in it.
pub async fn app_row(pool: &Db, app: &str, person_id: &str) -> Option<String> {
    let t = table(app)?;
    sqlx::query_scalar(&format!("SELECT id FROM {} WHERE person_id = ? LIMIT 1", t.table)).bind(person_id).fetch_optional(pool).await.ok().flatten()
}

/// The person an app's row belongs to.
pub async fn person_of(pool: &Db, app: &str, row_id: &str) -> Option<Person> {
    let t = table(app)?;
    let pid: String = sqlx::query_scalar(&format!("SELECT person_id FROM {} WHERE id = ?", t.table)).bind(row_id).fetch_optional(pool).await.ok().flatten()?;
    if pid.is_empty() { None } else { find(pool, &pid).await }
}

async fn unique_slug(pool: &Db, wanted: &str, except: &str) -> String {
    let base = if wanted.is_empty() { "person".to_string() } else { wanted.to_string() };
    let mut candidate = base.clone();
    for n in 2..500 {
        let taken: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM people WHERE slug = ? AND id <> ?").bind(&candidate).bind(except).fetch_one(pool).await.unwrap_or(0);
        if taken == 0 {
            return candidate;
        }
        candidate = format!("{base}-{n}");
    }
    format!("{base}-{}", ids::new_id())
}

/// Add or update a person, then refresh every app's copy of the profile.
pub async fn save(pool: &Db, id: Option<&str>, i: &PersonInput) -> Result<String> {
    let now = dates::now_db();
    let id = match id {
        Some(id) => id.to_string(),
        None => {
            let id = ids::new_id();
            sqlx::query("INSERT INTO people (id, slug, name, created_at, updated_at) VALUES (?,?,?,?,?)").bind(&id).bind(ids::new_id()).bind(&i.name).bind(&now).bind(&now).execute(pool).await.map_err(dberr)?;
            id
        }
    };
    let slug = unique_slug(pool, &i.slug, &id).await;
    sqlx::query("UPDATE people SET slug = ?, name = ?, title = ?, bio = ?, photo = ?, email = ?, phone = ?, website = ?, links = ?, status = ?, sort_order = ?, updated_at = ? WHERE id = ?")
        .bind(&slug).bind(&i.name).bind(&i.title).bind(&i.bio).bind(&i.photo).bind(&i.email).bind(&i.phone).bind(&i.website).bind(i.links.join("\n")).bind(&i.status).bind(i.sort_order).bind(&now).bind(&id)
        .execute(pool).await.map_err(dberr)?;
    mirror(pool, &id).await;
    crate::content::touch();
    Ok(id)
}

/// Copy the person's profile onto every app row linked to them.
///
/// The slug goes separately and best-effort: an app's own table keeps its
/// slugs unique, and a clash there must not stop the rest of the profile.
pub async fn mirror(pool: &Db, person_id: &str) {
    let Some(p) = find(pool, person_id).await else { return };
    for t in TABLES {
        let mut sets = vec!["name = ?".to_string(), format!("{} = ?", t.title), "bio = ?".into(), "photo = ?".into()];
        let mut vals: Vec<String> = vec![p.name.clone(), p.title.clone(), p.bio.clone(), p.photo.clone()];
        if t.email {
            sets.push("email = ?".into());
            vals.push(p.email.clone());
        }
        if t.phone {
            sets.push("phone = ?".into());
            vals.push(p.phone.clone());
        }
        if t.website {
            sets.push("website = ?".into());
            vals.push(p.website.clone());
        }
        if t.links {
            sets.push("links = ?".into());
            vals.push(p.links.clone());
        }
        let sql = format!("UPDATE {} SET {} WHERE person_id = ?", t.table, sets.join(", "));
        let mut q = sqlx::query(&sql);
        for v in &vals {
            q = q.bind(v);
        }
        let _ = q.bind(person_id).execute(pool).await;
        let _ = sqlx::query(&format!("UPDATE {} SET slug = ? WHERE person_id = ?", t.table)).bind(&p.slug).bind(person_id).execute(pool).await;
    }
}

/// Delete a person who is in no app. One still in an app is refused: take
/// them out of the app first, so nothing there loses its owner by surprise.
pub async fn delete(pool: &Db, id: &str) -> Result<()> {
    let apps = memberships(pool, id).await;
    if !apps.is_empty() {
        let names: Vec<&str> = apps.iter().map(|(a, _)| rules::app_label(a)).collect();
        return Err(GhostError::BadRequest(format!("Still in {}. Remove them there first.", names.join(", "))));
    }
    sqlx::query("DELETE FROM people WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    crate::content::touch();
    Ok(())
}

/// Link an app's row to a person and copy the profile onto it.
pub async fn link(pool: &Db, app: &str, row_id: &str, person_id: &str) -> Result<()> {
    let t = table(app).ok_or_else(|| GhostError::BadRequest("No such app.".into()))?;
    sqlx::query(&format!("UPDATE {} SET person_id = ? WHERE id = ?", t.table)).bind(person_id).bind(row_id).execute(pool).await.map_err(dberr)?;
    mirror(pool, person_id).await;
    Ok(())
}

#[derive(sqlx::FromRow)]
struct AppProfile {
    person_id: String,
    slug: String,
    name: String,
    title: String,
    #[sqlx(try_from = "Text")]
    bio: String,
    photo: String,
    email: String,
    phone: String,
    website: String,
    #[sqlx(try_from = "Text")]
    links: String,
}

async fn app_profile(pool: &Db, t: &AppTable, row_id: &str) -> Option<AppProfile> {
    let sql = format!(
        "SELECT person_id, slug, name, {title} AS title, COALESCE(bio, '') AS bio, photo, {email} AS email, {phone} AS phone, {website} AS website, {links} AS links FROM {table} WHERE id = ?",
        title = t.title,
        email = if t.email { "email" } else { "''" },
        phone = if t.phone { "phone" } else { "''" },
        website = if t.website { "website" } else { "''" },
        links = if t.links { "COALESCE(links, '')" } else { "''" },
        table = t.table,
    );
    sqlx::query_as::<_, AppProfile>(&sql).bind(row_id).fetch_optional(pool).await.ok().flatten()
}

/// Make sure an app's row has a person: the one already linked, else the
/// person with the same email, else the one with the same address (slug),
/// else a new one made from the row. Returns the person's id.
pub async fn ensure_for_app(pool: &Db, app: &str, row_id: &str) -> Result<String> {
    let t = table(app).ok_or_else(|| GhostError::BadRequest("No such app.".into()))?;
    let Some(row) = app_profile(pool, t, row_id).await else {
        return Err(GhostError::BadRequest("No such row.".into()));
    };
    if !row.person_id.is_empty() && find(pool, &row.person_id).await.is_some() {
        return Ok(row.person_id);
    }
    let mut found: Option<String> = None;
    if !row.email.is_empty() {
        found = sqlx::query_scalar("SELECT id FROM people WHERE email = ? LIMIT 1").bind(row.email.to_lowercase()).fetch_optional(pool).await.ok().flatten();
    }
    if found.is_none() {
        found = by_slug(pool, &row.slug).await.filter(|p| p.name.eq_ignore_ascii_case(&row.name)).map(|p| p.id);
    }
    let pid = match found {
        Some(id) => id,
        None => {
            let input = PersonInput {
                name: row.name.clone(),
                slug: row.slug.clone(),
                title: row.title.clone(),
                bio: row.bio.chars().take(rules::MAX_BIO).collect(),
                photo: row.photo.clone(),
                email: rules::clean_email(&row.email),
                phone: row.phone.clone(),
                website: row.website.clone(),
                links: row.links.lines().map(str::trim).filter(|l| !l.is_empty()).map(str::to_string).collect(),
                status: "active".into(),
                sort_order: 0,
            };
            // Saved without the mirror: the row is the source this once.
            let now = dates::now_db();
            let id = ids::new_id();
            let slug = unique_slug(pool, &input.slug, &id).await;
            sqlx::query("INSERT INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?)")
                .bind(&id).bind(&slug).bind(&input.name).bind(&input.title).bind(&input.bio).bind(&input.photo).bind(&input.email).bind(&input.phone).bind(&input.website).bind(input.links.join("\n")).bind("active").bind(0_i64).bind(&now).bind(&now)
                .execute(pool).await.map_err(dberr)?;
            id
        }
    };
    sqlx::query(&format!("UPDATE {} SET person_id = ? WHERE id = ?", t.table)).bind(&pid).bind(row_id).execute(pool).await.map_err(dberr)?;
    Ok(pid)
}

/// Give every app row that has no person one ([`ensure_for_app`]). Cheap
/// when there is nothing to do; the People screen runs it on every visit.
pub async fn adopt_all(pool: &Db) -> usize {
    let mut n = 0;
    for t in TABLES {
        let rows: Vec<String> = sqlx::query_scalar(&format!("SELECT id FROM {} WHERE person_id = '' OR person_id IS NULL", t.table)).fetch_all(pool).await.unwrap_or_default();
        for id in rows {
            if ensure_for_app(pool, t.app, &id).await.is_ok() {
                n += 1;
            }
        }
    }
    n
}

/// The people, as themes see them, with the apps each is in.
pub async fn views(pool: &Db) -> Vec<View> {
    let apps = all_memberships(pool).await;
    list(pool, false).await.iter().map(|p| p.view(apps.get(&p.id).cloned().unwrap_or_default())).collect()
}

/// What every app's own save ends with: the row gets its person
/// ([`ensure_for_app`]), the person takes the row's profile — the save just
/// made is the latest word — and every other app's copy follows ([`mirror`]).
/// The admin's app screens post the person's own profile, so for them this
/// changes nothing; an import or an API save that renames someone renames
/// them everywhere. Errors are swallowed: the app's own save already
/// succeeded.
pub async fn after_app_save(pool: &Db, app: &str, row_id: &str) {
    let Some(t) = table(app) else { return };
    let Ok(pid) = ensure_for_app(pool, app, row_id).await else { return };
    if let Some(row) = app_profile(pool, t, row_id).await {
        let mut sets = vec!["name = ?", "title = ?", "bio = ?", "photo = ?"];
        let mut vals: Vec<String> = vec![row.name, row.title, row.bio.chars().take(rules::MAX_BIO).collect(), row.photo];
        if t.email {
            sets.push("email = ?");
            vals.push(rules::clean_email(&row.email));
        }
        if t.phone {
            sets.push("phone = ?");
            vals.push(row.phone);
        }
        if t.website {
            sets.push("website = ?");
            vals.push(row.website);
        }
        if t.links {
            sets.push("links = ?");
            vals.push(row.links);
        }
        let sql = format!("UPDATE people SET {}, updated_at = ? WHERE id = ?", sets.join(", "));
        let mut q = sqlx::query(&sql);
        for v in &vals {
            q = q.bind(v);
        }
        let _ = q.bind(dates::now_db()).bind(&pid).execute(pool).await;
    }
    mirror(pool, &pid).await;
}

/// Put an app's row with the person the admin chose. A save can have given
/// the row a person of its own first (a new row with no email to match);
/// that stray one is dropped once nothing uses it.
pub async fn attach(pool: &Db, app: &str, row_id: &str, person_id: &str) -> Result<()> {
    let prior = person_of(pool, app, row_id).await;
    link(pool, app, row_id, person_id).await?;
    if let Some(prior) = prior.filter(|p| p.id != person_id) {
        if memberships(pool, &prior.id).await.is_empty() {
            let _ = sqlx::query("DELETE FROM people WHERE id = ?").bind(&prior.id).execute(pool).await;
        }
    }
    crate::content::touch();
    Ok(())
}
