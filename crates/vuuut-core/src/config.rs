//! Ghost-compatible layered configuration.
//!
//! Priority (highest wins), mirroring Ghost's nconf stack:
//! 1. `VUUUT_*` environment variables (`__` = nesting separator)
//! 2. `config.<env>.json` next to the binary / in working dir
//! 3. Built-in defaults
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::{Result, VuuutError};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub url: String,
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub paths: PathsConfig,
    #[serde(default)]
    pub mail: serde_json::Value,
    #[serde(default)]
    pub admin: serde_json::Value,
    #[serde(default)]
    pub storage: serde_json::Value,
    /// What the *host* has decided about this site, as opposed to what its
    /// owner has: plan limits, the billing URL, the subscription's start date.
    ///
    /// Empty on a self-hosted install, which is what makes every limit
    /// inactive there — see [`crate::limits`]. It is config rather than
    /// settings deliberately: these are terms the site is being run under, so
    /// the site's own admin screens must not be able to edit them.
    #[serde(default, rename = "hostSettings")]
    pub host_settings: serde_json::Value,
    /// HTTPS. `true` means "get certificates from Let's Encrypt and serve
    /// them"; see [`Ssl`].
    #[serde(default)]
    pub ssl: Ssl,
    /// Environment name this config was loaded for.
    #[serde(skip)]
    pub env: String,
    /// Directory the config file was loaded from (defaults to cwd).
    #[serde(skip)]
    pub base_dir: PathBuf,
}

/// The port this server binds when nothing says otherwise.
///
/// Deliberately **not** 2368. That is stock Ghost's port, and a machine
/// running this port is very often running a Ghost install to compare
/// against — on 2368, with Ghost CLI handing 2369, 2370 and upwards to any
/// further instances. Defaulting into that range meant one of the two simply
/// failed to start. 1971 sits clear of the whole range, and is above 1024 so
/// binding it needs no privileges.
pub const DEFAULT_PORT: u16 = 1971;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    #[serde(default = "default_host")]
    pub host: String,
    /// Left unset so the default can depend on HTTPS: 443 with TLS,
    /// [`DEFAULT_PORT`] without. Read it through [`Config::port`] rather
    /// than directly.
    #[serde(default)]
    pub port: Option<u16>,
    /// Reverse proxies on *public* addresses whose `X-Forwarded-For` is to
    /// be believed: addresses, CIDR ranges, or the word `cloudflare`. A proxy
    /// on this machine or its private network needs no entry. See
    /// `vuuut_api::brute::client_ip_for`.
    #[serde(default, rename = "trustedProxies", alias = "trusted_proxies", deserialize_with = "one_or_many")]
    pub trusted_proxies: Vec<String>,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self { host: default_host(), port: None, trusted_proxies: Vec::new() }
    }
}

/// A list, or the one comma-separated string an environment variable can carry.
fn one_or_many<'de, D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Vec<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Either {
        Many(Vec<String>),
        One(String),
    }
    Ok(match Either::deserialize(d)? {
        Either::Many(list) => list,
        Either::One(text) => text.split(',').map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect(),
    })
}

fn default_host() -> String {
    "127.0.0.1".into()
}

/// The `ssl` config value, which takes either a bool or an options object:
///
/// ```json
/// "ssl": true
/// "ssl": { "email": "admin@example.com", "staging": true }
/// "ssl": { "mode": "manual", "cert": "/etc/ssl/site.pem", "key": "/etc/ssl/site.key" }
/// ```
///
/// `true` is the whole configuration for a normal HTTPS site: certificates are
/// issued and renewed automatically for the host in `url`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Ssl {
    /// `"ssl": true` / `"ssl": false`
    Toggle(bool),
    /// `"ssl": { … }`
    Options(Box<SslOptions>),
}

