//! Where a tool call stands, as a small mark that swaps its glyph as the
//! call moves on, and the word screen readers hear for it.

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CircleCheckIcon, CircleXIcon, HandIcon, LoaderIcon};

use crate::components::lib::agent_run::CallStatus;
use crate::components::ui::chat_motion::Swap;

const CALL_STATUS_MARK: &str = "inline-flex size-4 shrink-0";

/// `CALL_STATUS_WORD`: what a status reads as.
pub const fn call_status_word_of(status: CallStatus) -> &'static str {
    match status {
        CallStatus::Queued => "Queued",
        CallStatus::Running => "Running",
        CallStatus::Waiting => "Waiting on you",
        CallStatus::Done => "Done",
        CallStatus::Failed => "Failed",
    }
}

fn glyph_of(status: CallStatus) -> AnyView {
    match status {
        CallStatus::Queued => view! {
            <span class="flex size-4 items-center justify-center">
                <span class="bg-muted-foreground/50 size-1.5 rounded-full"></span>
            </span>
        }
        .into_any(),
        CallStatus::Running => {
            view! { <LoaderIcon class="text-muted-foreground size-4 animate-spin" /> }.into_any()
        }
        CallStatus::Waiting => {
            view! { <HandIcon class="text-warning-foreground size-4" /> }.into_any()
        }
        CallStatus::Done => {
            view! { <CircleCheckIcon class="text-success-foreground size-4" /> }.into_any()
        }
        CallStatus::Failed => {
            view! { <CircleXIcon class="text-destructive-ink size-4" /> }.into_any()
        }
    }
}

/// The mark of a call's `status`: its glyph swaps as the status changes,
/// and screen readers hear the status's word.
#[component]
pub fn CallStatusMark(
    #[prop(into)] status: Signal<CallStatus>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[CALL_STATUS_MARK, &caller_classes])
    };
    let swap_key = Signal::derive(move || {
        let current = status.get();
        current.name().to_string()
    });
    let word = move || call_status_word_of(status.get());

    view! {
        <span class=classes>
            <Swap swap_key=swap_key class="size-4">
                {move || glyph_of(status.get())}
            </Swap>
            <span class="sr-only">{word}</span>
        </span>
    }
}
