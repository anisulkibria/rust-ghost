//! Outbound mail: the transactional transport (SMTP) that carries magic
//! links, and the bulk transport (Mailgun) that carries newsletters.
//!
//! Ghost configures both in `config.<env>.json` — `mail` for transactional
//! and `bulkEmail` for Mailgun — which means editing a file and restarting to
//! change them. Here they live in the settings table and are edited from
//! Settings, so this module reads its configuration fresh on every send and a
//! credential change takes effect immediately.
//!
//! Secrets (`mail_smtp_pass`, `mailgun_api_key`) are deliberately *not* in
//! the render context's public allowlist, so they never reach a theme or the
//! Content API; the Admin API masks them on read.

pub mod comments;
pub mod newsletter;
mod relay;
pub mod templates;
pub use relay::RelaySender;

use vuuut_core::{Result, VuuutError};
use vuuut_db::SettingsCache;

/// How to reach the SMTP server's TLS.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SmtpSecurity {
    /// Plain connection, upgraded with STARTTLS — what port 587 expects.
    StartTls,
    /// TLS from the first byte — what port 465 expects.
    Tls,
    /// No encryption at all. Only sane against a local relay such as
    /// MailHog/Mailpit; credentials would otherwise cross the wire in clear.
    None,
}

impl SmtpSecurity {
    fn parse(s: &str) -> Self {
        match s {
            "tls" | "ssl" => SmtpSecurity::Tls,
            "none" => SmtpSecurity::None,
            _ => SmtpSecurity::StartTls,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            SmtpSecurity::Tls => "tls",
            SmtpSecurity::None => "none",
            SmtpSecurity::StartTls => "starttls",
        }
    }
}

/// The transactional transport, as configured in Settings → Emails.
///
/// The names mirror Ghost's `mail.transport` values, so configuration
/// knowledge carries across: `"Direct"` and `"SMTP"`.
#[derive(Debug, Clone)]
pub enum Transport {
    /// Amazon SES over authenticated SMTP with mandatory STARTTLS.
    Ses {
        region: String,
        endpoint: String,
        user: String,
        pass: String,
    },
    /// Ghost's default. Looks up the recipient domain's MX records and
    /// delivers straight to their mail server, with no relay and no
    /// credentials.
    ///
    /// It needs outbound port 25, which most ISPs and every major cloud
    /// provider block, and mail from an IP with no SPF/DKIM/PTR is usually
    /// rejected or filed as spam. Ghost ships it as the default anyway, and
    /// says the same thing about it — real sites configure SMTP.
    Direct,
    Smtp {
        host: String,
        port: u16,
        security: SmtpSecurity,
        user: String,
        pass: String,
    },
}

/// A resolved mail configuration: transport plus the envelope identity every
/// message is sent as.
#[derive(Debug, Clone)]
pub struct MailConfig {
    pub transport: Transport,
    pub from_address: String,
    pub from_name: String,
    pub reply_to: Option<String>,
    pub meter: Option<vuuut_db::mail_usage::Meter>,
}

impl MailConfig {
    /// Read the current configuration out of the settings cache.
    ///
    /// An unset or unrecognised `mail_transport` means Direct, matching
    /// Ghost's `config.get('mail').transport || 'direct'`. SMTP selected
    /// without a host also falls back to Direct rather than failing every
    /// send, since a half-filled SMTP form should not take mail offline.
    pub fn from_settings(settings: &SettingsCache, site_title: &str, site_url: &str) -> Self {
        let s = |k: &str| settings.get_str(k).unwrap_or_default().trim().to_string();
        let host = s("mail_smtp_host");
        let transport = if s("mail_transport").eq_ignore_ascii_case("ses") {
            Transport::Ses {
                region: s("ses_region"),
                endpoint: s("ses_smtp_endpoint"),
                user: s("ses_smtp_user"),
                pass: s("ses_smtp_pass"),
            }
        } else if s("mail_transport").eq_ignore_ascii_case("smtp") && !host.is_empty() {
            let port = s("mail_smtp_port").parse().unwrap_or(587);
            let security = match SmtpSecurity::parse(&s("mail_smtp_security")) {
                // STARTTLS on 465 never connects: that port is TLS from the
                // first byte, so the port says what was meant.
                SmtpSecurity::StartTls if port == 465 => SmtpSecurity::Tls,
                other => other,
            };
            Transport::Smtp { host, port, security, user: s("mail_smtp_user"), pass: s("mail_smtp_pass") }
        } else {
            Transport::Direct
        };
        // An SMTP relay sends as the mailbox it signs in as (Hostinger,
        // Gmail, Microsoft 365 and most others refuse or junk anything else),
        // so with no From address set, an address-shaped username is it.
        let smtp_mailbox = match &transport {
            Transport::Smtp { user, .. } if user.contains('@') => Some(user.clone()),
            _ => None,
        };
        let from_address = match s("mail_from_address") {
            a if !a.is_empty() => a,
            _ if smtp_mailbox.is_some() => smtp_mailbox.unwrap_or_default(),
            // Ghost's fallback: `noreply@<site host>`, built from the bare
            // `members_support_address` mailbox name when that is not already
            // a full address.
            _ => {
                let mailbox = match s("members_support_address") {
                    m if m.is_empty() => "noreply".to_string(),
                    m => m,
                };
                if mailbox.contains('@') {
                    mailbox
                } else {
                    format!("{mailbox}@{}", site_domain(site_url))
                }
            }
        };
        let from_name = match s("mail_from_name") {
            n if !n.is_empty() => n,
            _ => site_title.to_string(),
        };
        let reply_to = Some(s("mail_reply_to")).filter(|r| !r.is_empty());
        MailConfig { transport, from_address, from_name, reply_to, meter: settings.mail_meter() }
    }

