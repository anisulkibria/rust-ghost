//! The site's typography: the heading and body font chosen under Settings →
//! General, and the Google Fonts list they can be chosen from.
//!
//! The two settings hold a CSS `font-family` stack. `{{vuuut_head}}` hands
//! them to the theme as `--gh-font-heading` and `--gh-font-body`, the names
//! Ghost themes already read, so a theme needs no code of its own beyond
//! `var(--gh-font-heading, "Its own font")`.
//!
//! A Google font is embedded the way Google hands it out: two `preconnect`s
//! and one stylesheet from fonts.googleapis.com carrying both families. A
//! site on the theme's fonts or a system stack asks Google for nothing.

/// Every family on Google Fonts, most popular first: `Name|kind|styles|scripts`.
/// Written by `tools/fonts/google-fonts.py`, which documents the columns.
pub const GOOGLE: &str = include_str!("../assets/google-fonts.txt");

/// The stacks that need no download, offered above the Google ones. The
/// empty value is "let the theme decide", which is what a new site has.
pub const SYSTEM: &[(&str, &str)] = &[
    ("", "Theme default"),
    ("-apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif", "Modern sans-serif"),
    ("'Helvetica Neue', Helvetica, Arial, sans-serif", "Clean sans-serif"),
    ("Georgia, 'Times New Roman', Times, serif", "Classic serif"),
    ("'Iowan Old Style', 'Palatino Linotype', 'Book Antiqua', Palatino, serif", "Elegant serif"),
    ("'SF Mono', 'Cascadia Code', Consolas, 'Courier New', monospace", "Monospace"),
];

/// One family of the Google list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Family {
    pub name: &'static str,
    kind: &'static str,
    styles: &'static str,
    scripts: &'static str,
}

impl Family {
    /// The family called `name`, whatever its case.
    pub fn find(name: &str) -> Option<Self> {
        let name = name.trim();
        GOOGLE.lines().filter_map(Self::parse).find(|f| f.name.eq_ignore_ascii_case(name))
    }

    fn parse(line: &'static str) -> Option<Self> {
        let mut parts = line.split('|');
        Some(Family {
            name: parts.next()?,
            kind: parts.next()?,
            styles: parts.next()?,
            scripts: parts.next().unwrap_or(""),
        })
    }

    /// What the setting stores: the family, then the browser's own font of
    /// the same kind for the moment before it has loaded.
    pub fn stack(&self) -> String {
        let generic = match self.kind {
            "s" | "e" => "serif",
            "h" => "cursive",
            "m" => "monospace",
            _ => "sans-serif",
        };
        format!("'{}', {generic}", self.name)
    }

    /// Its part of the body class.
    fn slug(&self) -> String {
        self.name.to_ascii_lowercase().replace(' ', "-")
    }

    /// Its `family=` in the address of a Google stylesheet: every style it
    /// has, so that whatever a theme asks for is really there rather than
    /// faked by the browser, which still downloads only the ones a page uses.
    /// The stylesheet lists each style of a Chinese, Japanese or Korean
    /// family a hundred times over, so those come in regular and bold.
    fn query(&self) -> String {
        let heavy = self.scripts.split(',').any(|s| s.starts_with("chinese") || s == "japanese" || s == "korean");
        let mut styles: Vec<&str> = self.styles.split(',').collect();
        if heavy && styles.contains(&"400") {
            styles.retain(|s| matches!(*s, "400" | "700"));
        }
        let (italic, upright): (Vec<&str>, Vec<&str>) = styles.into_iter().partition(|s| s.starts_with('i'));
        let axes = if italic.is_empty() {
            format!("wght@{}", upright.join(";"))
        } else {
            let tuples: Vec<String> = upright
                .iter()
                .map(|w| format!("0,{w}"))
                .chain(italic.iter().map(|w| format!("1,{}", &w[1..])))
                .collect();
            format!("ital,wght@{}", tuples.join(";"))
        };
        format!("family={}:{axes}", self.name.replace(' ', "+"))
    }
}

/// What a stored or posted value means.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Choice {
    /// The theme's own font.
    Theme,
    /// Fonts the reader's device already has.
    System(String),
    /// A family from Google Fonts.
    Google(Family),
}

