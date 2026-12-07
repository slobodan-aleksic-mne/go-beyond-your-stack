//! Curated links as a step lists them, with their kind and host.

use crate::domain::stack_plan::Resource;

/// A curated link with its "Video · youtube.com" line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    /// The link.
    pub resource: Resource,
    /// "Video · youtube.com".
    pub meta: String,
}

/// `resource` with its kind and host: "Docs · hexdocs.pm".
pub(super) fn link(resource: &Resource) -> Link {
    let kind = match resource.kind.as_str() {
        "video" => "Video",
        "docs" => "Docs",
        _ => "Guide",
    };
    let rest = resource
        .url
        .split_once("://")
        .map_or(resource.url.as_str(), |(_, r)| r);
    let host = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    Link {
        meta: format!("{kind} · {}", host.trim_start_matches("www.")),
        resource: resource.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meta(kind: &str, url: &str) -> String {
        let r = Resource {
            kind: kind.into(),
            title: "T".into(),
            url: url.into(),
        };
        link(&r).meta
    }

    #[test]
    fn a_link_shows_its_kind_and_host() {
        assert_eq!(
            meta("video", "https://www.youtube.com/watch?v=1"),
            "Video · youtube.com"
        );
        assert_eq!(meta("docs", "https://hexdocs.pm/ecto"), "Docs · hexdocs.pm");
        assert_eq!(
            meta("guide", "elixir-lang.org#intro"),
            "Guide · elixir-lang.org"
        );
    }
}
