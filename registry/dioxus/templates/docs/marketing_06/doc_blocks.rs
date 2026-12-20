use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ArrowRightIcon;

use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

use super::callout::Callout;
use super::code_block::CodeBlock;
use super::inline_text::InlineText;
use super::install::{Install, InstallControls};
use super::pages::{Block, PageId, PageLink};

const TABLE_TRAY: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] overflow-clip rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const LINK: &str = "group text-primary-ink inline-flex items-center gap-1.5 rounded-sm py-1 text-[15px] font-medium underline-offset-4 hover:underline";

const BULLET: &str = "bg-foreground/30 size-1.5 shrink-0 translate-y-[-0.15em] rounded-full";

fn table_row_of(row: &'static [&'static str; 2]) -> Element {
    let [name, meaning] = *row;
    rsx! {
        TableRow { key: "{name}",
            TableCell { class: "px-3 py-2.5 font-mono text-xs whitespace-nowrap", "{name}" }
            TableCell { class: "text-muted-foreground px-3 py-2.5", "{meaning}" }
        }
    }
}

fn link_of(link: &'static PageLink, on_open_page: EventHandler<PageId>) -> Element {
    let href = format!("#{}", link.page_id.id());
    let class = cn(&[LINK, FOCUS_RING]);
    let open = move |event: MouseEvent| {
        event.prevent_default();
        on_open_page.call(link.page_id);
    };
    rsx! {
        li { key: "{href}",
            a { href: href.clone(), onclick: open, class,
                "{link.label}"
                ArrowRightIcon { class: "size-4 transition-transform duration-100 group-hover:translate-x-0.5" }
            }
        }
    }
}

fn block_view_of(
    index: usize,
    block: &'static Block,
    install: InstallControls,
    on_open_page: EventHandler<PageId>,
) -> Element {
    match block {
        Block::Text { text } => rsx! {
            p { key: "{index}", class: "text-[15px] leading-7 text-pretty",
                InlineText { text: *text }
            }
        },
        Block::List { items } => rsx! {
            ul {
                key: "{index}",
                class: "flex flex-col gap-2 text-[15px] leading-6",
                for &item in items.iter() {
                    li { key: "{item}", class: "flex items-baseline gap-3",
                        span { aria_hidden: "true", class: BULLET }
                        span { class: "min-w-0",
                            InlineText { text: item }
                        }
                    }
                }
            }
        },
        Block::Code { code } => rsx! {
            CodeBlock { key: "{index}", code: *code }
        },
        Block::Callout { tone, text } => rsx! {
            Callout { key: "{index}", tone: *tone,
                InlineText { text: *text }
            }
        },
        Block::Install => rsx! {
            Install { key: "{index}", controls: install }
        },
        Block::Table { head, rows } => rsx! {
            div { key: "{index}", class: TABLE_TRAY,
                Table {
                    TableHeader {
                        TableRow {
                            for &title in head.iter() {
                                TableHead { key: "{title}", "{title}" }
                            }
                        }
                    }
                    TableBody {
                        for row in rows.iter() {
                            {table_row_of(row)}
                        }
                    }
                }
            }
        },
        Block::Links { links } => rsx! {
            ul { key: "{index}", class: "flex flex-col",
                for link in links.iter() {
                    {link_of(link, on_open_page)}
                }
            }
        },
    }
}

/// The blocks of a section, each drawn as its kind asks.
#[component]
pub fn DocBlocks(
    blocks: &'static [Block],
    install: InstallControls,
    on_open_page: EventHandler<PageId>,
) -> Element {
    rsx! {
        for (index, block) in blocks.iter().enumerate() {
            {block_view_of(index, block, install, on_open_page)}
        }
    }
}
