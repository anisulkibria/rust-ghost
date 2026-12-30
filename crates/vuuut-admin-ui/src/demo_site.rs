//! A site that is a demonstration: anybody may look round its admin, and
//! nobody can change anything there.
//!
//! A hosting platform turns this on with `hostSettings.demo`:
//!
//! ```json
//! { "email": "demo@example.com", "password": "look-around",
//!   "bar": { "name": "Halogen", "price": "$149", "url": "https://…" } }
//! ```
//!
//! The visitor signs in as an administrator, so that every screen is there to
//! see, and [`guard`] refuses everything else on the server, whatever the
//! screens offer:
//!
//! * every request that is not a plain read;
//! * reads that hand out files: exports, backups, paid downloads and the
//!   theme itself, which is the thing for sale;
//! * writes with an Admin API key, since the keys are on the Integrations
//!   screen for the visitor to read.
//!
//! The site's own staff, the owner included, are not held back.
//!
//! [`public_guard`] does the same for the site itself: what a visitor sends in
//! a form would be on show in an admin that is open to everybody, and a
//! sign-up form that sends email is a way to bother strangers. The cart works,
//! so that a store can be tried up to the checkout.
use super::*;
use axum::http::Method;

/// What the platform said about this demo.
pub(crate) struct Demo<'a> {
    pub email: &'a str,
    pub password: &'a str,
}

pub(crate) fn of(state: &AppState) -> Option<Demo<'_>> {
    settings_of(&state.config.host_settings)
}

fn settings_of(host: &serde_json::Value) -> Option<Demo<'_>> {
    let demo = &host["demo"];
    Some(Demo {
        email: demo["email"].as_str().filter(|s| !s.is_empty())?,
        password: demo["password"].as_str().filter(|s| !s.is_empty())?,
    })
}

/// The setting that remembers which account the visitors use. Kept with the
/// secrets, so that it is in no list of settings.
const ACCOUNT: &str = "demo_visitor_account";

/// Make sure the visitor's account exists and has the password that is shown,
/// or, on a site that is a demo no longer, that nobody can use it.
///
/// Run at every start. The second half matters as much as the first: a demo
/// can be handed to a customer or copied, and its visitor is an administrator
/// whose password was on the sign-in page.
pub async fn prepare(state: &AppState) {
    match settle(&state.db, of(state)).await {
        Ok(Settled::Open(email)) => {
            tracing::info!("this is a demo: visitors sign in as {email} and can change nothing")
        }
        Ok(Settled::Closed) => {
            tracing::info!("this site is not a demo any more: the visitors' account is switched off")
        }
        Ok(Settled::Nothing) => {}
        Err(e) => tracing::error!("could not settle the demo visitors' account: {}", e.message()),
    }
}

#[derive(Debug, PartialEq)]
enum Settled {
    Open(String),
    Closed,
    Nothing,
}

async fn settle(db: &vuuut_db::Db, demo: Option<Demo<'_>>) -> vuuut_core::Result<Settled> {
    let known = vuuut_db::settings_store::secret(db, ACCOUNT).await.filter(|id| !id.is_empty());
    let Some(demo) = demo else {
        let Some(id) = known else { return Ok(Settled::Nothing) };
        retire(db, &id).await?;
        vuuut_db::settings_store::set_secret(db, "demo", ACCOUNT, "").await?;
        return Ok(Settled::Closed);
    };
    let id = account(db, &demo, known.as_deref()).await?;
    if let Some(old) = known.filter(|old| *old != id) {
        retire(db, &old).await?;
    }
    vuuut_db::settings_store::set_secret(db, "demo", ACCOUNT, &id).await?;
    Ok(Settled::Open(demo.email.to_string()))
}

async fn account(db: &vuuut_db::Db, demo: &Demo<'_>, known: Option<&str>) -> vuuut_core::Result<String> {
    let hash = bcrypt::hash(demo.password, 10).map_err(|e| vuuut_core::VuuutError::Internal(e.to_string()))?;
    let Some(user) = repos::users::find_by_email(db, demo.email).await? else {
        return Ok(repos::users::insert_staff(db, "Demo visitor", demo.email, &hash, "Administrator").await?.id);
    };
    // The address of somebody who works on the site is theirs: taking it over
    // would put a public password on a real account.
    if known != Some(user.id.as_str()) {
        return Err(vuuut_core::VuuutError::Internal(format!("{} is already a member of staff here", demo.email)));
    }
    run(db, "UPDATE users SET password = ?, status = 'active' WHERE id = ?", &[&hash, &user.id]).await?;
    Ok(user.id)
}

