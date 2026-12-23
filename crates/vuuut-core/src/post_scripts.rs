//! What in a post's HTML a browser would run.
//!
//! The site and its admin share an address, so a script in a post can do
//! whatever the staff member reading it may do. Contributors and Authors
//! write posts but may not run the site, so what they save is checked here
//! (`vuuut_api::permissions::post_scripts`) for script an Editor has not put
//! there already.
//!
//! The HTML is read by html5ever's tree builder, the algorithm browsers use,
//! rather than by looking for `<script`: markup that is text to one reader
//! and a tag to another (`<svg><style><!--</style>…`) is how such checks are
//! walked around, and here there is only the one reading.
//!
//! Embeds go on working: iframes are left alone, being pages of their own,
//! and the scripts the embed card brings are known by address.
use html5ever::tendril::{StrTendril, TendrilSink};
use html5ever::tree_builder::{ElementFlags, NodeOrText, QuirksMode, TreeSink};
use html5ever::{Attribute, ExpandedName, QualName};
use serde_json::Value;
use std::borrow::Cow;
use std::cell::RefCell;
use std::rc::Rc;

/// The scripts oEmbed providers put in the HTML they return.
const EMBED_SCRIPTS: &[&str] = &[
    "platform.twitter.com/widgets.js",
    "platform.x.com/widgets.js",
    "www.instagram.com/embed.js",
    "www.tiktok.com/embed.js",
    "embed.bsky.app/static/embed.js",
    "www.threads.net/embed.js",
    "www.threads.com/embed.js",
    "embed.reddit.com/widgets.js",
    "embed.redditmedia.com/widgets/platform.js",
    "assets.pinterest.com/js/pinit.js",
    "embedr.flickr.com/assets/client-code.js",
    "s.imgur.com/min/embed.js",
    "cpwebassets.codepen.io/assets/embed/ei.js",
    "static.codepen.io/assets/embed/ei.js",
];

/// The comment that opens and closes a part of a post only some readers get.
const GATE: &str = "<!--kg-gated-block:";
const GATE_END: &str = "<!--kg-gated-block:end-->";

/// Everything in `html` that would run, as short descriptions that are equal
/// when the script is the same. Empty for ordinary content.
pub fn find(html: &str) -> Vec<String> {
    let mut found = scan(html);
    // Parts for some readers only are cut out for the rest, so what those get
    // is another page and is read as one too.
    if html.contains(GATE) {
        let (outside, inside) = gated(html);
        found.extend(scan(&outside));
        found.extend(inside.iter().flat_map(|part| scan(part)));
    }
    found
}

/// The page without its gated parts, and each part by itself.
fn gated(html: &str) -> (String, Vec<&str>) {
    let (mut outside, mut inside, mut rest) = (String::new(), Vec::new(), html);
    while let Some(start) = rest.find(GATE) {
        let after = &rest[start..];
        let Some(open) = after.find("-->").map(|i| i + 3) else { break };
        let Some(end) = after[open..].find(GATE_END) else { break };
        outside.push_str(&rest[..start]);
        inside.push(&after[open..open + end]);
        rest = &after[open + end + GATE_END.len()..];
    }
    outside.push_str(rest);
    (outside, inside)
}

/// The same for a page builder layout, `html` being what it draws to.
///
/// Its `[[post.title]]` tags are filled in when the page is viewed, with
/// words its author also chose. They are escaped, which is enough inside
/// quotes and nowhere else, so the page is read again with the worst they
/// could hold.
pub fn find_in_layout(html: &str, layout: &Value) -> Vec<String> {
    use crate::builder::dynamic;
    let mut found = find(html);
    if html.contains("%%vb:") {
        found.extend(scan(&dynamic::fill_tags(html, |_| Some("x onfilled=1 ".into()))));
        found.extend(scan(&dynamic::fill_tags(html, |tag| {
            Some(if dynamic::URL_TAGS.contains(&tag) { "/".into() } else { "javascript:filled".into() })
        })));
    }
    // Written by the renderer and by nothing else. Typed into an HTML widget
    // they would change the page after it has been checked.
    if holds(layout, &|s| s.contains("%%vb:") || s.contains("<!--vb-")) {
        found.push("<!--vb-->".into());
    }
    found
}

fn holds(value: &Value, test: &impl Fn(&str) -> bool) -> bool {
    match value {
        Value::String(s) => test(s),
        Value::Array(items) => items.iter().any(|v| holds(v, test)),
        Value::Object(map) => map.values().any(|v| holds(v, test)),
        _ => false,
    }
}

