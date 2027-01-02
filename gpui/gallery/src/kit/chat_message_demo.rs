use ndekoui_gpui::icons::{CopyIcon, FeatherIcon, ThumbsUpIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_message::{
    Message, MessageAction, MessageActions, MessageAvatar, MessageContent, MessageGlyph,
    MessageVariant,
};

const READER_NAME: &str = "Lena Fischer";

const QUESTION: &str = "Can you sum up what changed in the 2.4 release?";

const ANSWER: &str = "Three things changed: **cursor pagination** on `/documents`, a higher rate limit for workspace tokens, and a new endpoint to delete comments.";

fn action_look() -> Look {
    let variant_looks = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    cn([
        variant_looks,
        Look::new().text_color(theme().muted_foreground),
    ])
}

pub struct MessageDemo {
    key: Key,
}

component!(MessageDemo);
ndekoui_gpui::default_new!(MessageDemo);

#[allow(dead_code)]
impl MessageDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for MessageDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(28.0))
                    .flex_col()
                    .gap_5(),
            )
            .child(
                Message::new()
                    .look(Look::new().justify_end())
                    .child(
                        MessageContent::new()
                            .look(Look::new().max_w_4_5())
                            .text(QUESTION),
                    )
                    .child(MessageAvatar::new().alt(READER_NAME)),
            )
            .child(
                Message::new()
                    .child(MessageGlyph::new().child(FeatherIcon::new()))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .gap_y_2()
                                    .pt_1(),
                            )
                            .child(
                                MessageContent::new()
                                    .variant(MessageVariant::Plain)
                                    .markdown(true)
                                    .text(ANSWER),
                            )
                            .child(
                                MessageActions::new()
                                    .look(Look::new().ml_neg_1p5())
                                    .child(
                                        MessageAction::new()
                                            .tooltip("Copy")
                                            .trigger_look(action_look())
                                            .aria_label("Copy")
                                            .child(CopyIcon::new().look(Look::new().size_3p5())),
                                    )
                                    .child(
                                        MessageAction::new()
                                            .tooltip("Helpful")
                                            .trigger_look(action_look())
                                            .aria_label("Helpful")
                                            .child(
                                                ThumbsUpIcon::new().look(Look::new().size_3p5()),
                                            ),
                                    ),
                            ),
                    ),
            )
    }
}
