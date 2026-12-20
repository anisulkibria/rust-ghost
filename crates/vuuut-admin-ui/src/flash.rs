//! Outcome messages the admin only believes from itself.
//!
//! A save or an action answers with a redirect whose address carries the
//! outcome — `?ok=Saved.` or `?error=…` — and the page it lands on shows that
//! text in a banner. Read from the address alone, anybody could make the
//! admin say anything: a link to `/vuuut/themes/?ok=Your+site+was+hacked`
//! would show it as the admin's own word.
//!
//! So [`guard`] signs every outgoing redirect that carries a message
//! (`fs=<time>.<mac>`, an HMAC over the message and the time, keyed on the
//! site's `admin_session_secret`), and on the way in drops `ok` / `error`
//! unless that signature is there, matches, and is at most
//! [`MAX_AGE_SECS`] old. An edited, invented or stale message is simply not
//! shown; the page itself opens as usual. Handlers keep writing and reading
//! `?ok=` exactly as before.

use axum::extract::{Request, State};
use axum::http::{header, HeaderValue, Uri};
use axum::middleware::Next;
use axum::response::Response;
use sha2::{Digest, Sha256};
use vuuut_api::AppState;

/// The signature's parameter.
const PARAM: &str = "fs";
/// How long a signed message stays showable: long enough to follow the
/// redirect (and a slow page), short enough that a copied address has lost
/// it by the time anyone else opens it.
pub(crate) const MAX_AGE_SECS: i64 = 120;

fn key(state: &AppState) -> String {
    static FALLBACK: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| vuuut_core::ids::random_hex(32));
    state.settings.get_str("admin_session_secret").filter(|s| !s.is_empty()).unwrap_or_else(|| FALLBACK.clone())
}

fn hmac(key: &[u8], msg: &[u8]) -> [u8; 32] {
    const BLOCK: usize = 64;
    let mut k = [0u8; BLOCK];
    if key.len() > BLOCK {
        k[..32].copy_from_slice(&Sha256::digest(key));
    } else {
        k[..key.len()].copy_from_slice(key);
    }
    let mut inner = Sha256::new();
    inner.update(k.iter().map(|b| b ^ 0x36).collect::<Vec<_>>());
    inner.update(msg);
    let mut outer = Sha256::new();
    outer.update(k.iter().map(|b| b ^ 0x5c).collect::<Vec<_>>());
    outer.update(inner.finalize());
    outer.finalize().into()
}

fn mac(key: &str, ts: i64, ok: Option<&str>, error: Option<&str>) -> String {
    let msg = format!(
        "{ts}\n{}\n{}",
        ok.map(|m| format!("+{m}")).unwrap_or_default(),
        error.map(|m| format!("+{m}")).unwrap_or_default()
    );
    hmac(key.as_bytes(), msg.as_bytes()).iter().take(16).map(|b| format!("{b:02x}")).collect()
}

fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

type Pairs = Vec<(String, String)>;

fn pairs(query: &str) -> Pairs {
    form_urlencoded::parse(query.as_bytes()).map(|(k, v)| (k.into_owned(), v.into_owned())).collect()
}

fn find<'a>(p: &'a Pairs, name: &str) -> Option<&'a str> {
    p.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
}

fn encode(p: &Pairs) -> String {
    let mut s = form_urlencoded::Serializer::new(String::new());
    for (k, v) in p {
        s.append_pair(k, v);
    }
    s.finish()
}

/// `location` with its message signed, or `None` when it carries none.
pub(crate) fn sign_location(key: &str, location: &str, ts: i64) -> Option<String> {
    let (rest, fragment) = match location.split_once('#') {
        Some((r, f)) => (r, Some(f)),
        None => (location, None),
    };
    let (path, query) = rest.split_once('?')?;
    let mut p = pairs(query);
    let (ok, error) = (find(&p, "ok").map(str::to_owned), find(&p, "error").map(str::to_owned));
    if ok.is_none() && error.is_none() {
        return None;
    }
    p.retain(|(k, _)| k != PARAM);
    p.push((PARAM.into(), format!("{ts}.{}", mac(key, ts, ok.as_deref(), error.as_deref()))));
    let mut out = format!("{path}?{}", encode(&p));
    if let Some(f) = fragment {
        out.push('#');
        out.push_str(f);
    }
    Some(out)
}

/// The query with an untrusted message removed, or `None` when it can stand
/// as it is.
pub(crate) fn checked_query(key: &str, query: &str, now: i64) -> Option<String> {
    let p = pairs(query);
    let (ok, error) = (find(&p, "ok"), find(&p, "error"));
    if ok.is_none() && error.is_none() {
        return None;
    }
    let valid = find(&p, PARAM)
        .and_then(|s| s.split_once('.'))
        .and_then(|(ts, m)| ts.parse::<i64>().ok().map(|ts| (ts, m)))
        .is_some_and(|(ts, m)| ts <= now + 30 && now - ts <= MAX_AGE_SECS && same(m, &mac(key, ts, ok, error)));
    if valid {
        return None;
    }
    let kept: Pairs = p.into_iter().filter(|(k, _)| k != "ok" && k != "error" && k != PARAM).collect();
    Some(encode(&kept))
}

