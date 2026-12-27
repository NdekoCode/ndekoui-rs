use leptos::prelude::*;
use ndekoui_leptos::icons::{PencilIcon, RedoIcon, TextQuoteIcon, UndoIcon, XIcon};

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
fn BlockEditor(studio: RwSignal<Studio>) -> impl IntoView {
    let text = Signal::derive(move || studio.with(|studio| studio.edit_text.clone()));
    let is_empty = Signal::derive(move || text.get().trim().is_empty());
    view! {
        <div class="flex flex-col gap-2 py-2">
            <Textarea
                value=text
                attr:aria-label="Edit this passage"
                attr:rows="4"
                on_value_change=move |text: String| {
                    studio.update(|studio| studio.edit_text = text);
                }
            />
            <div class="flex gap-2">
                <Button
                    size=ButtonSize::Sm
                    disabled=is_empty
                    on_click=move |_| studio.update(Studio::save_editing)
                >
                    "Save version"
                </Button>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=move |_| studio.update(Studio::stop_editing)
                >
                    "Cancel"
                </Button>
            </div>
        </div>
    }
}

#[component]
fn BlockView(block: Block, index: usize, studio: RwSignal<Studio>) -> impl IntoView {
    let look = text_look_of(block.kind, index == 0);
    let is_streaming = Signal::derive(move || studio.with(Studio::is_streaming));
    view! {
        <div class=BLOCK>
            <p class=look>{block.text}</p>
            <div class=BLOCK_TOOLS>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label="Ask about this passage"
                    on_click=move |_| studio.update(|studio| studio.ask_about(index))
                >
                    <TextQuoteIcon />
                </Button>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label="Edit this passage"
                    attr:data-passage=index
                    disabled=is_streaming
                    on_click=move |_| studio.update(|studio| studio.start_editing(index))
                >
                    <PencilIcon />
                </Button>
            </div>
        </div>
    }
}

#[component]
pub fn Canvas(studio: RwSignal<Studio>) -> impl IntoView {
    let blocks = Memo::new(move |_| studio.with(Studio::canvas_blocks));
    let text = Signal::derive(move || blocks.with(|blocks| plain_text_of(blocks)));
    let line = Memo::new(move |_| studio.with(Studio::canvas_line));
    let editing = Memo::new(move |_| studio.with(|studio| studio.editing));
    let has_no_older = Signal::derive(move || !studio.with(Studio::has_older));
    let has_no_newer = Signal::derive(move || !studio.with(Studio::has_newer));
    let items = move || {
        let shown = blocks.get();
        let open = editing.get();
        shown
            .into_iter()
            .enumerate()
            .map(|(index, block)| {
                if open == Some(index) {
                    return view! { <BlockEditor studio=studio /> }.into_any();
                }
                view! { <BlockView block=block index=index studio=studio /> }.into_any()
            })
            .collect_view()
    };
    view! {
        <header class="flex h-12 shrink-0 items-center gap-1 px-4">
            <div class="flex min-w-0 flex-1 flex-col leading-tight">
                <h2 class="text-[13px] font-medium">"Canvas"</h2>
                <p
                    aria-live="polite"
                    class="text-muted-foreground truncate text-xs tabular-nums"
                >
                    {move || line.get()}
                </p>
            </div>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Older version"
                disabled=has_no_older
                on_click=move |_| studio.update(Studio::show_older)
            >
                <UndoIcon />
            </Button>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Newer version"
                disabled=has_no_newer
                on_click=move |_| studio.update(Studio::show_newer)
            >
                <RedoIcon />
            </Button>
            <CopyButton text=text label="Copy the page" />
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Close the canvas"
                on_click=move |_| studio.update(|studio| studio.is_canvas_open = false)
                class="@6xl:hidden"
            >
                <XIcon />
            </Button>
        </header>
        <article aria-label="Page" class="min-h-0 flex-1 overflow-y-auto px-7 pt-5 pb-12">
            <div class="mx-auto flex max-w-xl flex-col gap-1.5">{items}</div>
        </article>
    }
}
