use dioxus::prelude::*;
use ndekoui_dioxus::icons::ArrowRightIcon;

use super::blocks::{inlines_view, table_view};
use super::content::{Block, props_of};
use super::of_this_gallery;
use crate::docs::motion::motion_path_of;

const PAGE_LINK: &str = "text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 ms-auto inline-flex shrink-0 items-center gap-1 rounded-md px-1 text-[13px] outline-none transition-colors focus-visible:ring-[3px]";

fn block_view(block: &'static Block) -> Element {
    match block {
        Block::Heading { children, .. } => rsx! {
            h4 { class: "text-[13px] font-medium", {inlines_view(children)} }
        },
        Block::Paragraph(children) => rsx! {
            p { class: "text-muted-foreground text-[13px]", {inlines_view(children)} }
        },
        Block::Table { titles, rows } => table_view(titles, rows),
        Block::ByFlavour(sides) => blocks_view(of_this_gallery(sides)),
        _ => rsx! {},
    }
}

fn blocks_view(blocks: &'static [Block]) -> Element {
    let views = blocks.iter().map(block_view);
    rsx! {
        {views}
    }
}

/// What the page of an animated component says of its props, under its code.
#[component]
pub fn MotionDocs(slug: &'static str) -> Element {
    let Some(page_path) = motion_path_of(slug) else {
        return rsx! {};
    };
    let blocks = props_of(slug);
    let has_props = !blocks.is_empty();
    rsx! {
        section {
            "data-slot": "component-docs",
            class: "flex min-w-0 flex-col gap-3 [&_table]:min-w-2xl [&_td:last-child]:min-w-32",
            div { class: "flex flex-wrap items-center gap-x-3 gap-y-1",
                if has_props {
                    h3 { class: "text-sm font-semibold", "Component API in Dioxus" }
                }
                a { href: page_path, class: PAGE_LINK,
                    "Open the full docs"
                    ArrowRightIcon { class: "size-3.5" }
                }
            }
            {blocks_view(blocks)}
        }
    }
}