fn scan(html: &str) -> Vec<String> {
    // Nothing without a tag can run, and most saves are plain paragraphs.
    if !html.contains('<') {
        return Vec::new();
    }
    let sink = html5ever::parse_document(Sink::default(), Default::default())
        // Where a theme prints it: inside the body of a standards-mode page.
        .one(StrTendril::from(format!("<!doctype html><html><head></head><body><div>{html}").as_str()));
    let scripts = sink.scripts.into_inner();
    let mut found = sink.found.into_inner();
    found.extend(scripts.into_iter().map(|(open, node)| format!("{open}{}", node.text.borrow())));
    // A gate that is not a comment is inside something, a tag's attribute
    // say, and cutting it out would leave half of that behind.
    if html.matches(GATE).count() != sink.gates.into_inner() {
        found.push(GATE.into());
    }
    found
}

/// The first thing in `new` that would run and is not in any of `old`.
pub fn added(new: &[&str], old: &[&str]) -> Option<String> {
    let new: Vec<String> = new.iter().flat_map(|html| find(html)).collect();
    first_new(new, || old.iter().flat_map(|html| find(html)).collect())
}

/// The first of `new` that is not in `old`, which is only worked out when
/// there is something to look for.
pub fn first_new(new: Vec<String>, old: impl FnOnce() -> Vec<String>) -> Option<String> {
    if new.is_empty() {
        return None;
    }
    let old = old();
    new.into_iter().find(|script| !old.contains(script))
}

/// Whether a URL runs as script when it is followed. Browsers drop control
/// characters and spaces on the way in, so they are dropped here.
pub fn is_script_url(url: &str) -> bool {
    let start: String =
        url.chars().filter(|c| !c.is_whitespace() && !c.is_control()).take(11).collect::<String>().to_ascii_lowercase();
    start.starts_with("javascript:") || start.starts_with("vbscript:")
}

/// A script element that only holds data, or is a known embed's own.
fn is_harmless_script(attrs: &[Attribute]) -> bool {
    let get = |name: &str| attrs.iter().find(|a| &*a.name.local == name).map(|a| a.value.trim().to_string());
    if get("type")
        .is_some_and(|t| matches!(t.to_ascii_lowercase().as_str(), "application/ld+json" | "application/json"))
    {
        return true;
    }
    let Some(src) = get("src") else { return false };
    let Some(address) = src.strip_prefix("https://").or_else(|| src.strip_prefix("//")) else { return false };
    // Whole addresses: a longer one could be a different file on that host.
    EMBED_SCRIPTS.contains(&address)
}

struct Node {
    name: Option<QualName>,
    text: RefCell<String>,
    /// A template's contents, which are a tree of their own.
    contents: RefCell<Option<Rc<Node>>>,
}

fn node(name: Option<QualName>) -> Rc<Node> {
    Rc::new(Node { name, text: RefCell::default(), contents: RefCell::default() })
}

/// Hears about every element as the tree is built, and keeps no tree: only
/// which elements there are, not where, decides what runs.
struct Sink {
    document: Rc<Node>,
    found: RefCell<Vec<String>>,
    /// Scripts, with the text that is still to be read into them.
    scripts: RefCell<Vec<(String, Rc<Node>)>>,
    /// Gate comments seen, opening and closing.
    gates: RefCell<usize>,
}

impl Default for Sink {
    fn default() -> Self {
        Sink { document: node(None), found: RefCell::default(), scripts: RefCell::default(), gates: RefCell::default() }
    }
}

impl Sink {
    fn attributes(&self, element: &str, attrs: &[Attribute]) {
        let mut found = self.found.borrow_mut();
        for attr in attrs {
            let name = attr.name.local.to_ascii_lowercase();
            let value = attr.value.trim();
            // "JavaScript: The Good Parts" is a fine title for a picture.
            let words = matches!(&*name, "title" | "alt" | "placeholder" | "label" | "value" | "content" | "summary")
                || name.starts_with("aria-");
            let runs = name.starts_with("on")
                || &*name == "srcdoc"
                || (!words && is_script_url(value))
                // An SVG animation can set a link's address after the fact.
                || (matches!(&*name, "to" | "from" | "by" | "values") && value.split(';').any(is_script_url));
            if runs {
                found.push(format!("<{element} {name}=\"{value}\">"));
            }
        }
    }
}

impl TreeSink for Sink {
    type Handle = Rc<Node>;
    type Output = Self;
    type ElemName<'a> = ExpandedName<'a>;

