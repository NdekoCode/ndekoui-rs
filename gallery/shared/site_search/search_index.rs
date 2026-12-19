//! What the search finds, as `app/_site/site-search/build-search-index.ts`
//! lists it, built from the gallery's own tables: the primitives of the
//! catalogue the registry has, and the pages of components, blocks,
//! templates and motion items. The descriptions come from the registry's
//! index: an item the index does not hold yet has none.

use super::search_kinds::SearchKind;
use crate::bundle_pages::BUNDLE_PAGES;
use crate::component_pages::COMPONENT_PAGES;
use crate::docs::motion_item_name_of;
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
    /// None when the group has no page of its own, like the motion docs
    /// groups.
    pub group_href: Option<String>,
}

/// A page that explains how to use the library.
struct GuidePage {
    name: &'static str,
    title: &'static str,
    description: &'static str,
    href: &'static str,
}

const GUIDES_GROUP: &str = "Getting Started";

const GUIDE_PAGES: [GuidePage; 2] = [
    GuidePage {
        name: "introduction",
        title: "Introduction",
        description: "Reusable animated components built with Motion and Tailwind CSS",
        href: "/docs",
    },
    GuidePage {
        name: "installation",
        title: "Installation",
        description: "How to install ndekoui in your project",
        href: "/docs/installation",
    },
];

/// The docs page of a motion item.
struct MotionPage {
    /// Its group in the docs navigation.
    group: &'static str,
    slug: &'static str,
}

/// The docs pages whose motion item is ported, in the order of ndekoui's
/// `app/docs/navigation.ts`.
const MOTION_PAGES: [MotionPage; 2] = [
    MotionPage {
        group: "Text Effects",
        slug: "word-roll",
    },
    MotionPage {
        group: "Number Effects",
        slug: "motion-number",
    },
];

/// A description without its final stop.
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

fn add_motion(entries: &mut Vec<SearchEntry>) {
    for guide in GUIDE_PAGES {
        entries.push(SearchEntry {
            kind: SearchKind::Motion,
            name: guide.name.to_string(),
            title: guide.title,
            group: GUIDES_GROUP.to_string(),
            description: guide.description,
            href: guide.href.to_string(),
            group_href: None,
        });
    }
    for page in MOTION_PAGES {
        let item_name = motion_item_name_of(page.slug);
        let Some(item) = registry_item_of(&item_name) else {
            continue;
        };
        entries.push(SearchEntry {
            kind: SearchKind::Motion,
            name: item_name,
            title: item.title,
            group: page.group.to_string(),
            description: caption_of(item.description),
            href: format!("/docs/{}", page.slug),
            group_href: None,
        });
    }
}

pub fn build_search_index() -> Vec<SearchEntry> {
    let mut entries = Vec::new();
    add_primitives(&mut entries);
    add_components(&mut entries);
    add_bundles(&mut entries, BLOCKS, SearchKind::Block);
    add_bundles(&mut entries, TEMPLATES, SearchKind::Template);
    add_motion(&mut entries);
    entries
}
