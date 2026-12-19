//! The links of the site's bar and footer, as `app/_site/site-header.tsx` and
//! `app/_site/site-footer.tsx` list them. Both galleries include this file.
//!
//! Left out until they have somewhere to lead: the MCP pages, the registry
//! index, which the galleries do not serve, and everything on GitHub, since
//! the repository of ndekoui-rs is not published yet.

/// One section of the site.
#[derive(PartialEq)]
pub struct SectionLink {
    pub href: &'static str,
    pub label: &'static str,
}

/// The sections of the site, in the order of its bar.
pub const NAVIGATION: &[SectionLink] = &[
    SectionLink {
        href: "/kit",
        label: "Primitives",
    },
    SectionLink {
        href: "/components",
        label: "Components",
    },
    SectionLink {
        href: "/blocks",
        label: "Blocks",
    },
    SectionLink {
        href: "/templates",
        label: "Templates",
    },
    SectionLink {
        href: "/themes",
        label: "Themes",
    },
    SectionLink {
        href: "/docs",
        label: "Motion",
    },
];

/// Whether `path` is the section at `href`, or a page under it.
fn is_current_section(path: &str, href: &str) -> bool {
    let Some(rest) = path.strip_prefix(href) else {
        return false;
    };
    let is_exact = rest.is_empty();
    let is_nested = rest.starts_with('/');
    is_exact || is_nested
}

/// The `aria-current` of the link to `href` on the page at `path`.
pub fn aria_current_of(path: &str, href: &str) -> Option<&'static str> {
    let is_current = is_current_section(path, href);
    is_current.then_some("page")
}
