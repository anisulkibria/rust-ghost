//! Safe SVG: every SVG the site stores is rebuilt from an allowlist first.
//!
//! An SVG is a document, not a picture. It can carry `<script>`, `on…`
//! handlers, `javascript:` links, `<foreignObject>` full of HTML, and
//! references that make the browser fetch other files. As an `<img>` none of
//! that runs, and the file routes serve SVG with `Content-Security-Policy:
//! sandbox` — but a file outlives those routes: it is published to object
//! storage that sends no such header, copied into backups and exports, and
//! sometimes pasted inline by a theme. So the dangerous parts are removed from
//! the file itself, once, when it arrives.
//!
//! **Rebuilt, not filtered.** The document is parsed and written out again
//! from scratch: only allowlisted elements and attributes are copied, every
//! value is re-escaped, and anything not understood is dropped — a new
//! attack has to get past a list of what is allowed, not a list of what is
//! known to be bad.
//!
//! **What is refused outright** rather than cleaned: a file that is not
//! UTF-8 text, whose root is not `<svg>`, that is not well-formed XML, that
//! nests absurdly deep, or that declares entities (a `<!DOCTYPE` with an
//! internal subset — the "billion laughs" family). A plain `<!DOCTYPE svg
//! PUBLIC …>`, as older editors export, is fine and simply dropped.

use quick_xml::events::{BytesStart, Event};
use quick_xml::name::QName;
use quick_xml::{Reader, XmlVersion};

const SVG_NS: &str = "http://www.w3.org/2000/svg";
const XLINK_NS: &str = "http://www.w3.org/1999/xlink";

/// Deeper than any drawing an editor exports; deep enough to stop a file
/// built to exhaust whoever walks it.
pub const MAX_DEPTH: usize = 200;

/// Elements copied. Case matters in SVG (`linearGradient`), and so here.
/// Not here, and so dropped with everything inside them: `script`,
/// `foreignObject`, `iframe`, `embed`, `object`, `metadata`, editor-private
/// elements (`sodipodi:*`, `inkscape:*`) and anything not yet invented.
const ELEMENTS: &[&str] = &[
    "svg",
    "g",
    "defs",
    "symbol",
    "use",
    "title",
    "desc",
    "switch",
    "view",
    "path",
    "rect",
    "circle",
    "ellipse",
    "line",
    "polyline",
    "polygon",
    "text",
    "tspan",
    "textPath",
    "linearGradient",
    "radialGradient",
    "stop",
    "pattern",
    "clipPath",
    "mask",
    "marker",
    "image",
    "a",
    "style",
    "filter",
    "feBlend",
    "feColorMatrix",
    "feComponentTransfer",
    "feComposite",
    "feConvolveMatrix",
    "feDiffuseLighting",
    "feDisplacementMap",
    "feDistantLight",
    "feDropShadow",
    "feFlood",
    "feFuncA",
    "feFuncB",
    "feFuncG",
    "feFuncR",
    "feGaussianBlur",
    "feImage",
    "feMerge",
    "feMergeNode",
    "feMorphology",
    "feOffset",
    "fePointLight",
    "feSpecularLighting",
    "feSpotLight",
    "feTile",
    "feTurbulence",
    "animate",
    "animateMotion",
    "animateTransform",
    "set",
    "mpath",
];

/// Why a file was refused, in words for the person who uploaded it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    NotText,
    NotSvg,
    Entities,
    Malformed,
    TooDeep,
}

impl Refusal {
    pub fn message(self) -> &'static str {
        match self {
            Refusal::NotText => {
                "This SVG is not plain text (a compressed .svgz is not accepted). Export it again as a plain SVG."
            }
            Refusal::NotSvg => "This file does not contain an SVG drawing.",
            Refusal::Entities => {
                "This SVG declares its own entities, which are not accepted. Export it again without a DOCTYPE."
            }
            Refusal::Malformed => "This SVG is damaged and could not be read. Export it again and try once more.",
            Refusal::TooDeep => "This SVG nests its elements too deeply to be accepted.",
        }
    }
}

