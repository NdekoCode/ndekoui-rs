use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    BoldIcon, CodeIcon, Heading1Icon, Heading2Icon, ItalicIcon, ListChecksIcon, ListIcon,
    ListOrderedIcon, QuoteIcon,
};

use crate::components::lib::words::count_of;
use crate::components::ui::kbd::{Kbd, KbdGroup};
use crate::components::ui::toggle::{Toggle, ToggleSize};

use super::parts::block_editor::{BlockEditor, BlockRows, use_block_editor};
use super::parts::blocks::{BOLD, Block, BlockKind, CODE, ITALIC, word_count_of};
use super::parts::library::CARD;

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

fn mark_icon_of(marker: &str) -> AnyView {
    match marker {
        BOLD => view! { <BoldIcon /> }.into_any(),
        ITALIC => view! { <ItalicIcon /> }.into_any(),
        _ => view! { <CodeIcon /> }.into_any(),
    }
}

fn kind_icon_of(kind: BlockKind) -> AnyView {
    match kind {
        BlockKind::Heading => view! { <Heading1Icon /> }.into_any(),
        BlockKind::Subheading => view! { <Heading2Icon /> }.into_any(),
        BlockKind::Bullet => view! { <ListIcon /> }.into_any(),
        BlockKind::Number => view! { <ListOrderedIcon /> }.into_any(),
        BlockKind::Check => view! { <ListChecksIcon /> }.into_any(),
        _ => view! { <QuoteIcon /> }.into_any(),
    }
}

fn mark_toggle(tool: &'static MarkTool, editor: BlockEditor) -> impl IntoView {
    let is_idle = Signal::derive(move || editor.active.get().is_none());
    let is_pressed = Signal::derive(move || editor.is_marked(tool.marker));
    view! {
        <Toggle
            size=ToggleSize::Sm
            class=TOOL
            attr:aria-label=tool.label
            disabled=is_idle
            pressed=is_pressed
            on_mouse_down=move |event: ev::MouseEvent| event.prevent_default()
            on_pressed_change=move |_: bool| editor.mark(tool.marker)
        >
            {mark_icon_of(tool.marker)}
        </Toggle>
    }
}

fn kind_toggle(kind: BlockKind, editor: BlockEditor) -> impl IntoView {
    let is_idle = Signal::derive(move || editor.active.get().is_none());
    let is_pressed = Signal::derive(move || {
        let active = editor.active_block();
        active.is_some_and(|block| block.kind == kind)
    });
    view! {
        <Toggle
            size=ToggleSize::Sm
            class=TOOL
            attr:aria-label=kind.label()
            disabled=is_idle
            pressed=is_pressed
            on_mouse_down=move |event: ev::MouseEvent| event.prevent_default()
            on_pressed_change=move |_: bool| editor.pick_kind(kind)
        >
            {kind_icon_of(kind)}
        </Toggle>
    }
}

#[component]
fn Toolbar(editor: BlockEditor) -> impl IntoView {
    let marks = MARK_TOOLS.iter().map(|tool| mark_toggle(tool, editor));
    let kinds = KINDS.into_iter().map(|kind| kind_toggle(kind, editor));
    view! {
        <div role="toolbar" aria-label="Formatting" class=TOOLBAR>
            {marks.collect_view()}
            <span class=DIVIDER></span>
            {kinds.collect_view()}
        </div>
    }
}

#[component]
pub fn Notes03() -> impl IntoView {
    let title = RwSignal::new("Community garden, first meeting".to_string());
    let editor = use_block_editor(first_blocks);
    let words = move || editor.blocks.with(|blocks| word_count_of(blocks));
    view! {
        <section aria-label="Note editor" class=cn(&[CARD, "w-full max-w-xl"])>
            <Toolbar editor=editor />
            <div class="flex flex-col gap-3 px-5 pt-5 pb-6">
                <input
                    class=TITLE
                    aria-label="Note title"
                    placeholder="Untitled note"
                    prop:value=title
                    on:input=move |event| title.set(event_target_value(&event))
                />
                <BlockRows editor=editor label="Note body" />
            </div>
            <footer class="text-muted-foreground flex flex-wrap items-center justify-between gap-2 px-5 pb-4 text-xs">
                <span class="tabular-nums">{move || count_of(words(), "word", None)}</span>
                <span class="flex items-center gap-1.5">
                    <KbdGroup>
                        <Kbd>"Ctrl"</Kbd>
                        <Kbd>"B"</Kbd>
                    </KbdGroup>
                    "bold"
                    <KbdGroup>
                        <Kbd>"Ctrl"</Kbd>
                        <Kbd>"I"</Kbd>
                    </KbdGroup>
                    "italic"
                </span>
            </footer>
        </section>
    }
}
