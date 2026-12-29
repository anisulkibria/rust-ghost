//! One-click migration: pull a whole site across from where it lives now,
//! over that platform's own API, instead of exporting a file there and
//! uploading it here.
//!
//! | Source     | How                                   | What comes across |
//! |------------|---------------------------------------|-------------------|
//! | Ghost      | Admin API key (or Content API key)    | posts and pages with their Lexical, tags, members and labels — drafts too with an Admin key |
//! | WordPress  | REST API (`/wp-json/wp/v2/`)          | published posts and pages, categories and tags, feature images; drafts too with an application password |
//! | Substack   | its public API (`/api/v1/`)           | published posts; paid posts as far as Substack shows them publicly |
//! | Any feed   | RSS or Atom                           | what the feed holds — Medium, Blogger, Tumblr and most others |
//!
//! Everything goes through the same importer as an uploaded file
//! (`vuuut_db::transfer::import`), so a post that already exists here (same
//! slug) is updated rather than copied, and running a migration twice is
//! safe. Optionally every image the content uses is downloaded into
//! `content/images/imported/<host>/…` and the posts are pointed at the copy,
//! so the old site can be switched off.
//!
//! ## Safety
//!
//! Administrators only (the admin screen checks). The server fetches the
//! address it is given, so only public hosts are reached — never this
//! machine or a private network ([`allowed`]), and every redirect is checked
//! the same way. Keys are used for the one run and never stored. One
//! migration runs at a time; its progress is kept in memory for the screen.

use crate::AppState;
use serde_json::{json, Value};
use std::sync::Mutex;
use vuuut_core::content_import::{self as ci, Converted, Incoming};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Ghost,
    WordPress,
    Substack,
    Feed,
}

impl Source {
    pub fn parse(s: &str) -> Option<Source> {
        match s {
            "ghost" => Some(Source::Ghost),
            "wordpress" => Some(Source::WordPress),
            "substack" => Some(Source::Substack),
            "feed" => Some(Source::Feed),
            _ => None,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Source::Ghost => "Ghost",
            Source::WordPress => "WordPress",
            Source::Substack => "Substack",
            Source::Feed => "RSS feed",
        }
    }
}

/// What the form asked for.
#[derive(Debug, Clone)]
pub struct Request {
    pub source: Source,
    pub url: String,
    /// Ghost: an Admin API key (`id:secret`) or a Content API key.
    pub key: String,
    /// WordPress: a user name and an application password, for drafts.
    pub username: String,
    pub password: String,
    pub members: bool,
    pub images: bool,
    pub backup_first: bool,
}

/// Where a running (or the last) migration is.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Progress {
    pub source: String,
    pub host: String,
    pub running: bool,
    pub ok: bool,
    pub step: String,
    pub log: Vec<String>,
    pub summary: String,
    pub started: i64,
    pub finished: i64,
}

static JOB: Mutex<Option<Progress>> = Mutex::new(None);

/// The running or most recent migration, for the screen.
pub fn progress() -> Option<Progress> {
    JOB.lock().ok().and_then(|j| j.clone())
}

/// Forget a finished migration's report.
pub fn dismiss() {
    if let Ok(mut j) = JOB.lock() {
        if j.as_ref().is_some_and(|p| !p.running) {
            *j = None;
        }
    }
}

fn update(f: impl FnOnce(&mut Progress)) {
    if let Ok(mut j) = JOB.lock() {
        if let Some(p) = j.as_mut() {
            f(p);
        }
    }
}

fn step(text: impl Into<String>) {
    let text = text.into();
    tracing::info!("migration: {text}");
    update(|p| {
        p.step = text.clone();
        p.log.push(text);
    });
}

/// Is this an address the server may fetch? Public hosts only, over http or
/// https. In development a private host is allowed too, so a local Ghost or
/// WordPress can be migrated while trying things out.
pub fn allowed(state: &AppState, url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    let as_https = match lower.strip_prefix("http://") {
        Some(rest) => format!("https://{rest}"),
        None => lower.clone(),
    };
    if !as_https.starts_with("https://") {
        return false;
    }
    if vuuut_core::property_feeds::public_host(&as_https) {
        return true;
    }
    state.config.env == "development"
        && !as_https["https://".len()..].split(['/', '?', '#']).next().unwrap_or("").contains('@')
}

/// `example.com/blog/` → `https://example.com/blog`.
pub fn normalize(url: &str) -> String {
    let url = url.trim();
    let with_scheme = if url.starts_with("http://") || url.starts_with("https://") {
        url.to_string()
    } else {
        format!("https://{url}")
    };
    let mut out = with_scheme.split(['?', '#']).next().unwrap_or("").trim_end_matches('/').to_string();
    for suffix in ["/ghost", "/wp-admin", "/wp-json"] {
        if let Some(stripped) = out.strip_suffix(suffix) {
            out = stripped.to_string();
        }
    }
    out
}

pub fn host_of(url: &str) -> String {
    url.split("://").nth(1).unwrap_or(url).split(['/', '?', '#', ':']).next().unwrap_or("").to_ascii_lowercase()
}

/// Start a migration in the background. Refused while one is running.
pub fn start(state: &AppState, req: Request, owner_id: String) -> Result<(), String> {
    let url = normalize(&req.url);
    if host_of(&url).is_empty() {
        return Err("Enter the address of the site to migrate from.".into());
    }
    if !allowed(state, &url) {
        return Err("That address cannot be reached from here: it must be a public website, not this server or a private network.".into());
    }
    if req.source == Source::Ghost && req.key.trim().is_empty() {
        return Err("Ghost needs an API key: in the old site's admin, Settings → Integrations → Add custom integration, then copy its Admin API key.".into());
    }
    {
        let mut job = JOB.lock().map_err(|_| "The migration status is unavailable.".to_string())?;
        if job.as_ref().is_some_and(|p| p.running) {
            return Err("A migration is already running. Wait for it to finish.".into());
        }
        *job = Some(Progress {
            source: req.source.label().into(),
            host: host_of(&url),
            running: true,
            ok: false,
            step: "Starting".into(),
            log: Vec::new(),
            summary: String::new(),
            started: chrono::Utc::now().timestamp(),
            finished: 0,
        });
    }
    let state = state.clone();
    tokio::spawn(async move {
        let _working = vuuut_core::busy::working("bringing a site across");
        let req = Request { url, ..req };
        let result = run(&state, &req, &owner_id).await;
        let (ok, summary) = match result {
            Ok(s) => (true, s),
            Err(e) => (false, e),
        };
        if ok {
            crate::webhooks::fire(&state, "site.changed", json!({}));
        }
        tracing::info!("migration finished ({ok}): {summary}");
        update(|p| {
            p.running = false;
            p.ok = ok;
            p.summary = summary.clone();
            p.step = if ok { "Finished".into() } else { "Stopped".into() };
            p.finished = chrono::Utc::now().timestamp();
        });
    });
    Ok(())
}

