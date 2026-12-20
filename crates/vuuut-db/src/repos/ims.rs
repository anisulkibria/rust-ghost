//! Apps → Institute Management System: every query.
//!
//! Sessions, departments, programs, sections, subjects, staff, students,
//! admission applications, the timetable, attendance, exams and marks, the
//! grade scale, fees (plans, invoices, payments) and the academic
//! calendar. The rules for every column are `vuuut_core::ims`.
//!
//! Every value is bound; the few fragments written into SQL (table names for
//! the slug check, sort orders) come from fixed lists here, never from a
//! request. Long text is MEDIUMTEXT on MySQL and read through COALESCE.
//! Writes that change what the public pages show call `content::touch()` so
//! the page cache empties. Upserts are written as a delete and an insert, or
//! a look-up and an update, so the same SQL runs on both engines.

use super::dberr;
use crate::types::Text;
use crate::Db;
use std::collections::HashMap;
use vuuut_core::ims::{self as rules, Grade};
use vuuut_core::{dates, ids, Result};

fn touch() {
    crate::content::touch();
}

fn now() -> String {
    dates::now_db()
}

fn link(s: &rules::Settings, internal: &str) -> String {
    vuuut_core::url::base(&s.paths.public_path(internal))
}

fn opt(v: &str) -> serde_json::Value {
    if v.is_empty() {
        serde_json::Value::Null
    } else {
        serde_json::json!(v)
    }
}

/// Tables with a `slug` column, for [`unique_slug`].
const SLUGGED: &[&str] = &["ims_departments", "ims_programs", "ims_staff"];

/// `wanted`, or `wanted-2`, `wanted-3`… — the first that `table` does not
/// already use (besides `except`).
pub async fn unique_slug(pool: &Db, table: &str, wanted: &str, except: Option<&str>) -> String {
    let table = SLUGGED.iter().find(|t| **t == table).copied().unwrap_or("ims_staff");
    let base = {
        let s = vuuut_core::directory::slugify(wanted);
        if s.is_empty() {
            "item".to_string()
        } else {
            s.chars().take(150).collect()
        }
    };
    let mut slug = base.clone();
    let mut n = 1;
    loop {
        // Staff addresses are the people's (`people.slug`); `except` is the
        // staff row, so its own person is not counted.
        let sql = if table == "ims_staff" {
            "SELECT COUNT(*) FROM people WHERE slug = ? AND id NOT IN (SELECT person_id FROM people_roles WHERE id = ?)"
                .to_string()
        } else {
            format!("SELECT COUNT(*) FROM {table} WHERE slug = ? AND id <> ?")
        };
        let taken: i64 =
            sqlx::query_scalar(&sql).bind(&slug).bind(except.unwrap_or("")).fetch_one(pool).await.unwrap_or(0);
        if taken == 0 || n > 200 {
            return slug;
        }
        n += 1;
        slug = format!("{base}-{n}");
    }
}

// ---------------------------------------------------------------------------
// sessions
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Session {
    pub id: String,
    pub name: String,
    pub starts_on: String,
    pub ends_on: String,
    pub is_current: i64,
}

impl Session {
    pub fn current(&self) -> bool {
        self.is_current != 0
    }
}

