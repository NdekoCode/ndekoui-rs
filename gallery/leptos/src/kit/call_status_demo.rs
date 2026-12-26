use leptos::prelude::*;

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
pub fn CallStatusDemo() -> impl IntoView {
    let status = RwSignal::new(CallStatus::Queued);
    let word = move || call_status_word_of(status.get());
    let advance = move |_| {
        let current = status.get_untracked();
        let next = next_status_of(current);
        status.set(next);
    };

    view! {
        <div class="flex items-center gap-3 text-[13px]">
            <CallStatusMark status=status />
            <span class="w-24">{word}</span>
            <Button r#type="button" variant=ButtonVariant::Outline size=ButtonSize::Sm on_click=advance>
                "Next state"
            </Button>
        </div>
    }
}

pub fn render() -> AnyView {
    view! { <CallStatusDemo /> }.into_any()
}
