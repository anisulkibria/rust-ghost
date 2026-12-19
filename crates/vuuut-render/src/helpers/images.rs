//! `{{img_url}}` and `{{asset}}`.

use super::*;

// ---------------------------------------------------------------------------
// img_url / asset
// ---------------------------------------------------------------------------

pub struct ImgUrl;
impl HelperDef for ImgUrl {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        // {{img_url}} with no argument is a theme bug in Ghost; an argument
        // that resolves to null is a legitimately unset image.
        let Some(param) = h.param(0) else {
            tracing::warn!("attribute is required e.g. {{{{img_url feature_image}}}}");
            return Ok(());
        };
        let Some(path) = param.value().as_str() else {
            return Ok(());
        };
        if path.is_empty() {
            return Ok(());
        }

        let origin = root_get(rc, ctx, "site.url").as_str().unwrap_or_default().to_string();
        let origin = origin.trim_end_matches('/').to_string();
        let size = hash_str(h, "size");
        let format = hash_str(h, "format");
        let sizes = root_get(rc, ctx, "config.image_sizes");
        let absolute = hash_flag(h, "absolute");

        let remote=root_get(rc,ctx,"config.storage_image_prefix");
        let local=remote.as_str().filter(|prefix|!prefix.is_empty()).and_then(|prefix|path.strip_prefix(prefix)).map(|rest|format!("/content/images/{rest}"));
        let path=if size.is_some()||format.is_some(){local.as_deref().unwrap_or(path)}else{path};

        // external images are passed through untouched, except that Unsplash
        // honours the requested size and format via query parameters
        if !is_internal_image(path, &origin) {
            let url = if path.contains("images.unsplash.com") {
                unsplash_url(path, &sizes, size.as_deref(), format.as_deref())
            } else {
                path.to_string()
            };
            return write_out(rc, out, &url, false);
        }

        let mut url = image_with_size(path, &sizes, size.as_deref(), format.as_deref());
        // Three shapes reach this helper: image fields from serializers, which
        // already carry the base path; literal paths written by a theme, which
        // do not; and fields holding a full URL under our own origin.
        // `base_asset` resolves all three onto one browser-ready path without
        // ever applying the prefix twice.
        match url.strip_prefix(origin.as_str()).filter(|_| !origin.is_empty()) {
            Some(rest) => url = ensure_leading_slash(rest),
            None if !url.starts_with("http") => {
                url = vuuut_core::url::base_asset(&ensure_leading_slash(&url))
            }
            None => {}
        }
        if absolute {
            url = vuuut_core::url::absolute(&origin, &url);
        }
        write_out(rc, out, &url, false)
    }
}

pub(crate) fn ensure_leading_slash(s: &str) -> String {
    if s.starts_with('/') {
        s.to_string()
    } else {
        format!("/{s}")
    }
}

/// Ghost's `detectInternalImage`: anything relative, or absolute under our
/// own origin, is served by us.
pub(crate) fn is_internal_image(url: &str, origin: &str) -> bool {
    let is_absolute = url.starts_with("http://") || url.starts_with("https://");
    if is_absolute {
        return !origin.is_empty() && url.starts_with(origin);
    }
    // "//host/path" is protocol-relative, i.e. external
    !url.starts_with("//")
}

/// Look a named size up in `@config.image_sizes`, which we flatten into a
/// list of `{name, width, height}`.
pub(crate) fn find_image_size(sizes: &Value, name: &str) -> Option<(Option<u64>, Option<u64>)> {
    let entry = sizes
        .as_array()?
        .iter()
        .find(|s| s.get("name").and_then(|n| n.as_str()) == Some(name))?;
    let width = entry.get("width").and_then(|w| w.as_u64()).filter(|w| *w > 0);
    let height = entry.get("height").and_then(|w| w.as_u64()).filter(|h| *h > 0);
    (width.is_some() || height.is_some()).then_some((width, height))
}

pub(crate) const TRANSFORMABLE_FORMATS: &[&str] = &["avif", "gif", "jpg", "jpeg", "png", "webp"];

