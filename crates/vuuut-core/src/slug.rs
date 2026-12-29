//! Ghost-compatible slug generation ("generateSlug" plugin port).
use once_cell::sync::Lazy;
use regex::Regex;

/// Routing-reserved slugs that no model may claim verbatim.
pub const PROTECTED_SLUGS: &[&str] = &["ghost", "rss", "amp", "feed"];

/// Extra protected slugs per model (Ghost: tags may not be "new").
pub fn protected_for(model: &str) -> Vec<&'static str> {
    match model {
        "tags" => vec!["new"],
        "users" => vec!["ghost", "ghost-admin"],
        _ => vec![],
    }
}

static NON_ALNUM: Lazy<Regex> = Lazy::new(|| Regex::new(r"[^a-zA-Z0-9-_]").unwrap());
static MULTI_DASH: Lazy<Regex> = Lazy::new(|| Regex::new(r"-+").unwrap());

/// Letters and digits of every script but Latin, which are written in an
/// address as they are.
static OWN_SCRIPT: Lazy<Regex> = Lazy::new(|| Regex::new(r"^[\p{L}\p{Nd}&&[^\p{Latin}0-9]]$").unwrap());
/// Signs that belong to the letter before them: the vowel signs and the
/// hasanta of Bangla and Hindi, the points of Arabic and Hebrew. Not the
/// selectors that pick how an emoji is drawn.
static MARK: Lazy<Regex> = Lazy::new(|| Regex::new(r"^[\p{M}&&[^\x{FE00}-\x{FE0F}\x{E0100}-\x{E01EF}]]$").unwrap());

/// The most characters a slug has; the column holds 191, and a number may
/// come behind it.
pub const LONGEST: usize = 185;

/// Letters, digits and signs: what an address of the site can hold between its
/// dashes, as a class for a regular expression.
pub const URL_CLASS: &str = r"[\p{L}\p{M}\p{N}-]";

/// Characters without a width (joiners, direction marks, the soft hyphen).
/// They cannot be seen in an address, so they are no part of one.
pub fn is_invisible(c: char) -> bool {
    matches!(c, '\u{ad}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2064}' | '\u{feff}')
}

/// Whether a character is part of a word: a letter or digit of any script, or a
/// sign that belongs to one. `char::is_alphanumeric` leaves out the hasanta and
/// the nukta, and a word without them is another word.
pub fn is_word(c: char) -> bool {
    c.is_alphanumeric() || !c.is_ascii() && MARK.is_match(c.encode_utf8(&mut [0; 4]))
}

/// A slug for something with an address of its own.
///
/// Latin is written as [`safe_string`] writes it, `Café` as `cafe`. Every other
/// script stays as it is, as WordPress has it and as a reader of Bangla, Arabic
/// or Russian expects: `আজকের খবর` is `আজকের-খবর`. In a link such an address is
/// percent-encoded, see [`crate::url::encode_path`].
pub fn for_url(input: &str) -> String {
    let mut buf = [0u8; 4];
    let own = |c: char, buf: &mut [u8; 4]| !c.is_ascii() && OWN_SCRIPT.is_match(c.encode_utf8(buf));
    if !input.chars().any(|c| own(c, &mut buf)) {
        return safe_string(input);
    }
    let mut out = String::with_capacity(input.len());
    // Whether the character before was one of another script, so that a sign
    // can belong to it.
    let mut after_own = false;
    for c in input.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
            after_own = false;
        } else if is_invisible(c) {
            continue;
        } else if own(c, &mut buf) {
            out.extend(c.to_lowercase());
            after_own = true;
        } else if !c.is_ascii() && MARK.is_match(c.encode_utf8(&mut buf)) {
            if after_own {
                out.push(c);
            }
        } else {
            // An accented Latin letter, or something that is no letter.
            let latin = if c.is_alphabetic() { slug::slugify(c.to_string()) } else { String::new() };
            out.push_str(if latin.is_empty() { "-" } else { &latin });
            after_own = false;
        }
    }
    MULTI_DASH.replace_all(&out, "-").trim_matches('-').to_string()
}

/// `slug` with no more than `most` characters, and no dash left at its end.
pub fn cut(slug: &str, most: usize) -> String {
    match slug.char_indices().nth(most) {
        Some((at, _)) => slug[..at].trim_matches('-').to_string(),
        None => slug.to_string(),
    }
}

