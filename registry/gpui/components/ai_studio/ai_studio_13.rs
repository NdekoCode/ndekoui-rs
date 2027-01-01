use ndekoui_gpui::icons::{ArrowDownIcon, ArrowUpIcon, PlusIcon, Trash2Icon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::switch::Switch;
use crate::components::ui::textarea::Textarea;

use super::parts::panel::{PanelCard, enter_look, hint_look, well_look};

const LETTERS_PER_TOKEN: usize = 4;

fn block_look() -> Look {
    Look::new()
        .flex()
        .flex_col()
        .gap_2()
        .p_3()
        .transition(Moves::OPACITY, 200, Curve::Default)
}

#[derive(Clone, PartialEq)]
struct Block {
    id: usize,
    title: &'static str,
    placeholder: &'static str,
    text: String,
    is_on: bool,
}

#[derive(Clone)]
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

fn block_look_of(is_on: bool) -> Look {
    if is_on {
        return cn([well_look(), enter_look(), block_look()]);
    }
    cn([
        well_look(),
        enter_look(),
        block_look(),
        Look::new().opacity(0.6),
    ])
}

pub struct AiStudio13 {
    key: Key,
}

component!(AiStudio13);
ndekoui_gpui::default_new!(AiStudio13);

#[allow(dead_code)]
impl AiStudio13 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AiStudio13 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let blocks = use_signal(window, cx, starting_blocks);
        let current = blocks();
        let result = compiled(&current);
        let last = current.len().saturating_sub(1);

        PanelCard::new()
            .look(Look::new().max_w(rems(56.0)))
            .title("System prompt")
            .hint("Build it from blocks, switch one off to see what it changes.")
            .child(
                div()
                    .look(Look::new().grid().gap_4().md(|look| look.grid_cols(2)))
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2())
                            .children(
                                current
                                    .iter()
                                    .cloned()
                                    .enumerate()
                                    .map(|(index, block)| {
                                        div()
                                            .id(block.id)
                                            .look(block_look_of(block.is_on))
                                            .child(
                                                div()
                                                    .look(Look::new().flex().items_center().gap_1())
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .mr_auto()
                                                                    .text_size(px(13.0))
                                                                    .font_weight(FontWeight::MEDIUM),
                                                            )
                                                            .child(block.title),
                                                    )
                                                    .child(
                                                        Button::new()
                                                            .size(ButtonSize::IconSm)
                                                            .variant(ButtonVariant::Ghost)
                                                            .disabled(index == 0)
                                                            .focusable_when_disabled(true)
                                                            .aria_label(format!("Move {} up", block.title))
                                                            .on_click({
                                                                let block = block.clone();
                                                                let blocks = blocks.clone();
                                                                move |_| {
                                                                    let next = moved(&blocks.peek(), block.id, true);
                                                                    blocks.set(next);
                                                                }
                                                            })
                                                            .child(ArrowUpIcon::new()),
                                                    )
                                                    .child(
                                                        Button::new()
                                                            .size(ButtonSize::IconSm)
                                                            .variant(ButtonVariant::Ghost)
                                                            .disabled(index == last)
                                                            .focusable_when_disabled(true)
                                                            .aria_label(format!("Move {} down", block.title))
                                                            .on_click({
                                                                let block = block.clone();
                                                                let blocks = blocks.clone();
                                                                move |_| {
                                                                    let next = moved(&blocks.peek(), block.id, false);
                                                                    blocks.set(next);
                                                                }
                                                            })
                                                            .child(ArrowDownIcon::new()),
                                                    )
                                                    .child(
                                                        Button::new()
                                                            .size(ButtonSize::IconSm)
                                                            .variant(ButtonVariant::Ghost)
                                                            .aria_label(format!("Remove {}", block.title))
                                                            .on_click({
                                                                let block = block.clone();
                                                                let blocks = blocks.clone();
                                                                move |_| {
                                                                    let next = without(&blocks.peek(), block.id);
                                                                    blocks.set(next);
                                                                }
                                                            })
                                                            .child(Trash2Icon::new()),
                                                    )
                                                    .child(
                                                        Switch::new()
                                                            .look(Look::new().ml_1())
                                                            .checked(block.is_on)
                                                            .aria_label(format!("Use {}", block.title))
                                                            .on_checked_change({
                                                                let block = block.clone();
                                                                let blocks = blocks.clone();
                                                                move |is_on: bool| {
                                                                    let next = edited(
                                                                        &blocks.peek(),
                                                                        block.id,
                                                                        |found| found.is_on = is_on,
                                                                    );
                                                                    blocks.set(next);
                                                                }
                                                            }),
                                                    ),
                                            )
                                            .child(
                                                Textarea::new()
                                                    .look(Look::new().bg(theme().card).min_h(rems(3.5)))
                                                    .value(block.text.clone())
                                                    .aria_label(block.title)
                                                    .placeholder(block.placeholder)
                                                    .on_value_change({
                                                        let blocks = blocks.clone();
                                                        move |text: String| {
                                                            let next = edited(
                                                                &blocks.peek(),
                                                                block.id,
                                                                |found| found.text = text.clone(),
                                                            );
                                                            blocks.set(next);
                                                        }
                                                    }),
                                            )
                                    }),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_wrap().gap_1p5())
                                    .children(
                                        missing_kinds(&current)
                                            .into_iter()
                                            .map(|id| {
                                                Button::new()
                                                    .key(id)
                                                    .size(ButtonSize::Sm)
                                                    .variant(ButtonVariant::Outline)
                                                    .on_click({
                                                        let blocks = blocks.clone();
                                                        let id = id.clone();
                                                        move |_| blocks.write().push(block_of(id))
                                                    })
                                                    .child(PlusIcon::new())
                                                    .child(format!("Add {}", KINDS[id].title))
                                            }),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_col()
                                    .gap_2()
                                    .md(|look| look.sticky().top_4().self_start()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new().flex().items_center().justify_between().gap_2(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("What the model reads"),
                                    )
                                    .child(
                                        CopyButton::new()
                                            .text(result.clone())
                                            .label("Copy the system prompt"),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        cn([
                                            Look::new().font_family(MONO),
                                            cn([
                                                well_look(),
                                                Look::new()
                                                    .min_h_40()
                                                    .p_3()
                                                    .font_family(MONO)
                                                    .text_xs()
                                                    .line_height(relative(1.625))
                                                    .whitespace_normal(),
                                            ]),
                                        ]),
                                    )
                                    .map(|parent| {
                                        if result.is_empty() {
                                            return parent
                                                .child(
                                                    div()
                                                        .look(Look::new().text_color(theme().muted_foreground))
                                                        .child("Nothing is sent. Add a block or switch one on."),
                                                );
                                        }
                                        parent.child(result.clone())
                                    }),
                            )
                            .child(div().look(hint_look()).child(size_line_of(&result))),
                    ),
            )
    }
}