    /// Resolve SES independently of the transactional provider, preserving sender identity.
    pub fn for_ses_newsletter(settings: &SettingsCache, fallback: &Self) -> Self {
        let mut cfg = fallback.clone();
        let s = |key| settings.get_str(key).unwrap_or_default().trim().to_string();
        cfg.transport = Transport::Ses {
            region: s("ses_region"),
            endpoint: s("ses_smtp_endpoint"),
            user: s("ses_smtp_user"),
            pass: s("ses_smtp_pass"),
        };
        if let Some(from) = settings.get_str("bulk_email_from_address").filter(|s| !s.trim().is_empty()) {
            cfg.from_address = from.trim().to_string();
        }
        cfg
    }

    /// A selected SES transport must fail explicitly when incomplete.
    pub fn configuration_error(&self) -> Option<String> {
        if let Transport::Ses { region, endpoint, user, pass } = &self.transport {
            if vuuut_core::mail_settings::ses_smtp_endpoint(region, endpoint).is_none() {
                return Some("Set a valid Amazon SES region or SMTP endpoint in Settings → Emails".into());
            }
            if user.is_empty() || pass.is_empty() {
                return Some(
                    "Amazon SES requires SMTP credentials for the selected endpoint in Settings → Emails".into(),
                );
            }
        }
        None
    }

    /// Whether a relay is configured. Direct is always "available" but is
    /// not a configured relay — the UI uses this to decide whether to warn.
    pub fn uses_relay(&self) -> bool {
        matches!(self.transport, Transport::Smtp { .. } | Transport::Ses { .. })
    }

    pub fn transport_name(&self) -> &'static str {
        match self.transport {
            Transport::Direct => "Direct",
            Transport::Smtp { .. } => "SMTP",
            Transport::Ses { .. } => "Amazon SES",
        }
    }
}

/// The host part of the site URL, used to build a default sender address.
pub fn site_domain(site_url: &str) -> String {
    site_url
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or("localhost")
        .split(':')
        .next()
        .unwrap_or("localhost")
        .to_string()
}

/// One message to one recipient.
pub struct Message {
    pub to: String,
    pub subject: String,
    pub html: String,
    pub text: String,
}

/// A file sent with a message — an invoice PDF, say.
#[derive(Debug, Clone)]
pub struct Attachment {
    pub filename: String,
    pub content_type: String,
    pub bytes: Vec<u8>,
}

/// Send a transactional message. Errors carry the transport's own reason,
/// which is what makes a misconfiguration diagnosable.
pub async fn send(cfg: &MailConfig, msg: &Message) -> Result<()> {
    metered(cfg.meter.as_ref(), "transactional", provider(cfg), 1, send_unmetered(cfg, msg, &[])).await
}

/// [`send`], with files attached.
pub async fn send_with_attachments(cfg: &MailConfig, msg: &Message, attachments: &[Attachment]) -> Result<()> {
    metered(cfg.meter.as_ref(), "transactional", provider(cfg), 1, send_unmetered(cfg, msg, attachments)).await
}

pub async fn send_newsletter(cfg: &MailConfig, msg: &Message) -> Result<()> {
    metered(cfg.meter.as_ref(), "newsletter", provider(cfg), 1, send_unmetered(cfg, msg, &[])).await
}

pub(crate) fn provider(cfg: &MailConfig) -> &'static str {
    match cfg.transport {
        Transport::Ses { .. } => "ses",
        Transport::Smtp { .. } => "smtp",
        Transport::Direct => "direct",
    }
}

pub(crate) async fn metered<T>(
    meter: Option<&vuuut_db::mail_usage::Meter>,
    kind: &str,
    provider: &str,
    count: i64,
    future: impl std::future::Future<Output = Result<T>>,
) -> Result<T> {
    if vuuut_core::staging::on() {
        return Err(VuuutError::BadRequest(vuuut_core::staging::REFUSED.into()));
    }
    let reservation = match meter {
        Some(meter) if count > 0 => Some(meter.reserve(kind, provider, count).await?),
        _ => None,
    };
    let result = future.await;
    if let Some(reservation) = reservation {
        // Acceptance must never become a retryable failure if accounting is unavailable.
        // A retained reservation still consumes quota, so failure is conservative.
        if let Err(error) = reservation.finish(result.is_ok()).await {
            tracing::error!("email accounting could not finish: {error}");
        }
    }
    result
}

