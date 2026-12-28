//! routes.yaml parsing (Ghost's dynamic routing config).
use serde::{Deserialize, Serialize};
use vuuut_core::{Result, VuuutError};

pub const DEFAULT_ROUTES_YAML: &str = "routes:\ncollections:\n  /:\n    permalink: /{slug}/\n    template: index\ntaxonomies:\n  tag: /tag/{slug}/\n  author: /author/{slug}/\n";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RouteSettings {
    #[serde(default)]
    pub routes: Vec<RouteEntry>,
    #[serde(default)]
    pub collections: Vec<CollectionEntry>,
    #[serde(default)]
    pub taxonomies: TaxonomyConfig,
}

impl RouteSettings {
    fn paths(&self) -> impl Iterator<Item = &str> {
        let collections = self.collections.iter().flat_map(|c| [c.path.as_str(), c.permalink.as_str()]);
        collections.chain([&self.taxonomies.tag, &self.taxonomies.author].into_iter().flatten().map(String::as_str))
    }

    /// The one folder all of the blog is in: its lists, its posts, its tags
    /// and its authors. Empty when it starts at the top of the address.
    pub fn folder(&self) -> String {
        let tag = self.taxonomies.tag_permalink();
        let author = self.taxonomies.author_permalink();
        let mut folder: Option<Vec<&str>> = None;
        for path in self.paths().chain([tag.as_str(), author.as_str()]) {
            let mut own: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
            if let Some(i) = own.iter().position(|s| s.contains('{') || s.starts_with(':')) {
                own.truncate(i);
            }
            folder = Some(match folder {
                None => own,
                Some(so_far) => so_far.into_iter().zip(own).take_while(|(a, b)| a == b).map(|(a, _)| a).collect(),
            });
        }
        folder.unwrap_or_default().join("/")
    }

    /// The same blog in another folder, or with `""` at the top again. Routes
    /// of the site's own (`/about/team/`) stay where they are.
    pub fn moved(&self, to: &str) -> RouteSettings {
        let from = self.folder();
        let to = to.trim_matches('/');
        let place = |path: &str| {
            let rest = path.trim_start_matches('/');
            let rest = rest.strip_prefix(from.as_str()).unwrap_or(rest).trim_start_matches('/');
            if to.is_empty() {
                format!("/{rest}")
            } else {
                format!("/{to}/{rest}")
            }
        };
        let mut moved = self.clone();
        for c in &mut moved.collections {
            c.path = place(&c.path);
            c.permalink = place(&c.permalink);
        }
        moved.taxonomies.tag = Some(place(&self.taxonomies.tag_permalink()));
        moved.taxonomies.author = Some(place(&self.taxonomies.author_permalink()));
        moved
    }
}

