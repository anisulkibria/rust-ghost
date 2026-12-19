//! Ghost Handlebars helpers. Each helper mirrors the semantics of its
//! counterpart in ghost/core/core/frontend/helpers/*.
use handlebars::{
    Context, Handlebars, Helper, HelperDef, HelperResult, Output, RenderContext,
    Renderable,
};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::sync::Arc;

use crate::util::{current_resource, current_value, root_get, write_out};

mod content;
mod images;
mod date;
mod logic;
mod navigation;
mod text;
mod head;
mod misc;
mod members;
mod blocks;
pub use content::*;
pub use images::*;
pub use date::*;
pub use logic::*;
pub use navigation::*;
pub use text::*;
pub use head::*;
pub use misc::*;
pub use members::*;
pub use blocks::*;

// ---------------------------------------------------------------------------
// shared predicates — ports of frontend/services/data/checks.js and
// @tryghost/helpers utils/visibility.js
// ---------------------------------------------------------------------------

/// Ghost identifies resource kinds structurally, by which keys are present.
fn has_keys(v: &Value, keys: &[&str]) -> bool {
    let Value::Object(m) = v else { return false };
    keys.iter().all(|k| m.contains_key(*k))
}

fn is_post(v: &Value) -> bool {
    has_keys(v, &["html", "title", "slug"])
}

fn is_newsletter(v: &Value) -> bool {
    has_keys(v, &["name", "subscribe_on_signup", "visibility"])
}

/// `visibility.filter` — a comma-separated list, defaulting to "public".
/// Items without a visibility of their own are kept only when the list
/// includes "public"; "all" keeps everything.
fn visibility_keeps(item: &Value, visibility: Option<&str>) -> bool {
    let list: Vec<&str> = visibility
        .filter(|v| !v.trim().is_empty())
        .map(|v| v.split(',').map(str::trim).collect())
        .unwrap_or_else(|| vec!["public"]);
    if list.contains(&"all") {
        return true;
    }
    match item.get("visibility").and_then(|v| v.as_str()).filter(|s| !s.is_empty()) {
        Some(vis) => list.contains(&vis),
        None => list.contains(&"public"),
    }
}

/// A hash option parsed the way Ghost does (`parseInt(x, 10) || fallback`),
/// so both `limit=3` and `limit="3"` work and 0/garbage means "unset".
fn hash_count(h: &Helper<'_>, key: &str) -> Option<usize> {
    let v = h.hash_get(key)?.value();
    let n = v
        .as_i64()
        .or_else(|| v.as_str().and_then(|s| s.trim().parse::<i64>().ok()))?;
    (n > 0).then_some(n as usize)
}

/// Whether a flag-style hash option is on. Ghost treats the string
/// `"false"` as off, matching how themes write `absolute="false"`.
fn hash_flag(h: &Helper<'_>, key: &str) -> bool {
    match h.hash_get(key).map(|v| v.value()) {
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) => !s.is_empty() && s != "false",
        Some(Value::Null) | None => false,
        Some(_) => true,
    }
}

/// A string hash option, present only when it really is a string (Ghost
/// guards most of these with `isString`).
fn hash_str(h: &Helper<'_>, key: &str) -> Option<String> {
    h.hash_get(key).and_then(|v| v.value().as_str()).map(str::to_string)
}

/// A hash option as its raw JSON value, for the few helpers that have to
/// tell `count=false` from `count="false"` from an absent `count`.
fn hash_value(h: &Helper<'_>, key: &str) -> Option<Value> {
    h.hash_get(key).map(|v| v.value().clone())
}

// ---------------------------------------------------------------------------
// shared deps
// ---------------------------------------------------------------------------

/// Callback computing a resource's public URL (wired to the router tree).
pub type UrlResolver = Arc<dyn Fn(&Value) -> String + Send + Sync>;