async fn send_unmetered(cfg: &MailConfig, msg: &Message, attachments: &[Attachment]) -> Result<()> {
    match &cfg.transport {
        Transport::Ses { region, endpoint, user, pass } => {
            if let Some(error) = cfg.configuration_error() {
                return Err(VuuutError::EmailError(error));
            }
            let host = vuuut_core::mail_settings::ses_smtp_endpoint(region, endpoint).expect("validated SES region");
            send_smtp(cfg, msg, attachments, &host, 587, SmtpSecurity::StartTls, user, pass).await
        }
        Transport::Direct => send_direct(cfg, msg, attachments).await,
        Transport::Smtp { host, port, security, user, pass } => {
            send_smtp(cfg, msg, attachments, host, *port, *security, user, pass).await
        }
    }
}

/// Deliver straight to the recipient domain's mail servers.
///
/// Tries each MX host in preference order and reports the last failure if
/// none accept, because the useful error is usually from the lowest-priority
/// host that actually answered rather than the first one that timed out.
async fn send_direct(cfg: &MailConfig, msg: &Message, attachments: &[Attachment]) -> Result<()> {
    let domain = msg
        .to
        .rsplit('@')
        .next()
        .filter(|d| !d.is_empty() && d.len() < msg.to.len())
        .ok_or_else(|| VuuutError::EmailError(format!("no domain in recipient {}", msg.to)))?
        .to_string();

    let hosts = lookup_mx(&domain).await?;
    let email = build_email_with(cfg, msg, attachments)?;
    let mut last: Option<String> = None;

    for host in &hosts {
        match deliver_to_mx(host, email.clone()).await {
            Ok(()) => {
                tracing::debug!("mail: delivered to {} via {host}", msg.to);
                return Ok(());
            }
            Err(e) => {
                tracing::debug!("mail: {host} rejected message for {}: {e}", msg.to);
                last = Some(format!("{host}: {e}"));
            }
        }
    }
    // Don't assert a cause here — the two common ones look nothing alike. A
    // blocked port 25 times out; a reachable server refuses on policy with a
    // 5xx naming the reason. Report what actually came back and let the
    // operator read it.
    Err(VuuutError::EmailError(format!(
        "direct delivery to {domain} failed ({}). Direct sends from this server's own IP, which recipients widely refuse unless it has SPF/DKIM/PTR set up, and many networks block outbound port 25 — configure SMTP for dependable delivery. Last response: {}",
        if hosts.is_empty() { "no mail servers found".into() } else { format!("tried {} host(s)", hosts.len()) },
        last.unwrap_or_else(|| "none".into()),
    )))
}

/// The recipient domain's mail servers, best preference first.
///
/// A domain with no MX records falls back to its A record, which is what RFC
/// 5321 §5.1 calls the implicit MX — some small domains still rely on it.
async fn lookup_mx(domain: &str) -> Result<Vec<String>> {
    use hickory_resolver::proto::rr::RData;
    use hickory_resolver::Resolver;

    let resolver = Resolver::builder_tokio()
        .map_err(|e| VuuutError::EmailError(format!("could not read DNS configuration: {e}")))?
        .build()
        .map_err(|e| VuuutError::EmailError(format!("could not start DNS resolver: {e}")))?;

    if let Ok(resp) = resolver.mx_lookup(domain).await {
        let mut hosts: Vec<(u16, String)> = resp
            .answers()
            .iter()
            .filter_map(|record| match &record.data {
                RData::MX(mx) => Some((mx.preference, mx.exchange.to_utf8().trim_end_matches('.').to_string())),
                _ => None,
            })
            .filter(|(_, h)| !h.is_empty())
            .collect();
        hosts.sort_by_key(|(pref, _)| *pref);
        if !hosts.is_empty() {
            return Ok(hosts.into_iter().map(|(_, h)| h).collect());
        }
    }
    match resolver.lookup_ip(domain).await {
        Ok(ips) if ips.iter().next().is_some() => Ok(vec![domain.to_string()]),
        _ => Err(VuuutError::EmailError(format!("{domain} has no mail servers (no MX or A record)"))),
    }
}

