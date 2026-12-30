//! The general pages of an app, at the top of the site.
//!
//! An app lives in a folder of its own: the projects of a portfolio are at
//! `/portfolio/{slug}/`. Some of the pages it makes are not about its things
//! but about the whole site, though: About, Contact, Services. Those belong
//! at `/about/` and `/contact/`, where a site has them.
//!
//! Each app lists such pages in a [`Pages`]. One of them is at the top when
//! the app is on, its setting says so, and nothing else of the site has that
//! address: a page somebody wrote, a route, a redirect, another app. What has
//! is looked up by `vuuut_api::top_pages` and kept in the settings cache under
//! [`TAKEN`]. A page whose address is taken stays in the app's folder.
//!
//! Both addresses are always understood. The one in the folder redirects to
//! the top while the page is there.

/// The settings cache answers this with the pages whose address at the top is
/// taken, separated by spaces. It is worked out while the site runs and never
/// stored.
pub const TAKEN: &str = "taken_addresses";

/// An app's general pages, as they are named in its folder.
#[derive(Debug, Clone, Copy)]
pub struct Pages {
    /// The setting that switches the app on.
    pub enabled: &'static str,
    /// The setting that puts the pages at the top.
    pub setting: &'static str,
    /// `about` is one page; `services/*` is each page below it.
    pub list: &'static [&'static str],
}

/// Every app that has them.
pub const ALL: &[&Pages] =
    &[&crate::portfolio::TOP_PAGES, &crate::ims::TOP_PAGES, &crate::properties::TOP_PAGES, &crate::ecom::TOP_PAGES];

/// Those of an app's pages that are at the top now.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Top(Vec<&'static str>);

impl Top {
    pub fn read(pages: &Pages, get: impl Fn(&str) -> Option<String>) -> Top {
        let is = |key: &str, words: [&str; 2]| get(key).is_some_and(|v| words.contains(&v.trim().trim_matches('"')));
        if !is(pages.enabled, ["true", "1"]) || is(pages.setting, ["false", "0"]) {
            return Top::default();
        }
        // Not looked up yet: the folder is the address that is always right.
        let Some(taken) = get(TAKEN) else { return Top::default() };
        Top(pages.list.iter().copied().filter(|p| !taken.split(' ').any(|t| t == *p)).collect())
    }

    /// The address of the page `tail` of the app's folder (`contact/`,
    /// `services/design/?sent=1`), when that page is at the top.
    pub fn address(&self, tail: &str) -> Option<String> {
        let (path, rest) = tail.split_at(tail.find(['?', '#']).unwrap_or(tail.len()));
        let path = path.trim_end_matches('/');
        let (first, below) = path.split_once('/').unwrap_or((path, ""));
        let here = |p: &&str| match p.strip_suffix("/*") {
            Some(p) => p == first && !below.is_empty() && !below.contains('/'),
            None => *p == first && below.is_empty(),
        };
        (!first.is_empty() && self.0.iter().any(here)).then(|| format!("/{path}/{rest}"))
    }

    /// The other way round: `/contact/` is the page `contact/`. Only with the
    /// slash at the end, as the site first redirects an address without one.
    pub fn page<'a>(&self, public: &'a str) -> Option<&'a str> {
        let page = public.strip_prefix('/')?;
        (self.address(page)? == public).then_some(page)
    }
}

/// Where links to the apps lead now, for the menus: those keep the address
/// they were typed with, which may be from before an app moved.
#[derive(Debug, Clone, Default)]
pub struct Links {
    portfolio: Option<crate::portfolio::Paths>,
    ims: Option<crate::ims::Paths>,
    properties: Option<crate::properties::Paths>,
    ecom: Option<crate::ecom::Paths>,
}

impl Links {
    pub fn read(get: impl Fn(&str) -> Option<String>) -> Links {
        let on = |p: &Pages| get(p.enabled).is_some_and(|v| matches!(v.trim(), "true" | "1"));
        Links {
            portfolio: on(&crate::portfolio::TOP_PAGES).then(|| crate::portfolio::Paths::read(&get)),
            ims: on(&crate::ims::TOP_PAGES).then(|| crate::ims::Paths::read(&get)),
            properties: on(&crate::properties::TOP_PAGES).then(|| crate::properties::Paths::read(&get)),
            ecom: on(&crate::ecom::TOP_PAGES).then(|| crate::ecom::Paths::read(&get)),
        }
    }

    /// `/portfolio/contact/` is `/contact/`. Any other link comes back as it is.
    pub fn now(&self, url: &str) -> String {
        if !url.starts_with('/') || url.starts_with("//") {
            return url.into();
        }
        let (path, rest) = url.split_at(url.find(['?', '#']).unwrap_or(url.len()));
        let own = |folder: &str| path.starts_with(folder).then(|| path.to_string());
        let found = None
            .or_else(|| {
                let p = self.portfolio.as_ref()?;
                own("/portfolio/").or_else(|| p.internal_path(path)).map(|i| p.public_path(&i))
            })
            .or_else(|| {
                let p = self.ims.as_ref()?;
                own("/institute/").or_else(|| p.internal_path(path)).map(|i| p.public_path(&i))
            })
            .or_else(|| {
                let p = self.properties.as_ref()?;
                own("/properties/").or_else(|| p.internal_path(path)).map(|i| p.public_path(&i))
            })
            .or_else(|| {
                let p = self.ecom.as_ref()?;
                own("/shop/").or_else(|| p.internal_path(path)).map(|i| p.public_path(&i))
            });
        found.map_or_else(|| url.into(), |address| format!("{address}{rest}"))
    }

