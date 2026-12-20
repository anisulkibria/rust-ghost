//! Companies: the employers jobs are posted by. Each has a public page with
//! its open jobs, and receives the applications for them by email. Ones
//! sent in with a job from the site arrive as "pending" and appear when the
//! job is approved. Editor and above.

use super::*;

pub(crate) async fn companies_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = job_settings(&state);
    let companies = repo::companies(&state.db, false).await;
    let counts = repo::company_counts(&state.db, false).await;
    let live = repo::company_counts(&state.db, true).await;
    let cards: String = companies
        .iter()
        .map(|c| {
            format!(
                r#"<a class="card padded jb-company{hidden}" href="{COMPANIES}{id}/">{mark}<div><b>{name}</b><span class="muted">{tag}</span>
<span class="jb-company-meta">{n} · {open} open{contact}</span></div>{chip}</a>"#,
                hidden = if c.is_active() { "" } else { " jb-company-hidden" },
                id = esc(&c.id),
                mark = company_mark(Some(c)),
                name = esc(&c.name),
                tag = esc(&[c.industry.as_str(), c.location.as_str()].iter().filter(|x| !x.is_empty()).copied().collect::<Vec<_>>().join(" · ")),
                n = countable(counts.get(&c.id).copied().unwrap_or(0), "job"),
                open = live.get(&c.id).copied().unwrap_or(0),
                contact = if c.email.is_empty() { String::new() } else { format!(" · {}", esc(&c.email)) },
                chip = match c.status.as_str() {
                    "hidden" => r#"<span class="chip draft">Hidden</span>"#,
                    "pending" => r#"<span class="chip scheduled">Pending</span>"#,
                    _ if c.featured != 0 => r#"<span class="chip tonal">Featured</span>"#,
                    _ => "",
                },
            )
        })
        .collect();
    page_for_role(
        actor.role,
        "Companies",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}
<p class="muted dr-lead">Each company has a page at {path} listing its open jobs, and receives applications for them at its email address.</p>
<div class="jb-companies rise" style="--i:2">{body}</div>"#,
            head = crate::tools::tool_head_back("jobs", BASE, None, &format!(r#"<a class="btn" href="{COMPANIES}new/">{} New company</a>"#, svg("add"))),
            tabs = tabs_for(&state, "companies", &actor).await,
            banner = flash_banner(&q),
            path = esc(&s.paths.public_path("/jobs/company/name/")),
            body = if companies.is_empty() {
                format!(r#"<div class="card padded"><p class="muted" style="margin:0 0 12px">No companies yet.</p><a class="btn" href="{COMPANIES}new/">{} New company</a></div>"#, svg("add"))
            } else {
                cards
            },
        ),
        true,
    )
    .into_response()
}

pub(crate) async fn company_new(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    company_editor(&state, &actor, None, &q).await
}

pub(crate) async fn company_edit(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    if !vuuut_core::ids::is_objectid(&id) {
        return not_found_page_for(actor.role, &actor.user, "That company could not be found.");
    }
    let Some(c) = repo::find_company(&state.db, &id).await else {
        return not_found_page_for(actor.role, &actor.user, "That company could not be found.");
    };
    company_editor(&state, &actor, Some(c), &q).await
}

