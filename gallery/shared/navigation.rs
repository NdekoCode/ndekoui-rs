use std::cmp::Reverse;

use super::catalogue::{BLOCKS, CatalogueGroup, bundle_groups_of, component_categories};

pub const REPOSITORY_URL: &str = "https://github.com/NdekoCode/ndekoui-rs";

pub const SPONSOR_URL: &str = "https://github.com/sponsors/NdekoCode";

#[derive(PartialEq)]
pub struct SectionLink {
    pub href: &'static str,
    pub label: &'static str,
}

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
    SectionLink {
        href: "/mcp/connect",
        label: "MCP",
    },
];

fn is_current_section(path: &str, href: &str) -> bool {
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
        footer_link("/docs", "Motion"),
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
