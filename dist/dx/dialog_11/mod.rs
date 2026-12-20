use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::use_id;

use self::parts::submit_content::{SubmitContent, SubmitIcon, SubmitView};
use crate::components::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::dialog::{
    Dialog, DialogContent, DialogHeader, DialogTitle, DialogTrigger,
};
use crate::components::label::Label;
use crate::components::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::textarea::Textarea;

#[derive(Clone, Copy, PartialEq, Eq)]
enum SubmitState {
    Idle,
    Sending,
    Sent,
}

const SENDING_DURATION_MS: u64 = 1000;

const SCORES: [usize; 9] = [0, 1, 2, 3, 4, 5, 6, 7, 8];

const SEGMENT: &str = concat!(
    "relative flex h-8 flex-1 cursor-pointer items-center justify-center bg-card text-[13px] font-medium tabular-nums ",
    "shadow-[0_1px_2px_rgb(0_0_0/0.05)] hairline-ring ring-foreground/12 transition-[color,background-color,box-shadow] duration-150 ",
    "rounded-none first:rounded-s-full last:rounded-e-full hover:bg-foreground/[0.03] ",
    "has-data-checked:z-10 has-data-checked:bg-primary has-data-checked:text-primary-foreground has-data-checked:ring-(--ring-color) ",
    "[--ring-color:color-mix(in_oklab,black_15%,var(--primary))] dark:[--ring-color:color-mix(in_oklab,white_15%,var(--primary))] ",
    "has-focus-visible:z-10 has-focus-visible:ring-[3px] has-focus-visible:ring-ring/25",
);

/// What the submit button shows in each state.
fn submit_view_of(state: SubmitState) -> SubmitView {
    match state {
        SubmitState::Sending => SubmitView {
            key: "sending",
            icon: Some(SubmitIcon::Loader),
            label: "Sending…".to_string(),
        },
        SubmitState::Sent => SubmitView {
            key: "sent",
            icon: Some(SubmitIcon::Check),
            label: "Feedback sent".to_string(),
        },
        SubmitState::Idle => SubmitView {
            key: "idle",
            icon: None,
            label: "Send feedback".to_string(),
        },
    }
}

/// A scale from 0 to 8 on joined pills, then a reason.
#[component]
pub fn Dialog11() -> Element {
    let mut submit_state: Signal<SubmitState> = use_signal(|| SubmitState::Idle);
    let submit_view = submit_view_of(submit_state());
    let id = use_id();
    let question_id = format!("{id}-question");
    let scale_id = format!("{id}-scale");
    let reason_id = format!("{id}-reason");
    let is_idle = submit_state() == SubmitState::Idle;
    let class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    let readonly = !is_idle;
    let disabled = !is_idle;
    let reset_on_open = move |open: bool| {
        if open {
            submit_state.set(SubmitState::Idle);
        }
    };
    let send_feedback = move |event: FormEvent| {
        event.prevent_default();
        if !is_idle {
            return;
        }
        submit_state.set(SubmitState::Sending);
    };
    use_cleanup_effect(move || {
        if submit_state() != SubmitState::Sending {
            return;
        }
        let timeout = start_timeout(
            move || submit_state.set(SubmitState::Sent),
            SENDING_DURATION_MS,
        );
        on_cleanup(move || timeout.clear());
    });
    rsx! {
        Dialog { on_open_change: reset_on_open,
            DialogTrigger { class, "Rate your setup" }
            DialogContent {
                DialogHeader {
                    DialogTitle { "Help us improve" }
                }
                form { class: "flex flex-col gap-5", onsubmit: send_feedback,
                    div { class: "flex flex-col gap-3",
                        span {
                            id: "{question_id}",
                            class: "text-foreground text-[13px] leading-none font-medium",
                            "How hard was it to set up your account?"
                        }
                        div { class: "flex flex-col gap-2",
                            RadioGroup {
                                aria_labelledby: "{question_id}",
                                aria_describedby: "{scale_id}",
                                class: "flex gap-0 -space-x-px",
                                for score in SCORES.into_iter() {
                                    label { key: "{score}", class: SEGMENT,
                                        RadioGroupItem {
                                            value: score.to_string(),
                                            class: "sr-only",
                                        }
                                        "{score}"
                                    }
                                }
                            }
                            div {
                                id: "{scale_id}",
                                class: "text-muted-foreground flex justify-between text-xs",
                                span { "0 is very easy" }
                                span { "8 is very hard" }
                            }
                        }
                    }
                    div { class: "grid gap-2",
                        Label { r#for: "{reason_id}", "Why did you give this rating?" }
                        Textarea {
                            id: "{reason_id}",
                            placeholder: "The step that took the longest was...",
                            readonly,
                        }
                    }
                    Button {
                        r#type: "submit",
                        size: ButtonSize::Lg,
                        class: "w-full data-disabled:opacity-100",
                        disabled,
                        focusable_when_disabled: true,
                        SubmitContent { view: submit_view }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
