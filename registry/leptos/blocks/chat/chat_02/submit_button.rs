use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, LoaderIcon, SendIcon};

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
fn PhaseIcon(phase: SubmitPhase) -> impl IntoView {
    match phase {
        SubmitPhase::Sending => view! { <LoaderIcon class="animate-spin" /> }.into_any(),
        SubmitPhase::Sent => view! { <CheckIcon /> }.into_any(),
        SubmitPhase::Idle => view! { <SendIcon /> }.into_any(),
    }
}

/// Sends the prompt, then says it is sending and that it was sent, its
/// width following the words.
#[component]
pub fn SubmitButton(
    #[prop(into)] phase: Signal<SubmitPhase>,
    #[prop(into)] can_send: Signal<bool>,
    on_send: Callback<()>,
) -> impl IntoView {
    let is_disabled = Signal::derive(move || {
        let is_idle = phase.get() == SubmitPhase::Idle;
        let cannot_send = !can_send.get();
        is_idle && cannot_send
    });
    let swap_key = Signal::derive(move || phase.get().key().to_string());
    let send = move |_| {
        let is_idle = phase.get_untracked() == SubmitPhase::Idle;
        if is_idle {
            on_send.run(());
        }
    };
    let content = move || {
        let current = phase.get();
        view! {
            <span class="flex items-center gap-1.5">
                <PhaseIcon phase=current />
                {current.label()}
            </span>
        }
    };
    view! {
        <Button
            r#type="button"
            on_click=send
            disabled=is_disabled
            attr:aria-live="polite"
            class="px-3"
        >
            <AnimatedSize r#as=AnimatedSizeAs::Span axis=SizeAxis::Width content_class="flex items-center">
                <Swap swap_key=swap_key>{content}</Swap>
            </AnimatedSize>
        </Button>
    }
}