/// Ghost's `string.safe`: downcase, dash-separate non-alphanumerics, trim dashes.
/// Always plain ASCII, other scripts put in Latin letters: for file names,
/// handles and class names. An address is made with [`for_url`].
pub fn safe_string(input: &str) -> String {
    let s = input.trim();
    // slug::slugify handles spaces/punctuation and keeps unicode alphanumerics
    let slugged = slug::slugify(s);
    let cleaned = NON_ALNUM.replace_all(&slugged, "-");
    let deduped = MULTI_DASH.replace_all(&cleaned, "-");
    deduped.trim_matches('-').to_string()
}

/// Generate a unique slug for `model` (table name) from `base`.
///
/// `exists` must report whether some row already uses the slug; callers
/// editing an existing row must exclude that row's own id inside `exists`.
/// Posts are unique per (slug, type) — caller handles that by passing
/// a model string like "posts:page".
pub fn generate_slug(model: &str, base: &str, exists: &mut dyn FnMut(&str) -> bool) -> String {
    let mut slug = cut(&for_url(base), LONGEST);

    let mut all_protected: Vec<&str> = PROTECTED_SLUGS.to_vec();
    all_protected.extend(protected_for(model));

    if slug.is_empty() {
        slug = format!("{}-{}", model.split(':').next().unwrap_or(model), "1");
    } else if all_protected.contains(&slug.as_str()) {
        let model_name = model.split(':').next().unwrap_or(model);
        let singular = model_name.trim_end_matches('s');
        slug = format!("{}-{}", slug, singular);
    }

    if !exists(&slug) {
        return slug;
    }

    // uniquify: -2, -3, ...
    let mut i = 2u32;
    loop {
        let candidate = format!("{}-{}", slug, i);
        if !exists(&candidate) {
            return candidate;
        }
        i += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_titles() {
        assert_eq!(safe_string("Hello, World!"), "hello-world");
        assert_eq!(safe_string("  My  Fancy   Post  "), "my-fancy-post");
    }

    #[test]
    fn another_script_stays_as_it_is() {
        for (title, want) in [
            ("আজকের খবর: ১২ জন আহত!", "আজকের-খবর-১২-জন-আহত"),
            // hasanta and nukta are signs of their letter
            ("চূড়ান্ত বড়", "চূড়ান্ত-বড়"),
            // the joiner of র‍্যাব cannot be seen
            ("র\u{200d}্যাব অভিযান", "র্যাব-অভিযান"),
            ("বরিশাল Today ২০২৪ & Café", "বরিশাল-today-২০২৪-cafe"),
            ("Новости Дня", "новости-дня"),
            ("مرحبا بالعالم", "مرحبا-بالعالم"),
            ("東京 タワー", "東京-タワー"),
            ("খবর 🎉\u{fe0f}!", "খবর"),
        ] {
            assert_eq!(for_url(title), want);
            assert_eq!(for_url(want), want, "a slug is a slug of itself");
        }
    }

    #[test]
    fn latin_is_written_as_before() {
        for title in
            ["Hello, World!", "Café & Bar — Main St.", "Ünïcode ß", "Party 🎉\u{fe0f} time", "e\u{301}te", "!!!"]
        {
            assert_eq!(for_url(title), safe_string(title));
        }
    }

    #[test]
    fn a_long_slug_is_cut_between_characters() {
        assert_eq!(cut("খবর-আছে", 4), "খবর");
        assert_eq!(cut("খবর", 185), "খবর");
        let slug = generate_slug("posts", &"খবর ".repeat(200), &mut |_| false);
        assert_eq!(slug.chars().count(), LONGEST);
    }

    #[test]
    fn protected_slug_gets_suffix() {
        let slug = generate_slug("tags", "rss", &mut |_| false);
        assert_eq!(slug, "rss-tag");
    }

    #[test]
    fn uniquifies_with_counter() {
        let mut taken = 2;
        let slug = generate_slug("posts", "my post", &mut |s| {
            if s == "my-post" || (s == "my-post-2" && taken > 0) {
                taken -= 1;
                true
            } else {
                false
            }
        });
        assert_eq!(slug, "my-post-3");
    }

    #[test]
    fn empty_base_falls_back() {
        let slug = generate_slug("posts", "!!!", &mut |_| false);
        assert!(!slug.is_empty());
    }
}
