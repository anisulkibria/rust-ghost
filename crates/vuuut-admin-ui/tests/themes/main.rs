//! The bundled themes, each with its demo loaded the way
//! `vuuut seed-theme-demo --theme <name>` loads it, rendered through the
//! site. One test target with a module per theme, so the nine share a
//! single build.

mod civic;
mod dovetail;
mod groundswell;
mod kantha;
mod porchlight;
mod shortlist;
mod stride;
mod threshold;

/// Whether this checkout has the theme. The paid themes live in a private
/// repository, so a clone of this one (and CI) has only the free two; the
/// others are tested where they are linked into `content/themes`.
fn is_here(theme: &str) -> bool {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/themes").join(theme);
    let here = dir.join("package.json").is_file();
    if !here {
        eprintln!("skipped: {theme} is a paid theme and is not in this checkout");
    }
    here
}

/// A page's HTML on one line, so a test does not depend on how the template
/// is laid out: any run of spaces and line breaks is one space, and there is
/// none between two tags.
fn on_one_line(html: &str) -> String {
    html.split_whitespace().collect::<Vec<_>>().join(" ").replace("> <", "><")
}
