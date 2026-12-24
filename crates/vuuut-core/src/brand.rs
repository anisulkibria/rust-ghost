//! Vuuut's own mark, for the places that have no picture of the site's to show.

use std::sync::LazyLock;

/// The default favicon: the italic `v` and north-east arrow on the tile that
/// stands beside the site name in the admin rail.
///
/// The letter is a path rather than `<text>`, because a favicon is drawn with
/// whatever fonts the visitor has and the rail's Georgia is missing on Linux
/// and Android.
pub const FAVICON_SVG: &str = concat!(
    r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32">"##,
    r##"<path fill="#984059" d="M10 0h12a10 10 0 0 1 10 10v12a10 10 0 0 1-10 10H3a3 3 0 0 1-3-3V10A10 10 0 0 1 10 0z"/>"##,
    r##"<path fill="#fff" d="M6.3 14.5 6.6 13.2C8 12.5 9.4 12 10.7 12c1.7 0 2.4 1.1 2 2.9l-1.3 5.3c-.5 2.2.1 3.3 1.6 3.3 "##,
    r##"2.5 0 4.6-2.9 4.6-6.2 0-1.8-1.5-2.2-1.5-3.7 0-1.1.8-1.8 1.9-1.8 1.5 0 2.3 1.2 2.3 3.1 0 6.1-3.8 11.1-8.5 11.1"##,
    r##"-3.2 0-4.7-2-4-5l1.3-5.3c.3-1.2 0-1.7-.8-1.7-.6 0-1.3.2-2 .5z"/>"##,
    r##"<path fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" "##,
    r##"d="M21.6 10.4 26 6m-4.2 0H26v4.2"/></svg>"##,
);

/// [`FAVICON_SVG`] as a `data:` address, safe inside a double-quoted attribute.
pub fn favicon_data_uri() -> &'static str {
    static URI: LazyLock<String> = LazyLock::new(|| {
        let svg = FAVICON_SVG.replace('"', "'").replace('#', "%23").replace('<', "%3C").replace('>', "%3E");
        format!("data:image/svg+xml,{svg}")
    });
    &URI
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_favicon_address_survives_an_attribute() {
        let uri = favicon_data_uri();
        assert!(uri.starts_with("data:image/svg+xml,%3Csvg "), "{uri}");
        // A raw `#` would end the address at the first colour.
        assert!(!uri.contains(['"', '<', '>', '#']), "{uri}");
    }
}