/// Nothing hashes to `!`, so the public password stops working even if
/// somebody makes the account active again.
async fn retire(db: &vuuut_db::Db, id: &str) -> vuuut_core::Result<()> {
    run(db, "UPDATE users SET status = 'inactive', password = '!' WHERE id = ?", &[id]).await?;
    run(db, "DELETE FROM sessions WHERE user_id = ?", &[id]).await
}

async fn run(db: &vuuut_db::Db, sql: &'static str, binds: &[&str]) -> vuuut_core::Result<()> {
    let mut q = sqlx::query(sql);
    for b in binds {
        q = q.bind(b.to_string());
    }
    q.execute(db).await.map(|_| ()).map_err(|e| vuuut_core::VuuutError::Db(e.to_string()))
}

/// Reads that give a file away instead of showing a page.
fn gives_away(path: &str) -> bool {
    let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
    if parts.contains(&"assets") {
        return false;
    }
    let last = parts.last().copied().unwrap_or("");
    let file = [".zip", ".csv", ".json", ".yaml", ".yml", ".pdf", ".db", ".sql"].iter().any(|end| last.ends_with(end));
    let taken = parts.iter().any(|p| {
        p.starts_with("export") || p.starts_with("download") || p.starts_with("backup") || *p == "db" || *p == "migrate"
    });
    // `/ecom/products/{id}/files/{file}/`: what a customer would pay for.
    let paid = parts.iter().position(|p| *p == "files").is_some_and(|i| i > 0 && i + 1 < parts.len());
    file || taken || paid
}

/// The few requests that are not reads and change nothing: signing in and out.
fn harmless(path: &str) -> bool {
    let path = path.trim_end_matches('/');
    ["/signin", "/signout", "/session"].iter().any(|end| path.ends_with(end))
}

/// May this request go through on a demo site?
///
/// `staff` is a signed-in person who is not the demo visitor.
fn allowed(method: &Method, path: &str, staff: bool) -> bool {
    if staff {
        return true;
    }
    match *method {
        Method::GET | Method::HEAD => !gives_away(path),
        Method::OPTIONS => true,
        _ => harmless(path),
    }
}

pub async fn guard(
    State(state): State<AppState>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    let Some(demo) = of(&state) else { return next.run(req).await };
    // An API key says which account it acts for, and on a demo anybody can
    // read the keys, so one never counts as staff.
    let staff = if req.headers().contains_key(header::AUTHORIZATION) {
        false
    } else {
        current_user(&state, req.headers())
            .await
            .and_then(|u| u.email)
            .is_some_and(|e| !e.eq_ignore_ascii_case(demo.email))
    };
    if !allowed(req.method(), req.uri().path(), staff) {
        return refuse(&state, &req);
    }
    let refusal = refuse(&state, &req);
    let res = next.run(req).await;
    // Whatever the address said, a file to keep is not a page to look at.
    if !staff && is_a_file(res.headers()) {
        return refusal;
    }
    res
}

fn is_a_file(headers: &axum::http::HeaderMap) -> bool {
    let has = |name: header::HeaderName, what: &[&str]| {
        headers
            .get(name)
            .and_then(|v| v.to_str().ok())
            .is_some_and(|v| what.iter().any(|w| v.to_ascii_lowercase().starts_with(w)))
    };
    has(header::CONTENT_DISPOSITION, &["attachment"])
        || has(header::CONTENT_TYPE, &["text/csv", "application/zip", "application/octet-stream", "application/sql"])
}

/// What a visitor may send to the site itself: a cart that is kept in their
/// own browser, a lookup, the password of a page, a page view.
fn public_write_allowed(path: &str) -> bool {
    let path = path.trim_end_matches('/');
    // The admin answers for itself, and the platform holds a secret.
    path.starts_with("/vuuut/")
        || path == "/vuuut"
        || path.starts_with("/ghost/")
        || path.starts_with("/.vuuut/")
        || ["/cart/add", "/cart/update", "/private", "/unlock", "/admissions/status", "/results", "/ads/api/events"]
            .iter()
            .any(|end| path.ends_with(end))
}