impl Choice {
    /// Read a value of `heading_font` or `body_font`. `None` for anything
    /// that could not be a font stack: these end up inside a `<style>`.
    ///
    /// A bare family name (`Playfair Display`) is how Ghost stores its choice,
    /// so a site imported from Ghost keeps the font it had.
    pub fn read(value: &str) -> Option<Self> {
        let value = value.trim();
        if value.is_empty() {
            return Some(Choice::Theme);
        }
        let legal = |c: char| c.is_ascii_alphanumeric() || matches!(c, ' ' | ',' | '-' | '_' | '\'' | '"');
        let paired = |q: char| value.matches(q).count() % 2 == 0;
        if value.len() > 300 || !value.chars().all(legal) || !paired('\'') || !paired('"') {
            return None;
        }
        // The setting once held the label (`Modern sans-serif`) of a built-in stack.
        if let Some((stack, _)) = SYSTEM.iter().find(|(_, label)| label.eq_ignore_ascii_case(value)) {
            return Some(if stack.is_empty() { Choice::Theme } else { Choice::System(stack.to_string()) });
        }
        // The first name of a stack names the family. Ones that start with a
        // system font (`-apple-system, …, Roboto`) are not asking for Google's.
        let first = value.split(',').next().unwrap_or("").trim().trim_matches(['\'', '"']);
        match Family::find(first) {
            Some(family) => Some(Choice::Google(family)),
            None => Some(Choice::System(value.to_string())),
        }
    }

    /// The CSS stack, or nothing for the theme's own.
    pub fn stack(&self) -> String {
        match self {
            Choice::Theme => String::new(),
            Choice::System(stack) => stack.clone(),
            Choice::Google(family) => family.stack(),
        }
    }

    /// What a person calls it.
    pub fn label(&self) -> String {
        match self {
            Choice::Google(family) => family.name.to_string(),
            other => {
                let stack = other.stack();
                SYSTEM.iter().find(|(v, _)| *v == stack).map_or(stack.clone(), |(_, label)| label.to_string())
            }
        }
    }

    pub fn family(&self) -> Option<&Family> {
        match self {
            Choice::Google(family) => Some(family),
            _ => None,
        }
    }

    /// `playfair-display`: the end of its body class.
    fn class(&self) -> String {
        let label = match self {
            Choice::Theme => return String::new(),
            Choice::System(_) => self.label(),
            Choice::Google(family) => return family.slug(),
        };
        let mut out = String::new();
        for c in label.to_ascii_lowercase().chars() {
            if c.is_ascii_alphanumeric() {
                out.push(c);
            } else if !out.is_empty() && !out.ends_with('-') {
                out.push('-');
            }
        }
        out.trim_end_matches('-').to_string()
    }
}

const HEADINGS: &str = " :where(h1, h2, h3, h4, h5, h6) {font-family: var(--gh-font-heading);}";

