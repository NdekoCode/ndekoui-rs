//! Code to paste, as `app/mcp/_components/snippet-block.tsx` draws it: the
//! docs code surface, with the file or place the snippet belongs to above it.

use dioxus::prelude::*;
use ndekoui_dioxus::highlight::highlighted_html;

use super::content::Snippet;
use crate::site::copy_button::CopyButton;

pub fn snippet_block_of(snippet: &'static Snippet) -> Element {
    let html = highlighted_html(snippet.code, snippet.language);
    let label = snippet.label;
    rsx! {
        div { class: "dark bg-card text-card-foreground hairline-ring ring-border min-w-0 rounded-lg",
            div { class: "flex items-center gap-2 ps-3.5 pe-1 pt-1",
                p { class: "text-muted-foreground min-w-0 flex-1 truncate font-mono text-[11px]",
                    "{label}"
                }
                CopyButton { value: snippet.code, label: "Copy {label}" }
            }
            div { class: "overflow-x-auto px-3.5 pt-1 pb-3.5 font-mono text-[13px] leading-relaxed [&_.shiki]:text-(--shiki-dark) [&_.shiki_span]:text-(--shiki-dark) [&_pre]:!bg-transparent",
                div { dangerous_inner_html: html }
            }
        }
    }
}