fn client(state: &AppState) -> reqwest::Client {
    let dev = state.config.env == "development";
    // A developer moves sites between ports of one machine.
    let builder = if dev { reqwest::Client::builder() } else { crate::net::guarded(0) };
    builder
        .timeout(std::time::Duration::from_secs(60))
        .user_agent(vuuut_core::user_agent("site migration"))
        .redirect(reqwest::redirect::Policy::custom(move |a| {
            let u = a.url().as_str().replacen("http://", "https://", 1);
            if a.previous().len() < 6 && (dev || vuuut_core::property_feeds::public_host(&u)) {
                a.follow()
            } else {
                a.stop()
            }
        }))
        .build()
        .unwrap_or_default()
}

/// An answer that was not what was asked for.
#[derive(Debug)]
struct Refused {
    /// 0 when there was no answer at all.
    status: u16,
    /// The site's own name for the reason, such as WordPress's
    /// `incorrect_password`. Empty when it gave none.
    code: String,
    /// The site's own words, empty when it gave none.
    detail: String,
    text: String,
}

impl From<String> for Refused {
    fn from(text: String) -> Self {
        Refused { status: 0, code: String::new(), detail: String::new(), text }
    }
}

/// How long to wait before asking again, each time.
#[cfg(not(test))]
const WAITS: [std::time::Duration; 2] = [std::time::Duration::from_secs(3), std::time::Duration::from_secs(10)];
#[cfg(test)]
const WAITS: [std::time::Duration; 2] = [std::time::Duration::from_millis(1); 2];

/// Whether the same question may well be answered in a moment: the site is
/// busy, or its guard against robots took offence at so many questions. A
/// refusal in JSON is the site's own answer and stays the same.
fn for_now(res: &reqwest::Response) -> bool {
    let header = |name: &str| res.headers().get(name).and_then(|v| v.to_str().ok()).unwrap_or_default();
    match res.status().as_u16() {
        403 => !header("content-type").contains("json"),
        429 | 502 | 503 | 504 => true,
        _ => false,
    }
}

/// Send a request, and again after a pause when the site refuses it only for
/// now. Bringing a whole site across asks hundreds of questions in a row, and
/// one of them failing must not cost a page or a picture.
async fn send(req: reqwest::RequestBuilder) -> Result<reqwest::Response, reqwest::Error> {
    for wait in WAITS {
        let Some(again) = req.try_clone() else { break };
        match again.send().await {
            Ok(res) if !for_now(&res) => return Ok(res),
            Err(e) if !(e.is_timeout() || e.is_connect() || e.is_request()) => return Err(e),
            _ => tokio::time::sleep(wait).await,
        }
    }
    req.send().await
}

async fn get_json(
    http: &reqwest::Client,
    url: &str,
    auth: Option<&str>,
) -> Result<(Value, reqwest::header::HeaderMap), String> {
    ask(http, url, auth).await.map_err(|r| r.text)
}

async fn ask(
    http: &reqwest::Client,
    url: &str,
    auth: Option<&str>,
) -> Result<(Value, reqwest::header::HeaderMap), Refused> {
    let mut req = http.get(url).header("Accept", "application/json");
    if let Some(a) = auth {
        req = req.header("Authorization", a);
    }
    if url.contains("/ghost/api/") {
        req = req.header("Accept-Version", "v5.0");
    }
    let res = send(req).await.map_err(|e| format!("Could not reach {}: {e}", host_of(url)))?;
    let status = res.status();
    let headers = res.headers().clone();
    let text = res.text().await.map_err(|e| e.to_string())?;
    if !status.is_success() {
        let said: Value = serde_json::from_str(&text).unwrap_or_default();
        let detail = said["errors"][0]["message"].as_str().or_else(|| said["message"].as_str()).unwrap_or_default();
        return Err(Refused {
            status: status.as_u16(),
            code: said["code"].as_str().unwrap_or_default().to_string(),
            detail: detail.to_string(),
            text: format!(
                "{} answered {}{}",
                host_of(url),
                status.as_u16(),
                if detail.is_empty() { String::new() } else { format!(": {detail}") }
            ),
        });
    }
    let value = serde_json::from_str(&text)
        .map_err(|_| format!("{} did not answer with JSON — is that the right address?", host_of(url)))?;
    Ok((value, headers))
}

async fn run(state: &AppState, req: &Request, owner_id: &str) -> Result<String, String> {
    let http = client(state);
    if req.backup_first {
        step("Backing up this site first, so the migration can be undone");
        let note = format!("Before migrating from {}", host_of(&req.url));
        crate::backups::create_with_note(state, crate::backups::Kind::Manual, &note)
            .await
            .map_err(|e| format!("The safety backup failed, so nothing was imported: {}", e.message()))?;
    }
    let (mut data, members, extra) = match req.source {
        Source::Ghost => ghost(&http, req).await?,
        Source::WordPress => {
            let (data, extra) = wordpress(&http, req).await?;
            (data, Vec::new(), extra)
        }
        Source::Substack => substack(&http, req).await?,
        Source::Feed => (feed(&http, req).await?, Vec::new(), String::new()),
    };
    let mut images = (0, 0);
    if req.images {
        images = copy_images(state, &http, &req.url, &mut data).await;
    }
    let posts: Vec<Value> = data["posts"].as_array().cloned().unwrap_or_default();
    if posts.is_empty() {
        return Err("Nothing to import: the site gave no posts or pages.".into());
    }
    for p in data["posts"].as_array_mut().into_iter().flatten() {
        p["authors"] = json!([{"id": owner_id}]);
    }
    step(format!("Importing {} posts and pages", posts.len()));
    let prepared = crate::publishing::prepare_content_import(&data);
    vuuut_db::transfer::import(&state.db, &prepared, owner_id)
        .await
        .map_err(|e| format!("The import failed and nothing was changed: {}", e.message()))?;
    let _ = state.settings.reload(&state.db).await;

    let mut member_count = 0;
    if !members.is_empty() {
        step(format!("Importing {} members", members.len()));
        member_count = import_members(state, &members).await;
    }
    let pages = posts.iter().filter(|p| p["type"] == "page").count();
    let tags = data["tags"].as_array().map_or(0, Vec::len);
    let mut summary = format!(
        "Migrated {} {}, {} {} and {} {} from {}.",
        posts.len() - pages,
        if posts.len() - pages == 1 { "post" } else { "posts" },
        pages,
        if pages == 1 { "page" } else { "pages" },
        tags,
        if tags == 1 { "tag" } else { "tags" },
        host_of(&req.url),
    );
    if member_count > 0 {
        summary.push_str(&format!(" {member_count} members came across."));
    }
    if req.images {
        let (copied, left) = images;
        summary.push_str(&format!(" {copied} images were copied to this site."));
        if left > 0 {
            summary.push_str(&format!(
                " {left} could not be fetched from the old site, most often because they are no longer there."
            ));
        }
    } else {
        summary.push_str(" Images still load from the old site.");
    }
    if !extra.is_empty() {
        summary.push(' ');
        summary.push_str(&extra);
    }
    Ok(summary)
}

