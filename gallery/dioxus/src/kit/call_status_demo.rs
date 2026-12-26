use dioxus::prelude::*;

use crate::components::lib::agent_run::CallStatus;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::call_status::{CallStatusMark, call_status_word_of};

const STATUSES: [CallStatus; 5] = [
    CallStatus::Queued,
    CallStatus::Running,
    CallStatus::Waiting,
    CallStatus::Done,
    CallStatus::Failed,
];

fn next_status_of(status: CallStatus) -> CallStatus {
    let found = STATUSES.iter().position(|candidate| *candidate == status);
    let index = found.unwrap_or_default();
    let next = index + 1;
    let wrapped = next % STATUSES.len();
    STATUSES[wrapped]
}

#[component]
pub fn CallStatusDemo() -> Element {
    let mut status = use_signal(|| CallStatus::Queued);
    let current = status();
    let word = call_status_word_of(current);
    let advance = move |_| {
        let current = status();
        let next = next_status_of(current);
        status.set(next);
    };

    rsx! {
        div { class: "flex items-center gap-3 text-[13px]",
            CallStatusMark { status: current }
            span { class: "w-24", "{word}" }
            Button {
                r#type: "button",
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                onclick: advance,
                "Next state"
            }
        }
    }
}

pub fn render() -> Element {
    rsx! {
        CallStatusDemo {}
    }
}