/// A cleaned file, and how many elements and attributes were taken out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cleaned {
    pub bytes: Vec<u8>,
    pub removed: usize,
}

fn esc_text(s: &str, out: &mut String) {
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            c => out.push(c),
        }
    }
}

fn esc_attr(s: &str, out: &mut String) {
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            // Kept literally they would be normalised to spaces on the way
            // back in; as references they survive.
            '\n' => out.push_str("&#10;"),
            '\r' => out.push_str("&#13;"),
            '\t' => out.push_str("&#9;"),
            c => out.push(c),
        }
    }
}

/// The value as a browser's URL parser might read it: lower case, with the
/// whitespace, control characters and CSS escapes that hide `javascript:`
/// from a naive check taken out.
fn squash(v: &str) -> String {
    v.chars()
        .filter(|c| !c.is_whitespace() && !c.is_control() && *c != '\\' && *c != '\u{feff}')
        .flat_map(char::to_lowercase)
        .collect()
}

/// Schemes that run code or smuggle a document, anywhere in a value.
fn has_active_scheme(v: &str) -> bool {
    let s = squash(v);
    ["javascript:", "vbscript:", "livescript:", "data:text", "data:application", "data:image/svg"]
        .iter()
        .any(|bad| s.contains(bad))
}

/// CSS that may stay: no imports, no legacy script hooks, and every `url()`
/// pointing inside this file (`url(#gradient)`), so a stylesheet cannot make
/// a visitor's browser fetch anything.
pub fn css_is_safe(css: &str) -> bool {
    let s = squash(css);
    if ["@import", "expression(", "behavior:", "-moz-binding", "javascript:", "vbscript:", "</style"]
        .iter()
        .any(|bad| s.contains(bad))
    {
        return false;
    }
    let mut rest = s.as_str();
    while let Some(at) = rest.find("url(") {
        let after = rest[at + 4..].trim_start_matches(['"', '\'']);
        if !after.starts_with('#') {
            return false;
        }
        rest = &rest[at + 4..];
    }
    // `image-set()` and `src()` take bare strings as URLs.
    !s.contains("image-set(") && !s.contains("src(")
}

/// Where an `href` may point, by element: a link may leave the drawing; a
/// picture may only be embedded bitmap data; everything else (`use`,
/// gradients, `textPath`…) may only point inside the file.
fn href_ok(element: &str, value: &str) -> bool {
    let v = value.trim();
    if v.starts_with('#') {
        return !has_active_scheme(v);
    }
    let s = squash(v);
    match element {
        "a" => {
            (s.starts_with("https://")
                || s.starts_with("http://")
                || s.starts_with("mailto:")
                || (s.starts_with('/') && !s.starts_with("//")))
                && !has_active_scheme(v)
        }
        "image" => [
            "data:image/png;",
            "data:image/jpeg;",
            "data:image/jpg;",
            "data:image/gif;",
            "data:image/webp;",
            "data:image/avif;",
        ]
        .iter()
        .any(|ok| s.starts_with(ok)),
        _ => false,
    }
}

/// One attribute, cleaned — or `None` to drop it.
fn clean_attr(element: &str, name: &str, value: &str) -> Option<String> {
    let lower = name.to_ascii_lowercase();
    if lower.starts_with("on") || lower == "xmlns" || lower.starts_with("xmlns:") {
        // Namespaces are written fresh on the root; handlers never are.
        return None;
    }
    if let Some((prefix, local)) = name.split_once(':') {
        match prefix {
            "xlink" if local == "href" || local == "title" => {}
            "xml" if local == "space" || local == "lang" => {}
            _ => return None,
        }
    }
    if lower == "href" || lower == "xlink:href" {
        return href_ok(element, value).then(|| value.trim().to_string());
    }
    // An animation that rewrites a link or adds a handler is the classic way
    // past a filter that only checks attributes as written.
    if lower == "attributename" {
        let target = squash(value);
        if target.contains("href") || target.starts_with("on") || target.starts_with("xlink:") {
            return None;
        }
    }
    if has_active_scheme(value) {
        return None;
    }
    if (lower == "style" || value.contains("url(") || value.contains("URL(")) && !css_is_safe(value) {
        return None;
    }
    Some(value.to_string())
}