#[derive(Clone)]
pub struct HelperDeps {
    pub pool: Arc<vuuut_db::Db>,
    pub runtime: tokio::runtime::Handle,
    pub url_resolver: UrlResolver,
    /// theme asset path ("css/screen.css") → hash
    pub asset_hashes: Arc<HashMap<String, String>>,
    /// cache-busting hash for asset paths with no file of their own
    pub global_asset_hash: String,
    pub theme_dir: std::path::PathBuf,
    pub site_origin: String,
    /// public Content API key, for `{{content_api_key}}`
    pub content_api_key: String,
}

// ---------------------------------------------------------------------------
// registration
// ---------------------------------------------------------------------------


/// Register the Ghost helper set onto a registry.
pub fn register_all(
    hb: &mut Handlebars<'_>,
    deps: &HelperDeps,
    translations: HashMap<String, HashMap<String, String>>,
    blocks: BlockStore,
) {
    hb.register_helper("blockHelperMissing", Box::new(BlockHelperMissing));
    hb.register_helper("helperMissing", Box::new(HelperMissing));

    // functional
    hb.register_helper("foreach", Box::new(Foreach));
    hb.register_helper("is", Box::new(Is));
    hb.register_helper("has", Box::new(Has));
    hb.register_helper("match", Box::new(Match));

    // data
    hb.register_helper("content", Box::new(Content));
    hb.register_helper("excerpt", Box::new(Excerpt));
    hb.register_helper("title", Box::new(Title));
    hb.register_helper("url", Box::new(UrlHelper));
    hb.register_helper("img_url", Box::new(ImgUrl));
    hb.register_helper("date", Box::new(DateHelper));
    hb.register_helper("tags", Box::new(TagsList { is_authors: false }));
    hb.register_helper("authors", Box::new(TagsList { is_authors: true }));
    hb.register_helper("navigation", Box::new(Navigation));
    hb.register_helper("social_accounts", Box::new(SocialAccounts));
    hb.register_helper("social_url", Box::new(SocialUrl { fixed_platform: None }));
    // deprecated single-platform aliases, still used by older themes
    hb.register_helper("facebook_url", Box::new(SocialUrl { fixed_platform: Some("facebook") }));
    hb.register_helper("twitter_url", Box::new(SocialUrl { fixed_platform: Some("twitter") }));
    hb.register_helper("link", Box::new(LinkHelper));
    hb.register_helper("readable_url", Box::new(ReadableUrl));

    // utility
    hb.register_helper("body_class", Box::new(BodyClass));
    hb.register_helper("post_class", Box::new(PostClass));
    hb.register_helper("link_class", Box::new(LinkClass));
    // Vuuut's names, and Ghost's for Ghost themes: the same helpers.
    hb.register_helper("vuuut_head", Box::new(VuuutHead));
    hb.register_helper("vuuut_foot", Box::new(VuuutFoot));
    hb.register_helper("ghost_head", Box::new(VuuutHead));
    hb.register_helper("ghost_foot", Box::new(VuuutFoot));
    hb.register_helper("concat", Box::new(Concat));
    hb.register_helper("slider", Box::new(SliderHelper));
    hb.register_helper("table", Box::new(TableHelper));
    hb.register_helper("poll", Box::new(PollHelper));
    hb.register_helper("review_list", Box::new(ReviewListHelper));
    hb.register_helper("calendar", Box::new(CalendarHelper));
    hb.register_helper("map", Box::new(MapHelper));
    hb.register_helper("mega_menu", Box::new(MegaMenuHelper));
    hb.register_helper("length", Box::new(Length));
    hb.register_helper("split", Box::new(SplitHelper));
    hb.register_helper("encode", Box::new(Encode));
    hb.register_helper("json", Box::new(JsonHelper));
    hb.register_helper("plural", Box::new(Plural));
    hb.register_helper("pagination", Box::new(Pagination));
    hb.register_helper("page_url", Box::new(PageUrl));
    hb.register_helper("reading_time", Box::new(ReadingTime));
    hb.register_helper("color_to_rgba", Box::new(ColorToRgba));
    hb.register_helper("contrast_text_color", Box::new(ContrastTextColor));
    hb.register_helper("raw", Box::new(RawHelper));
    hb.register_helper("log", Box::new(LogHelper));
    hb.register_helper("meta_title", Box::new(MetaTitle));
    hb.register_helper("meta_description", Box::new(MetaDescription));

    // i18n — `translate` is the long-form name of the same helper
    let translations = Arc::new(translations);
    hb.register_helper("t", Box::new(Translate { translations: translations.clone() }));
    hb.register_helper("translate", Box::new(Translate { translations }));

    // express-hbs block/contentFor pair
    hb.register_helper("block", Box::new(BlockHelper { blocks: blocks.clone() }));
    hb.register_helper("contentFor", Box::new(ContentFor { blocks }));

    // members-era
    hb.register_helper("search", Box::new(SearchHelper));
    hb.register_helper("comments", Box::new(CommentsHelper));
    hb.register_helper("comment_count", Box::new(CommentCount));
    hb.register_helper("tiers", Box::new(TiersHelper));
    hb.register_helper("price", Box::new(PriceHelper));
    hb.register_helper("total_members", Box::new(TotalMembers { paid: false }));
    hb.register_helper("total_paid_members", Box::new(TotalMembers { paid: true }));
    hb.register_helper("cancel_link", Box::new(CancelLink));
    hb.register_helper("recommendations", Box::new(Recommendations::new(deps.clone())));
    hb.register_helper("content_api_url", Box::new(ContentApi { is_url: true, key: String::new() }));
    hb.register_helper(
        "content_api_key",
        Box::new(ContentApi { is_url: false, key: deps.content_api_key.clone() }),
    );

    // asset helper needs theme state
    hb.register_helper(
        "asset",
        Box::new(AssetHelper {
            hashes: deps.asset_hashes.clone(),
            site_origin: deps.site_origin.clone(),
            global_hash: deps.global_asset_hash.clone(),
        }),
    );

    // helpers with side deps
    hb.register_helper("get", Box::new(crate::get_helper::GetHelper::new(deps.clone())));
    hb.register_helper("prev_post", Box::new(crate::get_helper::PrevNextPost::new(deps.clone(), true)));
    hb.register_helper("next_post", Box::new(crate::get_helper::PrevNextPost::new(deps.clone(), false)));

    hb.register_helper("collection", Box::new(crate::get_helper::CollectionHelper::new(deps.clone())));
}