// ---------------------------------------------------------------------------
// Ghost
// ---------------------------------------------------------------------------

/// A five-minute Admin API token for an `id:secret` key.
fn ghost_token(key: &str) -> Result<String, String> {
    let (id, secret) = key.trim().split_once(':').ok_or("An Admin API key looks like id:secret.")?;
    let secret = hex::decode(secret.trim())
        .map_err(|_| "That Admin API key is not valid — copy it again from Settings → Integrations.".to_string())?;
    let now = chrono::Utc::now().timestamp();
    let mut header = jsonwebtoken::Header::new(jsonwebtoken::Algorithm::HS256);
    header.kid = Some(id.trim().to_string());
    jsonwebtoken::encode(
        &header,
        &json!({"iat": now, "exp": now + 300, "aud": "/admin/"}),
        &jsonwebtoken::EncodingKey::from_secret(&secret),
    )
    .map_err(|e| e.to_string())
}

async fn ghost_all(
    http: &reqwest::Client,
    base: &str,
    key: &str,
    resource: &str,
    extra: &str,
) -> Result<Vec<Value>, String> {
    let admin = key.contains(':');
    let mut out = Vec::new();
    let mut page = 1;
    loop {
        let url = if admin {
            format!("{base}/ghost/api/admin/{resource}/?limit=100&page={page}&{extra}")
        } else {
            format!("{base}/ghost/api/content/{resource}/?key={}&limit=100&page={page}&{extra}", key.trim())
        };
        let auth = if admin { Some(format!("Ghost {}", ghost_token(key)?)) } else { None };
        let (v, _) = get_json(http, &url, auth.as_deref()).await?;
        let rows = v[resource].as_array().cloned().unwrap_or_default();
        out.extend(rows);
        if v["meta"]["pagination"]["next"].is_null() || page > 1000 {
            break;
        }
        page += 1;
        step(format!("Read {} {resource}", out.len()));
    }
    Ok(out)
}

const GHOST_POST_FIELDS: &[&str] = &[
    "id",
    "title",
    "slug",
    "html",
    "lexical",
    "mobiledoc",
    "status",
    "visibility",
    "featured",
    "published_at",
    "created_at",
    "updated_at",
    "custom_excerpt",
    "feature_image",
    "feature_image_alt",
    "feature_image_caption",
    "meta_title",
    "meta_description",
    "og_image",
    "og_title",
    "og_description",
    "twitter_image",
    "twitter_title",
    "twitter_description",
    "codeinjection_head",
    "codeinjection_foot",
    "custom_template",
    "canonical_url",
    "email_subject",
];

async fn ghost(http: &reqwest::Client, req: &Request) -> Result<(Value, Vec<MemberIn>, String), String> {
    let base = &req.url;
    let key = req.key.trim();
    let admin = key.contains(':');
    step(format!("Connecting to the Ghost site at {}", host_of(base)));
    let formats =
        if admin { "formats=html,lexical,mobiledoc&include=tags,authors" } else { "formats=html&include=tags,authors" };
    let posts = ghost_all(http, base, key, "posts", formats).await?;
    step(format!("Read {} posts", posts.len()));
    let pages = ghost_all(http, base, key, "pages", formats).await?;
    step(format!("Read {} pages", pages.len()));

    let mut tags: Vec<Value> = Vec::new();
    let mut out_posts = Vec::new();
    for (kind, list) in [("post", &posts), ("page", &pages)] {
        for p in list {
            let mut obj = serde_json::Map::new();
            for f in GHOST_POST_FIELDS {
                if let Some(v) = p.get(*f).filter(|v| !v.is_null()) {
                    obj.insert((*f).to_string(), v.clone());
                }
            }
            obj.insert("type".into(), json!(kind));
            if obj.get("visibility").and_then(Value::as_str) == Some("tiers") {
                obj.insert("visibility".into(), json!("paid"));
            }
            let mut refs = Vec::new();
            for t in p["tags"].as_array().into_iter().flatten() {
                let Some(id) = t["id"].as_str() else { continue };
                if !tags.iter().any(|x| x["id"] == json!(id)) {
                    let mut tag = serde_json::Map::new();
                    for f in [
                        "id",
                        "name",
                        "slug",
                        "description",
                        "feature_image",
                        "visibility",
                        "meta_title",
                        "meta_description",
                        "accent_color",
                    ] {
                        if let Some(v) = t.get(f).filter(|v| !v.is_null()) {
                            tag.insert(f.into(), v.clone());
                        }
                    }
                    tags.push(Value::Object(tag));
                }
                refs.push(json!({"id": id}));
            }
            obj.insert("tags".into(), json!(refs));
            out_posts.push(Value::Object(obj));
        }
    }
    let mut members = Vec::new();
    let mut extra = String::new();
    if req.members {
        if admin {
            let rows = ghost_all(http, base, key, "members", "include=labels,newsletters").await?;
            step(format!("Read {} members", rows.len()));
            let paid = rows.iter().filter(|m| m["status"] != "free").count();
            for m in &rows {
                let Some(email) = m["email"].as_str() else { continue };
                members.push(MemberIn {
                    email: email.to_string(),
                    name: m["name"].as_str().unwrap_or("").to_string(),
                    note: m["note"].as_str().unwrap_or("").to_string(),
                    created_at: m["created_at"].as_str().unwrap_or("").to_string(),
                    labels: m["labels"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|l| l["name"].as_str().map(str::to_string))
                        .collect(),
                    subscribed: m["newsletters"].as_array().is_some_and(|n| !n.is_empty())
                        || m["subscribed"] == json!(true),
                });
            }
            if paid > 0 {
                extra = format!(
                    "{paid} paid members came across as free members: their subscriptions stay with Stripe. Connect the same Stripe account under Settings → Membership to carry billing on."
                );
            }
        } else {
            extra = "Members need an Admin API key; a Content API key can only read published posts.".into();
        }
    }
    if !admin {
        let note =
            "Only published, public content came across: a Content API key cannot read drafts or members-only posts.";
        extra = if extra.is_empty() { note.into() } else { format!("{note} {extra}") };
    }
    Ok((json!({"posts": out_posts, "tags": tags}), members, extra))
}

// ---------------------------------------------------------------------------
// WordPress
// ---------------------------------------------------------------------------

