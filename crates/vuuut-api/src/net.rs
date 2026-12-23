//! Addresses: which ones are ours to protect, and fetching a URL somebody
//! else chose without being walked into them.
//!
//! [`crate::mentions::fetchable`] judges a URL as written, so it refuses
//! `http://127.0.0.1/` and has nothing to say about
//! `http://innocent.example/` whose DNS record *is* 127.0.0.1. The name is
//! only turned into an address when the connection is made, so that is where
//! the second half of the check has to be: [`PublicOnly`] is the resolver a
//! guarded client uses, and it hands back public addresses or nothing. It
//! runs for every connection, redirects included, so there is no gap between
//! the check and the use for a second DNS answer to slip into.
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, LazyLock};
use vuuut_core::firewall::Pattern;

/// Whether `ip` is on the public internet, rather than this machine, its
/// network, or a range reserved for something else.
pub fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let [a, b, c, _] = v4.octets();
            !(v4.is_private()
                || v4.is_loopback()
                || v4.is_link_local()
                || v4.is_broadcast()
                || v4.is_documentation()
                || a == 0
                || a >= 224
                // carrier-grade NAT, which cloud networks hand out and some
                // metadata services answer on
                || (a == 100 && (64..128).contains(&b))
                || (a == 192 && b == 0 && c == 0)
                || (a == 198 && (b == 18 || b == 19)))
        }
        IpAddr::V6(v6) => {
            let s = v6.segments();
            // An IPv4 address in an IPv6 coat reaches the IPv4 address:
            // mapped, NAT64 (64:ff9b::/96) and 6to4 (2002::/16).
            if let Some(v4) = v6.to_ipv4_mapped() {
                return is_public(IpAddr::V4(v4));
            }
            if s[..6] == [0x64, 0xff9b, 0, 0, 0, 0] {
                return is_public(embedded_v4(s[6], s[7]));
            }
            if s[0] == 0x2002 {
                return is_public(embedded_v4(s[1], s[2]));
            }
            !(v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || s[0] == 0
                || (s[0] & 0xfe00) == 0xfc00
                || (s[0] & 0xffc0) == 0xfe80
                || (s[0] & 0xffc0) == 0xfec0
                || (s[0] == 0x64 && s[1] == 0xff9b)
                || (s[0] == 0x2001 && s[1] == 0x0db8))
        }
    }
}

fn embedded_v4(hi: u16, lo: u16) -> IpAddr {
    let ([a, b], [c, d]) = (hi.to_be_bytes(), lo.to_be_bytes());
    IpAddr::V4(std::net::Ipv4Addr::new(a, b, c, d))
}

/// Whether a connection from `ip` can only have come from this machine or
/// its private network, which is where a reverse proxy sits.
pub fn is_local(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => v4.is_loopback() || v4.is_private() || v4.is_link_local() || v4.is_unspecified(),
        IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
            Some(v4) => is_local(IpAddr::V4(v4)),
            None => v6.is_loopback() || v6.is_unspecified() || v6.is_unique_local() || v6.is_unicast_link_local(),
        },
    }
}

/// The DNS resolver of a client that fetches what a stranger names.
#[derive(Debug, Clone, Copy)]
pub struct PublicOnly;

impl reqwest::dns::Resolve for PublicOnly {
    fn resolve(&self, name: reqwest::dns::Name) -> reqwest::dns::Resolving {
        let host = name.as_str().to_string();
        Box::pin(async move {
            let found: Vec<SocketAddr> = tokio::net::lookup_host((host.as_str(), 0)).await?.collect();
            // One private address among public ones is refused as a whole:
            // choosing the public ones would let the next answer decide.
            if found.is_empty() || found.iter().any(|a| !is_public(a.ip())) {
                return Err(format!("{host} {NOT_PUBLIC}").into());
            }
            Ok(Box::new(found.into_iter()) as reqwest::dns::Addrs)
        })
    }
}

/// A client for URLs somebody else chose. It never connects to this server's
/// own network, however the address is spelled or wherever it redirects to.
///
/// The caller still runs the first URL through [`crate::mentions::fetchable`]:
/// an address written as a literal never reaches a resolver. The redirects
/// are checked here.
pub fn guarded(redirects: usize) -> reqwest::ClientBuilder {
    let builder = reqwest::Client::builder()
        .dns_resolver(Arc::new(PublicOnly))
        // A proxy from the environment would do its own lookup.
        .no_proxy();
    match redirects {
        0 => builder.redirect(reqwest::redirect::Policy::none()),
        n => builder.redirect(crate::mentions::guarded_redirect(n)),
    }
}

/// Why a request to an address on this server's own network was not sent.
pub const PRIVATE_ADDRESS: &str = "That address is on this server's own network. If the site needs to reach it, \
     turn off \u{201c}Refuse to fetch private addresses\u{201d} in Settings \u{2192} Security.";

/// A client for an address set in the admin that may be on the server's own
/// network when the site's owner has said so: webhooks and Slack messages.
/// `url` is refused before anything is sent when it is and they have not.
///
/// The caller sets the timeout, and words a failure with [`reason`].
/// Redirects are followed under the same rule.
pub fn chosen(state: &crate::AppState, url: &str) -> Result<reqwest::ClientBuilder, &'static str> {
    if !crate::security_settings::private_fetch_blocked(state) {
        return Ok(reqwest::Client::builder());
    }
    match crate::mentions::fetchable(url) {
        Some(_) => Ok(guarded(5)),
        None => Err(PRIVATE_ADDRESS),
    }
}

