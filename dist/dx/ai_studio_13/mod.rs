use dioxus::prelude::*;

use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ArrowDownIcon, ArrowUpIcon, PlusIcon, Trash2Icon};

use crate::components::words::count_of;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::copy_button::CopyButton;
use crate::components::switch::Switch;
use crate::components::textarea::Textarea;

use self::parts::panel::{ENTER, HINT, PanelCard, WELL};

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
pub fn AiStudio13() -> Element {
    let mut blocks = use_signal(starting_blocks);
    let current = blocks();
    let result = compiled(&current);
    let last = current.len().saturating_sub(1);

    rsx! {
        PanelCard {
            class: "max-w-4xl",
            title: "System prompt",
            hint: "Build it from blocks, switch one off to see what it changes.",
            div { class: "grid gap-4 md:grid-cols-2",
                div { class: "flex flex-col gap-2",
                    for (index, block) in current.iter().cloned().enumerate() {
                        div { key: "{block.id}", class: block_class_of(block.is_on),
                            div { class: "flex items-center gap-1",
                                span { class: "me-auto text-[13px] font-medium", "{block.title}" }
                                Button {
                                    size: ButtonSize::IconSm,
                                    variant: ButtonVariant::Ghost,
                                    disabled: index == 0,
                                    focusable_when_disabled: true,
                                    aria_label: "Move {block.title} up",
                                    onclick: move |_| {
                                        let next = moved(&blocks.peek(), block.id, true);
                                        blocks.set(next);
                                    },
                                    ArrowUpIcon {}
                                }
                                Button {
                                    size: ButtonSize::IconSm,
                                    variant: ButtonVariant::Ghost,
                                    disabled: index == last,
                                    focusable_when_disabled: true,
                                    aria_label: "Move {block.title} down",
                                    onclick: move |_| {
                                        let next = moved(&blocks.peek(), block.id, false);
                                        blocks.set(next);
                                    },
                                    ArrowDownIcon {}
                                }
                                Button {
                                    size: ButtonSize::IconSm,
                                    variant: ButtonVariant::Ghost,
                                    aria_label: "Remove {block.title}",
                                    onclick: move |_| {
                                        let next = without(&blocks.peek(), block.id);
                                        blocks.set(next);
                                    },
                                    Trash2Icon {}
                                }
                                Switch {
                                    class: "ms-1",
                                    checked: block.is_on,
                                    aria_label: "Use {block.title}",
                                    on_checked_change: move |is_on: bool| {
                                        let next = edited(&blocks.peek(), block.id, |found| found.is_on = is_on);
                                        blocks.set(next);
                                    },
                                }
                            }
                            Textarea {
                                value: block.text.clone(),
                                aria_label: "{block.title}",
                                placeholder: block.placeholder,
                                class: "bg-card min-h-14",
                                on_value_change: move |text: String| {
                                    let next = edited(&blocks.peek(), block.id, |found| found.text = text.clone());
                                    blocks.set(next);
                                },
                            }
                        }
                    }
                    div { class: "flex flex-wrap gap-1.5",
                        for id in missing_kinds(&current) {
                            Button {
                                key: "{id}",
                                size: ButtonSize::Sm,
                                variant: ButtonVariant::Outline,
                                onclick: move |_| blocks.write().push(block_of(id)),
                                PlusIcon {}
                                "Add {KINDS[id].title}"
                            }
                        }
                    }
                }
                div { class: "flex min-w-0 flex-col gap-2 md:sticky md:top-4 md:self-start",
                    div { class: "flex items-center justify-between gap-2",
                        span { class: "text-[13px] font-medium", "What the model reads" }
                        CopyButton { text: result.clone(), label: "Copy the system prompt" }
                    }
                    pre { class: cn(&[WELL, "min-h-40 p-3 font-mono text-xs leading-relaxed whitespace-pre-wrap"]),
                        if result.is_empty() {
                            span { class: "text-muted-foreground", "Nothing is sent. Add a block or switch one on." }
                        } else {
                            "{result}"
                        }
                    }
                    p { "aria-live": "polite", class: HINT, {size_line_of(&result)} }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