/// What WordPress calls a wrong user name or application password.
const WP_WRONG_SIGN_IN: [&str; 3] = ["incorrect_password", "invalid_username", "invalid_email"];

/// Why the drafts of a WordPress site stayed behind, if they did: a sign-in it
/// takes no notice of leaves what everybody can read.
///
/// A site with application passwords turned off, as security plugins do, or
/// with a server that drops the `Authorization` header, answers as if nobody
/// had signed in. It then refuses `status=any` with “Invalid parameter(s):
/// status”, which says nothing to anybody.
async fn wp_not_signed_in(http: &reqwest::Client, base: &str, root: &str, auth: &str) -> Result<String, String> {
    let host = host_of(base);
    let me = match ask(http, &wp_url(root, "users/me", "_fields=id"), Some(auth)).await {
        Ok(_) => return Ok(format!("Only what is published came across: that user may not edit the posts of {host}.")),
        Err(e) => e,
    };
    if WP_WRONG_SIGN_IN.contains(&me.code.as_str()) {
        return Err(wp_wrong_sign_in(&host, &me));
    }
    let index = get_json(http, &wp_url(root.trim_end_matches("wp/v2/"), "", "_fields=authentication"), None).await;
    let off = index.is_ok_and(|(v, _)| v["authentication"].get("application-passwords").is_none());
    Ok(if off {
        format!("Only what is published came across: application passwords are turned off at {host}, often by a security plugin. For the drafts, turn them on there, make one in your profile, and migrate again.")
    } else {
        format!("Only what is published came across: {host} took no notice of the user name and application password. For the drafts, make a new application password there in your profile, and migrate again.")
    })
}

fn wp_wrong_sign_in(host: &str, why: &Refused) -> String {
    format!(
        "{host} did not accept the user name and application password{} An application password is not the one you sign in with: make one in WordPress under Users → Profile. Leave both empty to bring only what is published.",
        if why.detail.is_empty() { ".".to_string() } else { format!(": {}", ci::decode_entities(&ci::strip_tags(&why.detail))) }
    )
}

async fn wordpress(http: &reqwest::Client, req: &Request) -> Result<(Value, String), String> {
    let base = &req.url;
    step(format!("Connecting to the WordPress site at {}", host_of(base)));
    let auth = if req.username.trim().is_empty() || req.password.trim().is_empty() {
        None
    } else {
        use base64::Engine;
        let pass: String = req.password.split_whitespace().collect();
        Some(format!(
            "Basic {}",
            base64::engine::general_purpose::STANDARD.encode(format!("{}:{pass}", req.username.trim()))
        ))
    };
    // Pretty permalinks give /wp-json/; without them only ?rest_route= works.
    let roots = [format!("{base}/wp-json/wp/v2/"), format!("{base}/?rest_route=/wp/v2/")];
    let mut root = None;
    let mut last_err = String::new();
    for r in &roots {
        let probe = wp_url(r, "types", "");
        match ask(http, &probe, auth.as_deref()).await {
            Ok((v, _)) if v.get("post").is_some() => {
                root = Some(r.clone());
                break;
            }
            Ok(_) => last_err = "the answer was not WordPress's".into(),
            Err(e) if WP_WRONG_SIGN_IN.contains(&e.code.as_str()) => return Err(wp_wrong_sign_in(&host_of(base), &e)),
            Err(e) => last_err = e.text,
        }
    }
    let root = root.ok_or_else(|| format!("No WordPress REST API at {} ({last_err}). Check the address, or upload the export file from Tools → Export instead.", host_of(base)))?;
    let mut out = Converted { source: "WordPress", ..Default::default() };
    let mut extra = String::new();
    for (kind, resource) in [("post", "posts"), ("page", "pages")] {
        // Asked for each: an author may edit posts and no pages.
        let mut edit = "";
        if let Some(a) = &auth {
            let drafts = "&status=any&context=edit";
            match ask(http, &wp_url(&root, resource, &format!("per_page=1&_fields=id{drafts}")), Some(a)).await {
                Ok(_) => edit = drafts,
                Err(e) if WP_WRONG_SIGN_IN.contains(&e.code.as_str()) => {
                    return Err(wp_wrong_sign_in(&host_of(base), &e))
                }
                // Out of reach or out of order, which is not a no.
                Err(e) if !matches!(e.status, 400 | 401 | 403) => return Err(e.text),
                Err(_) if kind == "post" => extra = wp_not_signed_in(http, base, &root, a).await?,
                Err(_) if extra.is_empty() => {
                    extra = format!(
                        "Only published pages came across: that user may not edit the pages of {}.",
                        host_of(base)
                    );
                }
                Err(_) => {}
            }
        }
        let mut page = 1;
        loop {
            let url = wp_url(&root, resource, &format!("per_page=100&page={page}&_embed=1{edit}"));
            let (v, headers) = match get_json(http, &url, auth.as_deref()).await {
                Ok(x) => x,
                Err(e) if page > 1 && e.contains("400") => break,
                Err(e) => return Err(e),
            };
            let rows = v.as_array().cloned().unwrap_or_default();
            if rows.is_empty() {
                break;
            }
            for p in &rows {
                match wp_item(p, kind) {
                    Some(i) => out.posts.push(i),
                    None => out.skipped += 1,
                }
            }
            step(format!("Read {} posts and pages", out.posts.len()));
            let total: u32 = headers
                .get("x-wp-totalpages")
                .and_then(|h| h.to_str().ok())
                .and_then(|s| s.parse().ok())
                .unwrap_or(page);
            if page >= total || page > 1000 {
                break;
            }
            page += 1;
        }
    }
    if out.posts.is_empty() {
        return Err("That WordPress site has no published posts or pages to read.".into());
    }
    Ok((out.to_ghost_data(), extra))
}

fn wp_url(root: &str, path: &str, query: &str) -> String {
    let sep = if root.contains('?') { '&' } else { '?' };
    if query.is_empty() {
        format!("{root}{path}")
    } else {
        format!("{root}{path}{sep}{query}")
    }
}