/// One delivery attempt to one mail server.
///
/// Port 25 with opportunistic TLS: upgrade when the server offers STARTTLS,
/// continue in the clear when it does not. Certificates are not verified,
/// which is deliberate and is what MTAs do between themselves — public mail
/// servers routinely present certificates for a different hostname, and
/// refusing those would mean falling back to plaintext anyway.
async fn deliver_to_mx(host: &str, email: lettre::Message) -> std::result::Result<(), String> {
    use lettre::transport::smtp::client::{Tls, TlsParameters};
    use lettre::{AsyncSmtpTransport, AsyncTransport, Tokio1Executor};

    let tls = TlsParameters::builder(host.to_string())
        .dangerous_accept_invalid_certs(true)
        .dangerous_accept_invalid_hostnames(true)
        .build()
        .map_err(|e| e.to_string())?;

    AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(host)
        .port(25)
        .tls(Tls::Opportunistic(tls))
        .timeout(Some(std::time::Duration::from_secs(20)))
        .build()
        .send(email)
        .await
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Build the MIME message both transports send.
fn build_email(cfg: &MailConfig, msg: &Message) -> Result<lettre::Message> {
    build_email_with(cfg, msg, &[])
}

fn build_email_with(cfg: &MailConfig, msg: &Message, attachments: &[Attachment]) -> Result<lettre::Message> {
    use lettre::message::{header, MultiPart, SinglePart};

    let from = format!("{} <{}>", cfg.from_name, cfg.from_address)
        .parse::<lettre::message::Mailbox>()
        .map_err(|e| VuuutError::EmailError(format!("invalid from address: {e}")))?;
    let to = msg
        .to
        .parse::<lettre::message::Mailbox>()
        .map_err(|e| VuuutError::EmailError(format!("invalid recipient: {e}")))?;

    let mut builder = lettre::Message::builder().from(from).to(to).subject(&msg.subject);
    if let Some(rt) = &cfg.reply_to {
        if let Ok(rt) = rt.parse() {
            builder = builder.reply_to(rt);
        }
    }
    // Both parts, so text-only clients still get a usable link.
    let body = MultiPart::alternative()
        .singlepart(SinglePart::builder().header(header::ContentType::TEXT_PLAIN).body(msg.text.clone()))
        .singlepart(SinglePart::builder().header(header::ContentType::TEXT_HTML).body(msg.html.clone()));
    if attachments.is_empty() {
        return builder.multipart(body).map_err(|e| VuuutError::EmailError(format!("could not build message: {e}")));
    }
    // multipart/mixed: the readable message first, then each file.
    let mut mixed = MultiPart::mixed().multipart(body);
    for a in attachments {
        let kind = header::ContentType::parse(&a.content_type)
            .map_err(|e| VuuutError::EmailError(format!("bad attachment type {}: {e}", a.content_type)))?;
        mixed = mixed.singlepart(lettre::message::Attachment::new(a.filename.clone()).body(a.bytes.clone(), kind));
    }
    builder.multipart(mixed).map_err(|e| VuuutError::EmailError(format!("could not build message: {e}")))
}

#[allow(clippy::too_many_arguments)]
async fn send_smtp(
    cfg: &MailConfig,
    msg: &Message,
    attachments: &[Attachment],
    host: &str,
    port: u16,
    security: SmtpSecurity,
    user: &str,
    pass: &str,
) -> Result<()> {
    use lettre::transport::smtp::authentication::Credentials;
    use lettre::{AsyncSmtpTransport, AsyncTransport, Tokio1Executor};

    let email = build_email_with(cfg, msg, attachments)?;

    let mut transport = match security {
        SmtpSecurity::Tls => AsyncSmtpTransport::<Tokio1Executor>::relay(host)
            .map_err(|e| VuuutError::EmailError(format!("smtp relay: {e}")))?,
        SmtpSecurity::StartTls => AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(host)
            .map_err(|e| VuuutError::EmailError(format!("smtp starttls relay: {e}")))?,
        SmtpSecurity::None => AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(host),
    };
    transport = transport.port(port);
    if !user.is_empty() {
        transport = transport.credentials(Credentials::new(user.to_string(), pass.to_string()));
    }

    transport.build().send(email).await.map(|_| ()).map_err(|e| VuuutError::EmailError(format!("{e}")))
}

// ---------------------------------------------------------------------------
// bulk mail — Mailgun
// ---------------------------------------------------------------------------

/// Mailgun credentials, as configured in Settings → Bulk email.
#[derive(Debug, Clone)]
pub struct MailgunConfig {
    pub api_key: String,
    pub domain: String,
    /// Region endpoint. Mailgun's EU region is a different host, and sending
    /// an EU domain's key to the US endpoint fails with a 401 that looks like
    /// a bad key, so this is worth being explicit about.
    pub base_url: String,
    pub from_address: String,
    pub from_name: String,
    pub meter: Option<vuuut_db::mail_usage::Meter>,
}

impl MailgunConfig {
    pub fn from_settings(settings: &SettingsCache, fallback: &MailConfig) -> Option<Self> {
        let s = |k: &str| settings.get_str(k).unwrap_or_default().trim().to_string();
        let api_key = s("mailgun_api_key");
        let domain = s("mailgun_domain");
        if api_key.is_empty() || domain.is_empty() {
            return None;
        }
        let base_url = match s("mailgun_base_url") {
            b if b.is_empty() => "https://api.mailgun.net/v3".to_string(),
            b => b.trim_end_matches('/').to_string(),
        };
        let from_address = match s("bulk_email_from_address") {
            a if !a.is_empty() => a,
            _ => fallback.from_address.clone(),
        };
        Some(MailgunConfig {
            api_key,
            domain,
            base_url,
            from_address,
            from_name: fallback.from_name.clone(),
            meter: fallback.meter.clone(),
        })
    }

    fn messages_url(&self) -> String {
        format!("{}/{}/messages", self.base_url, self.domain)
    }
}

/// How many recipients Mailgun accepts in one `recipient-variables` send.
/// Ghost's own default, and its hard ceiling on a batch.
pub const MAILGUN_BATCH_SIZE: usize = 1000;

/// One addressee of a batch, with the values its placeholders resolve to.
#[derive(Debug, Clone)]
pub struct BatchRecipient {
    pub email: String,
    /// Mailgun recipient variables, by variable name.
    pub variables: std::collections::BTreeMap<String, String>,
}

/// A batch body. The html and text carry `%recipient.<name>%` placeholders
/// rather than per-member values, which is what lets one request address a
/// thousand people.
#[derive(Debug, Clone)]
pub struct BatchMessage {
    pub subject: String,
    pub html: String,
    pub text: String,
    /// The `emails` row this batch belongs to. Mailgun echoes it back on
    /// every event as `email-id`, and it is the prefix of each recipient's
    /// Message-Id.
    pub email_id: String,
    pub track_opens: bool,
    pub track_clicks: bool,
}

/// What a batch submission produced.
#[derive(Debug, Clone)]
pub struct BatchOutcome {
    /// Mailgun's id for the request. `None` when the batch carried a
    /// per-recipient Message-Id, which is the case here: Mailgun echoes the
    /// template back rather than an id that identifies anything.
    pub provider_id: Option<String>,
    pub accepted: usize,
}

/// Each recipient's own Message-Id, so replies do not all thread together and
/// a delivery event can be attributed to one member.
///
/// Mailgun mints one Message-Id per API call, so a batch would otherwise
/// share it. Built exactly as Ghost builds it — `{email_id}.{digest}@{domain}`
/// with the address hashed rather than exposed — and deterministic in the
/// pair, so a retried batch reuses the same ids instead of orphaning the
/// events already recorded against them.
pub fn recipient_message_id(email_id: &str, recipient: &str, domain: &str) -> String {
    use sha2::{Digest, Sha256};
    let digest = hex::encode(Sha256::digest(format!("{email_id}:{recipient}").as_bytes()));
    format!("{email_id}.{}@{domain}", &digest[..32])
}

/// The recipient variable the `Message-Id` header is templated from.
pub const MESSAGE_ID_VARIABLE: &str = "message_id";

/// Send one batch through Mailgun.
///
/// `recipients` must be no longer than [`MAILGUN_BATCH_SIZE`] and must hold
/// no duplicate addresses: `recipient-variables` is keyed by address, so a
/// duplicate would silently reduce the send.
async fn send_mailgun_batch_unmetered(
    cfg: &MailgunConfig,
    msg: &BatchMessage,
    recipients: &[BatchRecipient],
) -> Result<BatchOutcome> {
    if recipients.is_empty() {
        return Err(VuuutError::EmailError("a batch needs at least one recipient".into()));
    }
    if recipients.len() > MAILGUN_BATCH_SIZE {
        return Err(VuuutError::EmailError(format!(
            "mailgun accepts at most {MAILGUN_BATCH_SIZE} recipients per batch, got {}",
            recipients.len()
        )));
    }

    let mut variables = serde_json::Map::new();
    for recipient in recipients {
        let mut values: serde_json::Map<String, serde_json::Value> = recipient
            .variables
            .iter()
            .map(|(name, value)| (name.clone(), serde_json::Value::String(value.clone())))
            .collect();
        values.insert(
            MESSAGE_ID_VARIABLE.into(),
            recipient_message_id(&msg.email_id, &recipient.email, &cfg.domain).into(),
        );
        variables.insert(recipient.email.clone(), values.into());
    }
    if variables.len() != recipients.len() {
        // Two recipients resolved to one key, so the request would address
        // fewer people than the caller counted. Better to refuse than to
        // under-send and record it as a success.
        return Err(VuuutError::EmailError(format!(
            "batch holds duplicate addresses: {} recipients, {} distinct",
            recipients.len(),
            variables.len()
        )));
    }

    let mut form = reqwest::multipart::Form::new()
        .text("from", format!("{} <{}>", cfg.from_name, cfg.from_address))
        .text("subject", msg.subject.clone())
        .text("text", msg.text.clone())
        .text("html", msg.html.clone())
        .text("recipient-variables", serde_json::Value::Object(variables).to_string())
        // The header is a template; the substituted value is per recipient.
        .text("h:Message-Id", format!("<%recipient.{MESSAGE_ID_VARIABLE}%>"))
        .text("h:Sender", cfg.from_address.clone())
        .text("h:Auto-Submitted", "auto-generated")
        .text("h:X-Auto-Response-Suppress", "OOF, AutoReply")
        // Echoed back on every event, so an event can be traced to the send.
        .text("v:email-id", msg.email_id.clone())
        .text("o:tag", "vuuut-email")
        .text("o:tag", "bulk-email")
        .text("o:tracking-opens", if msg.track_opens { "yes" } else { "no" })
        .text("o:tracking-clicks", if msg.track_clicks { "yes" } else { "no" });
    for recipient in recipients {
        form = form.text("to", recipient.email.clone());
    }

    let resp = reqwest::Client::new()
        .post(cfg.messages_url())
        .basic_auth("api", Some(&cfg.api_key))
        .multipart(form)
        .send()
        .await
        .map_err(|e| VuuutError::EmailError(format!("mailgun request failed: {e}")))?;

    let status = resp.status();
    let body = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(VuuutError::EmailError(format!("mailgun returned {status}: {body}")));
    }
    // Mailgun hands back the Message-Id it was given, which for this send is
    // the unsubstituted template — it identifies nothing, so it is dropped
    // rather than stored against the batch.
    let provider_id = serde_json::from_str::<serde_json::Value>(&body)
        .ok()
        .and_then(|v| v.get("id").and_then(|i| i.as_str()).map(str::to_owned))
        .map(|id| id.trim().trim_matches(|c| c == '<' || c == '>').to_string())
        .filter(|id| !id.is_empty() && !id.contains(&format!("%recipient.{MESSAGE_ID_VARIABLE}%")));
    Ok(BatchOutcome { provider_id, accepted: recipients.len() })
}

