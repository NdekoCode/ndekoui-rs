use leptos::ev;
use leptos::prelude::*;

use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ArrowDownIcon, ArrowUpIcon, PlusIcon, Trash2Icon};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::switch::Switch;
use crate::components::ui::textarea::Textarea;

use super::parts::panel::{ENTER, HINT, PanelCard, WELL};

const LETTERS_PER_TOKEN: usize = 4;

const BLOCK: &str = "flex flex-col gap-2 p-3 transition-opacity duration-200";

#[derive(Clone, PartialEq)]
struct Block {
    id: usize,
    title: &'static str,
    placeholder: &'static str,
    text: String,
    is_on: bool,
}

struct Kind {
    title: &'static str,
    placeholder: &'static str,
    text: &'static str,
}

static KINDS: [Kind; 5] = [
    Kind {
        title: "Role",
        placeholder: "Who is the assistant",
        text: "You help visitors of the Harbour Museum plan their day.",
    },
    Kind {
        title: "Rules",
        placeholder: "What it always or never does",
        text: "Only use the opening hours given below. Never promise a seat on a guided tour.",
    },
    Kind {
        title: "Tone",
        placeholder: "How it sounds",
        text: "Friendly and brief. No jokes about the exhibits.",
    },
    Kind {
        title: "Format",
        placeholder: "What the reply looks like",
        text: "Two sentences at most, then one suggestion.",
    },
    Kind {
        title: "Example",
        placeholder: "A question and the reply you want",
        text: "Question: is there a cafe? Reply: Yes, on the ground floor, open until five.",
    },
];

fn block_of(id: usize) -> Block {
    let kind = &KINDS[id];
    Block {
        id,
        title: kind.title,
        placeholder: kind.placeholder,
        text: kind.text.to_string(),
        is_on: true,
    }
}

fn starting_blocks() -> Vec<Block> {
    (0..4).map(block_of).collect()
}

fn missing_kinds(blocks: &[Block]) -> Vec<usize> {
    let mut missing = Vec::new();
    for id in 0..KINDS.len() {
        let is_used = blocks.iter().any(|block| block.id == id);
        if !is_used {
            missing.push(id);
        }
    }
    missing
}

fn is_included(block: &Block) -> bool {
    let has_text = !block.text.trim().is_empty();
    block.is_on && has_text
}

fn compiled(blocks: &[Block]) -> String {
    let mut parts = Vec::new();
    for block in blocks {
        if is_included(block) {
            let text = block.text.trim();
            parts.push(format!("# {}\n{text}", block.title));
        }
    }
    parts.join("\n\n")
}

fn moved(blocks: &[Block], id: usize, is_up: bool) -> Vec<Block> {
    let mut next = blocks.to_vec();
    let position = next.iter().position(|block| block.id == id);
    let Some(position) = position else {
        return next;
    };
    let last = next.len() - 1;
    let target = match is_up {
        true => position.saturating_sub(1),
        false => (position + 1).min(last),
    };
    next.swap(position, target);
    next
}

fn edited(blocks: &[Block], id: usize, edit: impl Fn(&mut Block)) -> Vec<Block> {
    let mut next = blocks.to_vec();
    for block in next.iter_mut() {
        if block.id == id {
            edit(block);
        }
    }
    next
}

fn without(blocks: &[Block], id: usize) -> Vec<Block> {
    let kept = blocks.iter().filter(|block| block.id != id);
    kept.cloned().collect()
}

fn size_line_of(text: &str) -> String {
    let tokens = text.len().div_ceil(LETTERS_PER_TOKEN);
    let label = count_of(tokens, "token", None);
    format!("About {label}, sent with every message")
}

fn block_class_of(is_on: bool) -> String {
    if is_on {
        return cn(&[WELL, ENTER, BLOCK]);
    }
    cn(&[WELL, ENTER, BLOCK, "opacity-60"])
}

