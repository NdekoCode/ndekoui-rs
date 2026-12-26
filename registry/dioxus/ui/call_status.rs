use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CircleCheckIcon, CircleXIcon, HandIcon, LoaderIcon};

use crate::components::lib::agent_run::CallStatus;
use crate::components::ui::chat_motion::Swap;

const CALL_STATUS_MARK: &str = "inline-flex size-4 shrink-0";

pub const fn call_status_word_of(status: CallStatus) -> &'static str {
    match status {
        CallStatus::Queued => "Queued",
        CallStatus::Running => "Running",
        CallStatus::Waiting => "Waiting on you",
        CallStatus::Done => "Done",
        CallStatus::Failed => "Failed",
    }
}

fn glyph_of(status: CallStatus) -> Element {
    match status {
        CallStatus::Queued => rsx! {
            span { class: "flex size-4 items-center justify-center",
                span { class: "bg-muted-foreground/50 size-1.5 rounded-full" }
            }
        },
        CallStatus::Running => rsx! {
            LoaderIcon { class: "text-muted-foreground size-4 animate-spin" }
        },
        CallStatus::Waiting => rsx! {
            HandIcon { class: "text-warning-foreground size-4" }
        },
        CallStatus::Done => rsx! {
            CircleCheckIcon { class: "text-success-foreground size-4" }
        },
        CallStatus::Failed => rsx! {
            CircleXIcon { class: "text-destructive-ink size-4" }
        },
    }
}

#[component]
pub fn CallStatusMark(status: CallStatus, #[props(into)] class: Option<String>) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[CALL_STATUS_MARK, &caller_classes]);
    let swap_key = status.name().to_string();
    let glyph = glyph_of(status);
    let word = call_status_word_of(status);

    rsx! {
        span { class: classes,
            Swap { swap_key, class: "size-4", {glyph} }
            span { class: "sr-only", "{word}" }
        }
    }
}
