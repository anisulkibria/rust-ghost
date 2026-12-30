//! "General pages at the top of the site": one row, the same under the address
//! of every app that has such pages. The rule is [`vuuut_core::top_pages`].
use super::*;
use vuuut_core::top_pages::{Pages, TAKEN};

fn is_on(state: &AppState, pages: &Pages) -> bool {
    state.settings.get_str(pages.setting).is_none_or(|v| v != "false" && v != "0")
}

/// `/about/, /contact/ and /team/`: each address once.
fn addresses<'a>(pages: impl Iterator<Item = &'a str>) -> String {
    let mut out: Vec<String> = Vec::new();
    for page in pages {
        let address = format!("/{}/", page.trim_end_matches("/*"));
        if !out.contains(&address) {
            out.push(address);
        }
    }
    match out.pop() {
        Some(last) if out.is_empty() => last,
        Some(last) => format!("{} and {last}", out.join(", ")),
        None => String::new(),
    }
}

/// The row. `folder` is the app's own address, `projects`.
pub(crate) fn row(state: &AppState, pages: &Pages, folder: &str) -> String {
    let on = is_on(state, pages);
    let mut detail = format!(
        "{} instead of /{folder}{}. The old addresses lead to the new ones.",
        addresses(pages.list.iter().copied()),
        addresses(pages.list.iter().copied().take(1)),
    );
    let taken = state.settings.get_str(TAKEN).unwrap_or_default();
    let kept = addresses(pages.list.iter().copied().filter(|p| taken.split(' ').any(|t| t == *p)));
    if on && !kept.is_empty() {
        detail.push_str(&format!(" Something else on this site already uses {kept}, so that stays in /{folder}/."));
    }
    format!(
        r#"<div class="row" style="align-items:center"><span class="ic tint-blue">{ic}</span>
<div class="body"><span class="title">General pages at the top of the site</span><span class="detail">{detail}</span></div>
<div class="trailing"><input type="hidden" name="{key}_shown" value="1"><label class="switch"><input type="checkbox" name="{key}" value="1"{c}><span class="track"><span class="thumb"></span></span></label></div></div>"#,
        ic = svg("layout"),
        detail = esc(&detail),
        key = pages.setting,
        c = if on { " checked" } else { "" },
    )
}

/// What the form says. One without the row keeps what is set.
pub(crate) fn chosen(state: &AppState, pages: &Pages, has: impl Fn(&str) -> bool) -> serde_json::Value {
    serde_json::json!(if has(&format!("{}_shown", pages.setting)) { has(pages.setting) } else { is_on(state, pages) })
}