    fn finish(self) -> Self {
        self
    }
    fn get_document(&self) -> Rc<Node> {
        self.document.clone()
    }
    fn elem_name<'a>(&'a self, target: &'a Rc<Node>) -> ExpandedName<'a> {
        // Only ever asked about an element, by the trait's own contract.
        target.name.as_ref().expect("an element").expanded()
    }
    fn create_element(&self, name: QualName, attrs: Vec<Attribute>, _: ElementFlags) -> Rc<Node> {
        let element = name.local.to_ascii_lowercase();
        self.attributes(&element, &attrs);
        let made = node(Some(name));
        match &*element {
            "script" if !is_harmless_script(&attrs) => {
                let written: String =
                    attrs.iter().map(|a| format!(" {}=\"{}\"", a.name.local, a.value.trim())).collect();
                self.scripts.borrow_mut().push((format!("<script{written}>"), made.clone()));
            }
            // Moves every relative address after it, the theme's own scripts
            // among them, to another site.
            "base" => self.found.borrow_mut().push("<base>".into()),
            _ => {}
        }
        made
    }
    fn create_comment(&self, text: StrTendril) -> Rc<Node> {
        *self.gates.borrow_mut() += usize::from(text.starts_with(&GATE[4..]));
        node(None)
    }
    fn create_pi(&self, _: StrTendril, _: StrTendril) -> Rc<Node> {
        node(None)
    }
    fn append(&self, parent: &Rc<Node>, child: NodeOrText<Rc<Node>>) {
        if let NodeOrText::AppendText(text) = child {
            parent.text.borrow_mut().push_str(&text);
        }
    }
    fn append_based_on_parent_node(&self, _: &Rc<Node>, _: &Rc<Node>, _: NodeOrText<Rc<Node>>) {}
    fn append_before_sibling(&self, _: &Rc<Node>, _: NodeOrText<Rc<Node>>) {}
    fn append_doctype_to_document(&self, _: StrTendril, _: StrTendril, _: StrTendril) {}
    fn get_template_contents(&self, target: &Rc<Node>) -> Rc<Node> {
        target.contents.borrow_mut().get_or_insert_with(|| node(None)).clone()
    }
    fn same_node(&self, x: &Rc<Node>, y: &Rc<Node>) -> bool {
        Rc::ptr_eq(x, y)
    }
    fn set_quirks_mode(&self, _: QuirksMode) {}
    fn add_attrs_if_missing(&self, target: &Rc<Node>, attrs: Vec<Attribute>) {
        // `<body onload=…>` in a post lands on the page's own body.
        let element = target.name.as_ref().map(|n| n.local.to_string()).unwrap_or_default();
        self.attributes(&element, &attrs);
    }
    fn remove_from_parent(&self, _: &Rc<Node>) {}
    fn reparent_children(&self, _: &Rc<Node>, _: &Rc<Node>) {}
    fn parse_error(&self, _: Cow<'static, str>) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinary_posts_and_embeds_are_left_alone() {
        for html in [
            "",
            "plain words, 1 < 2",
            r#"<p>Hello <a href="https://x.test/?a=1&b=2">there</a> <em>on</em> time</p>"#,
            r#"<iframe src="https://www.youtube.com/embed/x" allowfullscreen></iframe>"#,
            r#"<blockquote class="twitter-tweet"><p>Hi</p></blockquote><script async src="https://platform.twitter.com/widgets.js" charset="utf-8"></script>"#,
            r#"<script async src="//www.instagram.com/embed.js"></script>"#,
            r#"<script type="application/ld+json">{"@type":"Article"}</script>"#,
            r#"<svg viewBox="0 0 1 1"><title>Icon</title><path d="M0 0"/></svg>"#,
            "<style>.x > p { color: red }</style><pre><code>&lt;script&gt;alert(1)&lt;/script&gt;</code></pre>",
            r#"<img src="/a.png" alt="JavaScript: The Good Parts" title="javascript: x">"#,
            r#"<table><tr><td>one</td></tr></table><template><p>x</p></template>"#,
        ] {
            assert_eq!(find(html), Vec::<String>::new(), "{html}");
        }
    }