pub async fn sessions(pool: &Db) -> Vec<Session> {
    sqlx::query_as::<_, Session>(
        "SELECT id, name, starts_on, ends_on, is_current FROM ims_sessions ORDER BY starts_on DESC, name DESC",
    )
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

/// The current session, or the newest when none is marked.
pub async fn current_session(pool: &Db) -> Option<Session> {
    let all = sessions(pool).await;
    all.iter().find(|s| s.current()).cloned().or_else(|| all.into_iter().next())
}

pub async fn save_session(
    pool: &Db,
    id: Option<&str>,
    name: &str,
    starts_on: &str,
    ends_on: &str,
    current: bool,
) -> Result<String> {
    touch();
    let now = now();
    if current {
        sqlx::query("UPDATE ims_sessions SET is_current = 0").execute(pool).await.map_err(dberr)?;
    }
    match id {
        Some(id) => {
            sqlx::query("UPDATE ims_sessions SET name = ?, starts_on = ?, ends_on = ?, is_current = ?, updated_at = ? WHERE id = ?")
                .bind(name).bind(starts_on).bind(ends_on).bind(current as i64).bind(&now).bind(id).execute(pool).await.map_err(dberr)?;
            Ok(id.into())
        }
        None => {
            let id = ids::new_id();
            sqlx::query("INSERT INTO ims_sessions (id, name, starts_on, ends_on, is_current, created_at, updated_at) VALUES (?,?,?,?,?,?,?)")
                .bind(&id).bind(name).bind(starts_on).bind(ends_on).bind(current as i64).bind(&now).bind(&now).execute(pool).await.map_err(dberr)?;
            Ok(id)
        }
    }
}

/// The session goes; sections, students and exams in it keep their data
/// without a session.
pub async fn delete_session(pool: &Db, id: &str) -> Result<()> {
    touch();
    for t in ["ims_sections", "ims_students", "ims_exams", "ims_applications"] {
        sqlx::query(&format!("UPDATE {t} SET session_id = NULL WHERE session_id = ?"))
            .bind(id)
            .execute(pool)
            .await
            .map_err(dberr)?;
    }
    sqlx::query("DELETE FROM ims_sessions WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

// ---------------------------------------------------------------------------
// departments
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Department {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub kind: String,
    pub parent_id: Option<String>,
    pub head_id: Option<String>,
    pub summary: String,
    #[sqlx(try_from = "Text")]
    pub description: String,
    pub image: String,
    pub email: String,
    pub phone: String,
    pub sort_order: i64,
}

const DEPARTMENT_COLS: &str = "id, name, slug, kind, parent_id, head_id, summary, COALESCE(description, '') AS description, image, email, phone, sort_order";

#[derive(Debug, Clone, Default)]
pub struct DepartmentInput {
    pub name: String,
    pub slug: String,
    pub kind: String,
    pub parent_id: Option<String>,
    pub head_id: Option<String>,
    pub summary: String,
    pub description: String,
    pub image: String,
    pub email: String,
    pub phone: String,
    pub sort_order: i64,
}

pub async fn departments(pool: &Db) -> Vec<Department> {
    sqlx::query_as::<_, Department>(&format!("SELECT {DEPARTMENT_COLS} FROM ims_departments ORDER BY sort_order, name"))
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

pub async fn find_department(pool: &Db, id: &str) -> Option<Department> {
    sqlx::query_as::<_, Department>(&format!("SELECT {DEPARTMENT_COLS} FROM ims_departments WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn department_by_slug(pool: &Db, slug: &str) -> Option<Department> {
    sqlx::query_as::<_, Department>(&format!("SELECT {DEPARTMENT_COLS} FROM ims_departments WHERE slug = ?"))
        .bind(slug)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn save_department(pool: &Db, id: Option<&str>, d: &DepartmentInput) -> Result<String> {
    touch();
    let now = now();
    let id = match id {
        Some(id) => {
            sqlx::query("UPDATE ims_departments SET name = ?, slug = ?, kind = ?, parent_id = ?, head_id = ?, summary = ?, description = ?, image = ?, email = ?, phone = ?, sort_order = ?, updated_at = ? WHERE id = ?")
                .bind(&d.name).bind(&d.slug).bind(&d.kind).bind(&d.parent_id).bind(&d.head_id).bind(&d.summary).bind(&d.description).bind(&d.image).bind(&d.email).bind(&d.phone).bind(d.sort_order).bind(&now).bind(id)
                .execute(pool).await.map_err(dberr)?;
            id.to_string()
        }
        None => {
            let id = ids::new_id();
            sqlx::query("INSERT INTO ims_departments (id, name, slug, kind, parent_id, head_id, summary, description, image, email, phone, sort_order, created_at, updated_at) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?)")
                .bind(&id).bind(&d.name).bind(&d.slug).bind(&d.kind).bind(&d.parent_id).bind(&d.head_id).bind(&d.summary).bind(&d.description).bind(&d.image).bind(&d.email).bind(&d.phone).bind(d.sort_order).bind(&now).bind(&now)
                .execute(pool).await.map_err(dberr)?;
            id
        }
    };
    Ok(id)
}

pub async fn delete_department(pool: &Db, id: &str) -> Result<()> {
    touch();
    for (t, c) in
        [("ims_departments", "parent_id"), ("ims_programs", "department_id"), ("people_roles", "department_id")]
    {
        sqlx::query(&format!("UPDATE {t} SET {c} = NULL WHERE {c} = ?")).bind(id).execute(pool).await.map_err(dberr)?;
    }
    sqlx::query("DELETE FROM ims_departments WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

// ---------------------------------------------------------------------------
// programs
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Program {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub code: String,
    pub department_id: Option<String>,
    pub level: String,
    pub duration: String,
    pub credits: i64,
    pub seats: i64,
    pub fee_label: String,
    pub summary: String,
    #[sqlx(try_from = "Text")]
    pub description: String,
    #[sqlx(try_from = "Text")]
    pub eligibility: String,
    pub image: String,
    pub admissions_open: i64,
    pub public: i64,
    pub sort_order: i64,
}

impl Program {
    pub fn is_public(&self) -> bool {
        self.public != 0
    }
    pub fn takes_applications(&self) -> bool {
        self.public != 0 && self.admissions_open != 0
    }
}

const PROGRAM_COLS: &str = "id, name, slug, code, department_id, level, duration, credits, seats, fee_label, summary, \
COALESCE(description, '') AS description, COALESCE(eligibility, '') AS eligibility, image, admissions_open, public, sort_order";

pub async fn programs(pool: &Db) -> Vec<Program> {
    sqlx::query_as::<_, Program>(&format!("SELECT {PROGRAM_COLS} FROM ims_programs ORDER BY sort_order, name"))
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

pub async fn find_program(pool: &Db, id: &str) -> Option<Program> {
    sqlx::query_as::<_, Program>(&format!("SELECT {PROGRAM_COLS} FROM ims_programs WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn program_by_slug(pool: &Db, slug: &str) -> Option<Program> {
    sqlx::query_as::<_, Program>(&format!("SELECT {PROGRAM_COLS} FROM ims_programs WHERE slug = ?"))
        .bind(slug)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn save_program(pool: &Db, id: Option<&str>, p: &Program) -> Result<String> {
    touch();
    let now = now();
    match id {
        Some(id) => {
            sqlx::query("UPDATE ims_programs SET name = ?, slug = ?, code = ?, department_id = ?, level = ?, duration = ?, credits = ?, seats = ?, fee_label = ?, summary = ?, description = ?, eligibility = ?, image = ?, admissions_open = ?, public = ?, sort_order = ?, updated_at = ? WHERE id = ?")
                .bind(&p.name).bind(&p.slug).bind(&p.code).bind(&p.department_id).bind(&p.level).bind(&p.duration).bind(p.credits).bind(p.seats).bind(&p.fee_label).bind(&p.summary).bind(&p.description).bind(&p.eligibility).bind(&p.image).bind(p.admissions_open).bind(p.public).bind(p.sort_order).bind(&now).bind(id)
                .execute(pool).await.map_err(dberr)?;
            Ok(id.into())
        }
        None => {
            let id = ids::new_id();
            sqlx::query("INSERT INTO ims_programs (id, name, slug, code, department_id, level, duration, credits, seats, fee_label, summary, description, eligibility, image, admissions_open, public, sort_order, created_at, updated_at) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)")
                .bind(&id).bind(&p.name).bind(&p.slug).bind(&p.code).bind(&p.department_id).bind(&p.level).bind(&p.duration).bind(p.credits).bind(p.seats).bind(&p.fee_label).bind(&p.summary).bind(&p.description).bind(&p.eligibility).bind(&p.image).bind(p.admissions_open).bind(p.public).bind(p.sort_order).bind(&now).bind(&now)
                .execute(pool).await.map_err(dberr)?;
            Ok(id)
        }
    }
}

/// The program goes with its sections and timetable; students, subjects,
/// fee plans, exams and applications stay, unattached.
pub async fn delete_program(pool: &Db, id: &str) -> Result<()> {
    touch();
    let sections: Vec<String> = sqlx::query_scalar("SELECT id FROM ims_sections WHERE program_id = ?")
        .bind(id)
        .fetch_all(pool)
        .await
        .unwrap_or_default();
    for s in &sections {
        delete_section(pool, s).await?;
    }
    for t in ["ims_students", "ims_subjects", "ims_fee_plans", "ims_exams", "ims_applications"] {
        sqlx::query(&format!("UPDATE {t} SET program_id = NULL WHERE program_id = ?"))
            .bind(id)
            .execute(pool)
            .await
            .map_err(dberr)?;
    }
    sqlx::query("DELETE FROM ims_programs WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

// ---------------------------------------------------------------------------
// sections
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Section {
    pub id: String,
    pub program_id: String,
    pub session_id: Option<String>,
    pub name: String,
    pub room: String,
    pub teacher_id: Option<String>,
    pub capacity: i64,
}

const SECTION_COLS: &str = "id, program_id, session_id, name, room, teacher_id, capacity";

pub async fn sections(pool: &Db) -> Vec<Section> {
    sqlx::query_as::<_, Section>(&format!("SELECT {SECTION_COLS} FROM ims_sections ORDER BY program_id, name"))
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

pub async fn find_section(pool: &Db, id: &str) -> Option<Section> {
    sqlx::query_as::<_, Section>(&format!("SELECT {SECTION_COLS} FROM ims_sections WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn save_section(pool: &Db, id: Option<&str>, s: &Section) -> Result<String> {
    let now = now();
    match id {
        Some(id) => {
            sqlx::query("UPDATE ims_sections SET program_id = ?, session_id = ?, name = ?, room = ?, teacher_id = ?, capacity = ?, updated_at = ? WHERE id = ?")
                .bind(&s.program_id).bind(&s.session_id).bind(&s.name).bind(&s.room).bind(&s.teacher_id).bind(s.capacity).bind(&now).bind(id)
                .execute(pool).await.map_err(dberr)?;
            Ok(id.into())
        }
        None => {
            let id = ids::new_id();
            sqlx::query("INSERT INTO ims_sections (id, program_id, session_id, name, room, teacher_id, capacity, created_at, updated_at) VALUES (?,?,?,?,?,?,?,?,?)")
                .bind(&id).bind(&s.program_id).bind(&s.session_id).bind(&s.name).bind(&s.room).bind(&s.teacher_id).bind(s.capacity).bind(&now).bind(&now)
                .execute(pool).await.map_err(dberr)?;
            Ok(id)
        }
    }
}

/// The section and its timetable go; its students stay in their program
/// without a section, and their attendance stays with them.
pub async fn delete_section(pool: &Db, id: &str) -> Result<()> {
    sqlx::query("DELETE FROM ims_timetable WHERE section_id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    sqlx::query("UPDATE ims_students SET section_id = NULL WHERE section_id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    sqlx::query("UPDATE ims_attendance SET section_id = NULL WHERE section_id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    sqlx::query("DELETE FROM ims_sections WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

/// Active students per section.
pub async fn section_sizes(pool: &Db) -> HashMap<String, i64> {
    sqlx::query_as::<_, (String, i64)>("SELECT section_id, COUNT(*) FROM ims_students WHERE status = 'active' AND section_id IS NOT NULL GROUP BY section_id")
        .fetch_all(pool)
        .await
        .unwrap_or_default()
        .into_iter()
        .collect()
}

// ---------------------------------------------------------------------------
// subjects
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Subject {
    pub id: String,
    pub code: String,
    pub name: String,
    pub program_id: Option<String>,
    pub credits: i64,
    pub kind: String,
    pub teacher_id: Option<String>,
    pub lms_course_id: Option<String>,
    pub summary: String,
    pub sort_order: i64,
}

const SUBJECT_COLS: &str = "id, code, name, program_id, credits, kind, teacher_id, lms_course_id, summary, sort_order";

pub async fn subjects(pool: &Db) -> Vec<Subject> {
    sqlx::query_as::<_, Subject>(&format!("SELECT {SUBJECT_COLS} FROM ims_subjects ORDER BY sort_order, code, name"))
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

pub async fn subjects_for_program(pool: &Db, program_id: &str) -> Vec<Subject> {
    sqlx::query_as::<_, Subject>(&format!(
        "SELECT {SUBJECT_COLS} FROM ims_subjects WHERE program_id = ? ORDER BY sort_order, code, name"
    ))
    .bind(program_id)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

pub async fn find_subject(pool: &Db, id: &str) -> Option<Subject> {
    sqlx::query_as::<_, Subject>(&format!("SELECT {SUBJECT_COLS} FROM ims_subjects WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn save_subject(pool: &Db, id: Option<&str>, s: &Subject) -> Result<String> {
    touch();
    let now = now();
    match id {
        Some(id) => {
            sqlx::query("UPDATE ims_subjects SET code = ?, name = ?, program_id = ?, credits = ?, kind = ?, teacher_id = ?, lms_course_id = ?, summary = ?, sort_order = ?, updated_at = ? WHERE id = ?")
                .bind(&s.code).bind(&s.name).bind(&s.program_id).bind(s.credits).bind(&s.kind).bind(&s.teacher_id).bind(&s.lms_course_id).bind(&s.summary).bind(s.sort_order).bind(&now).bind(id)
                .execute(pool).await.map_err(dberr)?;
            Ok(id.into())
        }
        None => {
            let id = ids::new_id();
            sqlx::query("INSERT INTO ims_subjects (id, code, name, program_id, credits, kind, teacher_id, lms_course_id, summary, sort_order, created_at, updated_at) VALUES (?,?,?,?,?,?,?,?,?,?,?,?)")
                .bind(&id).bind(&s.code).bind(&s.name).bind(&s.program_id).bind(s.credits).bind(&s.kind).bind(&s.teacher_id).bind(&s.lms_course_id).bind(&s.summary).bind(s.sort_order).bind(&now).bind(&now)
                .execute(pool).await.map_err(dberr)?;
            Ok(id)
        }
    }
}

/// The subject goes with its marks and timetable periods.
pub async fn delete_subject(pool: &Db, id: &str) -> Result<()> {
    touch();
    sqlx::query("DELETE FROM ims_marks WHERE subject_id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    sqlx::query("DELETE FROM ims_timetable WHERE subject_id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    sqlx::query("DELETE FROM ims_subjects WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

// ---------------------------------------------------------------------------
// staff
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Staff {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub designation: String,
    pub department_id: Option<String>,
    pub kind: String,
    pub email: String,
    pub phone: String,
    pub photo: String,
    #[sqlx(try_from = "Text")]
    pub bio: String,
    #[sqlx(try_from = "Text")]
    pub qualifications: String,
    #[sqlx(try_from = "Text")]
    pub specialisation: String,
    #[sqlx(try_from = "Text")]
    pub joined_on: String,
    pub status: String,
    pub public: i64,
    pub sort_order: i64,
}

impl Staff {
    pub fn listed(&self) -> bool {
        self.public != 0 && self.status == "active"
    }
}

/// Staff: a role in `people_roles` (app `ims`) with the person's profile;
/// the person's title is the designation. Department and kind are columns
/// (filtered on); the rest is the role's `data`.
const STAFF_COLS: &str = "r.id AS id, p.name AS name, p.slug AS slug, p.title AS designation, r.department_id AS department_id, r.kind AS kind, p.email AS email, p.phone AS phone, \
p.photo AS photo, p.bio AS bio, COALESCE(json_extract(r.data, '$.qualifications'), '') AS qualifications, COALESCE(json_extract(r.data, '$.specialisation'), '') AS specialisation, \
COALESCE(json_extract(r.data, '$.joined_on'), '') AS joined_on, r.status AS status, CASE WHEN json_extract(r.data, '$.public') IN (0, '0') THEN 0 ELSE 1 END AS public, r.sort_order AS sort_order";

pub async fn staff(pool: &Db) -> Vec<Staff> {
    sqlx::query_as::<_, Staff>(&crate::dialect::sql_owned(&format!("SELECT {STAFF_COLS} FROM people_roles r JOIN people p ON p.id = r.person_id WHERE r.app = 'ims' ORDER BY r.sort_order, p.name"))).fetch_all(pool).await.unwrap_or_default()
}

pub async fn find_staff(pool: &Db, id: &str) -> Option<Staff> {
    sqlx::query_as::<_, Staff>(&crate::dialect::sql_owned(&format!(
        "SELECT {STAFF_COLS} FROM people_roles r JOIN people p ON p.id = r.person_id WHERE r.app = 'ims' AND r.id = ?"
    )))
    .bind(id)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()
}

pub async fn staff_by_slug(pool: &Db, slug: &str) -> Option<Staff> {
    sqlx::query_as::<_, Staff>(&crate::dialect::sql_owned(&format!("SELECT {STAFF_COLS} FROM people_roles r JOIN people p ON p.id = r.person_id WHERE r.app = 'ims' AND p.slug = ?"))).bind(slug).fetch_optional(pool).await.ok().flatten()
}

pub async fn save_staff(pool: &Db, id: Option<&str>, s: &Staff) -> Result<String> {
    touch();
    let profile = super::people::RoleProfile {
        name: &s.name,
        slug: &s.slug,
        title: &s.designation,
        bio: &s.bio,
        photo: &s.photo,
        email: Some(&s.email),
        phone: Some(&s.phone),
        ..Default::default()
    };
    let data = serde_json::json!({"qualifications": s.qualifications, "specialisation": s.specialisation, "joined_on": s.joined_on, "public": s.public}).to_string();
    let role = super::people::RoleFields {
        status: &s.status,
        sort_order: s.sort_order,
        department_id: s.department_id.as_deref().filter(|d| !d.is_empty()),
        kind: &s.kind,
        data,
    };
    super::people::save_role(pool, "ims", id, &profile, &role).await
}

/// The person goes; what they taught, headed or advised stays, unassigned.
pub async fn delete_staff(pool: &Db, id: &str) -> Result<()> {
    touch();
    for (t, c) in [
        ("ims_sections", "teacher_id"),
        ("ims_subjects", "teacher_id"),
        ("ims_timetable", "teacher_id"),
        ("ims_departments", "head_id"),
    ] {
        sqlx::query(&format!("UPDATE {t} SET {c} = NULL WHERE {c} = ?")).bind(id).execute(pool).await.map_err(dberr)?;
    }
    super::people::delete_role(pool, "ims", id).await?;
    Ok(())
}

// ---------------------------------------------------------------------------
// students
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Student {
    pub id: String,
    pub admission_no: String,
    pub roll_no: String,
    pub name: String,
    pub email: String,
    pub phone: String,
    pub dob: String,
    pub gender: String,
    pub blood_group: String,
    pub photo: String,
    pub address: String,
    pub guardian_name: String,
    pub guardian_relation: String,
    pub guardian_phone: String,
    pub guardian_email: String,
    pub program_id: Option<String>,
    pub section_id: Option<String>,
    pub session_id: Option<String>,
    pub status: String,
    pub admitted_on: String,
    pub member_id: Option<String>,
    #[sqlx(try_from = "Text")]
    pub notes: String,
    pub created_at: String,
}

const STUDENT_COLS: &str =
    "id, admission_no, roll_no, name, email, phone, dob, gender, blood_group, photo, address, guardian_name, \
guardian_relation, guardian_phone, guardian_email, program_id, section_id, session_id, status, admitted_on, member_id, \
COALESCE(notes, '') AS notes, created_at";

#[derive(Debug, Clone, Default)]
pub struct StudentQuery<'a> {
    pub q: &'a str,
    pub program_id: Option<&'a str>,
    pub section_id: Option<&'a str>,
    pub status: Option<&'a str>,
    pub limit: i64,
    pub offset: i64,
}

pub async fn browse_students(pool: &Db, b: &StudentQuery<'_>) -> (Vec<Student>, i64) {
    let mut sql = String::from(" WHERE 1 = 1");
    let mut binds: Vec<String> = Vec::new();
    if let Some(p) = b.program_id {
        sql.push_str(" AND program_id = ?");
        binds.push(p.into());
    }
    if let Some(s) = b.section_id {
        sql.push_str(" AND section_id = ?");
        binds.push(s.into());
    }
    if let Some(s) = b.status {
        sql.push_str(" AND status = ?");
        binds.push(s.into());
    }
    let q = b.q.trim().to_lowercase();
    if !q.is_empty() {
        sql.push_str(" AND (LOWER(name) LIKE ? OR LOWER(admission_no) LIKE ? OR LOWER(email) LIKE ? OR LOWER(guardian_name) LIKE ? OR roll_no = ?)");
        let like = format!("%{}%", q.replace(['%', '_'], ""));
        binds.extend([like.clone(), like.clone(), like.clone(), like, b.q.trim().to_string()]);
    }
    let count_sql = format!("SELECT COUNT(*) FROM ims_students{sql}");
    let mut count = sqlx::query_scalar::<_, i64>(&count_sql);
    for v in &binds {
        count = count.bind(v.clone());
    }
    let total = count.fetch_one(pool).await.unwrap_or(0);
    let list_sql = format!("SELECT {STUDENT_COLS} FROM ims_students{sql} ORDER BY name LIMIT ? OFFSET ?");
    let mut list = sqlx::query_as::<_, Student>(&list_sql);
    for v in &binds {
        list = list.bind(v.clone());
    }
    let rows = list.bind(b.limit.clamp(1, 5000)).bind(b.offset.max(0)).fetch_all(pool).await.unwrap_or_default();
    (rows, total)
}

pub async fn find_student(pool: &Db, id: &str) -> Option<Student> {
    sqlx::query_as::<_, Student>(&format!("SELECT {STUDENT_COLS} FROM ims_students WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn student_by_admission(pool: &Db, no: &str) -> Option<Student> {
    sqlx::query_as::<_, Student>(&format!("SELECT {STUDENT_COLS} FROM ims_students WHERE UPPER(admission_no) = ?"))
        .bind(no.trim().to_uppercase())
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn students_in_section(pool: &Db, section_id: &str) -> Vec<Student> {
    sqlx::query_as::<_, Student>(&format!(
        "SELECT {STUDENT_COLS} FROM ims_students WHERE section_id = ? AND status = 'active' ORDER BY roll_no, name"
    ))
    .bind(section_id)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

/// Every student a signed-in member may see: their own record, or the ones
/// they are the guardian of, matched by email or by the linked member.
pub async fn students_for_member(pool: &Db, member_id: &str, email: &str) -> Vec<Student> {
    let email = email.trim().to_lowercase();
    if email.is_empty() && member_id.is_empty() {
        return Vec::new();
    }
    sqlx::query_as::<_, Student>(&format!(
        "SELECT {STUDENT_COLS} FROM ims_students WHERE status <> 'left' AND (member_id = ? OR (? <> '' AND (LOWER(email) = ? OR LOWER(guardian_email) = ?))) ORDER BY name"
    ))
    .bind(member_id)
    .bind(&email)
    .bind(&email)
    .bind(&email)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

pub async fn admission_taken(pool: &Db, no: &str, except: Option<&str>) -> bool {
    sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM ims_students WHERE UPPER(admission_no) = ? AND id <> ?")
        .bind(no.trim().to_uppercase())
        .bind(except.unwrap_or(""))
        .fetch_one(pool)
        .await
        .unwrap_or(0)
        > 0
}

/// The next free `YYYY-NNNN` admission number.
pub async fn next_admission_number(pool: &Db, year: i32) -> String {
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM ims_students WHERE admission_no LIKE ?")
        .bind(format!("{year}-%"))
        .fetch_one(pool)
        .await
        .unwrap_or(0);
    let mut k = n + 1;
    loop {
        let candidate = rules::admission_number(year, k);
        if !admission_taken(pool, &candidate, None).await || k > n + 500 {
            return candidate;
        }
        k += 1;
    }
}

pub async fn save_student(pool: &Db, id: Option<&str>, s: &Student) -> Result<String> {
    let now = now();
    match id {
        Some(id) => {
            sqlx::query("UPDATE ims_students SET admission_no = ?, roll_no = ?, name = ?, email = ?, phone = ?, dob = ?, gender = ?, blood_group = ?, photo = ?, address = ?, guardian_name = ?, guardian_relation = ?, guardian_phone = ?, guardian_email = ?, program_id = ?, section_id = ?, session_id = ?, status = ?, admitted_on = ?, notes = ?, updated_at = ? WHERE id = ?")
                .bind(&s.admission_no).bind(&s.roll_no).bind(&s.name).bind(&s.email).bind(&s.phone).bind(&s.dob).bind(&s.gender).bind(&s.blood_group).bind(&s.photo).bind(&s.address).bind(&s.guardian_name).bind(&s.guardian_relation).bind(&s.guardian_phone).bind(&s.guardian_email).bind(&s.program_id).bind(&s.section_id).bind(&s.session_id).bind(&s.status).bind(&s.admitted_on).bind(&s.notes).bind(&now).bind(id)
                .execute(pool).await.map_err(dberr)?;
            Ok(id.into())
        }
        None => {
            let id = ids::new_id();
            sqlx::query("INSERT INTO ims_students (id, admission_no, roll_no, name, email, phone, dob, gender, blood_group, photo, address, guardian_name, guardian_relation, guardian_phone, guardian_email, program_id, section_id, session_id, status, admitted_on, member_id, notes, created_at, updated_at) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)")
                .bind(&id).bind(&s.admission_no).bind(&s.roll_no).bind(&s.name).bind(&s.email).bind(&s.phone).bind(&s.dob).bind(&s.gender).bind(&s.blood_group).bind(&s.photo).bind(&s.address).bind(&s.guardian_name).bind(&s.guardian_relation).bind(&s.guardian_phone).bind(&s.guardian_email).bind(&s.program_id).bind(&s.section_id).bind(&s.session_id).bind(&s.status).bind(&s.admitted_on).bind(&s.member_id).bind(&s.notes).bind(&now).bind(&now)
                .execute(pool).await.map_err(dberr)?;
            Ok(id)
        }
    }
}

pub async fn set_student_member(pool: &Db, id: &str, member_id: Option<&str>) -> Result<()> {
    sqlx::query("UPDATE ims_students SET member_id = ?, updated_at = ? WHERE id = ?")
        .bind(member_id)
        .bind(now())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

/// Moves students to another section (promotion), or changes their status.
pub async fn move_students(
    pool: &Db,
    ids_: &[String],
    program_id: Option<&str>,
    section_id: Option<&str>,
    session_id: Option<&str>,
    status: Option<&str>,
) -> Result<u64> {
    let now = now();
    let mut n = 0;
    for id in ids_ {
        let r = sqlx::query(
            "UPDATE ims_students SET program_id = COALESCE(?, program_id), section_id = COALESCE(?, section_id), session_id = COALESCE(?, session_id), status = COALESCE(?, status), updated_at = ? WHERE id = ?",
        )
        .bind(program_id)
        .bind(section_id)
        .bind(session_id)
        .bind(status)
        .bind(&now)
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
        n += r.rows_affected();
    }
    Ok(n)
}

/// The student and everything recorded about them: attendance, marks,
/// invoices and payments. Their application is kept, unlinked.
pub async fn delete_student(pool: &Db, id: &str) -> Result<()> {
    for t in ["ims_attendance", "ims_marks", "ims_payments", "ims_invoices"] {
        sqlx::query(&format!("DELETE FROM {t} WHERE student_id = ?")).bind(id).execute(pool).await.map_err(dberr)?;
    }
    sqlx::query("UPDATE ims_applications SET student_id = NULL WHERE student_id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    sqlx::query("DELETE FROM ims_students WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

pub async fn student_counts(pool: &Db) -> HashMap<String, i64> {
    sqlx::query_as::<_, (String, i64)>("SELECT status, COUNT(*) FROM ims_students GROUP BY status")
        .fetch_all(pool)
        .await
        .unwrap_or_default()
        .into_iter()
        .collect()
}

/// Active students per program.
pub async fn program_sizes(pool: &Db) -> HashMap<String, i64> {
    sqlx::query_as::<_, (String, i64)>("SELECT program_id, COUNT(*) FROM ims_students WHERE status = 'active' AND program_id IS NOT NULL GROUP BY program_id")
        .fetch_all(pool)
        .await
        .unwrap_or_default()
        .into_iter()
        .collect()
}

// ---------------------------------------------------------------------------
// applications
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Application {
    pub id: String,
    #[sqlx(rename = "ref")]
    pub reference: String,
    pub program_id: Option<String>,
    pub session_id: Option<String>,
    pub name: String,
    pub email: String,
    pub phone: String,
    pub dob: String,
    pub gender: String,
    pub address: String,
    pub guardian_name: String,
    pub guardian_phone: String,
    pub guardian_email: String,
    pub previous_school: String,
    pub previous_result: String,
    #[sqlx(try_from = "Text")]
    pub message: String,
    pub status: String,
    pub student_id: Option<String>,
    #[sqlx(try_from = "Text")]
    pub note: String,
    pub created_at: String,
}

const APPLICATION_COLS: &str = "id, ref, program_id, session_id, name, email, phone, dob, gender, address, guardian_name, guardian_phone, \
guardian_email, previous_school, previous_result, COALESCE(message, '') AS message, status, student_id, COALESCE(note, '') AS note, created_at";

pub async fn browse_applications(
    pool: &Db,
    status: Option<&str>,
    program_id: Option<&str>,
    q: &str,
    limit: i64,
    offset: i64,
) -> (Vec<Application>, i64) {
    let mut sql = String::from(" WHERE 1 = 1");
    let mut binds: Vec<String> = Vec::new();
    if let Some(s) = status {
        sql.push_str(" AND status = ?");
        binds.push(s.into());
    }
    if let Some(p) = program_id {
        sql.push_str(" AND program_id = ?");
        binds.push(p.into());
    }
    let q = q.trim().to_lowercase();
    if !q.is_empty() {
        sql.push_str(" AND (LOWER(name) LIKE ? OR LOWER(email) LIKE ? OR LOWER(ref) LIKE ?)");
        let like = format!("%{}%", q.replace(['%', '_'], ""));
        binds.extend([like.clone(), like.clone(), like]);
    }
    let count_sql = format!("SELECT COUNT(*) FROM ims_applications{sql}");
    let mut count = sqlx::query_scalar::<_, i64>(&count_sql);
    for v in &binds {
        count = count.bind(v.clone());
    }
    let total = count.fetch_one(pool).await.unwrap_or(0);
    let list_sql =
        format!("SELECT {APPLICATION_COLS} FROM ims_applications{sql} ORDER BY created_at DESC LIMIT ? OFFSET ?");
    let mut list = sqlx::query_as::<_, Application>(&list_sql);
    for v in &binds {
        list = list.bind(v.clone());
    }
    (list.bind(limit.clamp(1, 5000)).bind(offset.max(0)).fetch_all(pool).await.unwrap_or_default(), total)
}

pub async fn find_application(pool: &Db, id: &str) -> Option<Application> {
    sqlx::query_as::<_, Application>(&format!("SELECT {APPLICATION_COLS} FROM ims_applications WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

/// The application with this number sent from this address — what the
/// public status page asks for, so a number alone reveals nothing.
pub async fn application_by_ref(pool: &Db, reference: &str, email: &str) -> Option<Application> {
    sqlx::query_as::<_, Application>(&format!(
        "SELECT {APPLICATION_COLS} FROM ims_applications WHERE UPPER(ref) = ? AND LOWER(email) = ?"
    ))
    .bind(reference.trim().to_uppercase())
    .bind(email.trim().to_lowercase())
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()
}

/// Stores an application and returns `(id, ref)`.
pub async fn insert_application(
    pool: &Db,
    a: &rules::ApplicationInput,
    session_id: Option<&str>,
    year: i32,
) -> Result<(String, String)> {
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM ims_applications WHERE ref LIKE ?")
        .bind(format!("APP-{year}-%"))
        .fetch_one(pool)
        .await
        .unwrap_or(0);
    let now = now();
    let id = ids::new_id();
    let mut k = n + 1;
    loop {
        let reference = rules::application_ref(year, k);
        let res = sqlx::query("INSERT INTO ims_applications (id, ref, program_id, session_id, name, email, phone, dob, gender, address, guardian_name, guardian_phone, guardian_email, previous_school, previous_result, message, status, created_at, updated_at) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,'new',?,?)")
            .bind(&id).bind(&reference).bind(&a.program_id).bind(session_id).bind(&a.name).bind(&a.email).bind(&a.phone).bind(&a.dob).bind(&a.gender).bind(&a.address).bind(&a.guardian_name).bind(&a.guardian_phone).bind(&a.guardian_email).bind(&a.previous_school).bind(&a.previous_result).bind(&a.message).bind(&now).bind(&now)
            .execute(pool)
            .await;
        match res {
            Ok(_) => return Ok((id, reference)),
            // Two applications in the same instant took the same number.
            Err(e)
                if k < n + 20
                    && (e.to_string().to_lowercase().contains("unique") || e.to_string().contains("Duplicate")) =>
            {
                k += 1
            }
            Err(e) => return Err(dberr(e)),
        }
    }
}

pub async fn save_application(pool: &Db, id: &str, status: &str, note: &str) -> Result<()> {
    sqlx::query("UPDATE ims_applications SET status = ?, note = ?, updated_at = ? WHERE id = ?")
        .bind(status)
        .bind(note)
        .bind(now())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn link_application(pool: &Db, id: &str, student_id: &str) -> Result<()> {
    sqlx::query("UPDATE ims_applications SET status = 'enrolled', student_id = ?, updated_at = ? WHERE id = ?")
        .bind(student_id)
        .bind(now())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn delete_application(pool: &Db, id: &str) -> Result<()> {
    sqlx::query("DELETE FROM ims_applications WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

pub async fn application_counts(pool: &Db) -> HashMap<String, i64> {
    sqlx::query_as::<_, (String, i64)>("SELECT status, COUNT(*) FROM ims_applications GROUP BY status")
        .fetch_all(pool)
        .await
        .unwrap_or_default()
        .into_iter()
        .collect()
}

/// How many applications an address sent since `since` — the public form's cap.
pub async fn applications_since(pool: &Db, email: &str, since: &str) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM ims_applications WHERE LOWER(email) = ? AND created_at >= ?")
        .bind(email.trim().to_lowercase())
        .bind(since)
        .fetch_one(pool)
        .await
        .unwrap_or(0)
}

// ---------------------------------------------------------------------------
// timetable
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Period {
    pub id: String,
    pub section_id: String,
    pub day: i64,
    pub starts: String,
    pub ends: String,
    pub subject_id: Option<String>,
    pub teacher_id: Option<String>,
    pub room: String,
}

const PERIOD_COLS: &str = "id, section_id, day, starts, ends, subject_id, teacher_id, room";

pub async fn timetable(pool: &Db, section_id: &str) -> Vec<Period> {
    sqlx::query_as::<_, Period>(&format!(
        "SELECT {PERIOD_COLS} FROM ims_timetable WHERE section_id = ? ORDER BY day, starts"
    ))
    .bind(section_id)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

pub async fn timetable_for_teacher(pool: &Db, staff_id: &str) -> Vec<Period> {
    sqlx::query_as::<_, Period>(&format!(
        "SELECT {PERIOD_COLS} FROM ims_timetable WHERE teacher_id = ? ORDER BY day, starts"
    ))
    .bind(staff_id)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

/// Periods that overlap `p` for the same section, or the same teacher or
/// room anywhere — what would double-book someone.
pub async fn clashes(pool: &Db, p: &Period) -> Vec<Period> {
    sqlx::query_as::<_, Period>(&format!(
        "SELECT {PERIOD_COLS} FROM ims_timetable WHERE day = ? AND starts < ? AND ends > ? AND id <> ? AND (section_id = ? OR (? <> '' AND teacher_id = ?) OR (? <> '' AND room = ?))"
    ))
    .bind(p.day)
    .bind(&p.ends)
    .bind(&p.starts)
    .bind(&p.id)
    .bind(&p.section_id)
    .bind(p.teacher_id.clone().unwrap_or_default())
    .bind(p.teacher_id.clone().unwrap_or_default())
    .bind(&p.room)
    .bind(&p.room)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

pub async fn add_period(pool: &Db, p: &Period) -> Result<String> {
    let id = ids::new_id();
    sqlx::query("INSERT INTO ims_timetable (id, section_id, day, starts, ends, subject_id, teacher_id, room, created_at) VALUES (?,?,?,?,?,?,?,?,?)")
        .bind(&id).bind(&p.section_id).bind(p.day).bind(&p.starts).bind(&p.ends).bind(&p.subject_id).bind(&p.teacher_id).bind(&p.room).bind(now())
        .execute(pool).await.map_err(dberr)?;
    Ok(id)
}

pub async fn delete_period(pool: &Db, id: &str) -> Result<()> {
    sqlx::query("DELETE FROM ims_timetable WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

// ---------------------------------------------------------------------------
// attendance
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Mark {
    pub student_id: String,
    pub day: String,
    pub status: String,
    #[sqlx(try_from = "Text")]
    pub note: String,
}

/// The register for a day: student → (status, note).
pub async fn register(pool: &Db, student_ids: &[String], day: &str) -> HashMap<String, (String, String)> {
    let mut out = HashMap::new();
    if student_ids.is_empty() {
        return out;
    }
    for chunk in student_ids.chunks(200) {
        let marks = vec!["?"; chunk.len()].join(",");
        let sql = format!(
            "SELECT student_id, day, status, note FROM ims_attendance WHERE day = ? AND student_id IN ({marks})"
        );
        let mut q = sqlx::query_as::<_, Mark>(&sql).bind(day);
        for id in chunk {
            q = q.bind(id);
        }
        for m in q.fetch_all(pool).await.unwrap_or_default() {
            out.insert(m.student_id, (m.status, m.note));
        }
    }
    out
}

/// Takes the register: one row per student for `day`, replacing any.
pub async fn save_register(
    pool: &Db,
    section_id: Option<&str>,
    day: &str,
    marks: &[(String, String, String)],
) -> Result<usize> {
    let now = now();
    let mut n = 0;
    for (student, status, note) in marks {
        sqlx::query("DELETE FROM ims_attendance WHERE student_id = ? AND day = ?")
            .bind(student)
            .bind(day)
            .execute(pool)
            .await
            .map_err(dberr)?;
        sqlx::query("INSERT INTO ims_attendance (id, section_id, student_id, day, status, note, created_at, updated_at) VALUES (?,?,?,?,?,?,?,?)")
            .bind(ids::new_id()).bind(section_id).bind(student).bind(day).bind(status).bind(note).bind(&now).bind(&now)
            .execute(pool).await.map_err(dberr)?;
        n += 1;
    }
    Ok(n)
}

/// A student's days by status since `since` (inclusive).
pub async fn attendance_counts(pool: &Db, student_id: &str, since: &str) -> Vec<(String, i64)> {
    sqlx::query_as::<_, (String, i64)>(
        "SELECT status, COUNT(*) FROM ims_attendance WHERE student_id = ? AND day >= ? GROUP BY status",
    )
    .bind(student_id)
    .bind(since)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

/// A student's latest marked days.
pub async fn attendance_recent(pool: &Db, student_id: &str, limit: i64) -> Vec<Mark> {
    sqlx::query_as::<_, Mark>(
        "SELECT student_id, day, status, note FROM ims_attendance WHERE student_id = ? ORDER BY day DESC LIMIT ?",
    )
    .bind(student_id)
    .bind(limit)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

/// Everyone's marks on `day`, by status.
pub async fn day_totals(pool: &Db, day: &str) -> Vec<(String, i64)> {
    sqlx::query_as::<_, (String, i64)>("SELECT status, COUNT(*) FROM ims_attendance WHERE day = ? GROUP BY status")
        .bind(day)
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

/// Sections whose register was taken on `day`.
pub async fn registers_taken(pool: &Db, day: &str) -> Vec<String> {
    sqlx::query_scalar("SELECT DISTINCT section_id FROM ims_attendance WHERE day = ? AND section_id IS NOT NULL")
        .bind(day)
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

/// Attendance by day across the institute since `since`: (day, attended, counted).
pub async fn attendance_by_day(pool: &Db, since: &str) -> Vec<(String, i64, i64)> {
    let rows: Vec<(String, String, i64)> = sqlx::query_as(
        "SELECT day, status, COUNT(*) FROM ims_attendance WHERE day >= ? GROUP BY day, status ORDER BY day",
    )
    .bind(since)
    .fetch_all(pool)
    .await
    .unwrap_or_default();
    let mut map: std::collections::BTreeMap<String, (i64, i64)> = Default::default();
    for (day, status, n) in rows {
        let e = map.entry(day).or_default();
        match status.as_str() {
            "present" | "late" => {
                e.0 += n;
                e.1 += n;
            }
            "absent" => e.1 += n,
            _ => {}
        }
    }
    map.into_iter().map(|(d, (a, c))| (d, a, c)).collect()
}

// ---------------------------------------------------------------------------
// exams and marks
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Exam {
    pub id: String,
    pub name: String,
    pub session_id: Option<String>,
    pub program_id: Option<String>,
    pub term: String,
    pub starts_on: String,
    pub ends_on: String,
    pub max_marks: i64,
    pub weight: i64,
    pub published: i64,
}

impl Exam {
    pub fn is_published(&self) -> bool {
        self.published != 0
    }
}

const EXAM_COLS: &str = "id, name, session_id, program_id, term, starts_on, ends_on, max_marks, weight, published";

pub async fn exams(pool: &Db) -> Vec<Exam> {
    sqlx::query_as::<_, Exam>(&format!("SELECT {EXAM_COLS} FROM ims_exams ORDER BY starts_on DESC, name"))
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

pub async fn find_exam(pool: &Db, id: &str) -> Option<Exam> {
    sqlx::query_as::<_, Exam>(&format!("SELECT {EXAM_COLS} FROM ims_exams WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn save_exam(pool: &Db, id: Option<&str>, e: &Exam) -> Result<String> {
    touch();
    let now = now();
    match id {
        Some(id) => {
            sqlx::query("UPDATE ims_exams SET name = ?, session_id = ?, program_id = ?, term = ?, starts_on = ?, ends_on = ?, max_marks = ?, weight = ?, published = ?, updated_at = ? WHERE id = ?")
                .bind(&e.name).bind(&e.session_id).bind(&e.program_id).bind(&e.term).bind(&e.starts_on).bind(&e.ends_on).bind(e.max_marks).bind(e.weight).bind(e.published).bind(&now).bind(id)
                .execute(pool).await.map_err(dberr)?;
            Ok(id.into())
        }
        None => {
            let id = ids::new_id();
            sqlx::query("INSERT INTO ims_exams (id, name, session_id, program_id, term, starts_on, ends_on, max_marks, weight, published, created_at, updated_at) VALUES (?,?,?,?,?,?,?,?,?,?,?,?)")
                .bind(&id).bind(&e.name).bind(&e.session_id).bind(&e.program_id).bind(&e.term).bind(&e.starts_on).bind(&e.ends_on).bind(e.max_marks).bind(e.weight).bind(e.published).bind(&now).bind(&now)
                .execute(pool).await.map_err(dberr)?;
            Ok(id)
        }
    }
}

pub async fn set_exam_published(pool: &Db, id: &str, published: bool) -> Result<()> {
    touch();
    sqlx::query("UPDATE ims_exams SET published = ?, updated_at = ? WHERE id = ?")
        .bind(published as i64)
        .bind(now())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn delete_exam(pool: &Db, id: &str) -> Result<()> {
    touch();
    sqlx::query("DELETE FROM ims_marks WHERE exam_id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    sqlx::query("DELETE FROM ims_exams WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Score {
    pub exam_id: String,
    pub student_id: String,
    pub subject_id: String,
    pub score: f64,
    pub absent: i64,
    pub remark: String,
}

const SCORE_COLS: &str = "exam_id, student_id, subject_id, score, absent, remark";

/// The scores of one exam, for every subject and student.
pub async fn scores_for_exam(pool: &Db, exam_id: &str) -> Vec<Score> {
    sqlx::query_as::<_, Score>(&format!("SELECT {SCORE_COLS} FROM ims_marks WHERE exam_id = ?"))
        .bind(exam_id)
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

pub async fn scores_for_student(pool: &Db, student_id: &str) -> Vec<Score> {
    sqlx::query_as::<_, Score>(&format!("SELECT {SCORE_COLS} FROM ims_marks WHERE student_id = ?"))
        .bind(student_id)
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

/// Records one subject's scores for an exam: `(student, score, absent,
/// remark)`. A student whose box was left empty has their score removed.
pub async fn save_scores(
    pool: &Db,
    exam_id: &str,
    subject_id: &str,
    rows: &[(String, Option<f64>, bool, String)],
) -> Result<usize> {
    touch();
    let now = now();
    let mut n = 0;
    for (student, score, absent, remark) in rows {
        sqlx::query("DELETE FROM ims_marks WHERE exam_id = ? AND student_id = ? AND subject_id = ?")
            .bind(exam_id)
            .bind(student)
            .bind(subject_id)
            .execute(pool)
            .await
            .map_err(dberr)?;
        if score.is_none() && !absent {
            continue;
        }
        sqlx::query("INSERT INTO ims_marks (id, exam_id, student_id, subject_id, score, absent, remark, created_at, updated_at) VALUES (?,?,?,?,?,?,?,?,?)")
            .bind(ids::new_id()).bind(exam_id).bind(student).bind(subject_id).bind(score.unwrap_or(0.0)).bind(*absent as i64).bind(remark).bind(&now).bind(&now)
            .execute(pool).await.map_err(dberr)?;
        n += 1;
    }
    Ok(n)
}

// ---------------------------------------------------------------------------
// grade scale
// ---------------------------------------------------------------------------

/// The `site_settings` key holding a custom grade scale: a JSON array of
/// `{letter, min_percent, point, remark}`. Absent or empty means the
/// default for the kind of institute. (Was the `ims_grades` table until
/// migration 0096.)
pub const GRADE_SCALE_KEY: &str = "ims_grade_scale";

/// The stored scale, highest first. Empty means "use the default for this
/// kind of institute" — see [`scale`].
pub async fn stored_scale(pool: &Db) -> Vec<Grade> {
    let Some(raw) = crate::settings_store::get(pool, GRADE_SCALE_KEY).await else { return Vec::new() };
    let rows: Vec<serde_json::Value> = serde_json::from_str(&raw).unwrap_or_default();
    let mut grades: Vec<Grade> = rows
        .iter()
        .filter_map(|g| {
            Some(Grade {
                letter: g.get("letter")?.as_str()?.to_string(),
                min_percent: g.get("min_percent").and_then(|v| v.as_i64()).unwrap_or(0),
                point: g.get("point").and_then(|v| v.as_f64()).unwrap_or(0.0),
                remark: g.get("remark").and_then(|v| v.as_str()).unwrap_or("").to_string(),
            })
        })
        .collect();
    grades.sort_by(|a, b| b.min_percent.cmp(&a.min_percent));
    grades
}

/// The scale in force.
pub async fn scale(pool: &Db, kind: rules::Kind) -> Vec<Grade> {
    let s = stored_scale(pool).await;
    if s.is_empty() {
        rules::default_scale(kind)
    } else {
        s
    }
}

/// Store a custom scale; an empty one means "the default".
pub async fn save_scale(pool: &Db, grades: &[Grade]) -> Result<()> {
    touch();
    let json: Vec<serde_json::Value> = grades
        .iter()
        .map(|g| serde_json::json!({"letter": g.letter, "min_percent": g.min_percent, "point": g.point, "remark": g.remark}))
        .collect();
    crate::settings_store::put(pool, "ims", GRADE_SCALE_KEY, &serde_json::Value::Array(json).to_string(), "array").await
}

// ---------------------------------------------------------------------------
// fees
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct FeePlan {
    pub id: String,
    pub name: String,
    pub program_id: Option<String>,
    pub amount_cents: i64,
    pub frequency: String,
    pub product_id: Option<String>,
    pub summary: String,
    pub active: i64,
}

const PLAN_COLS: &str = "id, name, program_id, amount_cents, frequency, product_id, summary, active";

pub async fn fee_plans(pool: &Db) -> Vec<FeePlan> {
    sqlx::query_as::<_, FeePlan>(&format!("SELECT {PLAN_COLS} FROM ims_fee_plans ORDER BY name"))
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

pub async fn find_fee_plan(pool: &Db, id: &str) -> Option<FeePlan> {
    sqlx::query_as::<_, FeePlan>(&format!("SELECT {PLAN_COLS} FROM ims_fee_plans WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn plans_for_products(pool: &Db, product_ids: &[String]) -> Vec<FeePlan> {
    if product_ids.is_empty() {
        return Vec::new();
    }
    let marks = vec!["?"; product_ids.len()].join(",");
    let sql = format!("SELECT {PLAN_COLS} FROM ims_fee_plans WHERE product_id IN ({marks})");
    let mut q = sqlx::query_as::<_, FeePlan>(&sql);
    for p in product_ids {
        q = q.bind(p);
    }
    q.fetch_all(pool).await.unwrap_or_default()
}

pub async fn save_fee_plan(pool: &Db, id: Option<&str>, p: &FeePlan) -> Result<String> {
    touch();
    let now = now();
    match id {
        Some(id) => {
            sqlx::query("UPDATE ims_fee_plans SET name = ?, program_id = ?, amount_cents = ?, frequency = ?, product_id = ?, summary = ?, active = ?, updated_at = ? WHERE id = ?")
                .bind(&p.name).bind(&p.program_id).bind(p.amount_cents).bind(&p.frequency).bind(&p.product_id).bind(&p.summary).bind(p.active).bind(&now).bind(id)
                .execute(pool).await.map_err(dberr)?;
            Ok(id.into())
        }
        None => {
            let id = ids::new_id();
            sqlx::query("INSERT INTO ims_fee_plans (id, name, program_id, amount_cents, frequency, product_id, summary, active, created_at, updated_at) VALUES (?,?,?,?,?,?,?,?,?,?)")
                .bind(&id).bind(&p.name).bind(&p.program_id).bind(p.amount_cents).bind(&p.frequency).bind(&p.product_id).bind(&p.summary).bind(p.active).bind(&now).bind(&now)
                .execute(pool).await.map_err(dberr)?;
            Ok(id)
        }
    }
}

/// The plan goes; invoices raised from it stay.
pub async fn delete_fee_plan(pool: &Db, id: &str) -> Result<()> {
    touch();
    sqlx::query("UPDATE ims_invoices SET plan_id = NULL WHERE plan_id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    sqlx::query("DELETE FROM ims_fee_plans WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Invoice {
    pub id: String,
    pub number: String,
    pub student_id: String,
    pub plan_id: Option<String>,
    pub title: String,
    pub amount_cents: i64,
    pub paid_cents: i64,
    pub issued_on: String,
    pub due_on: String,
    pub status: String,
    #[sqlx(try_from = "Text")]
    pub note: String,
}

impl Invoice {
    pub fn balance(&self) -> i64 {
        if self.status == "void" {
            0
        } else {
            (self.amount_cents - self.paid_cents).max(0)
        }
    }
    pub fn is_open(&self) -> bool {
        matches!(self.status.as_str(), "unpaid" | "partial")
    }
}

const INVOICE_COLS: &str =
    "id, number, student_id, plan_id, title, amount_cents, paid_cents, issued_on, due_on, status, note";

#[derive(Debug, Clone, Default)]
pub struct InvoiceQuery<'a> {
    pub status: Option<&'a str>,
    pub student_id: Option<&'a str>,
    /// Only open invoices whose due day has passed.
    pub overdue_on: Option<&'a str>,
    pub q: &'a str,
    pub limit: i64,
    pub offset: i64,
}

pub async fn browse_invoices(pool: &Db, b: &InvoiceQuery<'_>) -> (Vec<Invoice>, i64) {
    let mut sql = String::from(" FROM ims_invoices i LEFT JOIN ims_students s ON s.id = i.student_id WHERE 1 = 1");
    let mut binds: Vec<String> = Vec::new();
    if let Some(s) = b.status {
        sql.push_str(" AND i.status = ?");
        binds.push(s.into());
    }
    if let Some(s) = b.student_id {
        sql.push_str(" AND i.student_id = ?");
        binds.push(s.into());
    }
    if let Some(d) = b.overdue_on {
        sql.push_str(" AND i.status IN ('unpaid', 'partial') AND i.due_on <> '' AND i.due_on < ?");
        binds.push(d.into());
    }
    let q = b.q.trim().to_lowercase();
    if !q.is_empty() {
        sql.push_str(" AND (LOWER(i.number) LIKE ? OR LOWER(i.title) LIKE ? OR LOWER(s.name) LIKE ? OR LOWER(s.admission_no) LIKE ?)");
        let like = format!("%{}%", q.replace(['%', '_'], ""));
        binds.extend([like.clone(), like.clone(), like.clone(), like]);
    }
    let count_sql = format!("SELECT COUNT(*){sql}");
    let mut count = sqlx::query_scalar::<_, i64>(&count_sql);
    for v in &binds {
        count = count.bind(v.clone());
    }
    let total = count.fetch_one(pool).await.unwrap_or(0);
    let cols = INVOICE_COLS.split(", ").map(|c| format!("i.{c}")).collect::<Vec<_>>().join(", ");
    let list_sql = format!("SELECT {cols}{sql} ORDER BY i.issued_on DESC, i.number DESC LIMIT ? OFFSET ?");
    let mut list = sqlx::query_as::<_, Invoice>(&list_sql);
    for v in &binds {
        list = list.bind(v.clone());
    }
    (list.bind(b.limit.clamp(1, 5000)).bind(b.offset.max(0)).fetch_all(pool).await.unwrap_or_default(), total)
}

pub async fn invoices_for_student(pool: &Db, student_id: &str) -> Vec<Invoice> {
    sqlx::query_as::<_, Invoice>(&format!(
        "SELECT {INVOICE_COLS} FROM ims_invoices WHERE student_id = ? ORDER BY issued_on DESC, number DESC"
    ))
    .bind(student_id)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

pub async fn find_invoice(pool: &Db, id: &str) -> Option<Invoice> {
    sqlx::query_as::<_, Invoice>(&format!("SELECT {INVOICE_COLS} FROM ims_invoices WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

/// Raises an invoice and returns its id.
pub async fn insert_invoice(
    pool: &Db,
    student_id: &str,
    plan_id: Option<&str>,
    title: &str,
    amount_cents: i64,
    issued_on: &str,
    due_on: &str,
    note: &str,
) -> Result<String> {
    let year: i32 = issued_on.get(..4).and_then(|y| y.parse().ok()).unwrap_or(2026);
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM ims_invoices WHERE number LIKE ?")
        .bind(format!("INV-{year}-%"))
        .fetch_one(pool)
        .await
        .unwrap_or(0);
    let now = now();
    let id = ids::new_id();
    let mut k = n + 1;
    let status = rules::invoice_status("unpaid", amount_cents, 0);
    loop {
        let number = rules::invoice_number(year, k);
        let res = sqlx::query("INSERT INTO ims_invoices (id, number, student_id, plan_id, title, amount_cents, paid_cents, issued_on, due_on, status, note, created_at, updated_at) VALUES (?,?,?,?,?,?,0,?,?,?,?,?,?)")
            .bind(&id).bind(&number).bind(student_id).bind(plan_id).bind(title).bind(amount_cents).bind(issued_on).bind(due_on).bind(status).bind(note).bind(&now).bind(&now)
            .execute(pool)
            .await;
        match res {
            Ok(_) => return Ok(id),
            Err(e)
                if k < n + 50
                    && (e.to_string().to_lowercase().contains("unique") || e.to_string().contains("Duplicate")) =>
            {
                k += 1
            }
            Err(e) => return Err(dberr(e)),
        }
    }
}

pub async fn void_invoice(pool: &Db, id: &str) -> Result<()> {
    sqlx::query("UPDATE ims_invoices SET status = 'void', updated_at = ? WHERE id = ?")
        .bind(now())
        .bind(id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn delete_invoice(pool: &Db, id: &str) -> Result<()> {
    sqlx::query("DELETE FROM ims_payments WHERE invoice_id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    sqlx::query("DELETE FROM ims_invoices WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    Ok(())
}

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Payment {
    pub id: String,
    pub invoice_id: String,
    pub student_id: String,
    pub amount_cents: i64,
    pub method: String,
    pub reference: String,
    pub paid_on: String,
    pub order_id: Option<String>,
    #[sqlx(try_from = "Text")]
    pub note: String,
}

const PAYMENT_COLS: &str = "id, invoice_id, student_id, amount_cents, method, reference, paid_on, order_id, note";

/// Records a payment against an invoice and recomputes what is paid from
/// the payments themselves (summed in Rust: `SUM()` is DECIMAL on MySQL).
pub async fn record_payment(
    pool: &Db,
    invoice: &Invoice,
    amount_cents: i64,
    method: &str,
    reference: &str,
    paid_on: &str,
    note: &str,
    order_id: Option<&str>,
) -> Result<String> {
    let id = ids::new_id();
    sqlx::query("INSERT INTO ims_payments (id, invoice_id, student_id, amount_cents, method, reference, paid_on, order_id, note, created_at) VALUES (?,?,?,?,?,?,?,?,?,?)")
        .bind(&id).bind(&invoice.id).bind(&invoice.student_id).bind(amount_cents).bind(method).bind(reference).bind(paid_on).bind(order_id).bind(note).bind(now())
        .execute(pool).await.map_err(dberr)?;
    refresh_invoice(pool, &invoice.id).await?;
    Ok(id)
}

pub async fn delete_payment(pool: &Db, id: &str) -> Result<Option<String>> {
    let invoice: Option<String> = sqlx::query_scalar("SELECT invoice_id FROM ims_payments WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(dberr)?;
    sqlx::query("DELETE FROM ims_payments WHERE id = ?").bind(id).execute(pool).await.map_err(dberr)?;
    if let Some(inv) = &invoice {
        refresh_invoice(pool, inv).await?;
    }
    Ok(invoice)
}

async fn refresh_invoice(pool: &Db, invoice_id: &str) -> Result<()> {
    let Some(inv) = find_invoice(pool, invoice_id).await else { return Ok(()) };
    let paid: i64 = payments_for_invoice(pool, invoice_id).await.iter().map(|p| p.amount_cents).sum();
    let status = rules::invoice_status(&inv.status, inv.amount_cents, paid);
    sqlx::query("UPDATE ims_invoices SET paid_cents = ?, status = ?, updated_at = ? WHERE id = ?")
        .bind(paid)
        .bind(status)
        .bind(now())
        .bind(invoice_id)
        .execute(pool)
        .await
        .map_err(dberr)?;
    Ok(())
}

pub async fn payments_for_invoice(pool: &Db, invoice_id: &str) -> Vec<Payment> {
    sqlx::query_as::<_, Payment>(&format!(
        "SELECT {PAYMENT_COLS} FROM ims_payments WHERE invoice_id = ? ORDER BY paid_on, created_at"
    ))
    .bind(invoice_id)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

pub async fn find_payment(pool: &Db, id: &str) -> Option<Payment> {
    sqlx::query_as::<_, Payment>(&format!("SELECT {PAYMENT_COLS} FROM ims_payments WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

pub async fn recent_payments(pool: &Db, limit: i64) -> Vec<Payment> {
    sqlx::query_as::<_, Payment>(&format!(
        "SELECT {PAYMENT_COLS} FROM ims_payments ORDER BY paid_on DESC, created_at DESC LIMIT ?"
    ))
    .bind(limit)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

/// Has this store order already paid something here.
pub async fn order_recorded(pool: &Db, order_id: &str) -> bool {
    sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM ims_payments WHERE order_id = ?")
        .bind(order_id)
        .fetch_one(pool)
        .await
        .unwrap_or(0)
        > 0
}

/// Fee totals, in cents: billed, collected, outstanding and overdue — the
/// non-void invoices, added up in Rust.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FeeTotals {
    pub billed: i64,
    pub collected: i64,
    pub outstanding: i64,
    pub overdue: i64,
    pub overdue_count: i64,
    pub open_count: i64,
}

pub async fn fee_totals(pool: &Db, today: &str) -> FeeTotals {
    let rows: Vec<(i64, i64, String, String)> =
        sqlx::query_as("SELECT amount_cents, paid_cents, status, due_on FROM ims_invoices WHERE status <> 'void'")
            .fetch_all(pool)
            .await
            .unwrap_or_default();
    let mut t = FeeTotals::default();
    for (amount, paid, status, due) in rows {
        t.billed += amount;
        t.collected += paid.min(amount);
        let balance = (amount - paid).max(0);
        t.outstanding += balance;
        if balance > 0 {
            t.open_count += 1;
        }
        if rules::overdue(&status, &due, today) {
            t.overdue += balance;
            t.overdue_count += 1;
        }
    }
    t
}

/// Payments received per day since `since`: (day, cents).
pub async fn collections_by_day(pool: &Db, since: &str) -> Vec<(String, i64)> {
    let rows: Vec<(String, i64)> = sqlx::query_as("SELECT paid_on, amount_cents FROM ims_payments WHERE paid_on >= ?")
        .bind(since)
        .fetch_all(pool)
        .await
        .unwrap_or_default();
    let mut map: std::collections::BTreeMap<String, i64> = Default::default();
    for (d, c) in rows {
        *map.entry(d).or_default() += c;
    }
    map.into_iter().collect()
}

// ---------------------------------------------------------------------------
// academic calendar
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Entry {
    pub id: String,
    pub title: String,
    pub kind: String,
    pub starts_on: String,
    pub ends_on: String,
    pub summary: String,
}

/// The calendar the institute reads — Tools → Calendars, `app = 'ims'`
/// since migration 0079 — made the first time something is written.
pub async fn academic_calendar(pool: &Db) -> Result<crate::repos::calendars::Calendar> {
    crate::repos::calendars::for_app(
        pool,
        "ims",
        "Academic calendar",
        "Terms, exams, holidays, events and admissions.",
        "purple",
    )
    .await
}

/// Entries that end on or after `from` (all of them when empty), soonest first.
pub async fn calendar(pool: &Db, from: &str, limit: i64) -> Vec<Entry> {
    let Some(cal) = crate::repos::calendars::of_app(pool, "ims").await else { return Vec::new() };
    crate::repos::calendars::entries(pool, &cal.id)
        .await
        .into_iter()
        .filter(|r| {
            from.is_empty() || r.starts_on.as_str() >= from || (!r.ends_on.is_empty() && r.ends_on.as_str() >= from)
        })
        .take(limit.max(0) as usize)
        .map(|r| Entry {
            id: r.id,
            title: r.title,
            kind: r.kind,
            starts_on: r.starts_on,
            ends_on: r.ends_on,
            summary: r.summary,
        })
        .collect()
}

/// Add a date to the academic calendar — the sample loader's path; staff
/// edit it in Tools → Calendars.
pub async fn save_entry(pool: &Db, id: Option<&str>, e: &Entry) -> Result<String> {
    let cal = academic_calendar(pool).await?;
    let form: HashMap<String, String> = [
        ("title", e.title.as_str()),
        ("kind", e.kind.as_str()),
        ("starts_on", e.starts_on.as_str()),
        ("ends_on", e.ends_on.as_str()),
        ("summary", e.summary.as_str()),
        ("all_day", "1"),
    ]
    .iter()
    .map(|(k, v)| (k.to_string(), v.to_string()))
    .collect();
    let input = vuuut_core::calendars::EntryInput::from_form(&form).map_err(vuuut_core::VuuutError::BadRequest)?;
    crate::repos::calendars::save_entry(pool, id, &cal.id, &input).await
}

// ---------------------------------------------------------------------------
// what themes see
// ---------------------------------------------------------------------------

/// The institute itself, for every theme template and `{{#get}}`.
pub fn institute_json(s: &rules::Settings) -> serde_json::Value {
    serde_json::json!({
        "name": s.name, "tagline": s.tagline, "about": s.about, "about_html": vuuut_core::directory::paragraphs(&s.about),
        "type": s.kind.key(), "type_label": s.kind.label(), "terms": s.terms(),
        "logo": opt(&s.logo), "cover": opt(&s.cover), "established": s.established, "accreditation": s.accreditation,
        "address": s.address, "phone": s.phone, "email": opt(&s.email),
        // "Sunday to Thursday" / "Friday and Saturday" (Settings → School week).
        "school_week": s.school_week_label(), "weekend": s.weekend_label(),
        "today_open": rules::is_school_day_today(s),
        "head": { "name": s.head_name, "title": if s.head_title.is_empty() { s.terms().head } else { s.head_title.as_str() }, "photo": opt(&s.head_photo),
                  "message": s.head_message, "message_html": vuuut_core::directory::paragraphs(&s.head_message), "initials": rules::initials(&s.head_name) },
        "url": link(s, "/institute/"),
        "programs_url": link(s, "/institute/programs/"),
        "departments_url": link(s, "/institute/departments/"),
        "faculty_url": if s.show_staff { serde_json::json!(link(s, "/institute/faculty/")) } else { serde_json::Value::Null },
        "notices_url": link(s, "/institute/notices/"),
        "calendar_url": link(s, "/institute/calendar/"),
        "admissions_url": if s.admissions { serde_json::json!(link(s, "/institute/admissions/")) } else { serde_json::Value::Null },
        "results_url": if s.results { serde_json::json!(link(s, "/institute/results/")) } else { serde_json::Value::Null },
        "portal_url": if s.portal { serde_json::json!(link(s, "/institute/portal/")) } else { serde_json::Value::Null },
    })
}

pub fn department_json(
    s: &rules::Settings,
    d: &Department,
    head: Option<&Staff>,
    programs: i64,
    staff: i64,
) -> serde_json::Value {
    serde_json::json!({
        "id": d.id, "name": d.name, "slug": d.slug, "kind": d.kind, "number": d.sort_order + 1, "kind_label": rules::label(rules::DEPARTMENT_KINDS, &d.kind),
        "summary": d.summary, "description_html": vuuut_core::directory::paragraphs(&d.description),
        // "Ages 2–5 · Playgroup to Reception" → a label a theme can set large, and the rest.
        "summary_label": d.summary.split_once(" · ").map(|(a, _)| a).unwrap_or(""),
        "summary_rest": d.summary.split_once(" · ").map(|(_, b)| b).unwrap_or(&d.summary),
        "image": opt(&d.image), "email": opt(&d.email), "phone": opt(&d.phone), "hue": rules::hue(&d.name), "initials": rules::initials(&d.name),
        "head": head.filter(|h| h.listed()).map(|h| serde_json::json!({ "name": h.name, "designation": h.designation, "title": rules::department_head_title(&d.kind), "url": link(s, &format!("/institute/faculty/{}/", h.slug)) })),
        "programs": programs, "staff": staff, "url": link(s, &format!("/institute/departments/{}/", d.slug)),
    })
}

pub fn program_json(
    s: &rules::Settings,
    p: &Program,
    department: Option<&Department>,
    subjects: i64,
) -> serde_json::Value {
    serde_json::json!({
        "id": p.id, "name": p.name, "slug": p.slug, "code": p.code, "level": p.level, "duration": p.duration, "credits": p.credits,
        "seats": p.seats, "fee": p.fee_label, "summary": p.summary,
        "description_html": vuuut_core::directory::paragraphs(&p.description), "eligibility_html": vuuut_core::directory::paragraphs(&p.eligibility),
        "image": opt(&p.image), "hue": rules::hue(&p.name), "initials": rules::initials(&p.name),
        "admissions_open": s.admissions && p.takes_applications(),
        "apply_url": if s.admissions && p.takes_applications() { serde_json::json!(format!("{}?program={}", link(s, "/institute/admissions/"), p.slug)) } else { serde_json::Value::Null },
        "department": department.map(|d| serde_json::json!({ "name": d.name, "slug": d.slug, "url": link(s, &format!("/institute/departments/{}/", d.slug)) })),
        "subjects": subjects, "url": link(s, &format!("/institute/programs/{}/", p.slug)),
    })
}

pub fn staff_json(s: &rules::Settings, p: &Staff, department: Option<&Department>) -> serde_json::Value {
    serde_json::json!({
        "id": p.id, "name": p.name, "slug": p.slug, "designation": p.designation, "kind": p.kind,
        "photo": opt(&p.photo), "initials": rules::initials(&p.name), "hue": rules::hue(&p.name),
        "bio_html": vuuut_core::directory::paragraphs(&p.bio), "qualifications": p.qualifications, "specialisation": p.specialisation,
        "email": opt(&p.email),
        "department": department.map(|d| serde_json::json!({ "name": d.name, "slug": d.slug, "url": link(s, &format!("/institute/departments/{}/", d.slug)) })),
        "url": link(s, &format!("/institute/faculty/{}/", p.slug)),
    })
}

pub fn entry_json(e: &Entry) -> serde_json::Value {
    serde_json::json!({
        "id": e.id, "title": e.title, "kind": e.kind, "kind_label": rules::label(rules::CALENDAR_KINDS, &e.kind),
        "starts_on": e.starts_on, "ends_on": e.ends_on, "when": rules::date_range(&e.starts_on, &e.ends_on), "summary": e.summary,
        "day": e.starts_on.get(8..10).unwrap_or(""),
        "month": chrono::NaiveDate::parse_from_str(&e.starts_on, "%Y-%m-%d").map(|d| d.format("%b").to_string()).unwrap_or_default(),
    })
}

/// Headline numbers: students, staff, programs, departments.
pub async fn headline_counts(pool: &Db) -> HashMap<&'static str, i64> {
    let one = |sql: &'static str| async move { sqlx::query_scalar::<_, i64>(sql).fetch_one(pool).await.unwrap_or(0) };
    let mut m = HashMap::new();
    m.insert("students", one("SELECT COUNT(*) FROM ims_students WHERE status = 'active'").await);
    m.insert("staff", one("SELECT COUNT(*) FROM people_roles WHERE app = 'ims' AND status = 'active'").await);
    m.insert(
        "teaching",
        one("SELECT COUNT(*) FROM people_roles WHERE app = 'ims' AND status = 'active' AND kind = 'teaching'").await,
    );
    m.insert("programs", one("SELECT COUNT(*) FROM ims_programs").await);
    m.insert("departments", one("SELECT COUNT(*) FROM ims_departments").await);
    m.insert("graduates", one("SELECT COUNT(*) FROM ims_students WHERE status = 'graduated'").await);
    m.insert("sections", one("SELECT COUNT(*) FROM ims_sections").await);
    m.insert("subjects", one("SELECT COUNT(*) FROM ims_subjects").await);
    m
}
