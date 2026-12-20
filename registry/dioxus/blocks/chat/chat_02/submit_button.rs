use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, LoaderIcon, SendIcon};

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::Button;
use crate::components::ui::chat_motion::Swap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubmitPhase {
    Idle,
    Sending,
    Sent,
}

impl SubmitPhase {
    fn key(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Sending => "sending",
            Self::Sent => "sent",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Idle => "Send",
            Self::Sending => "Sending",
            Self::Sent => "Sent",
        }
    }
}

/// The icon of a phase: a spinner while sending, a check once sent.
#[component]
fn PhaseIcon(phase: SubmitPhase) -> Element {
    match phase {
        SubmitPhase::Sending => rsx! {
            LoaderIcon { class: "animate-spin" }
        },
        SubmitPhase::Sent => rsx! {
            CheckIcon {}
        },
        SubmitPhase::Idle => rsx! {
            SendIcon {}
        },
    }
}

/// Sends the prompt, then says it is sending and that it was sent, its
/// width following the words.
#[component]
pub fn SubmitButton(phase: SubmitPhase, can_send: bool, on_send: EventHandler<()>) -> Element {
    let is_idle = phase == SubmitPhase::Idle;
    let cannot_send = !can_send;
    let is_disabled = is_idle && cannot_send;
    let label = phase.label();
    let send = move |_| {
        if is_idle {
            on_send.call(());
        }
    };
    rsx! {
        Button {
            r#type: "button",
            onclick: send,
            disabled: is_disabled,
            aria_live: "polite",
            class: "px-3",
            AnimatedSize {
                r#as: AnimatedSizeAs::Span,
                axis: SizeAxis::Width,
                content_class: "flex items-center",
                Swap { swap_key: phase.key(),
                    span { class: "flex items-center gap-1.5",
                        PhaseIcon { phase }
                        "{label}"
                    }
                }
            }
        }
    }
}
