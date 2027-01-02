use super::search_kinds::SearchKind;
use crate::bundle_pages::BUNDLE_PAGES;
use crate::component_pages::COMPONENT_PAGES;
use crate::docs::docs_examples_of;
use crate::docs::motion::{MOTION_CATEGORIES, motion_item_name_of, motion_path_of};
use crate::kit::KIT_GROUPS;
use crate::registry::registry_item_of;
use crate::site::catalogue::{BLOCKS, TEMPLATES, bundle_group_name_of};

pub struct SearchEntry {
    pub kind: SearchKind,
    pub name: String,
    pub title: &'static str,
    pub group: String,
    pub description: &'static str,
    pub href: String,
    pub group_href: Option<String>,
}

struct GuidePage {
    name: &'static str,
    title: &'static str,
    description: &'static str,
    href: &'static str,
}

const GUIDES_GROUP: &str = "Getting Started";

const GUIDE_PAGES: [GuidePage; 6] = [
    GuidePage {
        name: "introduction",
        title: "Introduction",
        description: "What the docs hold and where to start",
        href: "/docs",
    },
    GuidePage {
        name: "installation",
        title: "Installation",
        description: "How to install ndekoui in your project",
        href: "/docs/installation",
    },
    GuidePage {
        name: "gpui",
        title: "GPUI",
        description: "How to use ndekoui in a GPUI app",
        href: "/docs/gpui",
    },
    GuidePage {
        name: "theming",
        title: "Theming",
        description: "The tokens, the presets and your own colours",
        href: "/docs/theming",
    },
    GuidePage {
        name: "cli",
        title: "CLI",
        description: "Every command of ndekoui and its options",
        href: "/docs/cli",
    },
    GuidePage {
        name: "why-rust",
        title: "Why Rust",
        description: "When to pick the Rust edition, and when to pick React",
        href: "/docs/why-rust",
    },
];

fn caption_of(sentence: &'static str) -> &'static str {
    let trimmed = sentence.trim();
    let caption = trimmed.strip_suffix('.');
    caption.unwrap_or(trimmed)
}

fn description_of(name: &str) -> &'static str {
    let Some(item) = registry_item_of(name) else {
        return "";
    };
    caption_of(item.description)
}

fn add_primitives(entries: &mut Vec<SearchEntry>) {
    for group in KIT_GROUPS {
        for unit in group.units {
            let Some(item) = registry_item_of(unit.name) else {
                continue;
            };
            entries.push(SearchEntry {
                kind: SearchKind::Primitive,
                name: item.name.to_string(),
                title: item.title,
                group: group.title.to_string(),
                description: caption_of(item.description),
                href: format!("/kit#{}", item.name),
                group_href: Some(format!("/kit#kit-{}", group.id)),
            });
        }
    }
}

fn add_components(entries: &mut Vec<SearchEntry>) {
    for page in COMPONENT_PAGES {
        let group_href = format!("/components/{}", page.category);
        entries.push(SearchEntry {
            kind: SearchKind::Component,
            name: page.name.to_string(),
            title: page.title,
            group: page.category_name.to_string(),
            description: description_of(page.name),
            href: format!("{group_href}#{}", page.name),
            group_href: Some(group_href),
        });
    }
}

fn add_bundles(entries: &mut Vec<SearchEntry>, bundle_kind: &str, kind: SearchKind) {
    let pages = BUNDLE_PAGES.iter().filter(|page| page.kind == bundle_kind);
    for page in pages {
        let group_href = format!("/{bundle_kind}/{}", page.group);
        entries.push(SearchEntry {
            kind,
            name: page.name.to_string(),
            title: page.title,
            group: bundle_group_name_of(page.group),
            description: description_of(page.name),
            href: format!("{group_href}#{}", page.name),
            group_href: Some(group_href),
        });
    }
}

fn add_motions(entries: &mut Vec<SearchEntry>) {
    for category in MOTION_CATEGORIES {
        for slug in category.motions {
            let Some(example) = docs_examples_of(slug).next() else {
                continue;
            };
            let Some(href) = motion_path_of(slug) else {
                continue;
            };
            let item_name = motion_item_name_of(slug);
            let description = description_of(&item_name);
            entries.push(SearchEntry {
                kind: SearchKind::Component,
                name: item_name,
                title: example.page_title,
                group: category.name.to_string(),
                description,
                href,
                group_href: Some(format!("/components/{}", category.slug)),
            });
        }
    }
}

fn add_guides(entries: &mut Vec<SearchEntry>) {
    for guide in GUIDE_PAGES {
        entries.push(SearchEntry {
            kind: SearchKind::Guide,
            name: guide.name.to_string(),
            title: guide.title,
            group: GUIDES_GROUP.to_string(),
            description: guide.description,
            href: guide.href.to_string(),
            group_href: None,
        });
    }
}

pub fn build_search_index() -> Vec<SearchEntry> {
    let mut entries = Vec::new();
    add_primitives(&mut entries);
    add_components(&mut entries);
    add_motions(&mut entries);
    add_bundles(&mut entries, BLOCKS, SearchKind::Block);
    add_bundles(&mut entries, TEMPLATES, SearchKind::Template);
    add_guides(&mut entries);
    entries
}