pub async fn send_mailgun_batch(
    cfg: &MailgunConfig,
    msg: &BatchMessage,
    recipients: &[BatchRecipient],
) -> Result<BatchOutcome> {
    metered(
        cfg.meter.as_ref(),
        "newsletter",
        "mailgun",
        recipients.len() as i64,
        send_mailgun_batch_unmetered(cfg, msg, recipients),
    )
    .await
}

/// Send one message through Mailgun. Returns Mailgun's message id.
pub async fn send_mailgun(cfg: &MailgunConfig, msg: &Message) -> Result<String> {
    send_mailgun_with_reply(cfg, msg, None).await
}

pub async fn send_mailgun_with_reply(cfg: &MailgunConfig, msg: &Message, reply_to: Option<&str>) -> Result<String> {
    metered(cfg.meter.as_ref(), "transactional", "mailgun", 1, send_mailgun_unmetered(cfg, msg, reply_to)).await
}

async fn send_mailgun_unmetered(cfg: &MailgunConfig, msg: &Message, reply_to: Option<&str>) -> Result<String> {
    let mut form = reqwest::multipart::Form::new()
        .text("from", format!("{} <{}>", cfg.from_name, cfg.from_address))
        .text("to", msg.to.clone())
        .text("subject", msg.subject.clone())
        .text("text", msg.text.clone())
        .text("html", msg.html.clone());

    if let Some(reply_to) = reply_to.filter(|s| !s.is_empty()) {
        form = form.text("h:Reply-To", reply_to.to_owned());
    }
    let resp = reqwest::Client::new()
        .post(cfg.messages_url())
        // Mailgun authenticates with HTTP basic auth, user literally "api".
        .basic_auth("api", Some(&cfg.api_key))
        .multipart(form)
        .send()
        .await
        .map_err(|e| VuuutError::EmailError(format!("mailgun request failed: {e}")))?;

    let status = resp.status();
    let body = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        // Mailgun's own message is the useful part (bad domain, unverified
        // sender, wrong region), so surface it rather than just the code.
        return Err(VuuutError::EmailError(format!("mailgun returned {status}: {body}")));
    }
    let id = serde_json::from_str::<serde_json::Value>(&body)
        .ok()
        .and_then(|v| v.get("id").and_then(|i| i.as_str()).map(|s| s.to_string()))
        .unwrap_or_default();
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smtp_security_defaults_to_starttls() {
        // an unset or unrecognised value must not silently mean "no TLS"
        assert_eq!(SmtpSecurity::parse(""), SmtpSecurity::StartTls);
        assert_eq!(SmtpSecurity::parse("nonsense"), SmtpSecurity::StartTls);
        assert_eq!(SmtpSecurity::parse("tls"), SmtpSecurity::Tls);
        assert_eq!(SmtpSecurity::parse("ssl"), SmtpSecurity::Tls);
        assert_eq!(SmtpSecurity::parse("none"), SmtpSecurity::None);
    }

    #[test]
    fn site_domain_strips_scheme_and_port() {
        assert_eq!(site_domain("http://localhost:1971"), "localhost");
        assert_eq!(site_domain("https://example.com/"), "example.com");
        assert_eq!(site_domain("https://blog.example.com"), "blog.example.com");
    }

    /// Build a MailConfig without touching the settings table, so transport
    /// resolution can be asserted directly.
    fn cfg(transport: Transport) -> MailConfig {
        MailConfig {
            transport,
            from_address: "noreply@example.com".into(),
            from_name: "Example".into(),
            reply_to: None,
            meter: None,
        }
    }

    #[test]
    fn direct_is_not_a_relay_but_is_still_a_real_transport() {
        // Ghost's default. It genuinely attempts delivery, so the UI must not
        // describe it as "nothing configured" — but it is not a relay either,
        // which is what the warning banner keys off.
        let direct = cfg(Transport::Direct);
        assert!(!direct.uses_relay());
        assert_eq!(direct.transport_name(), "Direct");

        let smtp = cfg(Transport::Smtp {
            host: "smtp.example.com".into(),
            port: 587,
            security: SmtpSecurity::StartTls,
            user: "u".into(),
            pass: "p".into(),
        });
        assert!(smtp.uses_relay());
        assert_eq!(smtp.transport_name(), "SMTP");
    }

    #[test]
    fn an_attachment_travels_as_a_separate_mime_part() {
        let msg = Message {
            to: "ada@example.com".into(),
            subject: "Order #1".into(),
            html: "<p>Hi</p>".into(),
            text: "Hi".into(),
        };
        let pdf = Attachment {
            filename: "invoice-INV-00001.pdf".into(),
            content_type: "application/pdf".into(),
            bytes: b"%PDF-1.7 test".to_vec(),
        };
        let built = build_email_with(&cfg(Transport::Direct), &msg, &[pdf]).expect("builds");
        let raw = String::from_utf8_lossy(&built.formatted()).into_owned();
        assert!(raw.contains("multipart/mixed"), "{raw}");
        assert!(raw.contains("application/pdf") && raw.contains("invoice-INV-00001.pdf"));
        assert!(raw.contains("text/html") && raw.contains("text/plain"), "the body is still both parts");
        let plain = build_email(&cfg(Transport::Direct), &msg).expect("builds");
        assert!(
            !String::from_utf8_lossy(&plain.formatted()).contains("multipart/mixed"),
            "no attachment, no mixed wrapper"
        );
    }

    #[test]
    fn mailgun_url_is_region_aware() {
        let cfg = MailgunConfig {
            api_key: "k".into(),
            domain: "mg.example.com".into(),
            base_url: "https://api.eu.mailgun.net/v3".into(),
            from_address: "a@b.c".into(),
            meter: None,
            from_name: "N".into(),
        };
        assert_eq!(cfg.messages_url(), "https://api.eu.mailgun.net/v3/mg.example.com/messages");
    }
}