/// The same promise on the public side of a demo.
pub async fn public_guard(
    State(state): State<AppState>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    let reads = matches!(*req.method(), Method::GET | Method::HEAD | Method::OPTIONS);
    if reads || of(&state).is_none() || public_write_allowed(req.uri().path()) {
        return next.run(req).await;
    }
    const SAID: &str = "This is a demo, so nothing is sent or saved.";
    let html = req.headers().get(header::ACCEPT).and_then(|v| v.to_str().ok()).is_some_and(|a| a.contains("text/html"));
    if !html {
        return (
            StatusCode::FORBIDDEN,
            axum::Json(serde_json::json!({"errors": [{"message": SAID, "type": "NoPermissionError"}], "error": SAID})),
        )
            .into_response();
    }
    // Only ever a page of this site.
    let back = req
        .headers()
        .get(header::REFERER)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix(state.site_url().as_str()))
        .map(|p| format!("/{}", p.trim_start_matches('/')))
        .unwrap_or_else(|| "/".into());
    (
        StatusCode::FORBIDDEN,
        axum::response::Html(format!(
            r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta name="robots" content="noindex"><title>This is a demo</title>
<style>body{{margin:0;min-height:100vh;display:grid;place-items:center;font:17px/1.6 system-ui,sans-serif;background:#f6f5f4;color:#1d1b1a}}main{{max-width:420px;padding:32px}}h1{{font-size:28px;line-height:1.2;margin:0 0 8px}}p{{margin:0 0 24px}}a{{display:inline-block;padding:12px 22px;border-radius:10px;background:#1d1b1a;color:#fff;text-decoration:none}}@media(prefers-color-scheme:dark){{body{{background:#171615;color:#f1efed}}a{{background:#f1efed;color:#171615}}}}</style></head>
<body><main><h1>This is a demo</h1><p>Nothing is sent or saved here. On a site of your own, this form works.</p><a href="{}">Go back</a></main></body></html>"#,
            esc(&back)
        )),
    )
        .into_response()
}

const REFUSAL: &str = "This is a demo, so nothing can be saved, changed, deleted or downloaded.";

fn refuse(state: &AppState, req: &axum::extract::Request) -> Response {
    let wants =
        |name: header::HeaderName| req.headers().get(name).and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    let script = wants(header::ACCEPT).contains("json")
        || wants(header::CONTENT_TYPE).contains("json")
        || req.uri().path().contains("/api/")
        || (!wants(header::ACCEPT).contains("html") && *req.method() != Method::GET);
    if script {
        return (
            StatusCode::FORBIDDEN,
            axum::Json(
                serde_json::json!({"errors": [{"message": REFUSAL, "type": "NoPermissionError"}], "error": REFUSAL}),
            ),
        )
            .into_response();
    }
    // Back to the page the button was on, with the reason in its banner.
    let from = wants(header::REFERER);
    let path = from
        .strip_prefix(state.site_url().as_str())
        .filter(|p| p.starts_with(&state.admin_path()))
        .and_then(|p| p.split(['?', '#']).next())
        .unwrap_or(ADMIN_HOME)
        .to_string();
    let message = form_urlencoded::Serializer::new(String::new()).append_pair("error", REFUSAL).finish();
    Redirect::to(&format!("{path}?{message}")).into_response()
}

/// On the sign-in page: what to sign in with.
pub(crate) fn sign_in_note(demo: &Demo<'_>) -> String {
    format!(
        r#"<div class="banner info" style="margin:0 0 16px"><span class="msg">This is a demo. The details are filled in, so just press <b>Sign in</b> and look around. Nothing can be changed.<br>Email <code>{}</code>, password <code>{}</code></span></div>"#,
        esc(demo.email),
        esc(demo.password)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_visitor_can_look_and_nothing_else() {
        let visit = |m: Method, p: &str| allowed(&m, p, false);
        for page in [
            "/posts/",
            "/ecom/products/abc/",
            "/settings/",
            "/dashboard/",
            "/media/files/",
            "/assets/admin.js",
            "/assets/x/files/y.json",
            "/api/admin/posts/",
        ] {
            assert!(visit(Method::GET, page), "{page} should open");
        }
        for m in [Method::POST, Method::PUT, Method::PATCH, Method::DELETE] {
            for path in [
                "/posts/new/",
                "/settings/general/",
                "/api/admin/posts/",
                "/themes/upload/",
                "/danger/",
                "/forgot-password/",
                "/setup/",
            ] {
                assert!(!visit(m.clone(), path), "{m} {path} went through");
            }
        }
        assert!(visit(Method::POST, "/signin/") && visit(Method::POST, "/signout/"));
    }

    /// The theme is what is for sale, and a backup has it in it.
    #[test]
    fn nothing_can_be_taken_away() {
        for path in [
            "/backups/",
            "/backups/download/x.zip",
            "/backups/export/themes/",
            "/settings/migration/export/content/",
            "/members/export/",
            "/ecom/orders/export.csv",
            "/ecom/products/1/files/2/",
            "/api/admin/themes/halogen/download/",
            "/api/admin/db/",
            "/api/admin/exports/download/",
            "/routes/download/",
            "/tables/1/prices.csv",
            "/docs/spaces/import/export.zip",
            "/permissions/export.json",
        ] {
            assert!(!allowed(&Method::GET, path, false), "{path} was given away");
        }
    }

    #[test]
    fn the_sites_own_staff_are_not_held_back() {
        assert!(allowed(&Method::POST, "/posts/new/", true));
        assert!(allowed(&Method::GET, "/backups/", true));
    }

    #[test]
    fn files_are_known_by_what_they_are_too() {
        let with = |name: header::HeaderName, value: &str| {
            let mut h = axum::http::HeaderMap::new();
            h.insert(name, value.parse().unwrap());
            is_a_file(&h)
        };
        assert!(with(header::CONTENT_DISPOSITION, "Attachment; filename=\"members.csv\""));
        assert!(with(header::CONTENT_TYPE, "text/csv; charset=utf-8"));
        assert!(!with(header::CONTENT_TYPE, "text/html; charset=utf-8"));
        assert!(!with(header::CONTENT_DISPOSITION, "inline"));
    }

    /// What a visitor writes would be on show in the open admin.
    #[test]
    fn the_site_itself_takes_nothing_in_but_a_cart() {
        for path in [
            "/shop/cart/add/",
            "/store/cart/update/",
            "/private/",
            "/vuuut/signin/",
            "/.vuuut/platform/login",
            "/results/",
            "/institute/results/",
            "/admissions/status/",
        ] {
            assert!(public_write_allowed(path), "{path} should work");
        }
        for path in [
            "/members/api/send-magic-link/",
            "/members/api/comments/",
            "/shop/checkout/",
            "/shop/downloads/signin/",
            "/forums/new/",
            "/portfolio/contact/",
            "/contact/",
            "/admissions/",
            "/jobs/x/apply/",
            "/support/api/messages/",
            "/webmentions/receive/",
        ] {
            assert!(!public_write_allowed(path), "{path} went through");
        }
    }

    /// The whole life of the visitors' account, over several starts: a demo
    /// that is handed over must not leave its public password working.
    #[tokio::test]
    async fn the_public_password_dies_with_the_demo() {
        let test_db = vuuut_db::pool::connect_test().await.unwrap();
        let db = &test_db.pool();
        let demo = |password| Demo { email: "demo@example.com", password };
        let visitor = async || repos::users::find_by_email(db, "demo@example.com").await.unwrap();
        let works = async |password: &str| {
            let user = visitor().await.unwrap();
            user.status.as_deref() == Some("active")
                && bcrypt::verify(password, user.password.as_deref().unwrap_or("")).unwrap_or(false)
        };

        assert_eq!(settle(db, None).await.unwrap(), Settled::Nothing, "never was one");
        for password in ["look-around", "look-around", "changed-since"] {
            assert!(matches!(settle(db, Some(demo(password))).await.unwrap(), Settled::Open(_)));
            assert!(works(password).await, "{password}");
        }
        let id = visitor().await.unwrap().id;
        repos::sessions::create(db, &id).await.unwrap();

        assert_eq!(settle(db, None).await.unwrap(), Settled::Closed);
        assert!(!works("changed-since").await);
        let open: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM sessions WHERE user_id = ?")
            .bind(&id)
            .fetch_one(db)
            .await
            .unwrap();
        assert_eq!(open, 0, "a visitor stayed signed in");
        assert_eq!(settle(db, None).await.unwrap(), Settled::Nothing);

        // A real member of staff is never given the public password.
        repos::users::insert_staff(db, "Sam", "sam@example.com", "hash", "Editor").await.unwrap();
        assert!(settle(db, Some(Demo { email: "sam@example.com", password: "look-around" })).await.is_err());
    }

    #[test]
    fn an_ordinary_site_is_not_a_demo() {
        assert!(settings_of(&serde_json::Value::Null).is_none());
        assert!(settings_of(&serde_json::json!({"demo": {"email": "a@b.c"}})).is_none(), "no password, no demo");
    }
}
