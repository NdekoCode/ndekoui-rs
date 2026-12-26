use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    BoldIcon, CodeIcon, Heading1Icon, Heading2Icon, ItalicIcon, QuoteIcon,
};

use crate::components::lib::words::count_of;
use crate::components::ui::toggle::{Toggle, ToggleSize};

use super::parts::block_editor::{BlockEditor, BlockRows, use_block_editor};
use super::parts::blocks::{BOLD, Block, BlockKind, CODE, ITALIC, word_count_of};
use super::parts::surface::{CARD, LAYER};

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
        _ => view! { <QuoteIcon /> }.into_any(),
    }
}

fn mark_toggle(marker: &'static str, label: &'static str, editor: BlockEditor) -> impl IntoView {
    let is_pressed = Signal::derive(move || editor.is_marked(marker));
    view! {
        <Toggle
            size=ToggleSize::Sm
            class=TOOL
            attr:aria-label=label
            pressed=is_pressed
            on_mouse_down=move |event: ev::MouseEvent| event.prevent_default()
            on_pressed_change=move |_: bool| editor.mark(marker)
        >
            {mark_icon_of(marker)}
        </Toggle>
    }
}

fn kind_toggle(choice: BlockKind, editor: BlockEditor) -> impl IntoView {
    let is_pressed = Signal::derive(move || {
        let active = editor.active_block();
        active.is_some_and(|block| block.kind == choice)
    });
    view! {
        <Toggle
            size=ToggleSize::Sm
            class=TOOL
            attr:aria-label=choice.label()
            pressed=is_pressed
            on_mouse_down=move |event: ev::MouseEvent| event.prevent_default()
            on_pressed_change=move |_: bool| editor.pick_kind(choice)
        >
            {kind_icon_of(choice)}
        </Toggle>
    }
}

#[component]
fn FloatingToolbar(editor: BlockEditor) -> impl IntoView {
    let has_selection = Memo::new(move |_| {
        let (start, end) = editor.selection.get();
        start != end
    });
    let toolbar_class = cn(&[
        LAYER,
        "bottom-full left-0 mb-1.5 flex origin-bottom-left items-center gap-0.5",
    ]);
    let toolbar_class = StoredValue::new(toolbar_class);
    let marks = move || {
        let toggles = MARKS.into_iter();
        toggles
            .map(|(marker, label)| mark_toggle(marker, label, editor))
            .collect_view()
    };
    let kinds = move || {
        let toggles = KINDS.into_iter();
        toggles.map(|kind| kind_toggle(kind, editor)).collect_view()
    };
    view! {
        <Show when=move || has_selection.get()>
            <div
                role="toolbar"
                aria-label="Format the selection"
                class=toolbar_class.get_value()
            >
                {marks()}
                <span class="bg-foreground/10 mx-1 h-4 w-px"></span>
                {kinds()}
            </div>
        </Show>
    }
}

#[component]
pub fn Editor01() -> impl IntoView {
    let editor = use_block_editor(first_blocks);
    let words = move || editor.blocks.with(|blocks| word_count_of(blocks));
    view! {
        <section
            aria-label="Letter"
            class=cn(&[CARD, "flex w-full max-w-xl flex-col gap-6 px-6 pt-8 pb-4"])
        >
            <BlockRows
                editor=editor
                label="Letter text"
                layer=move || view! { <FloatingToolbar editor=editor /> }
            />
            <p class="text-muted-foreground text-xs tabular-nums">
                {move || count_of(words(), "word", None)}
            </p>
        </section>
    }
}
