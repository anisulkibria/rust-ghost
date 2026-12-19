//! `{{reading_time}}`, `{{page_url}}`, `{{encode}}`, `{{json}}`, `{{plural}}`, `{{t}}`.

use super::*;

// ---------------------------------------------------------------------------
// reading_time / page_url / encode / json / plural / t
// ---------------------------------------------------------------------------

pub struct ReadingTime;
impl HelperDef for ReadingTime {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let this = current_value(rc, ctx);
        // reading time is only meaningful on a post
        if !is_post(&this) {
            return Ok(());
        }
        let minutes = this.get("reading_time").and_then(|v| v.as_i64()).unwrap_or(0);

        // the labels are overridable so themes can translate them
        let text = if minutes < 1 {
            hash_str(h, "seconds").unwrap_or_else(|| "< 1 min read".into())
        } else if minutes == 1 {
            hash_str(h, "minute").unwrap_or_else(|| "1 min read".into())
        } else {
            hash_str(h, "minutes").unwrap_or_else(|| "% min read".into())
        };
        write_out(rc, out, &text.replace('%', &minutes.to_string()), false)
    }
}

pub struct PageUrl;
impl HelperDef for PageUrl {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let relative = root_get(rc, ctx, "relativeUrl").as_str().unwrap_or("/").to_string();
        let pagination = root_get(rc, ctx, "pagination");
        let base = paginated_base(&relative);

        // the argument is a page number, or "next"/"prev" to read it off the
        // pagination object
        let arg = h.param(0).map(|p| p.value().clone()).unwrap_or(json!(1));
        let page: Option<i64> = match &arg {
            Value::String(s) if s == "next" => pagination.get("next").and_then(|v| v.as_i64()),
            Value::String(s) if s == "prev" => pagination.get("prev").and_then(|v| v.as_i64()),
            Value::String(s) => s.trim().parse().ok(),
            other => other.as_i64(),
        };
        let Some(page) = page else {
            return Ok(());
        };
        write_out(rc, out, &paginated_url(&base, page), false)
    }
}

pub struct Encode;
impl HelperDef for Encode {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        _ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let s = h.param(0).map(|p| value_to_plain(p.value())).unwrap_or_default();
        write_out(rc, out, &encode_uri_component(&s), false)
    }
}

pub struct JsonHelper;
impl HelperDef for JsonHelper {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        // `{{json foo}}` serialises the value; `{{json a=1 b=2}}` the hash
        let payload = if h.hash().is_empty() {
            h.param(0).map(|p| p.value().clone()).unwrap_or_else(|| current_value(rc, ctx))
        } else {
            Value::Object(h.hash().iter().map(|(k, v)| ((*k).to_string(), v.value().clone())).collect())
        };
        // the output lands inside <script>, so the characters that could
        // close the tag early are escaped
        let serialized = payload
            .to_string()
            .replace('<', "\\u003C")
            .replace('>', "\\u003E")
            .replace('&', "\\u0026")
            .replace('\u{2028}', "\\u2028")
            .replace('\u{2029}', "\\u2029");
        write_out(rc, out, &serialized, false)
    }
}

/// `{{plural total empty='No posts' singular='% post' plural='% posts'}}`
pub struct Plural;
impl HelperDef for Plural {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        _ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let (Some(empty), Some(singular), Some(plural)) =
            (hash_str(h, "empty"), hash_str(h, "singular"), hash_str(h, "plural"))
        else {
            tracing::warn!("all values must be defined for empty, singular and plural");
            return Ok(());
        };

        let number = h
            .param(0)
            .map(|p| p.value())
            .and_then(|v| v.as_i64().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok())))
            .unwrap_or(0);

        let text = match number {
            0 => empty,
            1 => singular,
            _ => plural,
        };
        write_out(rc, out, &text.replace('%', &number.to_string()), false)
    }
}

/// `{{t "key" binding=value}}`. Ghost returns a plain string here (not a
/// SafeString) so that `{{t}}` escapes and `{{{t}}}` does not, and so that it
/// composes as a subexpression: `{{tags prefix=(t " on ")}}`.
/// Every language's strings, so one registry can render any of them.
///
/// Keyed by locale code; `""` holds the site default's strings, which is what
/// a single-language site has and the only entry it needs.
pub type Translations = Arc<HashMap<String, HashMap<String, String>>>;

/// `{{t "string"}}` — a theme string in the language of the page being
/// rendered.
///
/// The language is read off the render root rather than baked in at
/// registration. It used to be baked in, which is why a site could only ever
/// be in one language until it was restarted: `load_and_activate` compiled
/// the theme with exactly one locale file's strings and the registry is
/// shared by every request. Now the registry carries all of them and each
/// request picks.
pub struct Translate {
    pub translations: Translations,
}
impl HelperDef for Translate {
    fn call_inner<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
    ) -> Result<handlebars::ScopedJson<'rc>, handlebars::RenderError> {
        let key = h.param(0).and_then(|p| p.value().as_str()).unwrap_or_default().to_string();
        if key.is_empty() {
            return Ok(handlebars::ScopedJson::Derived(json!("")));
        }
        // The request's language, then the site default's strings, then the
        // key itself. A page in a language whose locale file is missing a
        // string shows the English (or key) text rather than a blank.
        let requested = root_get(rc, ctx, "locale").as_str().unwrap_or_default().to_string();
        let lookup = |code: &str| {
            self.translations
                .get(code)
                .and_then(|map| map.get(&key))
                .filter(|t| !t.is_empty())
                .cloned()
        };
        // Ghost's locale files list every string with an empty value until
        // it is actually translated, and fall back to the key itself.
        let mut s = lookup(&requested).or_else(|| lookup("")).unwrap_or(key);
        for (k, v) in h.hash() {
            s = s.replace(&format!("{{{}}}", k), &value_to_plain(v.value()));
        }
        Ok(handlebars::ScopedJson::Derived(Value::String(s)))
    }
}
