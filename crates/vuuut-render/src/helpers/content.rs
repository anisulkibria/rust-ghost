//! `{{#foreach}}`, `{{content}}`, `{{excerpt}}`, `{{title}}`, `{{url}}`.

use super::*;

// ---------------------------------------------------------------------------
// foreach
// ---------------------------------------------------------------------------

pub struct Foreach;

impl HelperDef for Foreach {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let Some(param) = h.param(0) else {
            tracing::warn!("need to pass an iterator to {{#foreach}}");
            return Ok(());
        };
        let value = param.value().clone();

        // Ghost iterates arrays and plain objects alike; keep each item's own
        // key so the context path still resolves after filtering.
        let pairs: Vec<(String, Value)> = match &value {
            Value::Array(a) => a.iter().cloned().enumerate().map(|(i, v)| (i.to_string(), v)).collect(),
            Value::Object(m) => m.iter().map(|(k, v)| (k.clone(), v.clone())).collect(),
            _ => Vec::new(),
        };

        // Collections of posts and newsletters default to visibility="all";
        // everything else to the "public" default of the visibility filter.
        let visibility = hash_str(h, "visibility").or_else(|| {
            let first = pairs.first().map(|(_, v)| v)?;
            (is_post(first) || is_newsletter(first)).then(|| "all".to_string())
        });
        let pairs: Vec<(String, Value)> =
            pairs.into_iter().filter(|(_, v)| visibility_keeps(v, visibility.as_deref())).collect();

        let length = pairs.len();
        if length == 0 {
            if let Some(t) = h.inverse() {
                t.render(r, ctx, rc, out)?;
            }
            return Ok(());
        }

        // limit / from / to — `to` is derived from `limit` when a limit was
        // given that actually narrows the collection (Ghost's rule).
        let limit = hash_count(h, "limit").unwrap_or(length);
        let from = hash_count(h, "from").unwrap_or(1);
        let mut to = hash_count(h, "to").unwrap_or(length);
        if limit < length && from + limit <= length {
            to = from - 1 + limit;
        }
        let columns = hash_count(h, "columns");

        let array_path = param.context_path().cloned();
        rc.push_block(handlebars::BlockContext::new());

        for (offset, (key, item)) in pairs.iter().enumerate() {
            let current = offset + 1;
            if current < from {
                continue;
            }
            if current > to {
                break;
            }
            // index is the position in the whole collection, not in the slice
            let index = current - 1;
            if let Some(block) = rc.block_mut() {
                match &array_path {
                    Some(p) => {
                        let mut newp = p.clone();
                        newp.push(key.clone());
                        *block.base_path_mut() = newp;
                    }
                    None => block.set_base_value(item.clone()),
                }
                let key_var: Value = match &value {
                    Value::Array(_) => index.into(),
                    _ => Value::String(key.clone()),
                };
                block.set_local_var("key", key_var.clone());
                block.set_local_var("index", index.into());
                block.set_local_var("number", (index + 1).into());
                block.set_local_var("first", (index == from - 1).into());
                block.set_local_var("last", (current == to).into());
                block.set_local_var("even", (index % 2 == 1).into());
                block.set_local_var("odd", (index % 2 == 0).into());
                // without columns= these stay false, as they do in Ghost
                // (`index % undefined` is NaN there)
                block.set_local_var("rowStart", columns.map(|c| index % c == 0).unwrap_or(false).into());
                block.set_local_var("rowEnd", columns.map(|c| index % c == c - 1).unwrap_or(false).into());
                let mut params = handlebars::BlockParams::new();
                if let Some((p_val, p_key)) = h.block_param_pair() {
                    params.add_value(p_val, item.clone())?;
                    params.add_value(p_key, key_var)?;
                } else if let Some(p_val) = h.block_param() {
                    params.add_value(p_val, item.clone())?;
                }
                block.set_block_params(params);
            }
            if let Some(t) = h.template() {
                t.render(r, ctx, rc, out)?;
            }
        }
        rc.pop_block();
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// content / excerpt / title / url
// ---------------------------------------------------------------------------

pub struct Content;
impl HelperDef for Content {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let this = current_value(rc, ctx);
        let html = this.get("html").and_then(|v| v.as_str()).unwrap_or_default();