fn wp_item(p: &Value, kind: &'static str) -> Option<Incoming> {
    let status = p["status"].as_str().unwrap_or("publish");
    if matches!(status, "trash" | "auto-draft" | "inherit") {
        return None;
    }
    let protected = p["content"]["protected"] == json!(true);
    let date = p["date_gmt"]
        .as_str()
        .and_then(|d| chrono::NaiveDateTime::parse_from_str(d, "%Y-%m-%dT%H:%M:%S").ok())
        .map(|d| d.and_utc().to_rfc3339())
        .unwrap_or_default();
    let feature_image = p["_embedded"]["wp:featuredmedia"][0]["source_url"].as_str().unwrap_or("").to_string();
    let tags = p["_embedded"]["wp:term"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|group| group.as_array().cloned().unwrap_or_default())
        .filter(|t| matches!(t["taxonomy"].as_str(), Some("category" | "post_tag")) && t["slug"] != "uncategorized")
        .map(|t| (ci::decode_entities(t["name"].as_str().unwrap_or("")), t["slug"].as_str().unwrap_or("").to_string()))
        .collect();
    Some(Incoming {
        title: ci::decode_entities(&ci::strip_tags(p["title"]["rendered"].as_str().unwrap_or(""))).trim().to_string(),
        slug: p["slug"].as_str().unwrap_or("").to_string(),
        html: p["content"]["rendered"].as_str().unwrap_or("").trim().to_string(),
        kind,
        published: matches!(status, "publish" | "future" | "private") && !protected,
        published_at: date,
        // `excerpt.raw` is only what the author wrote; `rendered` is
        // WordPress's automatic one, which the theme makes anyway.
        excerpt: p["excerpt"]["raw"].as_str().unwrap_or("").trim().to_string(),
        feature_image,
        visibility: if status == "private" { "members" } else { "public" },
        tags,
    })
}

// ---------------------------------------------------------------------------
// Substack
// ---------------------------------------------------------------------------

async fn substack(http: &reqwest::Client, req: &Request) -> Result<(Value, Vec<MemberIn>, String), String> {
    let base = &req.url;
    step(format!("Connecting to the Substack at {}", host_of(base)));
    let mut list = Vec::new();
    let mut offset = 0;
    loop {
        let (v, _) = get_json(http, &format!("{base}/api/v1/archive?sort=new&offset={offset}&limit=50"), None).await?;
        let rows = v.as_array().cloned().unwrap_or_default();
        if rows.is_empty() || offset > 10_000 {
            break;
        }
        offset += rows.len();
        list.extend(rows);
        step(format!("Found {} posts", list.len()));
    }
    let mut out = Converted { source: "Substack", ..Default::default() };
    let mut previews = 0;
    for (i, p) in list.iter().enumerate() {
        let slug = p["slug"].as_str().unwrap_or("");
        if slug.is_empty() || p["type"] == "thread" {
            out.skipped += 1;
            continue;
        }
        let body = match get_json(http, &format!("{base}/api/v1/posts/{slug}"), None).await {
            Ok((v, _)) => v,
            Err(_) => {
                out.skipped += 1;
                continue;
            }
        };
        let audience = p["audience"].as_str().unwrap_or("everyone");
        if matches!(audience, "only_paid" | "founding") && body["truncated_body_text"].is_string() {
            previews += 1;
        }
        let row = ci::SubstackRow {
            post_id: slug,
            post_date: p["post_date"].as_str().unwrap_or(""),
            is_published: "true",
            kind: p["type"].as_str().unwrap_or("newsletter"),
            audience,
            title: p["title"].as_str().unwrap_or(""),
            subtitle: p["subtitle"].as_str().unwrap_or(""),
        };
        if let Some(mut post) = ci::substack_post(&row, body["body_html"].as_str().unwrap_or("")) {
            post.feature_image = p["cover_image"].as_str().unwrap_or("").to_string();
            out.posts.push(post);
        }
        if (i + 1) % 10 == 0 {
            step(format!("Read {} of {} posts", i + 1, list.len()));
        }
    }
    let extra = if previews > 0 {
        format!("{previews} paid posts came across as previews: Substack only shows their full text to subscribers. For the full text, upload Substack's export file (Settings → Exports) under Import a file.")
    } else {
        String::new()
    };
    Ok((out.to_ghost_data(), Vec::new(), extra))
}

// ---------------------------------------------------------------------------
// Feeds
// ---------------------------------------------------------------------------

/// The feed address for a site on a platform whose feed is somewhere known.
pub fn feed_url_for(url: &str) -> (String, &'static str) {
    let host = host_of(url);
    let path = url.split("://").nth(1).and_then(|r| r.split_once('/')).map(|(_, p)| p).unwrap_or("");
    if host == "medium.com" {
        let user = path.split('/').find(|s| s.starts_with('@')).unwrap_or("");
        return (format!("https://medium.com/feed/{user}"), "Medium");
    }
    if host.ends_with(".medium.com") {
        return (format!("https://{host}/feed"), "Medium");
    }
    if host.ends_with(".blogspot.com") {
        return (format!("https://{host}/feeds/posts/default?max-results=500"), "Blogger");
    }
    if host.ends_with(".tumblr.com") {
        return (format!("https://{host}/rss"), "Tumblr");
    }
    if host.ends_with(".substack.com") {
        return (format!("https://{host}/feed"), "Substack");
    }
    (url.to_string(), "RSS feed")
}

async fn get_text(http: &reqwest::Client, url: &str) -> Result<String, String> {
    let res = send(http.get(url)).await.map_err(|e| format!("Could not reach {}: {e}", host_of(url)))?;
    if !res.status().is_success() {
        return Err(format!("{} answered {}", host_of(url), res.status().as_u16()));
    }
    res.text().await.map_err(|e| e.to_string())
}

async fn feed(http: &reqwest::Client, req: &Request) -> Result<Value, String> {
    let (url, label) = feed_url_for(&req.url);
    step(format!("Reading the feed at {}", host_of(&url)));
    let mut text = get_text(http, &url).await?;
    let head: String = text.chars().take(2000).collect::<String>().to_ascii_lowercase();
    if head.contains("<html") {
        // A web page: follow its <link rel="alternate" type="application/rss+xml">.
        let found =
            discover_feed(&text, &url).ok_or("That page does not link to a feed. Enter the feed's own address.")?;
        step(format!("Found the feed at {found}"));
        text = get_text(http, &found).await?;
    }
    let converted = ci::feed(&text, label)?;
    step(format!("Read {} posts from the feed", converted.posts.len()));
    Ok(converted.to_ghost_data())
}

fn discover_feed(html: &str, page: &str) -> Option<String> {
    let lower = html.to_ascii_lowercase();
    let mut from = 0;
    while let Some(at) = lower[from..].find("<link") {
        let start = from + at;
        let end = start + lower[start..].find('>')?;
        let tag = &html[start..end];
        let tl = tag.to_ascii_lowercase();
        if tl.contains("alternate") && (tl.contains("application/rss+xml") || tl.contains("application/atom+xml")) {
            let href = tag.split("href=").nth(1)?.trim_start_matches(['"', '\'']);
            let href = href.split(['"', '\'', ' ']).next()?;
            let href = ci::decode_entities(href);
            return Some(if href.starts_with("http") {
                href
            } else if href.starts_with("//") {
                format!("https:{href}")
            } else {
                let origin = page.split('/').take(3).collect::<Vec<_>>().join("/");
                format!("{origin}/{}", href.trim_start_matches('/'))
            });
        }
        from = end;
    }
    None
}