    #[test]
    fn whatever_would_run_is_found() {
        for html in [
            "<script>x()</script>",
            r#"<SCRIPT src="https://other.test/x.js"></SCRIPT>"#,
            r#"<script src="https://platform.twitter.com/widgets.js.other.test/x.js"></script>"#,
            r#"<script src="http://platform.twitter.com/widgets.js"></script>"#,
            r#"<script type="module">x()</script>"#,
            "<img src=x onerror=x()>",
            "<p><img src=x\nOnError = 'x()'></p>",
            r#"<a href="javascript:x()">y</a>"#,
            "<a href=\" java\nscript&colon;x()\">y</a>",
            r#"<iframe srcdoc="<p>x</p>"></iframe>"#,
            r#"<iframe src="javascript:x()"></iframe>"#,
            r#"<form><button formaction="javascript:x()">y</button></form>"#,
            r##"<svg><a xlink:href="javascript:x()"><text>y</text></a></svg>"##,
            r##"<svg><a><set attributeName="href" to="javascript:x()"/></a></svg>"##,
            r##"<svg><a><animate attributeName="href" values="#;javascript:x()"/></a></svg>"##,
            "<svg><script>x()</script></svg>",
            "<body onload=x()>",
            r#"<base href="https://other.test/">"#,
            "<template><img src=x onerror=x()></template>",
            // One reader's text is another's tag.
            "<style><!--</style><script>x()</script>-->",
            "<style><!--</style><svg><style><img src=x onerror=x()></style></svg>-->",
            r#"<svg><style><img b="</style><x y=" onerror=x() src=x ">"#,
            r#"<noscript><p title="</noscript><img src=x onerror=x()>">"#,
            r#"<math><mtext><table><mglyph><style><!--</style><img title="--&gt;&lt;img src=1 onerror=x()&gt;"></style><img src=x onerror=x()>"#,
        ] {
            assert!(!find(html).is_empty(), "{html}");
        }
    }

    #[test]
    fn a_part_for_some_readers_hides_nothing_from_the_rest() {
        let gate = |inner: &str| {
            format!(r#"<!--kg-gated-block:begin nonMember:false memberSegment:"status:free" -->{inner}{GATE_END}"#)
        };
        assert!(find(&format!("<p>Hi</p>{}<p>Bye</p>", gate("<p>Members <b>only</b></p>"))).is_empty());
        assert!(!find(&gate("<script>x()</script>")).is_empty());
        let begin = gate("").replace(GATE_END, "");
        for html in [
            // Safe while the gate is there, and not once it is cut out.
            format!(r#"{begin}<svg>{GATE_END}<style><a title="</style><img src=x onerror=x()>">"#),
            format!(r#"<p title='{begin}{GATE_END}' >x</p>"#),
        ] {
            assert!(!find(&html).is_empty(), "{html}");
        }
    }

    #[test]
    fn a_layouts_tags_are_read_with_the_worst_they_could_hold() {
        let none = serde_json::json!({});
        let layout = |html: &str| find_in_layout(html, &none);
        for html in [
            "<h1>%%vb:post.title%%</h1>",
            r#"<p title="%%vb:post.title%%">x</p>"#,
            r#"<a href="%%vb:post.url%%">x</a><img src="%%vb:post.feature_image%%">"#,
        ] {
            assert_eq!(layout(html), Vec::<String>::new(), "{html}");
        }
        for html in [
            "<img src=x alt=%%vb:post.title%%>",
            "<img %%vb:post.title%%>",
            r#"<a href="%%vb:post.excerpt%%">x</a>"#,
            "<p onclick=x()>x</p>",
        ] {
            assert!(!layout(html).is_empty(), "{html}");
        }
        let typed = serde_json::json!({"sections": [{"s": {"html": "<!--vb-if:a:who=paid-->"}}]});
        assert!(!find_in_layout("<p>x</p>", &typed).is_empty());
    }

    #[test]
    fn what_an_editor_put_there_stays() {
        let before = "<p>One</p><script>chart(1)</script>";
        assert_eq!(added(&["<p>Two, longer</p><script>chart(1)</script>"], &[before]), None);
        assert_eq!(added(&["<p>Two</p>"], &[before]), None);
        assert_eq!(
            added(&["<script>chart(2)</script>"], &[before]).as_deref(),
            Some("<script>chart(2)"),
            "a changed script is a new one"
        );
        assert!(added(&["<p>x</p>", "<img src=x onerror=x()>"], &[before]).is_some());
    }

    #[test]
    fn a_long_post_is_read_quickly() {
        let html = "<p>word <b>bold</b></p>".repeat(40_000);
        let started = std::time::Instant::now();
        assert!(find(&html).is_empty());
        assert!(started.elapsed() < std::time::Duration::from_secs(10), "{:?}", started.elapsed());
    }
}
