use ndekoui_gpui::icons::PlusIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_container::{ChatContainerContent, ChatContainerRoot};
use crate::components::ui::chat_message::{Message, MessageContent};

#[derive(Clone, PartialEq)]
struct ChatLine {
    id: String,
    is_mine: bool,
    text: &'static str,
}

const SEED_TEXTS: [&str; 4] = [
    "The pricing copy is ready for review",
    "Thanks, I will read it after lunch",
    "The hero demo still needs a pass",
    "I can take it this afternoon",
];

const NEW_TEXTS: [&str; 4] = [
    "Docs search ships tomorrow",
    "Design review moved to Thursday",
    "The beta list has fifty workspaces now",
    "Launch plan is attached to the project",
];

fn is_reader_line(index: usize) -> bool {
    index % 2 == 1
}

fn seed_lines() -> Vec<ChatLine> {
    let mut lines = Vec::new();
    for (index, text) in SEED_TEXTS.into_iter().enumerate() {
        let number = index + 1;
        lines.push(ChatLine {
            id: format!("seed-{number}"),
            is_mine: is_reader_line(index),
            text,
        });
    }
    lines
}

fn next_line_of(count: usize) -> ChatLine {
    let index = count % NEW_TEXTS.len();
    ChatLine {
        id: format!("added-{count}"),
        is_mine: is_reader_line(count),
        text: NEW_TEXTS[index],
    }
}

fn line_alignment_of(is_mine: bool) -> Look {
    if is_mine {
        return Look::new().justify_end();
    }
    Look::new().justify_start()
}

pub struct ChatContainerDemo {
    key: Key,
}

component!(ChatContainerDemo);
ndekoui_gpui::default_new!(ChatContainerDemo);

#[allow(dead_code)]
impl ChatContainerDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ChatContainerDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let lines = use_signal(window, cx, seed_lines);
        let added_count = use_signal(window, cx, || 0);
        let add_line = move |_| {
            let line = next_line_of(added_count());
            lines.write().push(line);
            *added_count.write() += 1;
        };

        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(28.0))
                    .flex_col()
                    .items_start()
                    .gap_3(),
            )
            .child(
                ChatContainerRoot::new()
                    .look(
                        Look::new()
                            .ring(theme().hairline, theme().border)
                            .h_56()
                            .w_full()
                            .rounded(theme().radius_lg),
                    )
                    .child(
                        ChatContainerContent::new()
                            .look(Look::new().gap_2().p_3())
                            .children(lines.read().iter().map(|line| {
                                Message::new()
                                    .key(line.id.clone())
                                    .look(line_alignment_of(line.is_mine))
                                    .child(
                                        MessageContent::new()
                                            .look(
                                                Look::new()
                                                    .max_w_4_5()
                                                    .py_1p5()
                                                    .text_size(px(13.0)),
                                            )
                                            .text(line.text),
                                    )
                            })),
                    ),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_click(add_line)
                    .child(PlusIcon::new())
                    .child("Add a message"),
            )
    }
}
