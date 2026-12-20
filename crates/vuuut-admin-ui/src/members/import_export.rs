//! Members CSV export and import, in Ghost's column order.

use super::*;

// --- members CSV: export and import, in Ghost's column order ---

/// Ghost's export columns, from `@tryghost/members-csv`. Keeping the order
/// and names identical means a file exported here imports into Ghost, and
/// vice versa.
pub(crate) const MEMBER_CSV_COLUMNS: &[&str] = &[
    "id",
    "email",
    "name",
    "note",
    "subscribed_to_emails",
    "complimentary_plan",
    "stripe_customer_id",
    "created_at",
    "deleted_at",
    "labels",
    "tiers",
];

/// Every member as CSV, or only those in `only` when the caller is exporting
/// a filtered view.
///
/// Separate from the download handler because the migration bundle puts the
/// same bytes inside a zip: one definition of what a member export *is*, so
/// the standalone file and the backup can never disagree.
pub(crate) async fn build_members_csv(state: &AppState, only: Option<&HashSet<String>>) -> Option<Vec<u8>> {
    let rows = sqlx::query_as::<_, (String, String, Option<String>, Option<String>, String, String, Option<String>)>(
        "SELECT m.id, m.email, m.name, m.note, m.status, m.created_at, sc.customer_id \
         FROM members m \
         LEFT JOIN members_stripe_customers sc ON sc.member_id = m.id \
         ORDER BY m.created_at",
    )
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let mut w = csv::Writer::from_writer(Vec::new());
    w.write_record(MEMBER_CSV_COLUMNS).ok()?;
    for (id, email, name, note, status, created_at, customer_id) in rows {
        if only.is_some_and(|ids| !ids.contains(&id)) {
            continue;
        }
        let labels = member_labels(state, &id).await.join(",");
        let tiers = sqlx::query_scalar::<_, String>(
            "SELECT p.name FROM products p JOIN members_products mp ON mp.product_id = p.id WHERE mp.member_id = ?",
        )
        .bind(&id)
        .fetch_all(&state.db)
        .await
        .unwrap_or_default()
        .join(",");
        // Ghost's `subscribed_to_emails` is "is this member on any
        // newsletter", not a column of its own.
        let subscribed: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM members_newsletters WHERE member_id = ?")
            .bind(&id)
            .fetch_one(&state.db)
            .await
            .unwrap_or(0);
        let record = [
            id,
            email,
            name.unwrap_or_default(),
            note.unwrap_or_default(),
            if subscribed > 0 { "true".into() } else { "false".into() },
            if status == "comped" { "true".into() } else { "false".into() },
            customer_id.unwrap_or_default(),
            created_at,
            String::new(), // deleted_at: rows are hard-deleted here
            labels,
            tiers,
        ];
        w.write_record(&record).ok()?;
    }
    w.into_inner().ok()
}

/// Today's date, for the dated filenames Ghost's exports carry.
pub(crate) fn export_date_stamp() -> String {
    vuuut_core::dates::now_db().chars().take(10).collect()
}

pub(crate) fn csv_download(filename: &str, body: Vec<u8>) -> Response {
    (
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8".to_string()),
            (header::CONTENT_DISPOSITION, format!("attachment; filename=\"{filename}\"")),
        ],
        body,
    )
        .into_response()
}

/// Every member as CSV, as a file download.
pub(crate) async fn members_export(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = require_role(&state, &headers, Role::Administrator).await {
        return r;
    }
    // `?filter=` is the view the list was showing when Export was clicked —
    // exporting the whole site from a filtered screen is the kind of surprise
    // you only notice after mailing the wrong people.
    let only = match q.get("filter").map(|s| s.trim()).filter(|s| !s.is_empty()) {
        None => None,
        Some(view) => match repos::members::browse(&state.db, Some(view), -1, 1).await {
            Ok((rows, _)) => Some(rows.into_iter().map(|m| m.id).collect::<HashSet<String>>()),
            Err(_) => return members_flash("error", "That filter did not parse, so nothing was exported."),
        },
    };
    match build_members_csv(&state, only.as_ref()).await {
        Some(body) => csv_download(&format!("members.{}.csv", export_date_stamp()), body),
        None => members_flash("error", "Could not build the export."),
    }
}

/// Outcome of an import, reported back to the operator.
#[derive(Default)]
pub(crate) struct ImportTally {
    pub(crate) created: usize,
    pub(crate) updated: usize,
    pub(crate) skipped: usize,
}

