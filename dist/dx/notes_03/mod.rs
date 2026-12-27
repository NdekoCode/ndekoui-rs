use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    BoldIcon, CodeIcon, Heading1Icon, Heading2Icon, ItalicIcon, ListChecksIcon, ListIcon,
    ListOrderedIcon, QuoteIcon,
};

use crate::components::words::count_of;
use crate::components::kbd::{Kbd, KbdGroup};
use crate::components::toggle::{Toggle, ToggleSize};

use self::parts::block_editor::{BlockEditor, BlockRows, use_block_editor};
use self::parts::blocks::{BOLD, Block, BlockKind, CODE, ITALIC, word_count_of};
use self::parts::library::CARD;

const TITLE: &str =
    "w-full bg-transparent text-xl font-semibold outline-none placeholder:text-muted-foreground";

const TOOLBAR: &str = "bg-foreground/[0.03] flex flex-wrap items-center gap-0.5 rounded-t-xl p-1.5";

const TOOL: &str = "size-7 min-w-7 px-0 [&_svg]:size-4";

const DIVIDER: &str = "bg-foreground/10 mx-1 h-4 w-px";

struct MarkTool {
    marker: &'static str,
    label: &'static str,
}

static MARK_TOOLS: [MarkTool; 3] = [
    MarkTool {
        marker: BOLD,
        label: "Bold",
    },
    MarkTool {
        marker: ITALIC,
        label: "Italic",
    },
    MarkTool {
        marker: CODE,
        label: "Code",
    },
];

const KINDS: [BlockKind; 6] = [
    BlockKind::Heading,
    BlockKind::Subheading,
    BlockKind::Bullet,
    BlockKind::Number,
    BlockKind::Check,
    BlockKind::Quote,
];

fn first_blocks() -> Vec<Block> {
    vec![
        Block::new(
            1,
            BlockKind::Text,
            "Agreed on **two sites** and _one_ shared shed. Ilan keeps the keys.",
        ),
        Block::new(2, BlockKind::Heading, "Before the first planting"),
        Block::new(3, BlockKind::Check, "Test the soil on both plots").done(),
        Block::new(4, BlockKind::Check, "Borrow the tiller from the school"),
        Block::new(5, BlockKind::Check, "Print the watering rota"),
        Block::new(6, BlockKind::Heading, "Order of work"),
        Block::new(7, BlockKind::Number, "Mark the beds with string"),
        Block::new(8, BlockKind::Number, "Lay the compost, about `4 cm`"),
        Block::new(
            9,
            BlockKind::Quote,
            "If it rains on Saturday, we meet on Sunday at ten.",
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
        BlockKind::Bullet => rsx! { ListIcon {} },
        BlockKind::Number => rsx! { ListOrderedIcon {} },
        BlockKind::Check => rsx! { ListChecksIcon {} },
        _ => rsx! { QuoteIcon {} },
    }
}

#[component]
fn Toolbar(editor: BlockEditor) -> Element {
    let active = editor.active_block();
    let is_idle = active.is_none();
    let active_kind = active.map(|block| block.kind);
    rsx! {
        div { role: "toolbar", aria_label: "Formatting", class: TOOLBAR,
            for tool in MARK_TOOLS.iter() {
                Toggle {
                    key: "{tool.label}",
                    size: ToggleSize::Sm,
                    class: TOOL,
                    aria_label: tool.label,
                    disabled: is_idle,
                    pressed: editor.is_marked(tool.marker),
                    onmousedown: move |event: MouseEvent| event.prevent_default(),
                    on_pressed_change: move |_| editor.mark(tool.marker),
                    {mark_icon_of(tool.marker)}
                }
            }
            span { class: DIVIDER }
            for kind in KINDS {
                Toggle {
                    key: "{kind.label()}",
                    size: ToggleSize::Sm,
                    class: TOOL,
                    aria_label: kind.label(),
                    disabled: is_idle,
                    pressed: active_kind == Some(kind),
                    onmousedown: move |event: MouseEvent| event.prevent_default(),
                    on_pressed_change: move |_| editor.pick_kind(kind),
                    {kind_icon_of(kind)}
                }
            }
        }
    }
}

#[component]
pub fn Notes03() -> Element {
    let mut title = use_signal(|| "Community garden, first meeting".to_string());
    let editor = use_block_editor(first_blocks);
    let words = word_count_of(&editor.blocks.read());
    rsx! {
        section { aria_label: "Note editor", class: cn(&[CARD, "w-full max-w-xl"]),
            Toolbar { editor }
            div { class: "flex flex-col gap-3 px-5 pt-5 pb-6",
                input {
                    class: TITLE,
                    aria_label: "Note title",
                    placeholder: "Untitled note",
                    value: title(),
                    oninput: move |event| title.set(event.value()),
                }
                BlockRows { editor, label: "Note body" }
            }
            footer { class: "text-muted-foreground flex flex-wrap items-center justify-between gap-2 px-5 pb-4 text-xs",
                span { class: "tabular-nums", {count_of(words, "word", None)} }
                span { class: "flex items-center gap-1.5",
                    KbdGroup {
                        Kbd { "Ctrl" }
                        Kbd { "B" }
                    }
                    "bold"
                    KbdGroup {
                        Kbd { "Ctrl" }
                        Kbd { "I" }
                    }
                    "italic"
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