/// Port of `getImageWithSize`: `/content/images/x.png` with size "m"
/// becomes `/content/images/size/w720/x.png`.
pub(crate) fn image_with_size(path: &str, sizes: &Value, size: Option<&str>, format: Option<&str>) -> String {
    const PREFIX: &str = "/content/images";
    let Some(size) = size else {
        return path.to_string();
    };
    let Some((width, height)) = find_image_size(sizes, size) else {
        return path.to_string();
    };
    let Some((before, after)) = path.split_once(PREFIX) else {
        return path.to_string();
    };
    if after.is_empty() {
        return path.to_string();
    }
    let dir = format!(
        "{}{}",
        width.map(|w| format!("w{w}")).unwrap_or_default(),
        height.map(|h| format!("h{h}")).unwrap_or_default()
    );
    let fmt = format
        .filter(|f| TRANSFORMABLE_FORMATS.contains(&f.to_ascii_lowercase().as_str()))
        .map(|f| format!("/format/{f}"))
        .unwrap_or_default();
    format!("{before}{PREFIX}/size/{dir}{fmt}{after}")
}

/// Unsplash serves its own transforms, so size and format become `w`/`h`/`fm`
/// query parameters rather than a path segment.
pub(crate) fn unsplash_url(path: &str, sizes: &Value, size: Option<&str>, format: Option<&str>) -> String {
    let (base, query) = path.split_once('?').unwrap_or((path, ""));
    let mut params: Vec<(String, String)> = query
        .split('&')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let (k, v) = p.split_once('=').unwrap_or((p, ""));
            (k.to_string(), v.to_string())
        })
        .collect();
    let mut set = |key: &str, value: String| {
        match params.iter_mut().find(|(k, _)| k == key) {
            Some(slot) => slot.1 = value,
            None => params.push((key.to_string(), value)),
        }
    };

    if let Some(f) = format {
        let f = f.to_ascii_lowercase();
        let f = if f == "jpeg" { "jpg".to_string() } else { f };
        if ["avif", "gif", "jpg", "png", "webp"].contains(&f.as_str()) {
            set("fm", f);
        }
    }
    if let Some((width, height)) = size.and_then(|s| find_image_size(sizes, s)) {
        params.retain(|(k, _)| k != "w" && k != "h");
        if let Some(w) = width {
            params.push(("w".into(), w.to_string()));
        }
        if let Some(hgt) = height {
            params.push(("h".into(), hgt.to_string()));
        }
    }

    if params.is_empty() {
        return base.to_string();
    }
    let q: Vec<String> = params.iter().map(|(k, v)| format!("{k}={v}")).collect();
    format!("{base}?{}", q.join("&"))
}

pub struct AssetHelper {
    pub hashes: Arc<HashMap<String, String>>,
    pub site_origin: String,
    /// Used when a path has no file of its own to hash, so the URL is still
    /// cache-busted the way Ghost's global asset hash does it.
    pub global_hash: String,
}
impl HelperDef for AssetHelper {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        _ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let Some(path) = h.param(0).and_then(|p| p.value().as_str()).filter(|p| !p.is_empty()) else {
            tracing::warn!("the {{{{asset}}}} helper must be passed a path");
            return Ok(());
        };

        // the favicon is served from its own route, not from the theme
        if path.trim_start_matches('/').starts_with("favicon.") {
            return write_out(rc, out, &vuuut_core::url::base("/favicon.ico"), false);
        }

        // Themes write the path both ways — `{{asset "built/x.js"}}` and
        // `{{asset "/built/x.js"}}` — and Ghost takes either. Without this,
        // the second form becomes `/assets//built/x.js` and 404s.
        let path = path.trim_start_matches('/');

        // `public/...` and `asset...` are Ghost-owned paths served from the
        // site root; everything else is a theme asset under /assets/.
        let is_public = path.starts_with("public/");
        let is_theme_asset = !is_public && !path.starts_with("asset");

        let mut path = path.to_string();
        if hash_flag(h, "hasMinFile") {
            if let Some((stem, ext)) = path.rsplit_once('.') {
                path = format!("{stem}.min.{ext}");
            }
        }

        // an anchor has to stay after the cache-busting query
        let (path, anchor) = match path.split_once('#') {
            Some((p, a)) => (p.to_string(), format!("#{a}")),
            None => (path, String::new()),
        };

        let hash = self
            .hashes
            .get(&path)
            .map(|h| h[..10.min(h.len())].to_string())
            .unwrap_or_else(|| self.global_hash.clone());

        let mut url = vuuut_core::url::base(&if is_theme_asset {
            format!("/assets/{path}?v={hash}{anchor}")
        } else {
            format!("/{path}?v={hash}{anchor}")
        });
        if hash_flag(h, "absolute") {
            url = vuuut_core::url::absolute(&self.site_origin, &url);
        }
        write_out(rc, out, &url, false)
    }
}
