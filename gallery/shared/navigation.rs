use std::cmp::Reverse;

use super::catalogue::{BLOCKS, CatalogueGroup, TEMPLATES, bundle_groups_of, component_categories};
use crate::bundle_pages::BUNDLE_PAGES;
use crate::component_pages::COMPONENT_PAGES;
use crate::docs::motion::motion_count;
use crate::registry::PRIMITIVE_COUNT;

pub const REPOSITORY_URL: &str = "https://github.com/NdekoCode/ndekoui-rs";

pub const SPONSOR_URL: &str = "https://github.com/sponsors/NdekoCode";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LibraryKind {
    Components,
    Blocks,
    Templates,
    Primitives,
}

fn bundle_count_of(kind: &str) -> usize {
    let bundles = BUNDLE_PAGES.iter().filter(|page| page.kind == kind);
    bundles.count()
}

impl LibraryKind {
    pub fn count(self) -> usize {
        match self {
            Self::Components => COMPONENT_PAGES.len() + motion_count(),
            Self::Blocks => bundle_count_of(BLOCKS),
            Self::Templates => bundle_count_of(TEMPLATES),
            Self::Primitives => PRIMITIVE_COUNT,
        }
    }
}

#[derive(PartialEq, Eq)]
pub struct LibrarySection {
    pub kind: LibraryKind,
    pub href: &'static str,
    pub label: &'static str,
    pub detail: &'static str,
}

pub const LIBRARY_SECTIONS: &[LibrarySection] = &[
    LibrarySection {
        kind: LibraryKind::Components,
        href: "/components",
        label: "Components",
        detail: "Finished pieces, in many variants",
    },
    LibrarySection {
        kind: LibraryKind::Blocks,
        href: "/blocks",
        label: "Blocks",
        detail: "Whole sections of a screen",
    },
    LibrarySection {
        kind: LibraryKind::Templates,
        href: "/templates",
        label: "Templates",
        detail: "Complete pages, ready to fill",
    },
    LibrarySection {
        kind: LibraryKind::Primitives,
        href: "/kit",
        label: "Primitives",
        detail: "The parts everything is made of",
    },
];

#[derive(PartialEq, Eq)]
pub struct SectionLink {
    pub href: &'static str,
    pub label: &'static str,
}

pub const GUIDE_SECTIONS: &[SectionLink] = &[
    SectionLink {
        href: "/themes",
        label: "Themes",
    },
    SectionLink {
        href: "/docs",
        label: "Docs",
    },
    SectionLink {
        href: "/mcp/connect",
        label: "MCP",
    },
];

pub const LIBRARY_KEY: &str = "library";

pub fn lit_key_of(hovered: Option<&'static str>, is_library_open: bool) -> Option<&'static str> {
    if hovered.is_some() {
        return hovered;
    }
    is_library_open.then_some(LIBRARY_KEY)
}

const THOUSAND: usize = 1000;

pub fn grouped_count_of(count: usize) -> String {
    let thousands = count / THOUSAND;
    let rest = count % THOUSAND;
    if thousands == 0 {
        return rest.to_string();
    }
    format!("{thousands},{rest:03}")
}

pub fn is_current_section(path: &str, href: &str) -> bool {
    let Some(rest) = path.strip_prefix(href) else {
        return false;
    };
    let is_exact = rest.is_empty();
    let is_nested = rest.starts_with('/');
    is_exact || is_nested
}

pub fn aria_current_of(path: &str, href: &str) -> Option<&'static str> {
    let is_current = is_current_section(path, href);
    is_current.then_some("page")
}

pub fn is_in_library(path: &str) -> bool {
    LIBRARY_SECTIONS
        .iter()
        .any(|section| is_current_section(path, section.href))
}

const COLUMN_SIZE: usize = 6;

#[derive(Clone, PartialEq)]
pub struct FooterLink {
    pub href: String,
    pub label: String,
}

#[derive(Clone, PartialEq)]
pub struct FooterColumn {
    pub title: &'static str,
    pub links: Vec<FooterLink>,
}

fn footer_link(href: &str, label: &str) -> FooterLink {
    FooterLink {
        href: href.to_string(),
        label: label.to_string(),
    }
}

fn group_links(section: &str, groups: &[CatalogueGroup], all_label: &str) -> Vec<FooterLink> {
    let mut links = Vec::new();
    for group in groups.iter().take(COLUMN_SIZE) {
        let href = format!("{section}/{}", group.slug);
        let link = footer_link(&href, &group.name);
        links.push(link);
    }
    let all = footer_link(section, all_label);
    links.push(all);
    links
}

fn largest_category_links() -> Vec<FooterLink> {
    let mut categories = component_categories();
    categories.sort_by_key(|category| Reverse(category.count));
    group_links("/components", &categories, "All categories")
}

fn block_group_links() -> Vec<FooterLink> {
    let groups = bundle_groups_of(BLOCKS);
    group_links("/blocks", &groups, "All blocks")
}

pub fn footer_columns() -> Vec<FooterColumn> {
    let library = vec![
        footer_link("/kit", "Primitives"),
        footer_link("/components", "Components"),
        footer_link("/blocks", "Blocks"),
        footer_link("/templates", "Templates"),
        footer_link("/docs", "Docs"),
    ];
    let resources = vec![
        footer_link("/docs/installation", "Installation"),
        footer_link("/mcp/connect", "MCP server"),
    ];
    vec![
        FooterColumn {
            title: "Library",
            links: library,
        },
        FooterColumn {
            title: "Components",
            links: largest_category_links(),
        },
        FooterColumn {
            title: "Blocks",
            links: block_group_links(),
        },
        FooterColumn {
            title: "Resources",
            links: resources,
        },
    ]
}