async fn company_editor(
    state: &AppState,
    actor: &Actor,
    c: Option<repo::Company>,
    q: &HashMap<String, String>,
) -> Response {
    let s = job_settings(state);
    let today = today();
    let get = |f: fn(&repo::Company) -> &str| c.as_ref().map(f).unwrap_or("").to_string();
    let field = |name: &str, label: &str, value: &str, kind: &str, extra: &str| {
        format!(
            r#"<label class="field"><input type="{kind}" name="{name}" value="{v}" placeholder=" "{extra}><span>{l}</span></label>"#,
            v = esc(value),
            l = esc(label)
        )
    };
    let action = match &c {
        Some(c) => format!("{COMPANIES}{}/", esc(&c.id)),
        None => format!("{COMPANIES}new/"),
    };
    let logo = get(|c| &c.logo);
    let sizes: String = std::iter::once(String::new())
        .chain(rules::COMPANY_SIZES.iter().map(|x| x.to_string()))
        .map(|x| {
            format!(
                r#"<option value="{v}"{s}>{l}</option>"#,
                v = esc(&x),
                s = if x == get(|c| &c.size) { " selected" } else { "" },
                l = if x.is_empty() { "Not given".to_string() } else { format!("{} people", esc(&x)) }
            )
        })
        .collect();
    let status = c.as_ref().map(|c| c.status.clone()).unwrap_or_else(|| "active".into());
    let statuses: String = [
        ("active", "Shown on the site"),
        ("hidden", "Hidden — not in the companies list"),
        ("pending", "Pending — sent in, not approved"),
    ]
    .iter()
    .map(|(k, l)| format!(r#"<option value="{k}"{s}>{l}</option>"#, s = if *k == status { " selected" } else { "" }))
    .collect();
    let jobs = match &c {
        Some(co) => {
            let (list, total) = repo::browse(
                &state.db,
                &repo::Browse { company_id: Some(&co.id), sort: "updated", limit: 8, ..Default::default() },
            )
            .await
            .unwrap_or_default();
            let cats = repo::categories(&state.db).await;
            format!(
                r#"<div class="section">Their jobs</div>{list}{more}<p><a class="btn tonal" href="{LISTINGS}new/?company={id}">{add} New job for {name}</a></p>"#,
                list = if list.is_empty() {
                    String::new()
                } else {
                    format!(
                        r#"<div class="card rows">{}</div>"#,
                        list.iter()
                            .map(|j| job_row(&s, j, std::slice::from_ref(co), &cats, &today))
                            .collect::<String>()
                    )
                },
                more = if total > 8 {
                    format!(r#"<p class="muted"><a href="{LISTINGS}?company={}">All {total}</a></p>"#, esc(&co.id))
                } else {
                    String::new()
                },
                id = esc(&co.id),
                add = svg("add"),
                name = esc(&co.name),
            )
        }
        None => String::new(),
    };
    let heading = c.as_ref().map(|c| c.name.clone()).unwrap_or_else(|| "New company".into());
    let body = format!(
        r#"{head}{banner}
<div class="dr-split">
<form class="card padded rise" style="--i:2" method="post" action="{action}" id="jb-company">
<div class="pr-agent-photo"><div class="pr-agent-photo-pic jb-logo-pic" id="jb-logo-preview">{preview}</div>
<div style="flex:1">{logo_field}<label class="btn tonal small pr-upload" data-logo-upload="jb-logo" data-preview="jb-logo-preview">{up} Upload a logo<input type="file" accept="image/*" hidden></label></div></div>
<div class="ec-grid2">{name}{slug}</div>
{tagline}
<div class="ec-grid2">{website}{email}</div>
<div class="ec-grid2">{industry}<label class="field fixed"><select name="size">{sizes}</select><span>Size</span>{caret}</label></div>
<div class="ec-grid2">{location}{phone}</div>
<div class="ec-grid2">{linkedin}{twitter}</div>
<label class="field"><textarea name="description" rows="6" maxlength="8000" placeholder=" ">{description}</textarea><span>About the company, on its page</span></label>
<label class="field fixed"><select name="status">{statuses}</select><span>Visibility</span>{caret}</label>
<label class="ec-check"><input type="checkbox" name="featured" value="1"{featured}> Featured — listed first on the companies page</label>
<div class="pr-form-actions">{delete}<button class="btn" type="submit">{check} {save}</button></div>
</form>
<div class="rise" style="--i:3">{jobs}</div></div>
{del_form}
<script src="{ASSETS}/jobs-editor.js?v={hash}" defer></script>"#,
        head = crate::tools::tool_head_back("jobs", COMPANIES, None, ""),
        banner = flash_banner(q),
        preview = if logo.is_empty() { String::new() } else { format!(r#"<img src="{}" alt="">"#, esc(&logo)) },
        logo_field = field("logo", "Logo address", &logo, "text", r#" maxlength="500" id="jb-logo""#),
        up = svg("upload"),
        name = field("name", "Name", &get(|c| &c.name), "text", r#" required maxlength="160""#),
        slug = field("slug", "Page address (blank: from the name)", &get(|c| &c.slug), "text", r#" maxlength="80""#),
        tagline = field("tagline", "Tagline — one line about what they do", &get(|c| &c.tagline), "text", r#" maxlength="200""#),
        website = field("website", "Website", &get(|c| &c.website), "url", r#" maxlength="500" placeholder="https://""#),
        email = field("email", "Email — applications go here", &get(|c| &c.email), "email", r#" maxlength="191""#),
        industry = field("industry", "Industry", &get(|c| &c.industry), "text", r#" maxlength="120""#),
        location = field("location", "Headquarters", &get(|c| &c.location), "text", r#" maxlength="120""#),
        phone = field("phone", "Phone", &get(|c| &c.phone), "tel", r#" maxlength="40""#),
        linkedin = field("linkedin", "LinkedIn page", &get(|c| &c.linkedin), "url", r#" maxlength="500" placeholder="https://""#),
        twitter = field("twitter", "X / Twitter", &get(|c| &c.twitter), "url", r#" maxlength="500" placeholder="https://""#),
        caret = SELECT_CARET,
        description = esc(&get(|c| &c.description)),
        featured = if c.as_ref().is_some_and(|c| c.featured != 0) { " checked" } else { "" },
        delete = if c.is_some() { format!(r#"<button class="btn text danger" type="submit" form="jb-company-delete">{} Delete</button>"#, svg("delete")) } else { String::new() },
        check = svg("check"),
        save = if c.is_some() { "Save" } else { "Create company" },
        del_form = c.as_ref().map(|c| format!(r#"<form method="post" action="{COMPANIES}{id}/delete/" id="jb-company-delete" data-confirm="Delete {n}|Their jobs and applications stay, with no company."></form>"#, id = esc(&c.id), n = esc(&c.name))).unwrap_or_default(),
        hash = super::editor::editor_script_hash(),
    );
    page_for_role(actor.role, &heading, "tools", Some(&actor.user), &body, true).into_response()
}

pub(crate) async fn company_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let input = match rules::CompanyInput::from_form(&form) {
        Ok(i) => i,
        Err(m) => return flash_to(&format!("{COMPANIES}new/"), "error", &m),
    };
    match repo::save_company(&state.db, None, &input).await {
        Ok(id) => flash_to(&format!("{COMPANIES}{id}/"), "ok", "Company added."),
        Err(e) => {
            tracing::error!("jobs: adding a company failed: {}", e.message());
            flash_to(&format!("{COMPANIES}new/"), "error", "The company could not be saved.")
        }
    }
}

pub(crate) async fn company_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) || repo::find_company(&state.db, &id).await.is_none() {
        return flash_to(COMPANIES, "error", "That company could not be found.");
    }
    let back = format!("{COMPANIES}{id}/");
    let input = match rules::CompanyInput::from_form(&form) {
        Ok(i) => i,
        Err(m) => return flash_to(&back, "error", &m),
    };
    match repo::save_company(&state.db, Some(&id), &input).await {
        Ok(_) => flash_to(&back, "ok", "Saved."),
        Err(e) => {
            tracing::error!("jobs: saving company {id} failed: {}", e.message());
            flash_to(&back, "error", "The company could not be saved.")
        }
    }
}

pub(crate) async fn company_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(COMPANIES, "error", "That company could not be found.");
    }
    match repo::delete_company(&state.db, &id).await {
        Ok(()) => flash_to(COMPANIES, "ok", "Company deleted. Its jobs now show no company."),
        Err(_) => flash_to(COMPANIES, "error", "That could not be deleted."),
    }
}
