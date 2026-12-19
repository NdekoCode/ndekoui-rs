use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::avatar::Avatar;

use super::data::{ArticleBlock, SECTIONS, Section};
use super::heading_id_of;

const HEADING: &str = "rounded-sm text-xl font-semibold text-balance";

fn block_of(block: &'static ArticleBlock) -> Element {
    match block {
        ArticleBlock::Quote { text, person, role } => rsx! {
            figure { class: "bg-foreground/[0.03] flex flex-col gap-3 rounded-xl p-5",
                blockquote { class: "text-lg leading-8 text-pretty", "{text}" }
                figcaption { class: "flex items-center gap-2.5 text-[13px]",
                    Avatar { seed: *person, class: "size-6" }
                    span {
                        span { class: "font-medium", "{person}" }
                        span { class: "text-muted-foreground", ", {role}" }
                    }
                }
            }
        },
        ArticleBlock::List { items } => rsx! {
            ul { class: "flex flex-col gap-2 text-base leading-7",
                for item in items.iter() {
                    li { key: "{item}", class: "flex items-baseline gap-3",
                        span {
                            aria_hidden: "true",
                            class: "bg-foreground/30 size-1.5 shrink-0 translate-y-[-0.15em] rounded-full",
                        }
                        "{item}"
                    }
                }
            }
        },
        ArticleBlock::Code { code, caption } => rsx! {
            figure { class: "flex flex-col gap-2",
                pre { class: "bg-foreground/[0.04] relative overflow-x-auto rounded-xl px-4 py-3 font-mono text-[13px] leading-relaxed",
                    code { "{code}" }
                }
                figcaption { class: "text-muted-foreground text-xs", "{caption}" }
            }
        },
        ArticleBlock::Paragraph { text } => rsx! {
            p { class: "text-base leading-7 text-pretty", "{text}" }
        },
    }
}

fn section_of(part: &'static Section, base_id: &str) -> Element {
    let heading_id = heading_id_of(base_id, part.id);
    let heading_class = cn(&[HEADING, FOCUS_RING]);
    rsx! {
        section { key: "{part.id}", class: "flex flex-col gap-5",
            h2 {
                id: heading_id,
                "data-heading": part.id,
                tabindex: "-1",
                class: heading_class,
                "{part.title}"
            }
            for block in part.blocks.iter() {
                {block_of(block)}
            }
        }
    }
}

/// The sections of the post, each heading carrying the id it has in the page, unique for each copy
/// of the block.
#[component]
pub fn ArticleBody(base_id: String) -> Element {
    rsx! {
        div { class: "flex flex-col gap-10",
            for part in SECTIONS.iter() {
                {section_of(part, &base_id)}
            }
        }
    }
}