// ---------------------------------------------------------------------------
// Members
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
struct MemberIn {
    email: String,
    name: String,
    note: String,
    created_at: String,
    labels: Vec<String>,
    subscribed: bool,
}

/// Add or update members by email; never touches a member's status, so an
/// existing paid member here stays paid.
async fn import_members(state: &AppState, members: &[MemberIn]) -> usize {
    use vuuut_core::{dates, ids};
    let newsletter: Option<String> =
        sqlx::query_scalar("SELECT id FROM newsletters WHERE status = 'active' ORDER BY sort_order LIMIT 1")
            .fetch_optional(&state.db)
            .await
            .ok()
            .flatten();
    let mut done = 0;
    for m in members {
        let email = m.email.trim().to_lowercase();
        if !email.contains('@') || email.contains(['\r', '\n', ' ']) {
            continue;
        }
        let created = vuuut_core::dates::from_api_string(&m.created_at)
            .map(|d| dates::to_db_string(&d))
            .unwrap_or_else(dates::now_db);
        let upsert = sqlx::query(vuuut_db::dialect::sql(
            "INSERT INTO members(id,uuid,transient_id,email,name,note,status,created_at,updated_at) VALUES(?,?,?,?,?,?,'free',?,?) \
             ON CONFLICT(email) DO UPDATE SET name=COALESCE(NULLIF(members.name,''),excluded.name),note=COALESCE(NULLIF(members.note,''),excluded.note)",
        ))
        .bind(ids::new_id())
        .bind(ids::uuid_v4())
        .bind(ids::uuid_v4())
        .bind(&email)
        .bind(Some(m.name.as_str()).filter(|s| !s.is_empty()))
        .bind(Some(m.note.as_str()).filter(|s| !s.is_empty()))
        .bind(&created)
        .bind(dates::now_db())
        .execute(&state.db)
        .await;
        if upsert.is_err() {
            continue;
        }
        let Ok(id) = sqlx::query_scalar::<_, String>("SELECT id FROM members WHERE email=?")
            .bind(&email)
            .fetch_one(&state.db)
            .await
        else {
            continue;
        };
        done += 1;
        for label in &m.labels {
            let _ = sqlx::query(vuuut_db::dialect::sql("INSERT INTO labels(id,name,created_at) VALUES(?,?,?) ON CONFLICT(name) DO UPDATE SET name=excluded.name"))
                .bind(ids::new_id())
                .bind(label)
                .bind(dates::now_db())
                .execute(&state.db)
                .await;
            if let Ok(label_id) = sqlx::query_scalar::<_, String>("SELECT id FROM labels WHERE name=?")
                .bind(label)
                .fetch_one(&state.db)
                .await
            {
                let _ = sqlx::query(vuuut_db::dialect::sql(
                    "INSERT OR IGNORE INTO members_labels(id,member_id,label_id) VALUES(?,?,?)",
                ))
                .bind(ids::new_id())
                .bind(&id)
                .bind(label_id)
                .execute(&state.db)
                .await;
            }
        }
        if let (true, Some(nl)) = (m.subscribed, newsletter.as_ref()) {
            let _ = sqlx::query(
                "INSERT INTO members_newsletters(id,member_id,newsletter_id) SELECT ?,?,? \
                 WHERE NOT EXISTS(SELECT 1 FROM members_newsletters WHERE member_id=? AND newsletter_id=?)",
            )
            .bind(ids::new_id())
            .bind(&id)
            .bind(nl)
            .bind(&id)
            .bind(nl)
            .execute(&state.db)
            .await;
        }
    }
    done
}

// ---------------------------------------------------------------------------
// Images
// ---------------------------------------------------------------------------

/// Image hosts content commonly points at besides the site itself.
const IMAGE_CDNS: &[&str] = &[
    "substackcdn.com",
    "substack-post-media.s3.amazonaws.com",
    "bucketeer-e05bbc84-baa3-437e-9518-adb32be77984.s3.amazonaws.com",
    "i0.wp.com",
    "i1.wp.com",
    "i2.wp.com",
    "miro.medium.com",
    "cdn-images-1.medium.com",
    "blogger.googleusercontent.com",
    "images.unsplash.com",
    "64.media.tumblr.com",
];

/// A picture's address. The last ending counts: `photo.jpg.webp` is one file.
static IMAGE_URL: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
    regex::Regex::new(r#"(?i)https?://[^\s"'<>()\\,?#]+\.(?:jpe?g|png|gif|webp|avif|svg)\b(?:\?[^\s"'<>()\\]*)?"#)
        .expect("image url pattern")
});

/// One URL's path inside `content/images/imported/`, made only of safe
/// segments. A name that has to change to be one gets a mark of what it was:
/// without it every picture named in another script would become the same row
/// of dashes, and a post would show the picture of another.
fn local_path(url: &str) -> Option<String> {
    use sha2::{Digest, Sha256};
    let host = host_of(url);
    let path = url.split("://").nth(1)?.split_once('/')?.1.split(['?', '#']).next()?;
    // `%E0%A6%AC` and the letter it stands for are the same file.
    let segments: Vec<String> = path
        .split('/')
        .map(|s| percent_encoding::percent_decode_str(s).decode_utf8_lossy().into_owned())
        .filter(|s| !s.trim_matches('.').is_empty())
        .collect();
    let mut clean: Vec<String> = segments.iter().map(|s| safe_name(s)).collect();
    let last = clean.last_mut()?;
    if host.is_empty() {
        return None;
    }
    let (stem, ext) = last.rsplit_once('.').map(|(s, e)| (s.to_string(), e.to_string()))?;
    let mut name: String = stem.chars().take(LONGEST_NAME).collect();
    if name.is_empty() {
        name.push_str("picture");
    }
    let mark = hex::encode(&Sha256::digest(segments.join("/").as_bytes())[..5]);
    *last = format!("{name}.{ext}");
    if clean.iter().zip(&segments).any(|(now, was)| now != was) {
        *clean.last_mut()? = format!("{name}-{mark}.{ext}");
    }
    Some(format!("{}/{}", safe_name(&host), clean.join("/")))
}

/// Long enough for any name WordPress makes, short enough for every disk.
const LONGEST_NAME: usize = 150;

/// A name with everything that is not a plain letter, digit, `_`, `-` or `.`
/// as one dash. One that is plain already stays exactly as it is.
fn safe_name(name: &str) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.');
    if name.chars().all(plain) {
        return name.to_string();
    }
    let mut out = String::with_capacity(name.len());
    for c in name.chars().map(|c| if plain(c) { c } else { '-' }) {
        match c {
            '-' if out.is_empty() || out.ends_with('-') => {}
            '.' => {
                out.truncate(out.trim_end_matches('-').len());
                out.push('.');
            }
            _ => out.push(c),
        }
    }
    let out = out.trim_end_matches('-');
    if out.is_empty() {
        "other".into()
    } else {
        out.to_string()
    }
}