impl Default for Ssl {
    fn default() -> Self {
        Ssl::Toggle(false)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SslOptions {
    /// `"auto"` (Let's Encrypt, the default), `"manual"`, or `"off"`.
    #[serde(default)]
    pub mode: Option<String>,
    /// Hostnames to get certificates for. Defaults to the host in `url`.
    #[serde(default)]
    pub domains: Vec<String>,
    /// Contact address registered with the certificate authority, which is
    /// where expiry warnings go if renewal ever stops working.
    #[serde(default)]
    pub email: Option<String>,
    /// Use Let's Encrypt's staging CA. Its certificates are not trusted by
    /// browsers, but its rate limits are far looser — the right place to
    /// confirm a setup works before spending real quota on it.
    #[serde(default)]
    pub staging: bool,
    /// `mode: "manual"`: PEM certificate chain and private key.
    #[serde(default)]
    pub cert: Option<String>,
    #[serde(default)]
    pub key: Option<String>,
    /// Where issued certificates are cached between restarts.
    #[serde(default, alias = "cacheDir")]
    pub cache_dir: Option<String>,
    /// Port for the HTTP listener that redirects to HTTPS. `0` disables it.
    /// Defaults to 80, which is also where Let's Encrypt's HTTP challenge
    /// would arrive.
    #[serde(default, alias = "redirectHttp")]
    pub redirect_http: Option<u16>,
}

/// How the server should listen: the resolved form of `server` + `ssl`.
#[derive(Debug, Clone)]
pub struct ServePlan {
    pub host: String,
    pub port: u16,
    pub tls: TlsPlan,
    /// Port serving permanent redirects to the canonical HTTPS url.
    pub redirect_http: Option<u16>,
}

#[derive(Debug, Clone)]
pub enum TlsPlan {
    /// Plain HTTP. Correct on its own for local use, and behind a proxy that
    /// terminates TLS itself.
    Off,
    /// Certificates issued and renewed automatically over ACME.
    Acme { domains: Vec<String>, email: Option<String>, staging: bool, cache_dir: PathBuf },
    /// Certificates supplied as files.
    Manual { cert: PathBuf, key: PathBuf },
}

impl ServePlan {
    pub fn bind_addr(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }

    pub fn is_tls(&self) -> bool {
        !matches!(self.tls, TlsPlan::Off)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    #[serde(default = "default_client")]
    pub client: String,
    pub connection: ConnectionConfig,
}

fn default_client() -> String {
    "sqlite3".into()
}

/// A knex `connection` block, in either of its two shapes.
///
/// Every field is optional because the two shapes share none of them: a
/// SQLite connection is a `filename`, a MySQL one is a host and a login.
/// Which fields are *required* depends on the client, and that is checked in
/// [`Config::db_target`] — where the error can name the missing field and the
/// client that wanted it, rather than serde reporting a missing key with no
/// idea why it mattered.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ConnectionConfig {
    /// SQLite: the database file, relative to the site directory.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    /// MySQL: the database name. Not `name`, because knex calls it this and a
    /// config is copied between Ghost installs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub database: Option<String>,
    /// Accepted and ignored: this build always uses `utf8mb4`, which is the
    /// only charset that can hold the emoji a post may contain. Present so
    /// that a config written for stock Ghost deserialises unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub charset: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PathsConfig {
    /// Ghost config files use `contentPath`; internal code uses snake_case.
    #[serde(default = "default_content_path", alias = "contentPath")]
    pub content_path: String,
}

fn default_content_path() -> String {
    "content".into()
}

impl Default for PathsConfig {
    fn default() -> Self {
        Self { content_path: default_content_path() }
    }
}

impl Config {
    /// Load config for `env` (from `VUUUT_ENV` or NODE_ENV or "development").
    pub fn load(env: Option<&str>) -> Result<Self> {
        let env = env
            .map(str::to_string)
            .or_else(|| std::env::var("VUUUT_ENV").ok().or_else(|| std::env::var("NODE_ENV").ok()))
            .unwrap_or_else(|| "development".into());

        let base_dir = std::env::current_dir()?;
        let mut merged = default_config(&env);

        // config.<env>.json from cwd (Ghost's location)
        let user_file = base_dir.join(format!("config.{env}.json"));
        if user_file.exists() {
            let raw = std::fs::read_to_string(&user_file)?;
            let val: serde_json::Value = serde_json::from_str(&raw)
                .map_err(|e| VuuutError::ConfigError(format!("{}: {e}", user_file.display())))?;
            merge_into(&mut merged, val);
        }

        // Environment variable overrides: VUUUT_DATABASE__CONNECTION__FILENAME=x
        apply_env_overrides(&mut merged);

        let mut cfg: Config =
            serde_json::from_value(merged).map_err(|e| VuuutError::ConfigError(format!("invalid config: {e}")))?;
        cfg.env = env;
        cfg.base_dir = base_dir;

        // Normalisations mirroring Ghost's config sanitation
        if !cfg.url.contains("://") {
            return Err(VuuutError::ConfigError(format!("url needs a protocol: {}", cfg.url)));
        }
        // The path component of `url` becomes the base path the whole app
        // mounts under, so an unusable one has to be a boot failure with a
        // readable reason rather than a site that 404s everywhere.
        crate::url::normalize(&cfg.url_path())
            .map_err(|e| VuuutError::ConfigError(format!("config url '{}': {e}", cfg.url)))?;
        Ok(cfg)
    }

    pub fn content_path(&self) -> PathBuf {
        let p = Path::new(&self.paths.content_path);
        if p.is_absolute() {
            p.to_path_buf()
        } else {
            self.base_dir.join(p)
        }
    }

    pub fn themes_dir(&self) -> PathBuf {
        self.content_path().join("themes")
    }

    pub fn data_dir(&self) -> PathBuf {
        self.content_path().join("data")
    }

    pub fn images_dir(&self) -> PathBuf {
        self.content_path().join("images")
    }

    pub fn files_dir(&self) -> PathBuf {
        self.content_path().join("files")
    }

    pub fn media_dir(&self) -> PathBuf {
        self.content_path().join("media")
    }

    /// The SQLite file this site would use.
    ///
    /// Still meaningful on a MySQL site: it is where a local database *would*
    /// live, which is what an import or an export needs in order to name the
    /// file being moved. Falls back to the default file when the config
    /// names no filename, which is the case on a MySQL site.
    pub fn db_path(&self) -> PathBuf {
        let configured = self.database.connection.filename.as_deref().unwrap_or("content/data/vuuut.db");
        let f = Path::new(configured);
        if f.is_absolute() {
            f.to_path_buf()
        } else {
            self.base_dir.join(f)
        }
    }

    /// The database this site runs on.
    ///
    /// The one function that decides SQLite versus MySQL. Everything else —
    /// the pool, `doctor`, the CLI — asks here, so there is no second place
    /// where the answer could be derived differently.
    pub fn db_target(&self) -> Result<crate::database::Target> {
        use crate::database::{Engine, Target};

        let c = &self.database.connection;
        match Engine::from_client(&self.database.client)? {
            Engine::Sqlite => Ok(Target::sqlite_file(&self.db_path())),
            Engine::MySql => {
                // Named individually so the error says which field is absent.
                // A host writes this block, and a half-written one is the
                // likeliest way a provisioned site fails to start.
                let need = |field: &str, value: Option<&str>| -> Result<String> {
                    value.map(str::trim).filter(|v| !v.is_empty()).map(str::to_string).ok_or_else(|| {
                        VuuutError::ConfigError(format!(
                            "database.client is \"{}\" but database.connection.{field} \
                                 is missing",
                            self.database.client
                        ))
                    })
                };

                let host = need("host", c.host.as_deref())?;
                let user = need("user", c.user.as_deref())?;
                let database = need("database", c.database.as_deref())?;
                // A password may legitimately be empty on a local server, so
                // it is not required — unlike the three above.
                let password = c.password.clone().unwrap_or_default();
                Ok(Target::mysql(&host, c.port.unwrap_or(3306), &user, &password, &database))
            }
        }
    }

    /// Base path of the configured url: `""` at a domain root, `"/blog"` when
    /// the site is installed under a subdirectory.
    ///
    /// This is the authoritative base path — `Config::load` has already
    /// rejected any value that could not be mounted, so this cannot fail.
    pub fn subdir(&self) -> String {
        crate::url::normalize(&self.url_path()).unwrap_or_default()
    }

    fn url_path(&self) -> String {
        self.url.splitn(4, '/').nth(3).map(|s| format!("/{s}")).unwrap_or_default()
    }

    /// The site url with any subdir stripped, no trailing slash.
    pub fn site_origin(&self) -> String {
        let parts: Vec<&str> = self.url.splitn(4, '/').collect();
        format!("{}//{}", parts[0], parts[2])
    }

    /// The configured url in canonical form: origin + base path, no trailing
    /// slash. `http://localhost:1971/blog/` normalizes to
    /// `http://localhost:1971/blog`, which is what every absolute URL the site
    /// emits is built from.
    pub fn canonical_url(&self) -> String {
        format!("{}{}", self.site_origin(), self.subdir())
    }

    /// Hostname from `url`, with any port removed.
    pub fn host(&self) -> String {
        self.url
            .split('/')
            .nth(2)
            .unwrap_or_default()
            .rsplit_once(':')
            // only a trailing *port* is stripped, not part of an IPv6 literal
            .filter(|(_, port)| port.chars().all(|c| c.is_ascii_digit()) && !port.is_empty())
            .map(|(host, _)| host)
            .unwrap_or_else(|| self.url.split('/').nth(2).unwrap_or_default())
            .to_string()
    }

    /// Whether `url` names a host a public certificate authority could
    /// validate. `localhost`, `*.local` and bare IPs cannot be.
    pub fn host_is_public(&self) -> bool {
        let host = self.host();
        if host.is_empty() || host == "localhost" || host.ends_with(".local") || host.ends_with(".localhost") {
            return false;
        }
        // an IP address has no DNS record to validate
        if host.parse::<std::net::IpAddr>().is_ok() {
            return false;
        }
        host.contains('.')
    }

    pub fn port(&self) -> u16 {
        self.serve_plan().map(|p| p.port).unwrap_or(DEFAULT_PORT)
    }

    /// Resolve `server` + `ssl` into one listening plan.
    ///
    /// Defaults are chosen so that the common cases need almost no config:
    /// `"ssl": true` alone is a complete HTTPS setup, because the domain comes
    /// from `url`, the port defaults to 443 and the HTTP redirect to 80.
    pub fn serve_plan(&self) -> Result<ServePlan> {
        let opts = match &self.ssl {
            Ssl::Toggle(false) => None,
            Ssl::Toggle(true) => Some(SslOptions::default()),
            Ssl::Options(o) => Some((**o).clone()),
        };
        let mode = opts.as_ref().and_then(|o| o.mode.clone()).unwrap_or_else(|| match opts.is_some() {
            true => "auto".into(),
            false => "off".into(),
        });

        let tls = match mode.as_str() {
            "off" | "false" | "none" => TlsPlan::Off,
            "manual" | "file" | "files" => {
                let o = opts.clone().unwrap_or_default();
                let (Some(cert), Some(key)) = (o.cert.clone(), o.key.clone()) else {
                    return Err(VuuutError::ConfigError(
                        "ssl mode \"manual\" needs both \"cert\" and \"key\" (paths to PEM files)".into(),
                    ));
                };
                TlsPlan::Manual { cert: self.resolve_path(&cert), key: self.resolve_path(&key) }
            }
            "auto" | "acme" | "letsencrypt" | "true" => {
                let o = opts.clone().unwrap_or_default();
                let domains = match o.domains.is_empty() {
                    true => vec![self.host()],
                    false => o.domains.clone(),
                };
                if !self.host_is_public() && o.domains.is_empty() {
                    return Err(VuuutError::ConfigError(format!(
                        "automatic certificates need a public domain, but url is '{}'. \
                         Use a real hostname, or for local HTTPS set \
                         ssl.mode to \"manual\" with your own cert and key.",
                        self.url
                    )));
                }
                TlsPlan::Acme {
                    domains,
                    email: o.email.clone(),
                    staging: o.staging,
                    cache_dir: o
                        .cache_dir
                        .as_deref()
                        .map(|d| self.resolve_path(d))
                        .unwrap_or_else(|| self.content_path().join("acme")),
                }
            }
            other => {
                return Err(VuuutError::ConfigError(format!(
                    "unknown ssl mode '{other}' (expected \"auto\", \"manual\" or \"off\")"
                )))
            }
        };

        let is_tls = !matches!(tls, TlsPlan::Off);
        // Serving HTTPS on a url that says http:// would make every link the
        // site writes point at a port that is not listening.
        if is_tls && self.url.starts_with("http://") {
            return Err(VuuutError::ConfigError(format!(
                "ssl is on but url is '{}' — change it to 'https://{}'",
                self.url,
                self.url.trim_start_matches("http://")
            )));
        }

        // Precedence: an explicit `server.port`, then whatever the url says,
        // then the scheme's default. Reading the url matters more than it
        // looks: this never did, and it went unnoticed only because the
        // default happened to equal the port everyone wrote in their url. The
        // moment the two differ, a config with `url: http://host:8080` and no
        // `server.port` would bind one port and write links to another.
        let port =
            self.server.port.or_else(|| port_in_url(&self.url)).unwrap_or(if is_tls { 443 } else { DEFAULT_PORT });
        let redirect_http = match (is_tls, opts.as_ref().and_then(|o| o.redirect_http)) {
            (false, _) => None,
            (true, Some(0)) => None,
            (true, Some(p)) => Some(p),
            (true, None) => Some(80),
        };

        Ok(ServePlan { host: self.server.host.clone(), port, tls, redirect_http })
    }

    /// Resolve a configured path against the config's directory, so relative
    /// paths in a config file mean what the person writing it expected.
    fn resolve_path(&self, p: &str) -> PathBuf {
        let path = Path::new(p);
        match path.is_absolute() {
            true => path.to_path_buf(),
            false => self.base_dir.join(path),
        }
    }
}

/// The explicit port in a url, if it carries one.
///
/// `http://host:1971/blog` → `Some(1971)`; `https://example.com` → `None`,
/// because the scheme's own default is not an explicit choice.
fn port_in_url(url: &str) -> Option<u16> {
    let after_scheme = url.split("://").nth(1)?;
    let authority = after_scheme.split('/').next()?;
    // IPv6 literals put colons inside brackets, so the port is whatever
    // follows the last bracket.
    let candidate = match authority.rsplit_once(']') {
        Some((_, rest)) => rest.strip_prefix(':')?,
        None => authority.rsplit_once(':').map(|(_, port)| port)?,
    };
    candidate.parse().ok()
}

fn default_config(env: &str) -> serde_json::Value {
    let db_file = if env == "production" { "content/data/vuuut.db" } else { "content/data/vuuut-dev.db" };
    serde_json::json!({
        "url": format!("http://localhost:{DEFAULT_PORT}"),
        // port is left out on purpose: its default depends on whether TLS is
        // on, which `serve_plan` decides
        "server": { "host": default_host() },
        "database": {
            "client": "sqlite3",
            "connection": { "filename": db_file }
        },
        "paths": { "contentPath": "content" },
        "mail": { "transport": "Direct" }
    })
}

fn merge_into(target: &mut serde_json::Value, src: serde_json::Value) {
    match (target, src) {
        (serde_json::Value::Object(t), serde_json::Value::Object(s)) => {
            for (k, v) in s {
                match t.get_mut(&k) {
                    Some(existing) if existing.is_object() && v.is_object() => merge_into(existing, v),
                    _ => {
                        t.insert(k, v);
                    }
                }
            }
        }
        (t, s) => *t = s,
    }
}

fn apply_env_overrides(cfg: &mut serde_json::Value) {
    for (k, v) in std::env::vars() {
        if !k.starts_with("VUUUT_") || k == "VUUUT_ENV" {
            continue;
        }
        let path: Vec<String> = k["VUUUT_".len()..].split("__").map(snake_to_camel).collect();
        let val: serde_json::Value = parse_env_value(&v);
        // navigate + set
        set_path(cfg, &path, val);
    }
}

fn set_path(cfg: &mut serde_json::Value, path: &[String], val: serde_json::Value) {
    let last = path.len() - 1;
    let mut cur = cfg;
    for (i, seg) in path.iter().enumerate() {
        if i == last {
            cur[seg] = val;
            return;
        }
        if !cur.get(seg).map(|c| c.is_object()).unwrap_or(false) {
            cur[seg] = serde_json::json!({});
        }
        cur = cur.get_mut(seg).unwrap();
    }
}

fn parse_env_value(v: &str) -> serde_json::Value {
    match v {
        "true" => serde_json::json!(true),
        "false" => serde_json::json!(false),
        "null" => serde_json::json!(null),
        _ => {
            if let Ok(n) = v.parse::<i64>() {
                serde_json::json!(n)
            } else {
                serde_json::json!(v)
            }
        }
    }
}

fn snake_to_camel(s: &str) -> String {
    let mut out = String::new();
    let mut upper_next = false;
    for c in s.chars() {
        if c == '_' {
            upper_next = true;
        } else if upper_next {
            out.extend(c.to_uppercase());
            upper_next = false;
        } else {
            out.push(c.to_lowercase().next().unwrap_or(c));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `Config::load` reads the filesystem and the environment; the base-path
    /// derivation under test here is pure, so build the value directly.
    pub(super) fn with_url(url: &str) -> Config {
        Config {
            url: url.into(),
            server: ServerConfig::default(),
            database: DatabaseConfig {
                client: default_client(),
                connection: ConnectionConfig { filename: Some("x.db".into()), ..Default::default() },
            },
            paths: PathsConfig::default(),
            mail: serde_json::Value::Null,
            admin: serde_json::Value::Null,
            storage: serde_json::Value::Null,
            host_settings: serde_json::Value::Null,
            ssl: Ssl::default(),
            env: "test".into(),
            base_dir: PathBuf::from("/tmp"),
        }
    }

    pub(super) fn with_ssl(url: &str, ssl: Ssl) -> Config {
        Config { ssl, ..with_url(url) }
    }

    #[test]
    fn derives_the_base_path_from_the_url() {
        assert_eq!(with_url("https://site.com").subdir(), "");
        assert_eq!(with_url("https://site.com/").subdir(), "");
        assert_eq!(with_url("https://site.com/blog").subdir(), "/blog");
        assert_eq!(with_url("https://site.com/blog/").subdir(), "/blog");
        assert_eq!(with_url("https://site.com/a/b/").subdir(), "/a/b");
        // a port must not be mistaken for part of the path
        assert_eq!(with_url("http://localhost:1971").subdir(), "");
        assert_eq!(with_url("http://localhost:1971/blog").subdir(), "/blog");
    }

    #[test]
    fn canonical_url_is_origin_plus_base_path() {
        assert_eq!(with_url("https://site.com/blog/").canonical_url(), "https://site.com/blog");
        assert_eq!(with_url("https://site.com/").canonical_url(), "https://site.com");
        assert_eq!(with_url("http://localhost:1971/blog").canonical_url(), "http://localhost:1971/blog");
    }

    #[test]
    fn site_origin_drops_the_base_path() {
        assert_eq!(with_url("https://site.com/blog").site_origin(), "https://site.com");
        assert_eq!(with_url("http://localhost:1971/a/b").site_origin(), "http://localhost:1971");
    }
}

#[cfg(test)]
mod serve_plan_tests {
    use super::tests::{with_ssl, with_url};
    use super::*;

    #[test]
    fn plain_http_is_the_default() {
        // A port in the url is bound, whatever the built-in default is.
        let plan = with_url("http://localhost:9000").serve_plan().unwrap();
        assert!(matches!(plan.tls, TlsPlan::Off));
        assert_eq!(plan.port, 9000);
        assert_eq!(plan.redirect_http, None);
    }

    #[test]
    fn the_url_decides_the_port_so_links_and_the_listener_agree() {
        // The failure this prevents: binding the default while every
        // absolute link the site writes points at the port in the url.
        for (url, expected) in [
            ("http://localhost:9000", 9000),
            ("http://localhost:8080/blog", 8080),
            ("http://[::1]:3000", 3000),
            ("http://localhost", DEFAULT_PORT),
        ] {
            assert_eq!(with_url(url).serve_plan().unwrap().port, expected, "{url}");
        }
    }

    #[test]
    fn a_url_with_no_port_falls_back_to_the_default() {
        // And the default is not Ghost's 2368, so Vuuut and a stock
        // Ghost install can run on one machine at the same time. Pinned
        // because the whole point of the number is that it does not collide.
        assert_eq!(DEFAULT_PORT, 1971);
        assert_ne!(DEFAULT_PORT, 2368, "stock Ghost holds 2368");
        // Nor anywhere in the range Ghost CLI walks for further instances.
        const { assert!(DEFAULT_PORT < 2368 || DEFAULT_PORT > 2400) };
        // Above the privileged range, so binding it needs no root.
        const { assert!(DEFAULT_PORT > 1024) };

        let plan = with_url("http://localhost").serve_plan().unwrap();
        assert_eq!(plan.port, DEFAULT_PORT);
    }

    #[test]
    fn an_explicit_server_port_still_wins_over_the_url() {
        // Behind a proxy the two legitimately differ: the url is public,
        // `server.port` is what to bind locally.
        let mut config = with_url("http://example.com");
        config.server.port = Some(9999);
        assert_eq!(config.serve_plan().unwrap().port, 9999);
    }

    #[test]
    fn a_port_is_only_read_when_the_url_states_one() {
        assert_eq!(port_in_url("http://localhost:1971"), Some(1971));
        assert_eq!(port_in_url("http://localhost:8080/blog"), Some(8080));
        assert_eq!(port_in_url("http://[::1]:3000/x"), Some(3000));
        // A scheme's own default is not an explicit choice.
        assert_eq!(port_in_url("https://example.com"), None);
        assert_eq!(port_in_url("http://example.com/blog"), None);
        // An IPv6 host with no port must not read part of the address as one.
        assert_eq!(port_in_url("http://[::1]/x"), None);
        assert_eq!(port_in_url("not a url"), None);
    }

    #[test]
    fn the_generated_config_names_the_default_port_in_its_url() {
        // Setup writes this file; a url pointing at a port the server does
        // not bind would send every absolute link to the wrong place.
        let generated = default_config("development");
        let url = generated["url"].as_str().unwrap();
        assert_eq!(url, format!("http://localhost:{DEFAULT_PORT}"));
    }

    /// `"ssl": true` has to be a complete HTTPS configuration on its own — the
    /// domain, the port and the redirect all follow from `url`.
    #[test]
    fn ssl_true_is_a_whole_https_setup() {
        let plan = with_ssl("https://example.com", Ssl::Toggle(true)).serve_plan().unwrap();
        assert_eq!(plan.port, 443);
        assert_eq!(plan.redirect_http, Some(80));
        match plan.tls {
            TlsPlan::Acme { domains, staging, .. } => {
                assert_eq!(domains, vec!["example.com".to_string()]);
                assert!(!staging);
            }
            other => panic!("expected acme, got {other:?}"),
        }
    }

    #[test]
    fn explicit_port_still_wins() {
        let mut cfg = with_ssl("https://example.com", Ssl::Toggle(true));
        cfg.server.port = Some(8443);
        assert_eq!(cfg.serve_plan().unwrap().port, 8443);
    }

    #[test]
    fn redirect_can_be_turned_off() {
        let cfg = with_ssl(
            "https://example.com",
            Ssl::Options(Box::new(SslOptions { redirect_http: Some(0), ..Default::default() })),
        );
        assert_eq!(cfg.serve_plan().unwrap().redirect_http, None);
    }

    #[test]
    fn manual_mode_takes_cert_and_key() {
        let cfg = with_ssl(
            "https://example.com",
            Ssl::Options(Box::new(SslOptions {
                mode: Some("manual".into()),
                cert: Some("/etc/ssl/a.pem".into()),
                key: Some("relative.key".into()),
                ..Default::default()
            })),
        );
        match cfg.serve_plan().unwrap().tls {
            TlsPlan::Manual { cert, key } => {
                assert_eq!(cert, PathBuf::from("/etc/ssl/a.pem"));
                // relative paths resolve against the config's directory
                assert_eq!(key, PathBuf::from("/tmp/relative.key"));
            }
            other => panic!("expected manual, got {other:?}"),
        }
    }

    #[test]
    fn manual_mode_without_files_is_refused() {
        let cfg = with_ssl(
            "https://example.com",
            Ssl::Options(Box::new(SslOptions { mode: Some("manual".into()), ..Default::default() })),
        );
        assert!(cfg.serve_plan().is_err());
    }

    /// The two ways a config can contradict itself. Both messages have to name
    /// the fix, since this is the first thing a new install hits.
    #[test]
    fn contradictions_are_refused_with_a_usable_message() {
        let http_with_ssl = with_ssl("http://example.com", Ssl::Toggle(true));
        let err = http_with_ssl.serve_plan().unwrap_err().message();
        assert!(err.contains("https://example.com"), "{err}");

        let local_with_acme = with_ssl("https://localhost", Ssl::Toggle(true));
        let err = local_with_acme.serve_plan().unwrap_err().message();
        assert!(err.contains("manual"), "{err}");
    }

    #[test]
    fn unknown_mode_is_refused() {
        let cfg = with_ssl(
            "https://example.com",
            Ssl::Options(Box::new(SslOptions { mode: Some("magic".into()), ..Default::default() })),
        );
        assert!(cfg.serve_plan().is_err());
    }

    #[test]
    fn host_parsing_handles_ports_and_paths() {
        assert_eq!(with_url("https://example.com").host(), "example.com");
        assert_eq!(with_url("https://example.com/blog").host(), "example.com");
        assert_eq!(with_url("http://localhost:1971").host(), "localhost");
        assert_eq!(with_url("http://127.0.0.1:1971/blog").host(), "127.0.0.1");
    }

    #[test]
    fn only_real_domains_can_get_automatic_certificates() {
        assert!(with_url("https://example.com").host_is_public());
        assert!(with_url("https://blog.example.co.uk/x").host_is_public());
        assert!(!with_url("http://localhost:1971").host_is_public());
        assert!(!with_url("http://127.0.0.1:1971").host_is_public());
        assert!(!with_url("https://mymac.local").host_is_public());
        assert!(!with_url("https://intranet").host_is_public());
    }

    /// `ssl` accepts a bool or an object; both shapes come from real configs.
    #[test]
    fn ssl_deserializes_from_bool_or_object() {
        let t: Ssl = serde_json::from_str("true").unwrap();
        assert!(matches!(t, Ssl::Toggle(true)));
        let o: Ssl = serde_json::from_str(r#"{"email":"a@b.c","staging":true}"#).unwrap();
        match o {
            Ssl::Options(o) => {
                assert_eq!(o.email.as_deref(), Some("a@b.c"));
                assert!(o.staging);
            }
            other => panic!("expected options, got {other:?}"),
        }
    }
}