        // members gating: render the content-cta partial instead
        if this.get("access") == Some(&Value::Bool(false)) {
            if let Some(tpl) = r.get_template("content-cta") {
                let mut block = handlebars::BlockContext::new();
                block.set_base_value(this.clone());
                rc.push_block(block);
                tpl.render(r, ctx, rc, out)?;
                rc.pop_block();
                return Ok(());
            }
        }

        // words=N / characters=N truncation
        let words = hash_count(h, "words").or_else(|| (h.hash_get("words").is_some()).then_some(0));
        let chars = hash_count(h, "characters").or_else(|| (h.hash_get("characters").is_some()).then_some(0));
        let html = crate::lexical::personalize_transistor(
            html,
            root_get(rc, ctx, "member.uuid").as_str(),
            root_get(rc, ctx, "site.site_uuid").as_str(),
        );
        let html_out = downsize(&html, words, chars);
        write_out(rc, out, &html_out, false)
    }
}

/// Elements that never have a closing tag, so they must not go on the
/// open-tag stack while truncating.
pub(crate) const VOID_ELEMENTS: &[&str] =
    &["area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source", "track", "wbr"];

/// Port of the `downsize` package Ghost truncates with. Markup does not count
/// towards the budget, and any element left open by the cut is closed again,
/// so the result is still well-formed HTML. Nothing is appended — Ghost does
/// not pass downsize an `append` option.
pub fn downsize(html: &str, words: Option<usize>, characters: Option<usize>) -> String {
    if words.is_none() && characters.is_none() {
        return html.to_string();
    }
    if words == Some(0) || characters == Some(0) {
        return String::new();
    }

    let mut open: Vec<String> = Vec::new();
    // markup seen since the last text character. A truncation discards it,
    // so a cut that lands just after `<p>` does not leave `<p></p>` behind.
    let mut pending = String::new();
    let mut committed_open: Vec<String> = Vec::new();
    let mut out = String::new();
    let mut word_count = 0usize;
    let mut char_count = 0usize;
    let mut in_word = false;
    let mut truncated = false;
    let mut rest = html;

    while !rest.is_empty() {
        if rest.starts_with("<!--") {
            match rest.find("-->") {
                Some(end) => {
                    pending.push_str(&rest[..end + 3]);
                    rest = &rest[end + 3..];
                }
                None => {
                    pending.push_str(rest);
                    break;
                }
            }
            continue;
        }
        if rest.starts_with('<') {
            match rest.find('>') {
                Some(end) => {
                    pending.push_str(&rest[..=end]);
                    track_tag(&rest[..=end], &mut open);
                    rest = &rest[end + 1..];
                    // a tag boundary also ends the current word
                    in_word = false;
                }
                None => {
                    pending.push_str(rest);
                    break;
                }
            }
            continue;
        }

        let ch = rest.chars().next().unwrap_or('\0');
        if ch.is_whitespace() {
            in_word = false;
        } else if !in_word {
            in_word = true;
            word_count += 1;
            if words.is_some_and(|w| word_count > w) {
                truncated = true;
                break;
            }
        }
        out.push_str(&pending);
        pending.clear();
        committed_open.clone_from(&open);
        out.push(ch);
        rest = &rest[ch.len_utf8()..];
        char_count += 1;
        if characters.is_some_and(|c| char_count >= c) {
            truncated = true;
            break;
        }
    }

    if !truncated {
        out.push_str(&pending);
        committed_open.clone_from(&open);
    }

    let mut out = out.trim_end().to_string();
    for name in committed_open.iter().rev() {
        out.push_str(&format!("</{name}>"));
    }
    out
}

/// Keep the open-element stack in step with one `<…>` tag.
pub(crate) fn track_tag(tag: &str, open: &mut Vec<String>) {
    let inner = tag.trim_start_matches('<').trim_end_matches('>').trim();
    // doctype, processing instruction and comment markers open nothing
    if inner.starts_with('!') || inner.starts_with('?') || inner.is_empty() {
        return;
    }
    if let Some(closing) = inner.strip_prefix('/') {
        let name = tag_name(closing);
        if let Some(pos) = open.iter().rposition(|n| *n == name) {
            open.truncate(pos);
        }
        return;
    }
    if inner.ends_with('/') {
        return;
    }
    let name = tag_name(inner);
    if !name.is_empty() && !VOID_ELEMENTS.contains(&name.as_str()) {
        open.push(name);
    }
}