async fn copy_images(state: &AppState, http: &reqwest::Client, site: &str, data: &mut Value) -> (usize, usize) {
    use futures::StreamExt;
    let site_host = host_of(site);
    let bare = site_host.trim_start_matches("www.").to_string();
    let text = data.to_string();
    let mut urls: Vec<String> = IMAGE_URL.find_iter(&text).map(|m| m.as_str().to_string()).collect();
    urls.sort();
    urls.dedup();
    urls.retain(|u| {
        let h = host_of(u);
        h.trim_start_matches("www.") == bare
            || h.ends_with(&format!(".{bare}"))
            || IMAGE_CDNS.iter().any(|c| h == *c || h.ends_with(&format!(".{c}")))
    });
    urls.truncate(5000);
    if urls.is_empty() {
        return (0, 0);
    }
    step(format!("Copying {} images", urls.len()));
    let root = state.config.images_dir().join("imported");
    let total = urls.len();
    // A site that gives no pictures at all is not asked for each one again.
    let in_vain = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let results: Vec<Option<(String, String)>> = futures::stream::iter(urls.into_iter().enumerate())
        .map(|(i, url)| {
            let http = http.clone();
            let root = root.clone();
            let state = state.clone();
            let in_vain = in_vain.clone();
            async move {
                use std::sync::atomic::Ordering::Relaxed;
                if i > 0 && i % 25 == 0 {
                    step(format!("Copied {i} of {total} images"));
                }
                let rel = local_path(&url)?;
                if !allowed(&state, &url) {
                    return None;
                }
                let target = root.join(&rel);
                if !target.is_file() {
                    let ask = http.get(&url);
                    let res = if in_vain.load(Relaxed) < 20 { send(ask).await } else { ask.send().await }.ok()?;
                    if !res.status().is_success() {
                        if for_now(&res) {
                            in_vain.fetch_add(1, Relaxed);
                        }
                        return None;
                    }
                    let ok_type = res
                        .headers()
                        .get("content-type")
                        .and_then(|v| v.to_str().ok())
                        .is_none_or(|t| t.starts_with("image/") || t.starts_with("application/octet-stream"));
                    if !ok_type || res.content_length().is_some_and(|n| n > 25 * 1024 * 1024) {
                        return None;
                    }
                    let bytes = res.bytes().await.ok()?;
                    if bytes.len() > 25 * 1024 * 1024 {
                        return None;
                    }
                    tokio::fs::create_dir_all(target.parent()?).await.ok()?;
                    tokio::fs::write(&target, &bytes).await.ok()?;
                }
                Some((url, format!("/content/images/imported/{rel}")))
            }
        })
        .buffer_unordered(6)
        .collect()
        .await;
    let mut text = text;
    let mut copied = 0;
    let mut pairs: Vec<(String, String)> = results.into_iter().flatten().collect();
    // Longest first, so a URL that is a prefix of another (one with a query
    // string) does not break the longer one.
    pairs.sort_by_key(|(u, _)| std::cmp::Reverse(u.len()));
    for (url, local) in &pairs {
        if text.contains(url.as_str()) {
            text = text.replace(url.as_str(), local);
            copied += 1;
        }
    }
    if let Ok(v) = serde_json::from_str(&text) {
        *data = v;
    }
    (copied, total - copied)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_are_normalised() {
        assert_eq!(normalize("example.com/blog/"), "https://example.com/blog");
        assert_eq!(normalize("https://example.com/ghost/"), "https://example.com");
        assert_eq!(normalize("http://x.test/wp-admin"), "http://x.test");
        assert_eq!(host_of("https://Ex.com:8080/a"), "ex.com");
    }

    #[test]
    fn known_platforms_have_known_feeds() {
        assert_eq!(feed_url_for("https://medium.com/@ann/latest"), ("https://medium.com/feed/@ann".into(), "Medium"));
        assert_eq!(feed_url_for("https://ann.blogspot.com").1, "Blogger");
        assert_eq!(feed_url_for("https://x.test/rss.xml"), ("https://x.test/rss.xml".into(), "RSS feed"));
    }

    #[test]
    fn a_feed_is_found_from_its_page() {
        let html =
            r#"<html><head><link rel="alternate" type="application/rss+xml" title="x" href="/feed/"></head></html>"#;
        assert_eq!(discover_feed(html, "https://x.test/blog/").as_deref(), Some("https://x.test/feed/"));
    }

    #[test]
    fn image_paths_stay_inside_the_folder() {
        assert_eq!(
            local_path("https://x.test/wp-content/uploads/2020/01/a_b-300x200.jpg?resize=300").as_deref(),
            Some("x.test/wp-content/uploads/2020/01/a_b-300x200.jpg")
        );
        assert_eq!(local_path("https://x.test/../../etc/passwd.png").as_deref(), Some("x.test/etc/passwd.png"));
        assert_eq!(local_path("https://x.test/%2e%2e/a.png").as_deref(), Some("x.test/a.png"));
        let odd = local_path("https://x.test/%2e%2e%2f%2e%2e%2fetc/a.png").unwrap();
        assert!(!odd.contains("/../") && odd.starts_with("x.test/"), "{odd}");
        assert!(local_path("https://x.test/").is_none());
    }

    #[test]
    fn pictures_named_in_another_script_each_keep_a_file() {
        let at = |name: &str| local_path(&format!("https://x.test/2023/10/{name}")).unwrap();
        // As many letters each, which used to make them one file.
        let (one, two) = (at("খবর.jpg"), at("ছবি.jpg"));
        assert_ne!(one, two);
        assert!(one.is_ascii() && one.starts_with("x.test/2023/10/picture-") && one.ends_with(".jpg"), "{one}");
        assert_eq!(at("%E0%A6%96%E0%A6%AC%E0%A6%B0.jpg"), one, "the same picture, written the other way");
        let small = at("আজকের-খবর-300x200.jpg");
        assert!(small.starts_with("x.test/2023/10/300x200-") && small != at("কালকের-খবর-300x200.jpg"), "{small}");
        assert_ne!(at("a%20b.jpg"), at("a-b.jpg"));
        assert_ne!(local_path("https://x.test/খ/a.jpg"), local_path("https://x.test/ছ/a.jpg"));
        let long = at(&format!("{}.jpg", "a".repeat(400)));
        assert!(long.len() < 200 && long != at(&format!("{}.jpg", "a".repeat(401))), "{long}");
    }

    #[test]
    fn a_picture_with_two_endings_is_found_whole() {
        let found = |text: &str| IMAGE_URL.find_iter(text).map(|m| m.as_str().to_string()).collect::<Vec<_>>();
        assert_eq!(
            found(
                r#"<img src="https://x.test/a.jpg.webp" srcset="https://x.test/খবর-1.jpg 300w, https://x.test/খবর.jpg?w=2 600w">"#
            ),
            ["https://x.test/a.jpg.webp", "https://x.test/খবর-1.jpg", "https://x.test/খবর.jpg?w=2"]
        );
    }

    #[tokio::test]
    async fn a_site_that_refuses_for_a_moment_is_asked_again() {
        use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
        static ASKED: AtomicUsize = AtomicUsize::new(0);
        let answer = |uri: axum::http::Uri| async move {
            use axum::response::IntoResponse;
            let n = ASKED.fetch_add(1, SeqCst);
            match uri.path() {
                "/busy" if n < 2 => {
                    (axum::http::StatusCode::FORBIDDEN, axum::response::Html("Are you a robot?")).into_response()
                }
                "/no" => (axum::http::StatusCode::FORBIDDEN, axum::Json(json!({"code": "no"}))).into_response(),
                _ => axum::Json(json!({"ok": true})).into_response(),
            }
        };
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let at = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, axum::Router::new().fallback(answer)).await });
        let http = reqwest::Client::new();
        assert_eq!(get_json(&http, &format!("{at}/busy"), None).await.unwrap().0["ok"], true);
        assert_eq!(ASKED.swap(0, SeqCst), 3);
        assert!(get_json(&http, &format!("{at}/no"), None).await.is_err());
        assert_eq!(ASKED.load(SeqCst), 1, "its own answer is taken as it is");
    }

    #[test]
    fn ghost_admin_keys_become_tokens() {
        let token =
            ghost_token("6489b2bd0b1b5e0001a1b2c3:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef")
                .unwrap();
        assert_eq!(token.split('.').count(), 3);
        assert!(ghost_token("nocolon").is_err());
        assert!(ghost_token("id:not-hex").is_err());
    }

    #[test]
    fn wordpress_rest_items_map() {
        let p = json!({"status":"publish","slug":"hi","date_gmt":"2021-01-02T03:04:05","title":{"rendered":"It&#8217;s"},
            "content":{"rendered":"<p>x</p>","protected":false},"excerpt":{"rendered":"<p>auto</p>"},
            "_embedded":{"wp:featuredmedia":[{"source_url":"https://x.test/a.jpg"}],
              "wp:term":[[{"taxonomy":"category","slug":"uncategorized","name":"Uncategorized"},{"taxonomy":"category","slug":"news","name":"News &amp; views"}],[]]}});
        let i = wp_item(&p, "post").unwrap();
        assert_eq!(i.title, "It’s");
        assert_eq!(i.tags, vec![("News & views".into(), "news".into())]);
        assert_eq!(i.excerpt, "", "the automatic excerpt is not kept");
        assert_eq!(i.published_at, "2021-01-02T03:04:05+00:00");
        assert!(wp_item(&json!({"status":"trash"}), "post").is_none());
    }

    /// A WordPress with one post, one page and a draft of each, and one way of
    /// treating a sign-in.
    async fn fake_wordpress(treats: &'static str) -> String {
        use axum::http::{HeaderMap, StatusCode, Uri};
        let answer = move |uri: Uri, headers: HeaderMap| async move {
            let no = |status: u16, code: &str, message: &str| {
                (StatusCode::from_u16(status).unwrap(), axum::Json(json!({"code": code, "message": message})))
            };
            let signed = headers.contains_key("authorization");
            let (path, query) = (uri.path(), uri.query().unwrap_or(""));
            if signed && treats == "wrong" {
                return no(
                    401,
                    "incorrect_password",
                    "<strong>Error</strong>: The provided password is an invalid application password.",
                );
            }
            let resource = path.rsplit('/').next().unwrap_or("");
            let drafts = query.contains("status=any");
            let may = signed && (treats == "editor" || (treats == "author" && resource == "posts"));
            if drafts && treats == "broken" {
                return no(503, "", "");
            }
            if drafts && !may {
                return no(400, "rest_invalid_param", "Invalid parameter(s): status");
            }
            let one = |status: &str| json!({"status": status, "slug": format!("{resource}-{status}"), "title": {"rendered": status}, "content": {"rendered": "<p>x</p>"}});
            let body = match resource {
                "types" => json!({"post": {}}),
                "me" if signed && matches!(treats, "editor" | "author" | "reader") => json!({"id": 1}),
                "me" => return no(401, "rest_not_logged_in", "You are not currently logged in."),
                "posts" | "pages" if drafts => json!([one("publish"), one("draft")]),
                "posts" | "pages" => json!([one("publish")]),
                _ if treats == "off" => json!({"authentication": []}),
                _ => json!({"authentication": {"application-passwords": {}}}),
            };
            (StatusCode::OK, axum::Json(body))
        };
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let at = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, axum::Router::new().fallback(answer)).await });
        at
    }

    #[tokio::test]
    async fn a_wordpress_that_ignores_the_sign_in_gives_what_is_published() {
        let read = |treats: &'static str, password: &'static str| async move {
            let req = Request {
                source: Source::WordPress,
                url: fake_wordpress(treats).await,
                key: String::new(),
                username: "ada".into(),
                password: password.into(),
                members: false,
                images: false,
                backup_first: false,
            };
            wordpress(&reqwest::Client::new(), &req)
                .await
                .map(|(data, extra)| (data["posts"].as_array().unwrap().len(), extra))
        };
        assert_eq!(read("editor", "abcd efgh").await.unwrap(), (4, String::new()), "drafts too");
        assert_eq!(read("off", "").await.unwrap(), (2, String::new()), "no sign-in, and nothing to say about one");

        let (n, why) = read("off", "abcd").await.unwrap();
        assert!(n == 2 && why.contains("application passwords are turned off"), "{n} {why}");
        let (n, why) = read("ignored", "abcd").await.unwrap();
        assert!(n == 2 && why.contains("took no notice"), "{n} {why}");
        let (n, why) = read("reader", "abcd").await.unwrap();
        assert!(n == 2 && why.contains("may not edit the posts"), "{n} {why}");
        let (n, why) = read("author", "abcd").await.unwrap();
        assert!(n == 3 && why.contains("may not edit the pages"), "{n} {why}");

        // Something to put right, so nothing comes across.
        let why = read("wrong", "abcd").await.unwrap_err();
        assert!(
            why.contains("did not accept") && why.contains("invalid application password.") && !why.contains('<'),
            "{why}"
        );
        assert!(read("broken", "abcd").await.unwrap_err().contains("503"));
    }
}
