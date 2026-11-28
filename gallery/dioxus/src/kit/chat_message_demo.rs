//! The demo of chat-message, as `app/kit/_demos/chat-demos.tsx` draws it
//! in ndekoui.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CopyIcon, FeatherIcon, ThumbsUpIcon};

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_message::{
    Message, MessageAction, MessageActions, MessageAvatar, MessageContent, MessageGlyph,
    MessageVariant,
};

const READER_NAME: &str = "Lena Fischer";

const QUESTION: &str = "Can you sum up what changed in the 2.4 release?";

const ANSWER: &str = "Three things changed: **cursor pagination** on `/documents`, a higher rate limit for workspace tokens, and a new endpoint to delete comments.";

/// The look of the demo's icon actions.
fn action_class() -> String {
    let variant_classes = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    cn(&[&variant_classes, "text-muted-foreground"])
}

/// A reader's question and the assistant's answer, with its actions.
#[component]
pub fn MessageDemo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-md flex-col gap-5",
            Message { class: "justify-end",
                MessageContent { class: "max-w-[80%]", text: QUESTION }
                MessageAvatar { alt: READER_NAME }
            }
            Message {
                MessageGlyph { FeatherIcon {} }
                div { class: "min-w-0 flex-1 space-y-2 pt-1",
                    MessageContent {
                        variant: MessageVariant::Plain,
                        markdown: true,
                        text: ANSWER,
                    }
                    MessageActions { class: "-ms-1.5",
                        MessageAction {
                            tooltip: "Copy",
                            trigger_class: action_class(),
                            aria_label: "Copy",
                            CopyIcon { class: "size-3.5" }
                        }
                        MessageAction {
                            tooltip: "Helpful",
                            trigger_class: action_class(),
                            aria_label: "Helpful",
                            ThumbsUpIcon { class: "size-3.5" }
                        }
                    }
                }
            }
        }
    }
}

/// The demo, for its tile on the kit page.
pub fn render() -> Element {
    rsx! {
        MessageDemo {}
    }
}
