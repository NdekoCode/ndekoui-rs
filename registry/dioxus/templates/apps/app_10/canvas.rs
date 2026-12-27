use dioxus::prelude::*;
use ndekoui_dioxus::icons::{PencilIcon, RedoIcon, TextQuoteIcon, UndoIcon, XIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::textarea::Textarea;

use super::format::plain_text_of;
use super::model::{Block, BlockKind, Studio};

const BLOCK: &str = "group hover:bg-foreground/[0.03] focus-within:bg-foreground/[0.03] relative -mx-3 rounded-lg px-3 py-1.5 transition-colors duration-150";

const BLOCK_TOOLS: &str = "bg-card hairline-ring ring-border absolute end-2 -top-4 z-10 flex rounded-full p-0.5 opacity-0 transition-opacity duration-150 group-focus-within:opacity-100 group-hover:opacity-100 pointer-coarse:opacity-100";

fn text_look_of(kind: BlockKind, is_first: bool) -> &'static str {
    if is_first {
        return "text-xl font-semibold text-balance";
    }
    match kind {
        BlockKind::Heading => "pt-2 text-base font-semibold text-balance",
        BlockKind::Text => "text-[15px] leading-relaxed text-pretty",
        BlockKind::Point => {
            "flex gap-2.5 text-[15px] leading-relaxed before:bg-foreground/40 before:mt-2.5 before:size-1.5 before:shrink-0 before:rounded-full"
        }
    }
}

#[component]
fn BlockEditor(studio: Signal<Studio>) -> Element {
    let mut studio = studio;
    let text = studio.read().edit_text.clone();
    let is_empty = text.trim().is_empty();
    rsx! {
        div { class: "flex flex-col gap-2 py-2",
            Textarea {
                value: text,
                aria_label: "Edit this passage",
                rows: "4",
                on_value_change: move |text: String| studio.write().edit_text = text,
            }
            div { class: "flex gap-2",
                Button {
                    size: ButtonSize::Sm,
                    disabled: is_empty,
                    onclick: move |_| studio.write().save_editing(),
                    "Save version"
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: move |_| studio.write().stop_editing(),
                    "Cancel"
                }
            }
        }
    }
}

#[component]
fn BlockView(block: Block, index: usize, studio: Signal<Studio>) -> Element {
    let mut studio = studio;
    let look = text_look_of(block.kind, index == 0);
    let is_streaming = studio.read().is_streaming();
    rsx! {
        div { class: BLOCK,
            p { class: look, "{block.text}" }
            div { class: BLOCK_TOOLS,
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: "Ask about this passage",
                    onclick: move |_| studio.write().ask_about(index),
                    TextQuoteIcon {}
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: "Edit this passage",
                    "data-passage": "{index}",
                    disabled: is_streaming,
                    onclick: move |_| studio.write().start_editing(index),
                    PencilIcon {}
                }
            }
        }
    }
}

#[component]
pub fn Canvas(studio: Signal<Studio>) -> Element {
    let mut studio = studio;
    let blocks = studio.read().canvas_blocks();
    let text = plain_text_of(&blocks);
    let line = studio.read().canvas_line();
    let editing = studio.read().editing;
    let has_older = studio.read().has_older();
    let has_newer = studio.read().has_newer();
    rsx! {
        header { class: "flex h-12 shrink-0 items-center gap-1 px-4",
            div { class: "flex min-w-0 flex-1 flex-col leading-tight",
                h2 { class: "text-[13px] font-medium", "Canvas" }
                p { "aria-live": "polite", class: "text-muted-foreground truncate text-xs tabular-nums", "{line}" }
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Older version",
                disabled: !has_older,
                onclick: move |_| studio.write().show_older(),
                UndoIcon {}
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Newer version",
                disabled: !has_newer,
                onclick: move |_| studio.write().show_newer(),
                RedoIcon {}
            }
            CopyButton { text, label: "Copy the page" }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Close the canvas",
                onclick: move |_| studio.write().is_canvas_open = false,
                class: "@6xl:hidden",
                XIcon {}
            }
        }
        article { "aria-label": "Page", class: "min-h-0 flex-1 overflow-y-auto px-7 pt-5 pb-12",
            div { class: "mx-auto flex max-w-xl flex-col gap-1.5",
                for (index , block) in blocks.into_iter().enumerate() {
                    if editing == Some(index) {
                        BlockEditor { key: "edit-{index}", studio }
                    } else {
                        BlockView { key: "{index}", block, index, studio }
                    }
                }
            }
        }
    }
}