#[cfg(test)]
mod direct_tests {
    use super::*;

    /// Hits real DNS, so it is ignored by default; run with
    /// `cargo test -p vuuut-mail -- --ignored` when changing MX handling.
    #[tokio::test]
    #[ignore]
    async fn resolves_real_mx_records_in_preference_order() {
        let hosts = lookup_mx("gmail.com").await.expect("gmail has MX records");
        assert!(!hosts.is_empty());
        assert!(hosts[0].contains("google"), "lowest-preference host first, got {hosts:?}");
        assert!(hosts.iter().all(|h| !h.ends_with('.')), "trailing dot stripped: {hosts:?}");
    }

    #[tokio::test]
    #[ignore]
    async fn a_domain_with_no_mail_server_is_an_error() {
        let err = lookup_mx("invalid-domain-that-does-not-exist-xyzzy.test").await;
        assert!(err.is_err());
    }

    #[test]
    fn deployment_smtp_mail_defaults_are_used_before_any_site_relay_is_configured() {
        let settings = SettingsCache::from_values([("mail_transport".into(), serde_json::json!("Direct"))])
            .with_mail_config(&serde_json::json!({"transport":"SMTP","options":{"host":"smtp.example.test","port":465,"auth":{"user":"support@example.test","pass":"file-secret"}}}));
        let cfg = MailConfig::from_settings(&settings, "Hello", "http://hello.localhost:8080");
        assert_eq!(cfg.from_address, "support@example.test");
        assert!(
            matches!(cfg.transport, Transport::Smtp { ref host, port: 465, security: SmtpSecurity::Tls, ref pass, .. } if host == "smtp.example.test" && pass == "file-secret")
        );
        let local = SettingsCache::default().with_mail_config(
            &serde_json::json!({"transport":"SMTP","options":{"host":"127.0.0.1","port":1025,"ignoreTLS":true}}),
        );
        assert!(
            matches!(MailConfig::from_settings(&local, "Hello", "http://hello.localhost").transport, Transport::Smtp { security: SmtpSecurity::None, ref user, ref pass, .. } if user.is_empty() && pass.is_empty())
        );
    }