/// What went wrong with a request, saying so when it was [`PublicOnly`] that
/// refused: reqwest's own message stops at "error sending request".
pub fn reason(error: &reqwest::Error) -> String {
    let mut cause = std::error::Error::source(error);
    while let Some(e) = cause {
        let text = e.to_string();
        if text.ends_with(NOT_PUBLIC) {
            return "Refused: a private address (see Security settings)".into();
        }
        cause = e.source();
    }
    error.to_string()
}

const NOT_PUBLIC: &str = "is not on the public internet";

/// Read a response body, giving up past `max` bytes. The length a server
/// declares is its own claim, so what arrives is what is counted.
pub async fn read_capped(mut response: reqwest::Response, max: usize) -> Option<Vec<u8>> {
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.ok()? {
        if body.len() + chunk.len() > max {
            return None;
        }
        body.extend_from_slice(&chunk);
    }
    Some(body)
}

/// Cloudflare's published edge ranges (<https://www.cloudflare.com/ips/>),
/// for `"trustedProxies": ["cloudflare"]`.
const CLOUDFLARE: &[&str] = &[
    "173.245.48.0/20",
    "103.21.244.0/22",
    "103.22.200.0/22",
    "103.31.4.0/22",
    "141.101.64.0/18",
    "108.162.192.0/18",
    "190.93.240.0/20",
    "188.114.96.0/20",
    "197.234.240.0/22",
    "198.41.128.0/17",
    "162.158.0.0/15",
    "104.16.0.0/13",
    "104.24.0.0/14",
    "172.64.0.0/13",
    "131.0.72.0/22",
    "2400:cb00::/32",
    "2606:4700::/32",
    "2803:f800::/32",
    "2405:b500::/32",
    "2405:8100::/32",
    "2a06:98c0::/29",
    "2c0f:f248::/32",
];

static CLOUDFLARE_RANGES: LazyLock<Vec<Pattern>> =
    LazyLock::new(|| CLOUDFLARE.iter().filter_map(|r| Pattern::parse(r)).collect());

/// Whether `ip` is a proxy whose word about the visitor's address counts:
/// this machine and its private network, or one named in the config's
/// `server.trustedProxies`.
pub fn is_trusted_proxy(ip: IpAddr, configured: &[String]) -> bool {
    is_local(ip)
        || configured.iter().any(|entry| {
            if entry.trim().eq_ignore_ascii_case("cloudflare") {
                CLOUDFLARE_RANGES.iter().any(|p| p.matches(ip))
            } else {
                Pattern::parse(entry).is_some_and(|p| p.matches(ip))
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(s: &str) -> IpAddr {
        s.parse().unwrap()
    }

    #[test]
    fn only_addresses_on_the_public_internet_are_public() {
        for private in [
            "127.0.0.1",
            "10.1.2.3",
            "172.16.0.1",
            "192.168.1.1",
            "169.254.169.254",
            "100.100.100.200",
            "0.0.0.0",
            "0.1.2.3",
            "224.0.0.1",
            "255.255.255.255",
            "198.18.0.1",
            "::1",
            "::",
            "fc00::1",
            "fe80::1",
            "fec0::1",
            "::ffff:127.0.0.1",
            "::ffff:169.254.169.254",
            "64:ff9b::7f00:1",
            "2002:7f00:1::",
            "2001:db8::1",
            "::7f00:1",
        ] {
            assert!(!is_public(ip(private)), "{private}");
        }
        for public in
            ["1.1.1.1", "203.0.114.7", "100.63.0.1", "2606:4700:4700::1111", "::ffff:8.8.8.8", "64:ff9b::808:808"]
        {
            assert!(is_public(ip(public)), "{public}");
        }
    }

    #[test]
    fn a_public_proxy_counts_only_when_it_is_named() {
        let cf = vec!["cloudflare".to_string()];
        assert!(is_trusted_proxy(ip("127.0.0.1"), &[]));
        assert!(!is_trusted_proxy(ip("104.16.1.1"), &[]));
        assert!(is_trusted_proxy(ip("104.16.1.1"), &cf) && is_trusted_proxy(ip("2606:4700::1"), &cf));
        assert!(!is_trusted_proxy(ip("8.8.8.8"), &cf));
        assert!(is_trusted_proxy(ip("203.0.114.9"), &["203.0.114.0/24".into()]));
        assert_eq!(CLOUDFLARE_RANGES.len(), CLOUDFLARE.len(), "every range parses");
    }

    /// The hole this module closes: a public-looking name whose record is a
    /// private address. `localhost` is the one such name every machine has.
    #[tokio::test]
    async fn a_name_that_resolves_inside_is_never_connected_to() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let client = guarded(0).timeout(std::time::Duration::from_secs(5)).build().unwrap();
        assert!(client.get(format!("http://localhost:{port}/")).send().await.is_err());
        let connected = tokio::time::timeout(std::time::Duration::from_millis(200), listener.accept()).await;
        assert!(connected.is_err(), "no connection may reach the listener");
    }
}