/// The middleware: drop untrusted messages coming in, sign messages going out.
pub(crate) async fn guard(State(state): State<AppState>, mut req: Request, next: Next) -> Response {
    let key = key(&state);
    if let Some(query) = req.uri().query() {
        if let Some(kept) = checked_query(&key, query, now()) {
            let path = req.uri().path();
            let rebuilt = if kept.is_empty() { path.to_string() } else { format!("{path}?{kept}") };
            if let Ok(uri) = rebuilt.parse::<Uri>() {
                *req.uri_mut() = uri;
            }
        }
    }
    let mut resp = next.run(req).await;
    if resp.status().is_redirection() {
        let signed = resp
            .headers()
            .get(header::LOCATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|l| sign_location(&key, l, now()));
        if let Some(v) = signed.and_then(|s| HeaderValue::from_str(&s).ok()) {
            resp.headers_mut().insert(header::LOCATION, v);
        }
    }
    resp
}

/// `?return_to=/vuuut/…` on a form's action: the app's handler runs as
/// usual (its checks, emails, moves), and its answer comes back to the page
/// the form was on, with the outcome. This is how a Tool's page edits what
/// an app filed in it without sending anyone to the app. Only POSTs, only
/// admin paths, and only `ok` / `error` are carried over (then signed by
/// [`guard`], which runs outside this).
pub(crate) async fn return_to(req: Request, next: Next) -> Response {
    let target = (req.method() == axum::http::Method::POST)
        .then(|| req.uri().query().map(str::to_string))
        .flatten()
        .and_then(|q| form_urlencoded::parse(q.as_bytes()).find(|(k, _)| k == "return_to").map(|(_, v)| v.into_owned()))
        .filter(|t| {
            t.starts_with("/vuuut/")
                && !t.contains("//")
                && !t.contains('\\')
                && t.len() < 400
                && !t.chars().any(|c| c.is_control())
        });
    let mut res = next.run(req).await;
    let Some(target) = target else { return res };
    if !res.status().is_redirection() {
        return res;
    }
    let Some(loc) = res.headers().get(header::LOCATION).and_then(|v| v.to_str().ok()).map(str::to_string) else {
        return res;
    };
    let query = loc.split_once('?').map(|(_, q)| q.split('#').next().unwrap_or("")).unwrap_or("");
    let mut keep = form_urlencoded::Serializer::new(String::new());
    let mut any = false;
    for (k, v) in form_urlencoded::parse(query.as_bytes()) {
        if k == "ok" || k == "error" {
            keep.append_pair(&k, &v);
            any = true;
        }
    }
    let (path, frag) = match target.split_once('#') {
        Some((p, f)) => (p.to_string(), format!("#{f}")),
        None => (target.clone(), String::new()),
    };
    let new = if any {
        format!("{path}{}{}{frag}", if path.contains('?') { '&' } else { '?' }, keep.finish())
    } else {
        format!("{path}{frag}")
    };
    if let Ok(v) = HeaderValue::from_str(&new) {
        res.headers_mut().insert(header::LOCATION, v);
    }
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &str = "0123456789abcdef0123456789abcdef";

    fn query_of(location: &str) -> &str {
        location.split_once('?').map(|(_, q)| q).unwrap_or("")
    }

    #[test]
    fn a_signed_message_is_kept() {
        let loc = sign_location(KEY, "/vuuut/themes/?ok=Theme+%27atrium%27+is+now+active.", 1_000).unwrap();
        assert!(loc.starts_with("/vuuut/themes/?ok=Theme+%27atrium%27+is+now+active.&fs=1000."), "{loc}");
        assert_eq!(checked_query(KEY, query_of(&loc), 1_030), None);
    }

    #[test]
    fn an_edited_invented_or_old_message_is_dropped() {
        let loc = sign_location(KEY, "/vuuut/themes/?tab=installed&ok=Saved.", 1_000).unwrap();
        // edited
        let edited = query_of(&loc).replace("Saved.", "Your+site+was+hacked");
        assert_eq!(checked_query(KEY, &edited, 1_001).as_deref(), Some("tab=installed"));
        // invented, no signature at all
        assert_eq!(checked_query(KEY, "ok=Hello", 1_001).as_deref(), Some(""));
        assert_eq!(checked_query(KEY, "error=Your+password+expired&x=1", 1_001).as_deref(), Some("x=1"));
        // ok swapped for error under the same signature
        let swapped = query_of(&loc).replace("ok=", "error=");
        assert!(checked_query(KEY, &swapped, 1_001).is_some());
        // too old, and from the future
        assert!(checked_query(KEY, query_of(&loc), 1_000 + MAX_AGE_SECS + 1).is_some());
        assert!(checked_query(KEY, query_of(&loc), 1_000 - 60).is_some());
        // another site's key
        assert!(checked_query("another-key", query_of(&loc), 1_001).is_some());
    }

    #[test]
    fn addresses_without_a_message_are_left_alone() {
        assert_eq!(sign_location(KEY, "/vuuut/themes/", 1), None);
        assert_eq!(sign_location(KEY, "/vuuut/posts/?tab=drafts", 1), None);
        assert_eq!(checked_query(KEY, "tab=web&range=30", 1), None);
    }

    #[test]
    fn a_fragment_and_an_old_signature_are_handled() {
        let loc = sign_location(KEY, "/vuuut/settings/?ok=Saved.&fs=1.bogus#billing", 5).unwrap();
        assert!(loc.ends_with("#billing") && loc.matches("fs=").count() == 1, "{loc}");
        let q = query_of(loc.split('#').next().unwrap());
        assert_eq!(checked_query(KEY, q, 6), None);
    }
}