/// A `routes:` entry — either a channel or a template route.
/// In YAML it's a map { path: {...} }; we accept the common shapes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteEntry {
    pub path: String,
    #[serde(default)]
    pub template: Option<String>,
    #[serde(default)]
    pub templates: Vec<String>,
    #[serde(default)]
    pub filter: Option<String>,
    #[serde(default)]
    pub order: Option<String>,
    #[serde(default)]
    pub limit: Option<serde_yaml::Value>,
    #[serde(default)]
    pub data: Option<serde_yaml::Value>,
    #[serde(default)]
    pub content_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollectionEntry {
    pub path: String,
    pub permalink: String,
    #[serde(default)]
    pub template: Option<String>,
    #[serde(default)]
    pub templates: Vec<String>,
    #[serde(default)]
    pub filter: Option<String>,
    #[serde(default)]
    pub order: Option<String>,
    #[serde(default)]
    pub limit: Option<serde_yaml::Value>,
    #[serde(default)]
    pub data: Option<serde_yaml::Value>,
    #[serde(default)]
    pub rss: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TaxonomyConfig {
    #[serde(default)]
    pub tag: Option<String>,
    #[serde(default)]
    pub author: Option<String>,
}

impl TaxonomyConfig {
    pub fn tag_permalink(&self) -> String {
        self.tag.clone().unwrap_or_else(|| "/tag/{slug}/".into())
    }
    pub fn author_permalink(&self) -> String {
        self.author.clone().unwrap_or_else(|| "/author/{slug}/".into())
    }
}

/// Raw YAML shapes we tolerate: `{ "/path/": { ... } }` maps.
#[derive(Debug, Deserialize)]
struct RawYaml {
    #[serde(default)]
    routes: serde_yaml::Value,
    #[serde(default)]
    collections: serde_yaml::Value,
    #[serde(default)]
    taxonomies: serde_yaml::Value,
}

fn parse_entries(v: &serde_yaml::Value) -> Vec<(String, serde_yaml::Mapping)> {
    let mut out = Vec::new();
    if let serde_yaml::Value::Mapping(m) = v {
        for (k, val) in m {
            if let (serde_yaml::Value::String(path), inner) = (k, val) {
                let spec = match inner {
                    serde_yaml::Value::Mapping(inner) => inner.clone(),
                    serde_yaml::Value::Null => serde_yaml::Mapping::new(),
                    _ => serde_yaml::Mapping::new(),
                };
                out.push((path.clone(), spec));
            }
        }
    }
    out
}

fn get_str(m: &serde_yaml::Mapping, key: &str) -> Option<String> {
    m.get(serde_yaml::Value::String(key.into())).and_then(|v| v.as_str().map(str::to_string))
}

fn get_str_vec(m: &serde_yaml::Mapping, key: &str) -> Vec<String> {
    match m.get(serde_yaml::Value::String(key.into())) {
        Some(serde_yaml::Value::String(s)) => vec![s.clone()],
        Some(serde_yaml::Value::Sequence(seq)) => seq.iter().filter_map(|v| v.as_str().map(str::to_string)).collect(),
        _ => Vec::new(),
    }
}

/// Parse routes.yaml content. `template:` (string) and `templates:` (list)
/// both populate `templates` in YAML order.
pub fn parse_routes_yaml(yaml: &str) -> Result<RouteSettings> {
    let raw: RawYaml = serde_yaml::from_str(yaml).map_err(|e| VuuutError::BadRequest(format!("routes.yaml: {e}")))?;

    let mut settings = RouteSettings::default();

    for (path, spec) in parse_entries(&raw.routes) {
        settings.routes.push(RouteEntry {
            path,
            template: get_str(&spec, "template"),
            templates: {
                let mut t = get_str_vec(&spec, "templates");
                if let Some(one) = get_str(&spec, "template") {
                    t.insert(0, one);
                }
                t
            },
            filter: get_str(&spec, "filter"),
            order: get_str(&spec, "order"),
            limit: spec.get(serde_yaml::Value::String("limit".into())).cloned(),
            data: spec.get(serde_yaml::Value::String("data".into())).cloned(),
            content_type: get_str(&spec, "content_type"),
        });
    }

    for (path, spec) in parse_entries(&raw.collections) {
        let permalink = get_str(&spec, "permalink")
            .ok_or_else(|| VuuutError::BadRequest(format!("collection {path} requires a permalink")))?;
        if !permalink.contains("{slug}") && !permalink.contains("{id}") && !permalink.contains("{uuid}") {
            return Err(VuuutError::BadRequest(format!("collection {path} permalink must contain a {{param}}")));
        }
        settings.collections.push(CollectionEntry {
            path,
            permalink,
            template: get_str(&spec, "template"),
            templates: {
                let mut t = get_str_vec(&spec, "templates");
                if let Some(one) = get_str(&spec, "template") {
                    t.insert(0, one);
                }
                t
            },
            filter: get_str(&spec, "filter"),
            order: get_str(&spec, "order"),
            limit: spec.get(serde_yaml::Value::String("limit".into())).cloned(),
            data: spec.get(serde_yaml::Value::String("data".into())).cloned(),
            rss: spec.get(serde_yaml::Value::String("rss".into())).and_then(|v| v.as_bool()),
        });
    }

    if let serde_yaml::Value::Mapping(t) = raw.taxonomies {
        settings.taxonomies.tag =
            t.get(serde_yaml::Value::String("tag".into())).and_then(|v| v.as_str().map(str::to_string));
        settings.taxonomies.author =
            t.get(serde_yaml::Value::String("author".into())).and_then(|v| v.as_str().map(str::to_string));
    }

    Ok(settings)
}

/// Write settings back out as routes.yaml, in Ghost's shape: each section a
/// map keyed by path. One `template` is written as `template:`, several as
/// `templates:`. A route with a filter is a channel, and says so with
/// `controller: channel` so Ghost reads the file the same way this does.
pub fn to_yaml(settings: &RouteSettings) -> String {
    use serde_yaml::{Mapping, Value};
    fn put(m: &mut Mapping, key: &str, value: Option<Value>) {
        if let Some(v) = value {
            m.insert(key.into(), v);
        }
    }
    fn templates(m: &mut Mapping, list: &[String]) {
        match list {
            [] => {}
            [one] => put(m, "template", Some(one.clone().into())),
            many => put(m, "templates", Some(many.iter().cloned().map(Value::from).collect::<Vec<_>>().into())),
        }
    }
    let section = |m: Mapping| if m.is_empty() { Value::Null } else { Value::Mapping(m) };

    let mut routes = Mapping::new();
    for r in &settings.routes {
        let mut m = Mapping::new();
        if r.filter.is_some() {
            put(&mut m, "controller", Some("channel".into()));
        }
        templates(&mut m, &r.templates);
        put(&mut m, "filter", r.filter.clone().map(Value::from));
        put(&mut m, "order", r.order.clone().map(Value::from));
        put(&mut m, "limit", r.limit.clone());
        put(&mut m, "data", r.data.clone());
        put(&mut m, "content_type", r.content_type.clone().map(Value::from));
        routes.insert(r.path.clone().into(), section(m));
    }
    let mut collections = Mapping::new();
    for c in &settings.collections {
        let mut m = Mapping::new();
        put(&mut m, "permalink", Some(c.permalink.clone().into()));
        templates(&mut m, &c.templates);
        put(&mut m, "filter", c.filter.clone().map(Value::from));
        put(&mut m, "order", c.order.clone().map(Value::from));
        put(&mut m, "limit", c.limit.clone());
        put(&mut m, "rss", c.rss.map(Value::from));
        put(&mut m, "data", c.data.clone());
        collections.insert(c.path.clone().into(), Value::Mapping(m));
    }
    let mut taxonomies = Mapping::new();
    put(&mut taxonomies, "tag", settings.taxonomies.tag.clone().map(Value::from));
    put(&mut taxonomies, "author", settings.taxonomies.author.clone().map(Value::from));

    let mut doc = Mapping::new();
    doc.insert("routes".into(), section(routes));
    doc.insert("collections".into(), section(collections));
    doc.insert("taxonomies".into(), section(taxonomies));
    serde_yaml::to_string(&doc).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_blog_moves_into_a_folder_and_back() {
        let start = parse_routes_yaml(DEFAULT_ROUTES_YAML).unwrap();
        assert_eq!(start.folder(), "");
        let blog = start.moved("blog");
        assert_eq!(blog.folder(), "blog");
        assert_eq!(
            (blog.collections[0].path.as_str(), blog.collections[0].permalink.as_str()),
            ("/blog/", "/blog/{slug}/")
        );
        assert_eq!(blog.taxonomies.tag.as_deref(), Some("/blog/tag/{slug}/"));
        let news = blog.moved("/company/news/");
        assert_eq!(news.folder(), "company/news");
        assert_eq!(news.taxonomies.author.as_deref(), Some("/company/news/author/{slug}/"));
        assert_eq!(to_yaml(&news.moved("")), to_yaml(&start));
        let feed = |r: &RouteSettings| crate::RouterTree::build(r).unwrap().feed_path();
        assert_eq!([feed(&start), feed(&blog), feed(&news)], ["/rss/", "/blog/rss/", "/company/news/rss/"]);
    }

    #[test]
    fn a_blog_that_is_not_all_in_one_folder_moves_whole() {
        // Its tags are outside, so “blog” is not the folder everything is in.
        let yaml = "collections:\n  /blog/:\n    permalink: /blog/{slug}/\n  /:\n    permalink: /{slug}/\n";
        let s = parse_routes_yaml(yaml).unwrap();
        assert_eq!(s.folder(), "");
        let moved = s.moved("site");
        let at: Vec<&str> = moved.collections.iter().map(|c| c.path.as_str()).collect();
        assert_eq!(at, ["/site/blog/", "/site/"]);
        assert_eq!(moved.moved("").collections[0].path, "/blog/");
    }

    #[test]
    fn written_settings_read_back_the_same() {
        let yaml = r#"
routes:
  /about/team/:
    template: team
  /podcast/:
    controller: channel
    filter: tag:podcast
    templates: [podcast, index]
collections:
  /blog/:
    permalink: /blog/{slug}/
    filter: tag:blog
    rss: false
  /:
    permalink: /{slug}/
    template: index
taxonomies:
  tag: /topic/{slug}/
"#;
        let a = parse_routes_yaml(yaml).unwrap();
        let b = parse_routes_yaml(&to_yaml(&a)).unwrap();
        assert_eq!(serde_json::to_value(&a).unwrap(), serde_json::to_value(&b).unwrap());
        assert!(b.taxonomies.author.is_none());
    }

    #[test]
    fn parses_default() {
        let s = parse_routes_yaml(DEFAULT_ROUTES_YAML).unwrap();
        assert_eq!(s.collections.len(), 1);
        assert_eq!(s.collections[0].path, "/");
        assert_eq!(s.collections[0].permalink, "/{slug}/");
        assert_eq!(s.taxonomies.tag.as_deref(), Some("/tag/{slug}/"));
    }

    #[test]
    fn parses_flux_routes() {
        let yaml = r#"
routes:
collections:
  /blog/:
    permalink: /{slug}/
    template: blog
    data: page.blog
  /:
    permalink: /{slug}/
    template: index
taxonomies:
  tag: /tag/{slug}/
  author: /author/{slug}/
"#;
        let s = parse_routes_yaml(yaml).unwrap();
        assert_eq!(s.collections.len(), 2);
        assert_eq!(s.collections[0].path, "/blog/");
        assert_eq!(s.collections[0].template.as_deref(), Some("blog"));
        let data = s.collections[0].data.clone().unwrap();
        assert_eq!(data.as_str(), Some("page.blog"));
    }

    #[test]
    fn rejects_collection_without_permalink() {
        let yaml = "collections:\n  /:\n    template: index\n";
        assert!(parse_routes_yaml(yaml).is_err());
    }
}
