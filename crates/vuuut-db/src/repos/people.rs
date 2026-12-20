//! Team & People (Tools → Team & People): the one profile of each person the
//! apps show.
//!
//! The apps keep what only they need in `people_roles` (one row per person
//! per app, `app` = booking, properties, podcast, portfolio, ims), linked by
//! `person_id`. The profile itself — name, slug, title, bio, photo and
//! contact — lives here only; the apps read it through [`ROLE_FROM`].
//!
//! Every app's save goes through [`save_role`]: a row saved by a demo
//! sample, an import or anything else that never heard of people gets a
//! person — the one with the same email or address, or a new one made from
//! the row — so nothing is ever left out of the team.

use super::dberr;
use crate::types::Text;
use crate::Db;
use std::collections::HashMap;
use vuuut_core::people::{self as rules, PersonInput, View};
use vuuut_core::{dates, ids, Result, VuuutError};

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Person {
    pub id: String,
    pub slug: String,
    pub name: String,
    pub title: String,
    #[sqlx(try_from = "Text")]
    pub bio: String,
    pub photo: String,
    pub email: String,
    pub phone: String,
    pub website: String,
    #[sqlx(try_from = "Text")]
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

const COLS: &str =
    "id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at";

/// The apps that give people a role, by key (`people_roles.app`).
const APP_KEYS: &[&str] = &["booking", "properties", "podcast", "portfolio", "ims"];

fn app_key(app: &str) -> Option<&'static str> {
    APP_KEYS.iter().copied().find(|k| *k == app)
}

/// The join every app reads its people through: the role (what only the
/// app knows) and the person (the one profile).
pub const ROLE_FROM: &str = "people_roles r JOIN people p ON p.id = r.person_id";

