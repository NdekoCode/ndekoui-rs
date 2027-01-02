use crate::docs::docs_example_at;

use super::gpui::{GPUI, GPUI_ITEM};
use super::introduction::INTRODUCTION;
use super::of_this_gallery;
use super::pages::{NAVIGATION, PAGES};

const DOCS_ROUTE: &str = "/docs";

const TITLE_LEVEL: u8 = 1;

const STEP_LEVEL: u8 = 3;

const INSTALLATION_SLUG: &str = "installation";

#[allow(dead_code, reason = "each gallery reads its own side")]
#[derive(PartialEq)]
pub struct ByFlavour<T: 'static> {
    pub leptos: T,
    pub dioxus: T,
}

#[derive(PartialEq)]
#[allow(
    dead_code,
    reason = "a mark may only be used by pages that wait for their component"
)]
pub enum Inline {
    Text(&'static str),
    Code(&'static str),
    Strong(&'static [Inline]),
    Link {
        href: &'static str,
        children: &'static [Inline],
    },
    Break,
    MotionCount,
}

#[derive(PartialEq)]
pub struct Example {
    pub name: &'static str,
    pub title: &'static str,
    pub file: &'static str,
    pub class: &'static str,
    pub is_replayable: bool,
}

#[derive(PartialEq)]
pub enum Block {
    Heading {
        level: u8,
        id: &'static str,
        label: &'static str,
        children: &'static [Inline],
    },
    Paragraph(&'static [Inline]),
    List(&'static [&'static [Inline]]),
    Table {
        titles: &'static [&'static str],
        rows: &'static [&'static [&'static [Inline]]],
    },
    Code {
        code: &'static str,
        language: &'static str,
        class: &'static str,
    },
    Source {
        file: &'static str,
    },
    Command {
        line: &'static str,
    },
    Install {
        item: &'static str,
    },
    InstallTabs {
        cli: &'static [Block],
        manual: &'static [Block],
    },
    Steps(&'static [Block]),
    Step {
        id: &'static str,
        label: &'static str,
        children: &'static [Inline],
    },
    Section(&'static [Block]),
    Preview(Example),
    MotionHighlights,
    MotionIndex,
    ByFlavour(ByFlavour<&'static [Block]>),
}

#[derive(PartialEq)]
pub struct DocsPage {
    pub slug: &'static str,
    pub title: &'static str,
    pub is_ported: ByFlavour<bool>,
    pub blocks: &'static [Block],
}

pub struct NavGroup {
    pub name: &'static str,
    pub items: &'static [NavItem],
}

pub struct NavItem {
    pub name: &'static str,
    pub slug: &'static str,
    pub is_new: bool,
    pub is_updated: bool,
}

#[derive(Clone, PartialEq)]
pub struct Heading {
    pub level: u8,
    pub id: &'static str,
    pub label: &'static str,
}

pub fn docs_path_of(slug: &str) -> String {
    if slug.is_empty() {
        return DOCS_ROUTE.to_string();
    }
    format!("{DOCS_ROUTE}/{slug}")
}

pub fn example_path_of(slug: &str, example: &Example) -> String {
    let name = example.name;
    format!("/view/docs/{slug}/{name}")
}

pub fn is_example_shown(slug: &str, example: &Example) -> bool {
    let path = example_path_of(slug, example);
    docs_example_at(&path).is_some()
}

fn is_shown_example(slug: &str, block: &Block) -> bool {
    match block {
        Block::Preview(example) => is_example_shown(slug, example),
        Block::Section(blocks) => is_section_shown(slug, blocks),
        _ => false,
    }
}

pub fn is_section_shown(slug: &str, blocks: &[Block]) -> bool {
    let mut blocks = blocks.iter();
    blocks.any(|block| is_shown_example(slug, block))
}

fn holds_examples(block: &Block) -> bool {
    matches!(block, Block::Preview(_) | Block::Section(_))
}

fn is_page_shown(page: &DocsPage) -> bool {
    let is_ported = of_this_gallery(&page.is_ported);
    if !is_ported {
        return false;
    }
    let shows_examples = page.blocks.iter().any(holds_examples);
    if !shows_examples {
        return true;
    }
    is_section_shown(page.slug, page.blocks)
}

// NOTE: two pages are written by hand: the introduction, which stands in for the one the converter writes in `PAGES`, and the GPUI page.
pub fn docs_page_at(path: &str) -> Option<&'static DocsPage> {
    if path == DOCS_ROUTE {
        return Some(&INTRODUCTION);
    }
    if path == docs_path_of(GPUI.slug) {
        return Some(&GPUI);
    }
    let is_docs_path = path.starts_with(DOCS_ROUTE);
    if !is_docs_path {
        return None;
    }
    let page = PAGES.iter().find(|page| docs_path_of(page.slug) == path)?;
    if !is_page_shown(page) {
        return None;
    }
    Some(page)
}

pub fn is_link_ready(href: &str) -> bool {
    let is_docs_link = href.starts_with(DOCS_ROUTE);
    if !is_docs_link {
        return true;
    }
    let path = href.split('#').next().unwrap_or(href);
    docs_page_at(path).is_some()
}

fn is_item_shown(item: &NavItem) -> bool {
    let path = docs_path_of(item.slug);
    docs_page_at(&path).is_some()
}

pub fn shown_items_of(group: &'static NavGroup) -> Vec<&'static NavItem> {
    let items = group.items.iter();
    let mut items: Vec<_> = items.filter(|item| is_item_shown(item)).collect();
    let installation = items.iter().position(|item| item.slug == INSTALLATION_SLUG);
    if let Some(place) = installation {
        items.insert(place + 1, &GPUI_ITEM);
    }
    items
}

pub fn shown_groups() -> Vec<&'static NavGroup> {
    let groups = NAVIGATION.iter();
    groups
        .filter(|group| !shown_items_of(group).is_empty())
        .collect()
}

// NOTE: the first group holds the guides, the others the motion components.
pub fn motion_groups() -> Vec<&'static NavGroup> {
    shown_groups().into_iter().skip(1).collect()
}

pub fn motion_count() -> usize {
    let groups = motion_groups().into_iter();
    groups.map(|group| shown_items_of(group).len()).sum()
}

pub fn headings_of(page: &DocsPage, shows_manual: bool) -> Vec<Heading> {
    let mut headings = Vec::new();
    collect_headings(page.slug, page.blocks, shows_manual, &mut headings);
    headings
}

fn collect_headings(
    slug: &str,
    blocks: &'static [Block],
    shows_manual: bool,
    headings: &mut Vec<Heading>,
) {
    for block in blocks {
        match block {
            Block::Heading {
                level, id, label, ..
            } => {
                let is_title = *level == TITLE_LEVEL;
                if is_title {
                    continue;
                }
                headings.push(Heading {
                    level: *level,
                    id,
                    label,
                });
            }
            Block::Step { id, label, .. } => headings.push(Heading {
                level: STEP_LEVEL,
                id,
                label,
            }),
            Block::Steps(blocks) => collect_headings(slug, blocks, shows_manual, headings),
            Block::Section(blocks) => {
                if is_section_shown(slug, blocks) {
                    collect_headings(slug, blocks, shows_manual, headings);
                }
            }
            Block::InstallTabs { cli, manual } => {
                let mut open = cli;
                if shows_manual {
                    open = manual;
                }
                collect_headings(slug, open, shows_manual, headings);
            }
            Block::ByFlavour(sides) => {
                let blocks = of_this_gallery(sides);
                collect_headings(slug, blocks, shows_manual, headings);
            }
            Block::Paragraph(_)
            | Block::List(_)
            | Block::Table { .. }
            | Block::Code { .. }
            | Block::Source { .. }
            | Block::Command { .. }
            | Block::Install { .. }
            | Block::Preview(_)
            | Block::MotionHighlights
            | Block::MotionIndex => {}
        }
    }
}