    /// The same for every link in a page made with the page builder.
    pub fn in_html(&self, html: &str) -> String {
        const HREF: &str = "href=\"";
        let mut out = String::with_capacity(html.len());
        let mut rest = html;
        while let Some((before, after)) = rest.split_once(HREF) {
            let (url, tail) = after.split_at(after.find('"').unwrap_or(after.len()));
            out.push_str(before);
            out.push_str(HREF);
            out.push_str(&self.now(url));
            rest = tail;
        }
        out + rest
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn site(settings: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = settings.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        move |k| map.get(k).cloned()
    }

    #[test]
    fn no_two_apps_want_the_same_address() {
        let mut seen = std::collections::HashSet::new();
        for page in ALL.iter().flat_map(|p| p.list) {
            assert!(seen.insert(*page), "{page} is on two lists");
            assert_eq!(page.trim_end_matches("/*"), crate::directory::slugify_ascii(page.trim_end_matches("/*")));
        }
    }

    #[test]
    fn general_pages_are_at_the_top_and_projects_in_the_folder() {
        let p = crate::portfolio::Paths::read(site(&[
            ("portfolio_enabled", "true"),
            ("portfolio_base_path", "projects"),
            (TAKEN, ""),
        ]));
        for (internal, public) in [
            ("/portfolio/", "/projects/"),
            ("/portfolio", "/projects"),
            ("/portfolio/vuuut/", "/projects/vuuut/"),
            ("/portfolio/category/web/", "/projects/category/web/"),
            ("/portfolio/assets/1/portfolio.css", "/projects/assets/1/portfolio.css"),
            ("/portfolio/contact/", "/contact/"),
            ("/portfolio/contact/?sent=1#form", "/contact/?sent=1#form"),
            ("/portfolio/services/", "/services/"),
            ("/portfolio/services/web-design/", "/services/web-design/"),
            ("/portfolio/team/ada/", "/team/ada/"),
        ] {
            assert_eq!(p.public_path(internal), public);
            if !public.contains('?') {
                assert_eq!(p.internal_path(public).as_deref(), Some(internal));
            }
        }
        // One hop from the old address, whatever it lacks.
        assert_eq!(p.public_path("/portfolio/contact"), "/contact/");
        // `/team/` is nobody's list, and a page of one's own may be there.
        assert_eq!(p.internal_path("/team/"), None);
        assert_eq!(p.internal_path("/contact"), None);
        assert_eq!(p.internal_path("/contact/more/"), None);
        assert_eq!(p.internal_path("/services/web/more/"), None);
        assert_eq!(p.internal_path("//contact/"), None);
        assert_eq!(p.internal_path("/"), None);
        assert_eq!(p.internal_path(""), None);
        // The address in the folder is still understood.
        assert_eq!(p.internal_path("/projects/contact/").as_deref(), Some("/portfolio/contact/"));
    }

    #[test]
    fn a_page_stays_in_the_folder_when_its_address_is_taken_or_unknown() {
        let on = ("portfolio_enabled", "true");
        let read = |s: &[(&str, &str)]| crate::portfolio::Paths::read(site(s));
        let p = read(&[on, (TAKEN, "about services/*")]);
        assert_eq!(p.public_path("/portfolio/about/"), "/portfolio/about/");
        assert_eq!(p.public_path("/portfolio/services/web/"), "/portfolio/services/web/");
        assert_eq!(p.public_path("/portfolio/services/"), "/services/");
        assert_eq!(p.internal_path("/about/"), None);
        for settings in [
            vec![on],
            vec![on, (TAKEN, ""), ("portfolio_top_pages", "false")],
            vec![("portfolio_enabled", "false"), (TAKEN, "")],
        ] {
            assert_eq!(read(&settings).public_path("/portfolio/contact/"), "/portfolio/contact/", "{settings:?}");
        }
    }

    #[test]
    fn a_menu_follows_the_apps() {
        let links = Links::read(site(&[
            ("portfolio_enabled", "true"),
            ("portfolio_base_path", "projects"),
            ("ims_enabled", "true"),
            ("ecom_enabled", "true"),
            ("ecom_base_path", "store"),
            ("ecom_product_path", "store"),
            (TAKEN, "about"),
        ]));
        for (typed, now) in [
            ("/portfolio/", "/projects/"),
            ("/portfolio/contact/?a=1", "/contact/?a=1"),
            ("/projects/contact/", "/contact/"),
            ("/projects/about/", "/projects/about/"),
            ("/portfolio/about/", "/projects/about/"),
            ("/institute/admissions/", "/admissions/"),
            ("/institute/admissions/status/", "/admissions/status/"),
            ("/institute/", "/institute/"),
            ("/shop/policies/refund/", "/policies/refund/"),
            ("/store/cart/", "/store/cart/"),
            // Not on, not theirs, not here.
            ("/properties/agents/", "/properties/agents/"),
            ("/about/", "/about/"),
            ("/", "/"),
            ("#work", "#work"),
            ("https://example.com/portfolio/contact/", "https://example.com/portfolio/contact/"),
            ("//example.com/portfolio/contact/", "//example.com/portfolio/contact/"),
        ] {
            assert_eq!(links.now(typed), now, "{typed}");
        }
        let page = r##"<p>é href</p><a class="b" href="/portfolio/contact/">Hire me</a> <a href="#x">x</a><a href="/portfolio/vuuut/">"##;
        let now =
            r##"<p>é href</p><a class="b" href="/contact/">Hire me</a> <a href="#x">x</a><a href="/projects/vuuut/">"##;
        assert_eq!(links.in_html(page), now);
        assert_eq!(links.in_html(r#"<a href="/portfolio/"#), r#"<a href="/projects/"#);
    }
}