pub struct Noop;
impl HelperDef for Noop {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        _rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let _ = (h, r, ctx, out);
        Ok(())
    }
}

#[cfg(test)]
mod social_tests {
    use super::*;

    #[test]
    fn builds_hrefs_from_handles_and_urls() {
        let site = json!({
            "facebook": "ghostorg",
            "twitter": "@ghost",
            "bluesky": "https://bsky.app/profile/ghost.org",
            "youtube": "@ghostcms",
            "instagram": "   ",
            "linkedin": "company/ghost",
        });
        let got: Vec<(String, String)> = SocialAccounts::accounts(&site)
            .iter()
            .map(|a| (a["type"].as_str().unwrap().into(), a["href"].as_str().unwrap().into()))
            .collect();

        // the order is the canonical one from Ghost's social_accounts helper
        assert_eq!(
            got,
            vec![
                ("x".to_string(), "https://x.com/ghost".to_string()),
                ("facebook".into(), "https://www.facebook.com/ghostorg".into()),
                ("linkedin".into(), "https://www.linkedin.com/company/ghost".into()),
                ("bluesky".into(), "https://bsky.app/profile/ghost.org".into()),
                ("youtube".into(), "https://www.youtube.com/@ghostcms".into()),
            ]
        );
    }

    #[test]
    fn no_accounts_configured_yields_nothing() {
        assert!(SocialAccounts::accounts(&json!({ "title": "A blog" })).is_empty());
        assert!(SocialAccounts::accounts(&Value::Null).is_empty());
    }
}