/// Import members from a CSV.
///
/// Matching is by email, which is the member's identity: a row whose address
/// already exists updates that member rather than creating a duplicate.
/// Unknown columns are ignored, so a file exported from Ghost — which carries
/// more columns than Vuuut uses — imports cleanly.
/// Where a stashed upload waits between the mapping screen and the import.
///
/// The browser cannot hold the file across two posts, and re-uploading it to
/// confirm a mapping would be worse, so it is parked on disk under a random
/// name and removed as soon as it has been read.
pub(crate) fn import_stash_path(state: &AppState, token: &str) -> Option<std::path::PathBuf> {
    if token.is_empty() || !token.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let dir = state.config.content_path().join("data").join("imports");
    let _ = std::fs::create_dir_all(&dir);
    Some(dir.join(format!("{token}.csv")))
}

/// The member fields an uploaded column can be pointed at.
pub(crate) const IMPORT_FIELDS: &[(&str, &str)] = &[
    ("email", "Email"),
    ("name", "Name"),
    ("note", "Note"),
    ("subscribed_to_emails", "Subscribed to emails"),
    ("complimentary_plan", "Complimentary plan"),
    ("labels", "Labels"),
    ("stripe_customer_id", "Stripe customer ID"),
];

/// Step one: read the upload, park it, and ask which column is which.
///
/// Ghost guesses by name and lets you correct it, which is the whole point —
/// before this, a column called `Email Address` simply did not import.
pub(crate) async fn members_import(
    State(state): State<AppState>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Response {
    if let Err(r) = require_role(&state, &headers, Role::Administrator).await {
        return r;
    }
    let data = loop {
        let field = match multipart.next_field().await {
            Ok(Some(f)) => f,
            Ok(None) => return members_flash("error", "No CSV file was uploaded."),
            Err(e) => return members_flash("error", &upload_error_message(&e)),
        };
        if field.name() != Some("file") {
            continue;
        }
        match field.bytes().await {
            Ok(d) => break d.to_vec(),
            Err(e) => return members_flash("error", &upload_error_message(&e)),
        }
    };

    let mut reader = csv::ReaderBuilder::new().flexible(true).from_reader(data.as_slice());
    let headers_row = match reader.headers() {
        Ok(h) => h.clone(),
        Err(e) => return members_flash("error", &format!("That file is not valid CSV: {e}")),
    };
    let columns: Vec<String> = headers_row.iter().map(|h| h.trim().to_string()).collect();
    if columns.is_empty() {
        return members_flash("error", "That CSV has no header row.");
    }
    // A sample row makes the mapping checkable at a glance.
    let sample: Vec<String> = reader
        .records()
        .next()
        .and_then(|r| r.ok())
        .map(|r| r.iter().map(|v| v.trim().to_string()).collect())
        .unwrap_or_default();

    let token = vuuut_core::ids::random_hex(16);
    let Some(path) = import_stash_path(&state, &token) else {
        return members_flash("error", "Could not stage the upload.");
    };
    if std::fs::write(&path, &data).is_err() {
        return members_flash("error", "Could not stage the upload.");
    }

    // Ghost's guess: an exact-ish name match, so a tidy CSV needs no edits.
    let guess = |field: &str| -> Option<usize> {
        let norm = |s: &str| s.trim().to_lowercase().replace([' ', '-'], "_");
        let target = norm(field);
        columns.iter().position(|c| norm(c) == target).or_else(|| match field {
            "email" => columns.iter().position(|c| norm(c).contains("email")),
            "subscribed_to_emails" => columns.iter().position(|c| norm(c) == "subscribed"),
            _ => None,
        })
    };

    let options = |selected: Option<usize>| -> String {
        let mut out = format!(
            r#"<option value="">{}</option>"#,
            if selected.is_none() { "— not imported —" } else { "— not imported —" }
        );
        for (i, c) in columns.iter().enumerate() {
            out.push_str(&format!(
                r#"<option value="{i}"{sel}>{name}</option>"#,
                i = i,
                sel = if selected == Some(i) { " selected" } else { "" },
                name = esc(c),
            ));
        }
        out
    };

    let field_rows: String = IMPORT_FIELDS
        .iter()
        .map(|(key, label)| {
            let picked = guess(key);
            format!(
                r#"<div class="row"><span class="ic tint-blue">{ic}</span>
<div class="body"><label class="field fixed" style="margin:0;max-width:320px"><select name="map_{key}">{opts}</select><span>{label}{req}</span>{car}</label>
<p class="muted" style="margin:6px 0 0">{preview}</p></div></div>"#,
                ic = svg("person"),
                key = esc(key),
                opts = options(picked),
                label = esc(label),
                req = if *key == "email" { " · required" } else { "" },
                car = SELECT_CARET,
                preview = match picked.and_then(|i| sample.get(i)) {
                    Some(v) if !v.is_empty() => format!("First row: <code>{}</code>", esc(v)),
                    _ => String::new(),
                },
            )
        })
        .collect();

    // Custom fields are importable too, which is most of why mapping matters:
    // a column nobody anticipated can still land somewhere useful.
    let metafields = repos::metafields::list_definitions(&state.db).await.unwrap_or_default();
    let metafield_rows: String = metafields
        .iter()
        .filter(|m| m.is_active() && m.parts().is_none())
        .map(|m| {
            let picked = columns
                .iter()
                .position(|c| c.trim().to_lowercase().replace(' ', "_") == m.key);
            format!(
                r#"<div class="row"><span class="ic tint-purple">{ic}</span>
<div class="body"><label class="field fixed" style="margin:0;max-width:320px"><select name="mf_{key}">{opts}</select><span>{label}</span>{car}</label></div></div>"#,
                ic = svg("notes"),
                key = esc(&m.key),
                opts = options(picked),
                label = esc(&m.name),
                car = SELECT_CARET,
            )
        })
        .collect();

    let (user, actor_role) = match require_role(&state, &headers, Role::Administrator).await {
        Ok(a) => (a.user, a.role),
        Err(r) => return r,
    };
    page_for_role(actor_role,
        "Import members",
        "members",
        Some(&user),
        &format!(
            r#"<header class="page-head rise"><a class="icon-btn" style="transform:rotate(180deg)" href="/vuuut/members/" title="Back to members">{back}</a>
<div><h1>Import members</h1><p class="sub">{count} column{plural} found — check where each one goes</p></div>
<div class="actions"><button class="btn" type="submit" form="import-form">{check} Import</button></div></header>
<form method="post" action="/vuuut/members/import/run/" id="import-form">
<input type="hidden" name="token" value="{token}">
<div class="section">Member fields</div>
<div class="card rows rise" style="--i:1">{field_rows}</div>
{metafield_section}
<p class="muted" style="margin:14px 0 0 16px">Rows without a valid email are skipped. An email that already exists is updated rather than duplicated.</p>
</form>"#,
            back = svg("chevron"),
            check = svg("check"),
            count = columns.len(),
            plural = if columns.len() == 1 { "" } else { "s" },
            token = esc(&token),
            field_rows = field_rows,
            metafield_section = if metafield_rows.is_empty() {
                String::new()
            } else {
                format!(
                    r#"<div class="section">Custom fields</div><div class="card rows rise" style="--i:2">{metafield_rows}</div>"#
                )
            },
        ),
        true,
    )
    .into_response()
}

/// Step two: apply the mapping and import.
pub(crate) async fn members_import_run(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = require_role(&state, &headers, Role::Administrator).await {
        return r;
    }
    let token = form.get("token").cloned().unwrap_or_default();
    let Some(path) = import_stash_path(&state, &token) else {
        return members_flash("error", "That upload has expired — please upload the file again.");
    };
    let Ok(data) = std::fs::read(&path) else {
        return members_flash("error", "That upload has expired — please upload the file again.");
    };
    // Read once: the file is gone whether the import succeeds or not, so a
    // stash cannot be replayed or left lying around.
    let _ = std::fs::remove_file(&path);

    let mut reader = csv::ReaderBuilder::new().flexible(true).from_reader(data.as_slice());
    if reader.headers().is_err() {
        return members_flash("error", "That file is not valid CSV.");
    }
    let mapped =
        |field: &str| -> Option<usize> { form.get(&format!("map_{field}")).and_then(|v| v.parse::<usize>().ok()) };
    let (c_email, c_name, c_note, c_sub, c_comp, c_labels, c_stripe) = (
        mapped("email"),
        mapped("name"),
        mapped("note"),
        mapped("subscribed_to_emails"),
        mapped("complimentary_plan"),
        mapped("labels"),
        mapped("stripe_customer_id"),
    );
    let Some(c_email) = c_email else {
        return members_flash("error", "Choose which column holds the email address.");
    };

    // Custom-field columns, by key.
    let metafield_cols: Vec<(String, usize)> = form
        .iter()
        .filter_map(|(k, v)| {
            k.strip_prefix("mf_").and_then(|key| v.parse::<usize>().ok().map(|i| (key.to_string(), i)))
        })
        .collect();

    // Default newsletters, for rows that ask to be subscribed.
    let default_newsletters: Vec<String> = sqlx::query_scalar(
        "SELECT id FROM newsletters WHERE status = 'active' AND subscribe_on_signup = 1 ORDER BY sort_order",
    )
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let truthy = |v: &str| matches!(v.trim().to_ascii_lowercase().as_str(), "true" | "1" | "yes");
    let mut tally = ImportTally::default();
    let now = vuuut_core::dates::now_db();

    for record in reader.records().flatten() {
        let get = |i: Option<usize>| i.and_then(|i| record.get(i)).unwrap_or("").trim().to_string();
        let email = get(Some(c_email)).to_lowercase();
        if email.is_empty() || !email.contains('@') {
            tally.skipped += 1;
            continue;
        }
        let name = get(c_name);
        let note = get(c_note);
        let comped = truthy(&get(c_comp));
        let subscribe = c_sub.map(|_| truthy(&get(c_sub))).unwrap_or(true);
        let status = if comped { "comped" } else { "free" };

        let existing: Option<String> = sqlx::query_scalar("SELECT id FROM members WHERE lower(email) = ?")
            .bind(&email)
            .fetch_optional(&state.db)
            .await
            .ok()
            .flatten();

        let member_id = match existing {
            Some(id) => {
                let res = sqlx::query(
                    "UPDATE members SET name = COALESCE(NULLIF(?, ''), name), \
                     note = COALESCE(NULLIF(?, ''), note), status = ?, updated_at = ? WHERE id = ?",
                )
                .bind(&name)
                .bind(&note)
                .bind(status)
                .bind(&now)
                .bind(&id)
                .execute(&state.db)
                .await;
                if res.is_err() {
                    tally.skipped += 1;
                    continue;
                }
                tally.updated += 1;
                id
            }
            None => {
                let id = vuuut_core::ids::new_id();
                let res = sqlx::query(
                    "INSERT INTO members (id, uuid, transient_id, email, name, note, status, created_at, updated_at) \
                     VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
                )
                .bind(&id)
                .bind(vuuut_core::ids::uuid_v4())
                .bind(vuuut_core::ids::uuid_v4())
                .bind(&email)
                .bind(if name.is_empty() { None } else { Some(&name) })
                .bind(if note.is_empty() { None } else { Some(&note) })
                .bind(status)
                .bind(&now)
                .bind(&now)
                .execute(&state.db)
                .await;
                if res.is_err() {
                    tally.skipped += 1;
                    continue;
                }
                let _ = sqlx::query(
                    "INSERT INTO members_created_events (id, member_id, source, created_at) VALUES (?, ?, 'import', ?)",
                )
                .bind(vuuut_core::ids::new_id())
                .bind(&id)
                .bind(&now)
                .execute(&state.db)
                .await;
                tally.created += 1;
                id
            }
        };

        let labels = get(c_labels);
        if !labels.is_empty() {
            sync_member_labels(&state, &member_id, &labels).await;
        }

        // Custom fields, where a column was pointed at one. Written through
        // the same path the admin uses, so the same validation applies and a
        // bad cell is skipped rather than stored.
        if !metafield_cols.is_empty() {
            let mut writes: HashMap<String, HashMap<String, String>> = HashMap::new();
            for (key, idx) in &metafield_cols {
                let value = get(Some(*idx));
                if !value.is_empty() {
                    writes.entry(key.clone()).or_default().insert(String::new(), value);
                }
            }
            if !writes.is_empty() {
                let writer = repos::metafields::Writer {
                    writer_type: "import".into(),
                    writer_id: None,
                    source: "import".into(),
                };
                let _ = repos::metafields::write_values(&state.db, &member_id, &writes, &writer).await;
            }
        }
        if subscribe {
            for nid in &default_newsletters {
                let _ = sqlx::query(
                    "INSERT INTO members_newsletters (id, member_id, newsletter_id, status) \
                     SELECT ?, ?, ?, 'confirmed' WHERE NOT EXISTS \
                     (SELECT 1 FROM members_newsletters WHERE member_id = ? AND newsletter_id = ?)",
                )
                .bind(vuuut_core::ids::new_id())
                .bind(&member_id)
                .bind(nid)
                .bind(&member_id)
                .bind(nid)
                .execute(&state.db)
                .await;
            }
        } else {
            let _ = sqlx::query("DELETE FROM members_newsletters WHERE member_id = ?")
                .bind(&member_id)
                .execute(&state.db)
                .await;
        }
        let stripe = get(c_stripe);
        if !stripe.is_empty() {
            let _ = sqlx::query(
                "INSERT INTO members_stripe_customers (id, member_id, customer_id, created_at, updated_at) \
                 SELECT ?, ?, ?, ?, ? WHERE NOT EXISTS (SELECT 1 FROM members_stripe_customers WHERE customer_id = ?)",
            )
            .bind(vuuut_core::ids::new_id())
            .bind(&member_id)
            .bind(&stripe)
            .bind(&now)
            .bind(&now)
            .bind(&stripe)
            .execute(&state.db)
            .await;
        }
    }

    let skipped = if tally.skipped > 0 {
        format!(", {} skipped (missing or invalid email)", tally.skipped)
    } else {
        String::new()
    };
    members_flash("ok", &format!("Imported {} new and updated {}{skipped}.", tally.created, tally.updated))
}