/// What `<head>` needs for the two choices: Google's embed for the families
/// among them, and the variables the theme reads. Nothing at all when the
/// theme decides both.
pub fn head_tags(heading: &str, body: &str) -> Vec<String> {
    let mut vars = String::new();
    let mut families: Vec<String> = Vec::new();
    for (name, value) in [("heading", heading), ("body", body)] {
        let choice = Choice::read(value).unwrap_or(Choice::Theme);
        if choice != Choice::Theme {
            vars.push_str(&format!("--gh-font-{name}: {};", choice.stack()));
        }
        if let Choice::Google(family) = choice {
            let query = family.query();
            if !families.contains(&query) {
                families.push(query);
            }
        }
    }
    let mut tags = Vec::new();
    if !families.is_empty() {
        tags.push(r#"<link rel="preconnect" href="https://fonts.googleapis.com">"#.to_string());
        tags.push(r#"<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>"#.to_string());
        tags.push(format!(
            r#"<link rel="stylesheet" href="https://fonts.googleapis.com/css2?{}&amp;display=swap">"#,
            families.join("&amp;")
        ));
    }
    if !vars.is_empty() {
        // A heading the theme gave no font of its own takes the body's. With
        // a heading font chosen it is that one's; `:where` weighs nothing, so
        // whatever a theme does say about a heading still holds.
        let headings = if vars.contains("--gh-font-heading") { HEADINGS } else { "" };
        tags.push(format!("<style>:root {{{vars}}}{headings}</style>"));
    }
    tags
}

/// `gh-font-heading-lora gh-font-body-inter`, which Ghost puts on `<body>`
/// so a theme can adjust itself to a font.
pub fn body_classes(heading: &str, body: &str) -> Vec<String> {
    [("heading", heading), ("body", body)]
        .into_iter()
        .filter_map(|(name, value)| {
            let class = Choice::read(value)?.class();
            (!class.is_empty()).then(|| format!("gh-font-{name}-{class}"))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_google_list_is_complete_and_well_formed() {
        let families: Vec<Family> = GOOGLE.lines().map(|l| Family::parse(l).expect(l)).collect();
        assert!(families.len() > 1900);
        for f in &families {
            assert!(f.name.chars().all(|c| c.is_ascii_alphanumeric() || c == ' '), "{}", f.name);
            assert!(["n", "s", "d", "e", "h", "m"].contains(&f.kind), "{}", f.name);
            assert!(!f.styles.is_empty(), "{}", f.name);
            // What is stored reads back as the same family.
            assert_eq!(Choice::read(&f.stack()), Some(Choice::Google(*f)), "{}", f.name);
        }
    }

    #[test]
    fn a_family_asks_google_for_the_styles_it_has() {
        let query = |line| Family::parse(line).unwrap().query();
        assert_eq!(Family::find("lobster").unwrap().query(), "family=Lobster:wght@400");
        assert_eq!(query("A B|n|300,700,i400,i700|"), "family=A+B:ital,wght@0,300;0,700;1,400;1,700");
        assert_eq!(query("A|s|400..900,i400..900|"), "family=A:ital,wght@0,400..900;1,400..900");
        assert_eq!(query("A|h|i300|"), "family=A:ital,wght@1,300");
        // Japanese drawn weight by weight, and as one variable font.
        assert_eq!(query("J|n|100,400,700,900|japanese"), "family=J:wght@400;700");
        assert_eq!(query("J|n|100..900|japanese"), "family=J:wght@100..900");
    }

    #[test]
    fn a_stored_value_is_a_google_family_a_system_stack_or_the_theme() {
        assert_eq!(Choice::read(""), Some(Choice::Theme));
        assert_eq!(Choice::read("'Lora', serif").unwrap().label(), "Lora");
        // Ghost's way of storing it.
        assert_eq!(Choice::read("Playfair Display").unwrap().stack(), "'Playfair Display', serif");
        for (stack, label) in SYSTEM {
            let choice = Choice::read(stack).unwrap();
            assert_eq!(choice.stack(), *stack);
            assert_eq!(choice.label(), *label);
            assert_eq!(choice.family(), None, "{label} needs no download");
            assert_eq!(Choice::read(label), Some(choice), "the label it was once stored as");
        }
        for bad in ["x;}</style><script>", "'Lora, serif", "url(x)", "a{b", "Lora/../x"] {
            assert_eq!(Choice::read(bad), None, "{bad}");
        }
    }

    #[test]
    fn the_theme_gets_only_what_was_chosen() {
        assert!(head_tags("", "").is_empty());
        assert!(head_tags("</style>", "").is_empty());
        // A system stack asks Google for nothing.
        assert_eq!(head_tags("", SYSTEM[3].0), [format!("<style>:root {{--gh-font-body: {};}}</style>", SYSTEM[3].0)]);
        let tags = head_tags("Lobster", "'Pacifico', cursive");
        assert_eq!(tags.len(), 4);
        assert_eq!(
            tags[2],
            r#"<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Lobster:wght@400&amp;family=Pacifico:wght@400&amp;display=swap">"#
        );
        assert_eq!(
            tags[3],
            format!("<style>:root {{--gh-font-heading: 'Lobster', sans-serif;--gh-font-body: 'Pacifico', cursive;}}{HEADINGS}</style>")
        );
        // One family for both is asked for once.
        assert_eq!(head_tags("Lobster", "Lobster")[2].matches("family=").count(), 1);
    }

    #[test]
    fn the_body_says_which_fonts_were_chosen() {
        assert_eq!(
            body_classes("'Playfair Display', serif", SYSTEM[2].0),
            ["gh-font-heading-playfair-display", "gh-font-body-clean-sans-serif"]
        );
        assert!(body_classes("", "").is_empty());
    }
}
