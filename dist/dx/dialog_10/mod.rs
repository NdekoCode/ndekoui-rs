use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};

use self::parts::submit_content::{SubmitContent, SubmitIcon, SubmitView};
use crate::components::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger,
};
use crate::components::textarea::Textarea;

#[derive(Clone, Copy, PartialEq, Eq)]
enum SubmitState {
    Idle,
    Sending,
    Sent,
}

const SENDING_DURATION_MS: u64 = 1000;

const LINK: &str = concat!(
    "text-primary-ink rounded-sm font-medium underline-offset-4 hover:underline ",
    "focus-visible:outline-none focus-visible:ring-[3px] focus-visible:ring-ring/25",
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

/// A short message with links to help, sent in place.
#[component]
pub fn Dialog10() -> Element {
    let mut submit_state: Signal<SubmitState> = use_signal(|| SubmitState::Idle);
    let submit_view = submit_view_of(submit_state());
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
            DialogTrigger { class, "Send feedback" }
            DialogContent {
                DialogHeader {
                    DialogTitle { "Send us feedback" }
                    DialogDescription {
                        "Watch the"
                        {" "}
                        a { href: "#", class: LINK, "tutorials" }
                        ", read the"
                        {" "}
                        a { href: "#", class: LINK, "documentation" }
                        {" "}
                        "or ask the"
                        {" "}
                        a { href: "#", class: LINK, "community forum" }
                        {" "}
                        "for help."
                    }
                }
                form { class: "flex flex-col gap-4", onsubmit: send_feedback,
                    Textarea {
                        aria_label: "Feedback",
                        placeholder: "What should we improve first?",
                        readonly,
                        required: true,
                    }
                    div { class: "flex flex-col sm:flex-row sm:justify-end",
                        Button {
                            r#type: "submit",
                            size: ButtonSize::Lg,
                            class: "min-w-36 data-disabled:opacity-100",
                            disabled,
                            focusable_when_disabled: true,
                            SubmitContent { view: submit_view }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
