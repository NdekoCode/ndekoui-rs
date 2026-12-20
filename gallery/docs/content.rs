//! What a page of the documentation is made of, and which pages, examples
//! and headings a gallery shows. Both galleries include this file and the
//! pages beside it, which tools/docs/convert.mjs writes from ndekoui's.

use crate::docs::docs_example_at;

use super::pages::{NAVIGATION, PAGES};
use super::{of_this_gallery, source_of};

const DOCS_ROUTE: &str = "/docs";

/// The headings the table of contents leaves out: the page's own title.
const TITLE_LEVEL: u8 = 1;

/// The level of a step's heading.
const STEP_LEVEL: u8 = 3;

/// What differs between the two flavours.
#[allow(dead_code, reason = "each gallery reads its own side")]
#[derive(PartialEq)]
pub struct ByFlavour<T: 'static> {
    pub leptos: T,
    pub dioxus: T,
}

/// A piece of a sentence.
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
}

/// An example of a component, with its Preview and Code tabs.
#[derive(PartialEq)]
pub struct Example {
    /// Its name in the address of its own page, such as `word-roll-seats`.
    pub name: &'static str,
    /// Its name as a sentence, for the button that opens it alone.
    pub title: &'static str,
    /// Its Rust file, as `source_of` finds it.
    pub file: &'static str,
    /// The classes of its stage.
    pub class: &'static str,
    /// Whether a button plays it again.
    pub is_replayable: bool,
}

/// A part of a page, from top to bottom.
#[derive(PartialEq)]
pub enum Block {
    Heading {
        level: u8,
        id: &'static str,
        /// The heading's text alone, for the table of contents.
        label: &'static str,
        children: &'static [Inline],
    },
    Paragraph(&'static [Inline]),
    List(&'static [&'static [Inline]]),
    Table {
        titles: &'static [&'static str],
        rows: &'static [&'static [&'static [Inline]]],
    },
    /// A piece of code or a command.
    Code {
        code: &'static str,
        language: &'static str,
        class: &'static str,
    },
    /// The whole file of a component.
    Source {
        file: &'static str,
    },
    /// The command that adds a component to a project.
    Install {
        item: &'static str,
    },
    /// The two ways to install a component.
    InstallTabs {
        cli: &'static [Block],
        manual: &'static [Block],
    },
    Steps(&'static [Block]),
    /// The numbered heading of a step.
    Step {
        id: &'static str,
        label: &'static str,
        children: &'static [Inline],
    },
    /// A heading, its examples and what is said of them. The gallery shows
    /// it once it has one of them.
    Section(&'static [Block]),
    Preview(Example),
    ByFlavour(ByFlavour<&'static [Block]>),
}

/// One page of the documentation.
#[derive(PartialEq)]
pub struct DocsPage {
    /// Its address after `/docs/`, blank for the introduction.
    pub slug: &'static str,
    pub title: &'static str,
    /// Whether its component was ported when the pages were written. A page
    /// about no component is always ready.
    pub is_ported: ByFlavour<bool>,
    pub blocks: &'static [Block],
}

/// A group of the side navigation.
pub struct NavGroup {
    pub name: &'static str,
    pub items: &'static [NavItem],
}

/// A page of the side navigation.
pub struct NavItem {
    pub name: &'static str,
    pub slug: &'static str,
    pub is_new: bool,
    pub is_updated: bool,
}

/// A line of the table of contents.
#[derive(Clone, PartialEq)]
pub struct Heading {
    pub level: u8,
    pub id: &'static str,
    pub label: &'static str,
}

/// The address of a page.
pub fn docs_path_of(slug: &str) -> String {
    if slug.is_empty() {
        return DOCS_ROUTE.to_string();
    }
    format!("{DOCS_ROUTE}/{slug}")
}

/// The address of an example alone on its page.
pub fn example_path_of(slug: &str, example: &Example) -> String {
    let name = example.name;
    format!("/view/docs/{slug}/{name}")
}

/// Whether the gallery has the example, with its file.
pub fn is_example_shown(slug: &str, example: &Example) -> bool {
    let path = example_path_of(slug, example);
    let has_demo = docs_example_at(&path).is_some();
    let has_source = source_of(example.file).is_some();
    has_demo && has_source
}

fn is_shown_example(slug: &str, block: &Block) -> bool {
    match block {
        Block::Preview(example) => is_example_shown(slug, example),
        Block::Section(blocks) => is_section_shown(slug, blocks),
        _ => false,
    }
}

/// Whether the gallery has one of the examples of a section.
pub fn is_section_shown(slug: &str, blocks: &[Block]) -> bool {
    let mut blocks = blocks.iter();
    blocks.any(|block| is_shown_example(slug, block))
}

fn holds_examples(block: &Block) -> bool {
    matches!(block, Block::Preview(_) | Block::Section(_))
}

/// Whether the page is ready: its component is ported, and the gallery has
/// one of its examples when it shows any.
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

/// The page at `path`, once it is ready.
pub fn docs_page_at(path: &str) -> Option<&'static DocsPage> {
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

/// Whether a link leads somewhere: a page of the documentation may wait for
/// its component.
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

/// The pages of a group that are ready.
pub fn shown_items_of(group: &'static NavGroup) -> Vec<&'static NavItem> {
    let items = group.items.iter();
    items.filter(|item| is_item_shown(item)).collect()
}

/// The groups with a page that is ready.
pub fn shown_groups() -> Vec<&'static NavGroup> {
    let groups = NAVIGATION.iter();
    groups
        .filter(|group| !shown_items_of(group).is_empty())
        .collect()
}

/// The headings under the page's title that are on screen, those of the
/// steps by hand only while their tab is open.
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
            | Block::Install { .. }
            | Block::Preview(_) => {}
        }
    }
}