/// The element name to write, or `None` when it is not allowed. `svg:rect`
/// is `rect`; any other prefix belongs to some editor and is dropped.
fn allowed_name(qname: &str) -> Option<&'static str> {
    let local = match qname.split_once(':') {
        Some(("svg", local)) => local,
        Some(_) => return None,
        None => qname,
    };
    ELEMENTS.iter().copied().find(|e| *e == local)
}

fn write_open(
    e: &BytesStart<'_>,
    name: &str,
    root: bool,
    out: &mut String,
    removed: &mut usize,
) -> Result<(), Refusal> {
    out.push('<');
    out.push_str(name);
    if root {
        out.push_str(&format!(r#" xmlns="{SVG_NS}" xmlns:xlink="{XLINK_NS}""#));
    }
    for attr in e.attributes() {
        let attr = attr.map_err(|_| Refusal::Malformed)?;
        let key: &str = attr.key.as_ref();
        let value = match attr.normalized_value(XmlVersion::Implicit1_0) {
            Ok(v) => v,
            // An entity nobody declared, inside a value.
            Err(_) => return Err(Refusal::Entities),
        };
        let is_ns = key == "xmlns" || key.starts_with("xmlns:");
        match clean_attr(name, key, &value) {
            Some(v) => {
                out.push(' ');
                out.push_str(key);
                out.push_str("=\"");
                esc_attr(&v, out);
                out.push('"');
            }
            None if is_ns => {}
            None => *removed += 1,
        }
    }
    Ok(())
}

/// Clean one SVG, or refuse it.
pub fn sanitize(bytes: &[u8]) -> Result<Cleaned, Refusal> {
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let text = std::str::from_utf8(bytes).map_err(|_| Refusal::NotText)?;
    let mut reader = Reader::from_str(text);
    reader.config_mut().check_end_names = true;

    let mut out = String::with_capacity(text.len());
    let mut stack: Vec<&'static str> = Vec::new();
    let mut removed = 0usize;
    let mut seen_root = false;
    let mut in_style = false;
    let mut style = String::new();

    loop {
        let event = reader.read_event().map_err(|_| Refusal::Malformed)?;
        match event {
            Event::Start(ref e) | Event::Empty(ref e) => {
                let empty = matches!(event, Event::Empty(_));
                let qname: &str = e.name().0;
                if !seen_root {
                    if allowed_name(qname) != Some("svg") {
                        return Err(Refusal::NotSvg);
                    }
                    seen_root = true;
                } else if stack.is_empty() {
                    // Something after the drawing closed: not part of it.
                    break;
                }
                if in_style {
                    // Markup inside <style> is not CSS.
                    return Err(Refusal::Malformed);
                }
                let Some(name) = allowed_name(qname) else {
                    removed += 1;
                    if !empty {
                        let end = qname.to_string();
                        reader.read_to_end(QName(&end)).map_err(|_| Refusal::Malformed)?;
                    }
                    continue;
                };
                if stack.len() >= MAX_DEPTH {
                    return Err(Refusal::TooDeep);
                }
                let mut tag = String::new();
                write_open(e, name, stack.is_empty(), &mut tag, &mut removed)?;
                if empty {
                    tag.push_str("/>");
                    out.push_str(&tag);
                    if stack.is_empty() {
                        break;
                    }
                } else {
                    tag.push('>');
                    out.push_str(&tag);
                    stack.push(name);
                    if name == "style" {
                        in_style = true;
                        style.clear();
                    }
                }
            }
            Event::End(_) => {
                let Some(name) = stack.pop() else { return Err(Refusal::Malformed) };
                if name == "style" {
                    in_style = false;
                    if css_is_safe(&style) {
                        esc_text(&style, &mut out);
                    } else {
                        removed += 1;
                    }
                }
                out.push_str("</");
                out.push_str(name);
                out.push('>');
                if stack.is_empty() {
                    break;
                }
            }
            Event::Text(t) => {
                if stack.is_empty() {
                    continue;
                }
                let content = t.xml_content(XmlVersion::Implicit1_0);
                if in_style {
                    style.push_str(&content);
                } else {
                    esc_text(&content, &mut out);
                }
            }
            Event::CData(c) => {
                if stack.is_empty() {
                    continue;
                }
                let content = c.xml_content(XmlVersion::Implicit1_0);
                if in_style {
                    style.push_str(&content);
                } else {
                    esc_text(&content, &mut out);
                }
            }
            Event::GeneralRef(r) => {
                let resolved = if r.is_char_ref() {
                    r.resolve_char_ref().ok().flatten()
                } else {
                    match &*r {
                        "lt" => Some('<'),
                        "gt" => Some('>'),
                        "amp" => Some('&'),
                        "quot" => Some('"'),
                        "apos" => Some('\''),
                        _ => return Err(Refusal::Entities),
                    }
                };
                let Some(c) = resolved else { return Err(Refusal::Malformed) };
                if stack.is_empty() {
                    continue;
                }
                if in_style {
                    style.push(c);
                } else {
                    esc_text(c.encode_utf8(&mut [0u8; 4]), &mut out);
                }
            }
            Event::DocType(d) => {
                if d.contains('[') {
                    return Err(Refusal::Entities);
                }
            }
            Event::Comment(_) | Event::PI(_) | Event::Decl(_) => {}
            Event::Eof => {
                if !seen_root {
                    return Err(Refusal::NotSvg);
                }
                if !stack.is_empty() {
                    return Err(Refusal::Malformed);
                }
                break;
            }
        }
    }
    Ok(Cleaned { bytes: out.into_bytes(), removed })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clean(s: &str) -> String {
        String::from_utf8(sanitize(s.as_bytes()).expect("accepted").bytes).unwrap()
    }

    #[test]
    fn an_ordinary_drawing_survives_intact() {
        let s = clean(
            r##"<?xml version="1.0"?><!-- logo --><svg viewBox="0 0 10 10" width="10"><defs><linearGradient id="g"><stop offset="0" stop-color="#f00"/></linearGradient></defs><rect width="10" height="10" fill="url(#g)"/><text x="1" y="9">A &amp; B</text></svg>"##,
        );
        assert!(s.starts_with(r#"<svg xmlns="http://www.w3.org/2000/svg""#), "{s}");
        assert!(s.contains(r##"fill="url(#g)""##));
        assert!(s.contains("<linearGradient id=\"g\">"), "case kept: {s}");
        assert!(s.contains("A &amp; B"));
        assert!(!s.contains("<!--") && !s.contains("<?xml"));
    }

    #[test]
    fn scripts_handlers_and_foreign_objects_are_removed() {
        let out = sanitize(br#"<svg onload="alert(1)"><script>alert(2)</script><foreignObject><iframe src="x"/></foreignObject><g ONCLICK="x()"><circle r="2"/></g></svg>"#).unwrap();
        let s = String::from_utf8(out.bytes).unwrap();
        for bad in ["onload", "script", "alert", "foreignObject", "iframe", "ONCLICK"] {
            assert!(!s.contains(bad), "{bad} left in {s}");
        }
        assert!(s.contains("<circle r=\"2\"/>"));
        assert!(out.removed >= 4);
    }

    #[test]
    fn links_may_not_run_code_however_they_are_spelled() {
        for href in [
            "javascript:alert(1)",
            " JaVa\tScRiPt:alert(1)",
            "&#106;avascript:alert(1)",
            "data:text/html,<script>",
            "data:image/svg+xml;base64,AAAA",
            "vbscript:x",
        ] {
            let s = clean(&format!(r#"<svg><a href="{href}"><rect width="1" height="1"/></a></svg>"#));
            assert!(!s.contains("href"), "{href} survived: {s}");
        }
        let s = clean(r#"<svg><a href="https://example.com/"><rect width="1" height="1"/></a></svg>"#);
        assert!(s.contains(r#"href="https://example.com/""#));
    }

    #[test]
    fn nothing_is_fetched_from_elsewhere() {
        let s = clean(
            r##"<svg><use href="https://evil.test/x.svg#a"/><use xlink:href="other.svg#b"/><use href="#ok"/><image href="https://tracker.test/p.gif"/><image href="data:image/png;base64,iVBOR"/></svg>"##,
        );
        assert!(!s.contains("evil.test") && !s.contains("other.svg") && !s.contains("tracker.test"), "{s}");
        assert!(s.contains(r##"href="#ok""##) && s.contains("data:image/png;base64,iVBOR"));
        let s = clean(
            r##"<svg><rect style="fill:url(https://t.test/a)" width="1"/><style>@import url(https://t.test/a.css); rect{fill:red}</style><style>.a > .b{fill:url(#g)}</style></svg>"##,
        );
        assert!(!s.contains("t.test"), "{s}");
        assert!(s.contains(".a &gt; .b{fill:url(#g)}"), "safe CSS kept: {s}");
    }

    #[test]
    fn an_animation_cannot_rewrite_a_link() {
        let s = clean(
            r##"<svg><a href="#x"><animate attributeName="href" values="javascript:alert(1)"/><set attributeName="onmouseover" to="alert(1)"/><text>t</text></a></svg>"##,
        );
        assert!(!s.contains("javascript") && !s.contains("onmouseover") && !s.contains("attributeName"), "{s}");
    }

    #[test]
    fn editor_extras_are_dropped_but_the_drawing_is_kept() {
        let s = clean(
            r#"<svg xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape" inkscape:version="1.3"><sodipodi:namedview/><metadata><rdf:RDF/></metadata><svg:path d="M0 0h1"/></svg>"#,
        );
        assert!(!s.contains("inkscape") && !s.contains("sodipodi") && !s.contains("metadata"), "{s}");
        assert!(s.contains(r#"<path d="M0 0h1"/>"#));
    }

    #[test]
    fn entity_tricks_and_non_drawings_are_refused() {
        let bomb = r#"<?xml version="1.0"?><!DOCTYPE svg [<!ENTITY a "aaaa"><!ENTITY b "&a;&a;">]><svg><text>&b;</text></svg>"#;
        assert_eq!(sanitize(bomb.as_bytes()), Err(Refusal::Entities));
        assert_eq!(sanitize(br#"<svg><text>&nope;</text></svg>"#), Err(Refusal::Entities));
        assert_eq!(sanitize(b"<html><body>hi</body></html>"), Err(Refusal::NotSvg));
        assert_eq!(sanitize(b"\x1f\x8b\x08\x00binary"), Err(Refusal::NotText));
        assert_eq!(sanitize(b"<svg><g></svg>"), Err(Refusal::Malformed));
        assert_eq!(sanitize(b""), Err(Refusal::NotSvg));
        let deep = format!("<svg>{}{}</svg>", "<g>".repeat(MAX_DEPTH + 5), "</g>".repeat(MAX_DEPTH + 5));
        assert_eq!(sanitize(deep.as_bytes()), Err(Refusal::TooDeep));
    }

    #[test]
    fn a_public_doctype_from_an_old_editor_is_accepted() {
        let s = clean(
            r#"<?xml version="1.0" encoding="UTF-8"?><!DOCTYPE svg PUBLIC "-//W3C//DTD SVG 1.1//EN" "http://www.w3.org/Graphics/SVG/1.1/DTD/svg11.dtd"><svg version="1.1"><rect width="1" height="1"/></svg>"#,
        );
        assert!(!s.contains("DOCTYPE") && s.contains("<rect"));
    }

    #[test]
    fn cleaning_twice_changes_nothing_more() {
        let once = clean(
            r##"<svg onload="x"><script>y</script><text x="1">a &lt; b</text><style>.a{fill:url(#g)}</style></svg>"##,
        );
        let twice = clean(&once);
        assert_eq!(once, twice);
        assert_eq!(sanitize(once.as_bytes()).unwrap().removed, 0);
    }
}
