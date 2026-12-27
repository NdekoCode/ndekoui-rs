use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    BoldIcon, CodeIcon, Heading1Icon, Heading2Icon, ItalicIcon, QuoteIcon,
};

use crate::components::words::count_of;
use crate::components::toggle::{Toggle, ToggleSize};

use self::parts::block_editor::{BlockEditor, BlockRows, use_block_editor};
use self::parts::blocks::{BOLD, Block, BlockKind, CODE, ITALIC, word_count_of};
use self::parts::surface::{CARD, LAYER};

const TOOL: &str = "size-7 min-w-7 px-0 [&_svg]:size-4";

const MARKS: [(&str, &str); 3] = [(BOLD, "Bold"), (ITALIC, "Italic"), (CODE, "Code")];

const KINDS: [BlockKind; 3] = [BlockKind::Heading, BlockKind::Subheading, BlockKind::Quote];

fn first_blocks() -> Vec<Block> {
    vec![
        Block::new(1, BlockKind::Heading, "A letter to new volunteers"),
        Block::new(
            2,
            BlockKind::Text,
            "Thank you for giving us your **Saturday mornings**. The first hour is slow on purpose: we walk the rows, we name the plants, and nobody carries anything heavy.",
        ),
        Block::new(
            3,
            BlockKind::Text,
            "Select a few words in this paragraph and the toolbar opens above it. Press `Ctrl B` or `Ctrl I` if you would rather keep your hands on the keyboard.",
        ),
        Block::new(
            4,
            BlockKind::Quote,
            "Bring gloves. We have _two_ spare pairs, and they are always the first to go.",
        ),
    ]
}

fn mark_icon_of(marker: &str) -> Element {
    match marker {
        BOLD => rsx! { BoldIcon {} },
        ITALIC => rsx! { ItalicIcon {} },
        _ => rsx! { CodeIcon {} },
    }
}

fn kind_icon_of(kind: BlockKind) -> Element {
    match kind {
        BlockKind::Heading => rsx! { Heading1Icon {} },
        BlockKind::Subheading => rsx! { Heading2Icon {} },
        _ => rsx! { QuoteIcon {} },
    }
}

#[component]
fn FloatingToolbar(editor: BlockEditor) -> Element {
    let (start, end) = (editor.selection)();
    let kind = editor.active_block().map(|block| block.kind);
    if start == end {
        return rsx! {};
    }
    rsx! {
        div {
            role: "toolbar",
            aria_label: "Format the selection",
            class: cn(&[LAYER, "bottom-full left-0 mb-1.5 flex origin-bottom-left items-center gap-0.5"]),
            for (marker, label) in MARKS {
                Toggle {
                    key: "{label}",
                    size: ToggleSize::Sm,
                    class: TOOL,
                    aria_label: label,
                    pressed: editor.is_marked(marker),
                    onmousedown: move |event: MouseEvent| event.prevent_default(),
                    on_pressed_change: move |_| editor.mark(marker),
                    {mark_icon_of(marker)}
                }
            }
            span { class: "bg-foreground/10 mx-1 h-4 w-px" }
            for choice in KINDS {
                Toggle {
                    key: "{choice.label()}",
                    size: ToggleSize::Sm,
                    class: TOOL,
                    aria_label: choice.label(),
                    pressed: kind == Some(choice),
                    onmousedown: move |event: MouseEvent| event.prevent_default(),
                    on_pressed_change: move |_| editor.pick_kind(choice),
                    {kind_icon_of(choice)}
                }
            }
        }
    }
}

#[component]
pub fn Editor01() -> Element {
    let editor = use_block_editor(first_blocks);
    let words = word_count_of(&editor.blocks.read());
    rsx! {
        section { aria_label: "Letter", class: cn(&[CARD, "flex w-full max-w-xl flex-col gap-6 px-6 pt-8 pb-4"]),
            BlockRows {
                editor,
                label: "Letter text",
                layer: rsx! {
                    FloatingToolbar { editor }
                },
            }
            p { class: "text-muted-foreground text-xs tabular-nums", {count_of(words, "word", None)} }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