pub(crate) fn tag_name(s: &str) -> String {
    s.trim().split(|c: char| c.is_whitespace() || c == '/' || c == '>').next().unwrap_or("").to_ascii_lowercase()
}

pub struct Excerpt;
impl HelperDef for Excerpt {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let this = current_value(rc, ctx);
        let custom = this.get("custom_excerpt").and_then(|v| v.as_str()).filter(|s| !s.is_empty());
        let text = custom.or_else(|| this.get("excerpt").and_then(|v| v.as_str())).unwrap_or_default();
        // Ghost escapes first, then truncates the escaped string
        let escaped = html_escape_full(text);

        let (words, chars) = if custom.is_some() {
            // a custom excerpt is never word-truncated, only capped at its
            // own (escape-expanded) length
            (None, Some(escaped.chars().count()))
        } else {
            let words = hash_count(h, "words");
            let chars = hash_count(h, "characters");
            if words.is_none() && chars.is_none() {
                (Some(50), None)
            } else {
                (words, chars)
            }
        };

        let excerpt = downsize(&escaped, words, chars);
        write_out(rc, out, &excerpt, false)
    }
}

pub struct Title;
impl HelperDef for Title {
    fn call<'reg: 'rc, 'rc>(
        &self,
        _h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let this = current_value(rc, ctx);
        let t = this.get("title").and_then(|v| v.as_str()).unwrap_or_default();
        write_out(rc, out, &escape_expression(t), false)
    }
}

pub struct UrlHelper;
impl HelperDef for UrlHelper {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        // {{url}} — current scope; {{url post}} / {{url "/about/"}} — explicit
        let target = match h.param(0).map(|p| p.value()) {
            // a literal path written by the theme is in site terms, so it is
            // the one form here that still needs the base path applied; a
            // resource's `url` field already carries it
            Some(Value::String(s)) => {
                let url = vuuut_core::url::base(s);
                let url = match hash_flag(h, "absolute") {
                    true => vuuut_core::url::absolute(root_get(rc, ctx, "site.url").as_str().unwrap_or_default(), &url),
                    false => url,
                };
                return write_out(rc, out, &encode_uri(&url), false);
            }
            Some(v @ Value::Object(_)) => v.clone(),
            _ => current_value(rc, ctx),
        };
        let mut url = target
            .get("url")
            .and_then(|v| v.as_str())
            .map(str::to_string)
            .unwrap_or_else(|| vuuut_core::url::base("/"));
        if hash_flag(h, "absolute") && !url.starts_with("http") {
            let origin = root_get(rc, ctx, "site.url").as_str().unwrap_or_default().to_string();
            // A bare `#/portal/` belongs to the site's front page, which is in
            // the install's own folder; any other `url` already carries it.
            url = match url.starts_with('#') {
                true => vuuut_core::url::base(&format!("/{url}")),
                false => ensure_leading_slash(&url),
            };
            url = vuuut_core::url::absolute(&origin, &url);
        }
        write_out(rc, out, &encode_uri(&url), false)
    }
}

/// JavaScript's `encodeURI`: percent-encode everything outside the unreserved
/// and reserved sets, leaving an already-valid URL untouched. Ghost then
/// restores `[` and `]`.
pub(crate) fn encode_uri(s: &str) -> String {
    const KEEP: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789\
                        -_.!~*'();/?:@&=+$,#[]%";
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        if KEEP.contains(ch) {
            out.push(ch);
        } else {
            let mut buf = [0u8; 4];
            for b in ch.encode_utf8(&mut buf).as_bytes() {
                out.push_str(&format!("%{b:02X}"));
            }
        }
    }
    out
}

/// JavaScript's `encodeURIComponent` — the stricter set `{{encode}}` uses.
pub(crate) fn encode_uri_component(s: &str) -> String {
    const KEEP: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_.!~*'()";
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        if KEEP.contains(ch) {
            out.push(ch);
        } else {
            let mut buf = [0u8; 4];
            for b in ch.encode_utf8(&mut buf).as_bytes() {
                out.push_str(&format!("%{b:02X}"));
            }
        }
    }
    out
}