    #[test]
    fn smtp_sends_as_its_mailbox_and_465_means_tls() {
        let settings = SettingsCache::from_values([
            ("mail_transport".into(), serde_json::json!("SMTP")),
            ("mail_smtp_host".into(), serde_json::json!("smtp.hostinger.com")),
            ("mail_smtp_port".into(), serde_json::json!("465")),
            ("mail_smtp_security".into(), serde_json::json!("starttls")),
            ("mail_smtp_user".into(), serde_json::json!("support@vuuut.com")),
            ("members_support_address".into(), serde_json::json!("noreply")),
        ]);
        let cfg = MailConfig::from_settings(&settings, "Vuuut", "https://vuuut.com");
        assert_eq!(cfg.from_address, "support@vuuut.com", "the mailbox, not noreply@");
        assert!(matches!(cfg.transport, Transport::Smtp { security: SmtpSecurity::Tls, port: 465, .. }));
        // An explicit From address still wins.
        let chosen = settings.with_overrides([("mail_from_address".into(), serde_json::json!("hello@vuuut.com"))]);
        assert_eq!(MailConfig::from_settings(&chosen, "Vuuut", "https://vuuut.com").from_address, "hello@vuuut.com");
        // A username that is not an address keeps the old fallback; 587 keeps STARTTLS.
        let plain = settings.with_overrides([
            ("mail_smtp_user".into(), serde_json::json!("apikey")),
            ("mail_smtp_port".into(), serde_json::json!("587")),
        ]);
        let cfg = MailConfig::from_settings(&plain, "Vuuut", "https://vuuut.com");
        assert_eq!(cfg.from_address, "noreply@vuuut.com");
        assert!(matches!(cfg.transport, Transport::Smtp { security: SmtpSecurity::StartTls, .. }));
        // Direct mail is untouched.
        let direct = settings.with_overrides([("mail_transport".into(), serde_json::json!("Direct"))]);
        assert_eq!(MailConfig::from_settings(&direct, "Vuuut", "https://vuuut.com").from_address, "noreply@vuuut.com");
    }

