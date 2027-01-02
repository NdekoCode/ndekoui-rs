use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::code::{CodeBlock, CommandTabs, FileCode, InstallationCli};
use super::content::{Block, Inline, is_link_ready, is_section_shown};
use super::example::ExamplePreview;
use super::of_this_gallery;
use super::tabs::{Tabs, TabsContent, TabsList, TabsTrigger};
use crate::site::tray_style::{TRAY, TRAY_CELL};

pub const CLI: &str = "cli";

pub const MANUAL: &str = "manual";

#[derive(Clone, Copy, PartialEq)]
pub struct PageContext {
    pub slug: &'static str,
    pub install_tab: Signal<String>,
    pub runner: Signal<String>,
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

pub fn inlines_view(inlines: &'static [Inline]) -> Element {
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
                td { class: "px-4 py-2 text-left align-middle max-md:last:min-w-44 [&_a]:font-medium [&_a]:underline [&_a]:underline-offset-4", {inlines_view(cell)} }
            }
        }
    }
}

pub fn table_view(
    titles: &'static [&'static str],
    rows: &'static [&'static [&'static [Inline]]],
) -> Element {
    let rows = rows.iter().map(|row| row_view(row));
    let tray_class = cn(&["not-prose w-full text-sm", TRAY]);
    let cell_class = cn(&[TRAY_CELL, "overflow-auto"]);
    rsx! {
        div { class: tray_class,
            div { class: cell_class,
                table { class: "w-full",
                    thead { class: "text-muted-foreground",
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
}

fn source_view(file: &'static str) -> Element {
    rsx! {
        FileCode { file }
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
        Block::Command { line } => rsx! {
            div { class: "my-5",
                CommandTabs { line: *line, runner: context.runner }
            }
        },
        Block::Typeset { html } => rsx! {
            div { class: cn(&["not-prose my-5", TRAY]),
                div { class: cn(&[TRAY_CELL, "p-6 sm:p-8"]),
                    article { class: "typeset", dangerous_inner_html: *html }
                }
            }
        },
        Block::Install { item } => rsx! {
            InstallationCli { item: *item, runner: context.runner }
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
