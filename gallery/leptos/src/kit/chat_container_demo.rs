//! The demo of chat-container, as `app/kit/_demos/chat-live.tsx` draws it
//! in ndekoui.

use leptos::prelude::*;
use ndekoui_leptos::icons::PlusIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_container::{ChatContainerContent, ChatContainerRoot};
use crate::components::ui::chat_message::{Message, MessageContent};

#[derive(Clone)]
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

/// The two people write in turn: every second line is the reader's.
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

fn line_alignment_of(is_mine: bool) -> &'static str {
    if is_mine {
        return "justify-end";
    }
    "justify-start"
}

fn line_row(line: ChatLine) -> impl IntoView {
    view! {
        <Message class=line_alignment_of(line.is_mine)>
            <MessageContent class="max-w-[80%] py-1.5 text-[13px]" text=line.text />
        </Message>
    }
}

/// A short thread that follows its newest message, and a button that adds
/// one.
#[component]
pub fn ChatContainerDemo() -> impl IntoView {
    let lines = RwSignal::new(seed_lines());
    let added_count = RwSignal::new(0);
    let add_line = move |_| {
        let line = next_line_of(added_count.get());
        lines.update(|current| current.push(line));
        added_count.update(|count| *count += 1);
    };

    view! {
        <div class="flex w-full max-w-md flex-col items-start gap-3">
            <ChatContainerRoot class="hairline-ring ring-border h-56 w-full rounded-lg">
                <ChatContainerContent class="gap-2 p-3">
                    <For each=move || lines.get() key=|line| line.id.clone() children=line_row />
                </ChatContainerContent>
            </ChatContainerRoot>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on_click=add_line>
                <PlusIcon />
                "Add a message"
            </Button>
        </div>
    }
}

/// Draws the demo in the catalogue.
pub fn render() -> AnyView {
    view! { <ChatContainerDemo /> }.into_any()
}