    #[test]
    fn mail_manager_settings_apply_to_transactional_and_newsletter_mail() {
        let endpoint = "example.fips.region.mail-manager-smtp.amazonaws.com";
        let settings = SettingsCache::from_values([
            ("mail_transport".into(), serde_json::json!("SES")),
            ("ses_smtp_endpoint".into(), serde_json::json!(endpoint)),
            ("ses_smtp_user".into(), serde_json::json!("ingress-identifier")),
            ("ses_smtp_pass".into(), serde_json::json!("sample-password")),
        ]);
        let cfg = MailConfig::from_settings(&settings, "Publication", "https://example.test");
        assert!(cfg.configuration_error().is_none());
        let bulk = MailConfig::for_ses_newsletter(&settings, &cfg);
        assert!(bulk.configuration_error().is_none());
        assert!(matches!(bulk.transport, Transport::Ses { endpoint: ref e, .. } if e == endpoint));
        let invalid = settings.with_overrides([("ses_smtp_endpoint".into(), serde_json::json!("https://evil.test"))]);
        assert!(MailConfig::from_settings(&invalid, "Publication", "https://example.test")
            .configuration_error()
            .is_some());
    }

    #[tokio::test]
    async fn ses_uses_regional_credentials_and_never_falls_back_to_direct() {
        let settings = SettingsCache::from_values([
            ("mail_transport".into(), serde_json::json!("SES")),
            ("ses_region".into(), serde_json::json!("eu-west-1")),
            ("ses_smtp_user".into(), serde_json::json!("ses-user")),
            ("mail_smtp_host".into(), serde_json::json!("stale-relay.invalid")),
        ]);
        let cfg = MailConfig::from_settings(&settings, "Publication", "https://example.test");
        assert_eq!(cfg.transport_name(), "Amazon SES");
        assert!(cfg.uses_relay());
        let error = send(
            &cfg,
            &Message { to: "reader@example.test".into(), subject: "Test".into(), html: "Hi".into(), text: "Hi".into() },
        )
        .await
        .unwrap_err();
        assert!(error.message().contains("SMTP credentials"));
        let settings =
            settings.with_overrides([("bulk_email_from_address".into(), serde_json::json!("bulk@example.test"))]);
        let bulk = MailConfig::for_ses_newsletter(&settings, &cfg);
        assert_eq!(bulk.from_address, "bulk@example.test");
        assert!(matches!(bulk.transport, Transport::Ses { .. }));
    }
}