#[component]
fn BlockCard(block: Block, blocks: RwSignal<Vec<Block>>) -> impl IntoView {
    let id = block.id;
    let title = block.title;
    let starting_text = block.text.clone();
    let starts_on = block.is_on;
    let found = move || blocks.with(|current| current.iter().find(|entry| entry.id == id).cloned());
    let text = Signal::derive(move || match found() {
        Some(entry) => entry.text,
        None => starting_text.clone(),
    });
    let is_on = Signal::derive(move || match found() {
        Some(entry) => entry.is_on,
        None => starts_on,
    });
    let is_first = Signal::derive(move || {
        blocks.with(|current| current.first().is_some_and(|entry| entry.id == id))
    });
    let is_last = Signal::derive(move || {
        blocks.with(|current| current.last().is_some_and(|entry| entry.id == id))
    });
    let move_up = move |_: ev::MouseEvent| {
        let next = blocks.with_untracked(|current| moved(current, id, true));
        blocks.set(next);
    };
    let move_down = move |_: ev::MouseEvent| {
        let next = blocks.with_untracked(|current| moved(current, id, false));
        blocks.set(next);
    };
    let remove = move |_: ev::MouseEvent| {
        let next = blocks.with_untracked(|current| without(current, id));
        blocks.set(next);
    };
    let change_on = move |next_on: bool| {
        let next =
            blocks.with_untracked(|current| edited(current, id, |entry| entry.is_on = next_on));
        blocks.set(next);
    };
    let change_text = move |next_text: String| {
        let next = blocks
            .with_untracked(|current| edited(current, id, |entry| entry.text = next_text.clone()));
        blocks.set(next);
    };
    view! {
        <div class=move || block_class_of(is_on.get())>
            <div class="flex items-center gap-1">
                <span class="me-auto text-[13px] font-medium">{title}</span>
                <Button
                    size=ButtonSize::IconSm
                    variant=ButtonVariant::Ghost
                    disabled=is_first
                    focusable_when_disabled=true
                    attr:aria-label=format!("Move {title} up")
                    on_click=move_up
                >
                    <ArrowUpIcon />
                </Button>
                <Button
                    size=ButtonSize::IconSm
                    variant=ButtonVariant::Ghost
                    disabled=is_last
                    focusable_when_disabled=true
                    attr:aria-label=format!("Move {title} down")
                    on_click=move_down
                >
                    <ArrowDownIcon />
                </Button>
                <Button
                    size=ButtonSize::IconSm
                    variant=ButtonVariant::Ghost
                    attr:aria-label=format!("Remove {title}")
                    on_click=remove
                >
                    <Trash2Icon />
                </Button>
                <Switch
                    class="ms-1"
                    checked=is_on
                    attr:aria-label=format!("Use {title}")
                    on_checked_change=change_on
                />
            </div>
            <Textarea
                value=text
                attr:aria-label=title
                attr:placeholder=block.placeholder
                class="bg-card min-h-14"
                on_value_change=change_text
            />
        </div>
    }
}

#[component]
pub fn AiStudio13() -> impl IntoView {
    let blocks = RwSignal::new(starting_blocks());
    let result = Memo::new(move |_| blocks.with(|current| compiled(current)));
    let result_text = Signal::derive(move || result.get());
    let is_empty = move || result.with(String::is_empty);
    let add_button = move |id: usize| {
        let add = move |_: ev::MouseEvent| blocks.update(|current| current.push(block_of(id)));
        view! {
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline on_click=add>
                <PlusIcon />
                {format!("Add {}", KINDS[id].title)}
            </Button>
        }
    };

    view! {
        <PanelCard
            class="max-w-4xl"
            title="System prompt"
            hint="Build it from blocks, switch one off to see what it changes."
        >
            <div class="grid gap-4 md:grid-cols-2">
                <div class="flex flex-col gap-2">
                    <For each=move || blocks.get() key=|block| block.id let:block>
                        <BlockCard block=block blocks=blocks />
                    </For>
                    <div class="flex flex-wrap gap-1.5">
                        <For
                            each=move || blocks.with(|current| missing_kinds(current))
                            key=|id| *id
                            children=add_button
                        />
                    </div>
                </div>
                <div class="flex min-w-0 flex-col gap-2 md:sticky md:top-4 md:self-start">
                    <div class="flex items-center justify-between gap-2">
                        <span class="text-[13px] font-medium">"What the model reads"</span>
                        <CopyButton text=result_text label="Copy the system prompt" />
                    </div>
                    <pre class=cn(
                        &[
                            WELL,
                            "min-h-40 p-3 font-mono text-xs leading-relaxed whitespace-pre-wrap",
                        ],
                    )>
                        <Show when=is_empty fallback=move || move || result.get()>
                            <span class="text-muted-foreground">
                                "Nothing is sent. Add a block or switch one on."
                            </span>
                        </Show>
                    </pre>
                    <p aria-live="polite" class=HINT>
                        {move || result.with(|text| size_line_of(text))}
                    </p>
                </div>
            </div>
        </PanelCard>
    }
}
