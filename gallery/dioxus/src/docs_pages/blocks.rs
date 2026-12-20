//! Draws the blocks of a docs page with the elements and classes that
//! ndekoui's `mdx-components.tsx` gives them.

use dioxus::prelude::*;

use super::code::{CodeBlock, InstallationCli};
use super::content::{Block, Inline, is_link_ready, is_section_shown};
use super::example::ExamplePreview;
use super::tabs::{Tabs, TabsContent, TabsList, TabsTrigger};
use super::{of_this_gallery, source_of};

/// The tab that holds the command.
pub const CLI: &str = "cli";

/// The tab that holds the steps by hand.
pub const MANUAL: &str = "manual";

/// What the blocks of one page share.
#[derive(Clone, Copy, PartialEq)]
pub struct PageContext {
    pub slug: &'static str,
    /// The open tab of the page's installation.
    pub install_tab: Signal<String>,
}

fn link_view(href: &'static str, children: &'static [Inline]) -> Element {
    let content = inlines_view(children);
    if !is_link_ready(href) {
        return content;
    }
    rsx! {
        a { href, {content} }
    }
}

fn inline_view(inline: &'static Inline) -> Element {
    match inline {
        Inline::Text(text) => rsx! { "{text}" },
        Inline::Code(text) => rsx! {
            code { "{text}" }
        },
        Inline::Strong(children) => rsx! {
            strong { {inlines_view(children)} }
        },
        Inline::Link { href, children } => link_view(href, children),
        Inline::Break => rsx! {
            br {}
        },
    }
}

fn inlines_view(inlines: &'static [Inline]) -> Element {
    let views = inlines.iter().map(inline_view);
    rsx! {
        {views}
    }
}

fn heading_view(level: u8, id: &'static str, children: &'static [Inline]) -> Element {
    let content = inlines_view(children);
    match level {
        1 => rsx! {
            h1 { id, "data-heading": "1", {content} }
        },
        2 => rsx! {
            h2 { id, "data-heading": "2", {content} }
        },
        3 => rsx! {
            h3 { id, "data-heading": "3", {content} }
        },
        _ => rsx! {
            h4 { id, "data-heading": "4", {content} }
        },
    }
}

fn list_view(items: &'static [&'static [Inline]]) -> Element {
    rsx! {
        ul {
            for item in items {
                li { {inlines_view(item)} }
            }
        }
    }
}

fn row_view(cells: &'static [&'static [Inline]]) -> Element {
    rsx! {
        tr { class: "h-10",
            for cell in cells {
                td { class: "px-4 py-2 text-left align-middle", {inlines_view(cell)} }
            }
        }
    }
}

fn table_view(
    titles: &'static [&'static str],
    rows: &'static [&'static [&'static [Inline]]],
) -> Element {
    let rows = rows.iter().map(|row| row_view(row));
    rsx! {
        div { class: "not-prose bg-card hairline-ring ring-border relative w-full table-auto overflow-auto rounded-xl text-sm",
            table { class: "w-full",
                thead { class: "bg-foreground/[0.03] text-foreground",
                    tr { class: "h-10",
                        for title in titles {
                            th { class: "px-4 pb-0 text-left align-middle font-[450]", "{title}" }
                        }
                    }
                }
                tbody { class: "hairline-divide-y divide-border", {rows} }
            }
        }
    }
}

fn source_view(file: &str) -> Element {
    let Some(code) = source_of(file) else {
        return rsx! {};
    };
    rsx! {
        CodeBlock { code }
    }
}

#[component]
fn InstallTabs(context: PageContext, cli: &'static [Block], manual: &'static [Block]) -> Element {
    let mut install_tab = context.install_tab;
    rsx! {
        Tabs {
            value: install_tab(),
            on_value_change: move |tab: String| install_tab.set(tab),
            class: "relative mt-6 w-full",
            TabsList {
                TabsTrigger { value: CLI, "CLI" }
                TabsTrigger { value: MANUAL, "Manual" }
            }
            TabsContent { value: CLI, {blocks_view(context, cli)} }
            TabsContent { value: MANUAL, {blocks_view(context, manual)} }
        }
    }
}

fn block_view(context: PageContext, block: &'static Block) -> Element {
    match block {
        Block::Heading {
            level,
            id,
            children,
            ..
        } => heading_view(*level, id, children),
        Block::Paragraph(children) => rsx! {
            p { {inlines_view(children)} }
        },
        Block::List(items) => list_view(items),
        Block::Table { titles, rows } => table_view(titles, rows),
        Block::Code {
            code,
            language,
            class,
        } => rsx! {
            CodeBlock { code: *code, language: *language, class: *class }
        },
        Block::Source { file } => source_view(file),
        Block::Install { item } => rsx! {
            InstallationCli { item: *item }
        },
        Block::InstallTabs { cli, manual } => rsx! {
            InstallTabs { context, cli: *cli, manual: *manual }
        },
        Block::Steps(blocks) => rsx! {
            div { class: "steps mb-12 ml-4 border-l pl-8 [counter-reset:step]",
                {blocks_view(context, blocks)}
            }
        },
        Block::Step { id, children, .. } => rsx! {
            h3 { id: *id, class: "step", "data-heading": "3", {inlines_view(children)} }
        },
        Block::Section(blocks) => {
            if !is_section_shown(context.slug, blocks) {
                return rsx! {};
            }
            blocks_view(context, blocks)
        }
        Block::Preview(example) => rsx! {
            ExamplePreview { slug: context.slug, example }
        },
        Block::ByFlavour(sides) => blocks_view(context, of_this_gallery(sides)),
    }
}

pub fn blocks_view(context: PageContext, blocks: &'static [Block]) -> Element {
    let views = blocks.iter().map(|block| block_view(context, block));
    rsx! {
        {views}
    }
}