pub async fn list(pool: &Db, include_hidden: bool) -> Vec<Person> {
    let f = if include_hidden { "" } else { " WHERE status = 'active'" };
    sqlx::query_as::<_, Person>(&format!("SELECT {COLS} FROM people{f} ORDER BY sort_order, name"))
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

pub async fn find(pool: &Db, id: &str) -> Option<Person> {
    sqlx::query_as::<_, Person>(&format!("SELECT {COLS} FROM people WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn by_slug(pool: &Db, slug: &str) -> Option<Person> {
    sqlx::query_as::<_, Person>(&format!("SELECT {COLS} FROM people WHERE slug = ?"))
        .bind(slug)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn count(pool: &Db) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM people").fetch_one(pool).await.unwrap_or(0)
}

/// The apps a person is in, each with the app's own row id.
pub async fn memberships(pool: &Db, person_id: &str) -> Vec<(&'static str, String)> {
    let rows: Vec<(String, String)> =
        sqlx::query_as("SELECT app, id FROM people_roles WHERE person_id = ? ORDER BY created_at, id")
            .bind(person_id)
            .fetch_all(pool)
            .await
            .unwrap_or_default();
    rows.into_iter().filter_map(|(app, id)| app_key(&app).map(|k| (k, id))).collect()
}

/// Every person's apps, for the list.
pub async fn all_memberships(pool: &Db) -> HashMap<String, Vec<String>> {
    let mut out: HashMap<String, Vec<String>> = HashMap::new();
    let rows: Vec<(String, String)> = sqlx::query_as("SELECT person_id, app FROM people_roles ORDER BY created_at, id")
        .fetch_all(pool)
        .await
        .unwrap_or_default();
    for (p, app) in rows {
        let apps = out.entry(p).or_default();
        if !apps.contains(&app) {
            apps.push(app);
        }
    }
    out
}

/// The app's row for this person, if they are in it.
pub async fn app_row(pool: &Db, app: &str, person_id: &str) -> Option<String> {
    sqlx::query_scalar("SELECT id FROM people_roles WHERE app = ? AND person_id = ? LIMIT 1")
        .bind(app)
        .bind(person_id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

/// The person an app's row belongs to.
pub async fn person_of(pool: &Db, app: &str, row_id: &str) -> Option<Person> {
    let pid: String = sqlx::query_scalar("SELECT person_id FROM people_roles WHERE app = ? AND id = ?")
        .bind(app)
        .bind(row_id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()?;
    find(pool, &pid).await
}

async fn unique_slug(pool: &Db, wanted: &str, except: &str) -> String {
    let base = if wanted.is_empty() { "person".to_string() } else { wanted.to_string() };
    let mut candidate = base.clone();
    for n in 2..500 {
        let taken: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM people WHERE slug = ? AND id <> ?")
            .bind(&candidate)
            .bind(except)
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

/// Add or update a person, then refresh every app's copy of the profile.
pub async fn save(pool: &Db, id: Option<&str>, i: &PersonInput) -> Result<String> {
    let now = dates::now_db();
    let id = match id {
        Some(id) => id.to_string(),
        None => {
            let id = ids::new_id();
            sqlx::query("INSERT INTO people (id, slug, name, created_at, updated_at) VALUES (?,?,?,?,?)")
                .bind(&id)
                .bind(ids::new_id())
                .bind(&i.name)
                .bind(&now)
                .bind(&now)
                .execute(pool)
                .await
                .map_err(dberr)?;
            id
        }
    };
    let slug = unique_slug(pool, &i.slug, &id).await;
    sqlx::query("UPDATE people SET slug = ?, name = ?, title = ?, bio = ?, photo = ?, email = ?, phone = ?, website = ?, links = ?, status = ?, sort_order = ?, updated_at = ? WHERE id = ?")
        .bind(&slug).bind(&i.name).bind(&i.title).bind(&i.bio).bind(&i.photo).bind(&i.email).bind(&i.phone).bind(&i.website).bind(i.links.join("\n")).bind(&i.status).bind(i.sort_order).bind(&now).bind(&id)
        .execute(pool).await.map_err(dberr)?;
    crate::content::touch();
    Ok(id)
}

/// Delete a person who is in no app. One still in an app is refused: take
/// them out of the app first, so nothing there loses its owner by surprise.
pub async fn delete(pool: &Db, id: &str) -> Result<()> {
    let apps = memberships(pool, id).await;
    if !apps.is_empty() {
        let names: Vec<&str> = apps.iter().map(|(a, _)| rules::app_label(a)).collect();
        return Err(VuuutError::BadRequest(format!("Still in {}. Remove them there first.", names.join(", "))));
    }
    sqlx::query("DELETE FROM people WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    crate::content::touch();
    Ok(())
}

/// Move an app's row to another person.
pub async fn link(pool: &Db, app: &str, row_id: &str, person_id: &str) -> Result<()> {
    let app = app_key(app).ok_or_else(|| VuuutError::BadRequest("No such app.".into()))?;
    sqlx::query("UPDATE people_roles SET person_id = ? WHERE app = ? AND id = ?")
        .bind(person_id)
        .bind(app)
        .bind(row_id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    crate::content::touch();
    Ok(())
}

/// The profile an app's save carries. `None` is a field the app's form
/// does not have, so the person's value is left as it is.
#[derive(Debug, Default)]
pub struct RoleProfile<'a> {
    pub name: &'a str,
    pub slug: &'a str,
    pub title: &'a str,
    pub bio: &'a str,
    pub photo: &'a str,
    pub email: Option<&'a str>,
    pub phone: Option<&'a str>,
    pub website: Option<&'a str>,
    pub links: Option<&'a str>,
}

/// What only the app knows about the person.
#[derive(Debug, Default)]
pub struct RoleFields<'a> {
    pub status: &'a str,
    pub sort_order: i64,
    pub department_id: Option<&'a str>,
    pub kind: &'a str,
    /// JSON object of the app's other fields.
    pub data: String,
}

fn slug_from(p: &RoleProfile<'_>) -> String {
    let s = vuuut_core::directory::slugify(if p.slug.trim().is_empty() { p.name } else { p.slug });
    if s.is_empty() {
        "person".into()
    } else {
        s.chars().take(150).collect()
    }
}

/// The person a new app row belongs to: the one with the same email, else
/// the one with the same address (slug) and name, else a new one.
async fn person_for_new_row(pool: &Db, p: &RoleProfile<'_>) -> Result<String> {
    let email = p.email.map(rules::clean_email).unwrap_or_default();
    if !email.is_empty() {
        if let Some(id) = sqlx::query_scalar::<_, String>("SELECT id FROM people WHERE email = ? LIMIT 1")
            .bind(&email)
            .fetch_optional(pool)
            .await
            .ok()
            .flatten()
        {
            return Ok(id);
        }
    }
    let wanted = slug_from(p);
    if let Some(found) = by_slug(pool, &wanted).await.filter(|x| x.name.eq_ignore_ascii_case(p.name)) {
        return Ok(found.id);
    }
    let now = dates::now_db();
    let id = ids::new_id();
    let slug = unique_slug(pool, &wanted, &id).await;
    sqlx::query("INSERT INTO people (id, slug, name, created_at, updated_at) VALUES (?,?,?,?,?)")
        .bind(&id)
        .bind(&slug)
        .bind(p.name)
        .bind(&now)
        .bind(&now)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(id)
}

/// An app's save: the person takes the profile (the save just made is the
/// latest word, everywhere the person is shown), the role takes the rest.
/// A new row gets a person ([`person_for_new_row`]) and keeps `id` if one is
/// given. The address (slug) is the person's: it is set when the person is
/// made, and changed in Team & People. Returns the row's id.
pub async fn save_role(
    pool: &Db,
    app: &str,
    id: Option<&str>,
    p: &RoleProfile<'_>,
    r: &RoleFields<'_>,
) -> Result<String> {
    let app = app_key(app).ok_or_else(|| VuuutError::BadRequest("No such app.".into()))?;
    let now = dates::now_db();
    let existing: Option<String> = match id {
        Some(id) => sqlx::query_scalar("SELECT person_id FROM people_roles WHERE app = ? AND id = ?")
            .bind(app)
            .bind(id)
            .fetch_optional(pool)
            .await
            .map_err(dberr)?,
        None => None,
    };
    let person = match &existing {
        Some(pid) if find(pool, pid).await.is_some() => pid.clone(),
        _ => person_for_new_row(pool, p).await?,
    };
    let mut sets = vec!["name = ?", "title = ?", "bio = ?", "photo = ?"];
    let mut vals: Vec<String> = vec![
        p.name.to_string(),
        p.title.to_string(),
        p.bio.chars().take(rules::MAX_BIO).collect(),
        p.photo.to_string(),
    ];
    for (col, v) in [
        ("email = ?", p.email.map(rules::clean_email)),
        ("phone = ?", p.phone.map(str::to_string)),
        ("website = ?", p.website.map(str::to_string)),
        ("links = ?", p.links.map(str::to_string)),
    ] {
        if let Some(v) = v {
            sets.push(col);
            vals.push(v);
        }
    }
    let sql = format!("UPDATE people SET {}, updated_at = ? WHERE id = ?", sets.join(", "));
    let mut q = sqlx::query(&sql);
    for v in &vals {
        q = q.bind(v);
    }
    q.bind(&now).bind(&person).execute(pool).await.map_err(dberr)?;

    let row = match (id, &existing) {
        (Some(id), Some(_)) => {
            sqlx::query("UPDATE people_roles SET person_id = ?, status = ?, sort_order = ?, department_id = ?, kind = ?, data = ?, updated_at = ? WHERE app = ? AND id = ?")
                .bind(&person).bind(r.status).bind(r.sort_order).bind(r.department_id).bind(r.kind).bind(&r.data).bind(&now).bind(app).bind(id)
                .execute(pool).await.map_err(dberr)?;
            id.to_string()
        }
        _ => {
            let id = id.map(str::to_string).unwrap_or_else(ids::new_id);
            sqlx::query("INSERT INTO people_roles (id, person_id, app, status, sort_order, department_id, kind, data, created_at, updated_at) VALUES (?,?,?,?,?,?,?,?,?,?)")
                .bind(&id).bind(&person).bind(app).bind(r.status).bind(r.sort_order).bind(r.department_id).bind(r.kind).bind(&r.data).bind(&now).bind(&now)
                .execute(pool).await.map_err(dberr)?;
            id
        }
    };
    crate::content::touch();
    Ok(row)
}

/// Take a person out of an app. Their profile stays in Team & People.
pub async fn delete_role(pool: &Db, app: &str, id: &str) -> Result<()> {
    sqlx::query("DELETE FROM people_roles WHERE app = ? AND id = ?")
        .bind(app)
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    crate::content::touch();
    Ok(())
}

/// The people, as themes see them, with the apps each is in.
pub async fn views(pool: &Db) -> Vec<View> {
    let apps = all_memberships(pool).await;
    list(pool, false).await.iter().map(|p| p.view(apps.get(&p.id).cloned().unwrap_or_default())).collect()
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
