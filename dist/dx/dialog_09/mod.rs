use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::MailIcon;

use self::parts::submit_content::{SubmitContent, SubmitIcon, SubmitView};
use crate::components::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger,
};
use crate::components::input::Input;

#[derive(Clone, Copy, PartialEq, Eq)]
enum SubmitState {
    Idle,
    Sending,
    Sent,
}

const SENDING_DURATION_MS: u64 = 1000;

const BRAND_STYLE: &str = "--gem:var(--primary)";

const LINK: &str = concat!(
    "text-primary-ink rounded-sm font-medium underline-offset-4 hover:underline ",
    "focus-visible:outline-none focus-visible:ring-[3px] focus-visible:ring-ring/25",
);

#[component]
fn AcmeMark() -> Element {
    rsx! {
        span {
            aria_hidden: "true",
            style: BRAND_STYLE,
            class: "gem-plate flex size-10 shrink-0 items-center justify-center rounded-xl",
            svg {
                "viewBox": "0 0 24 24",
                "fill": "none",
                "stroke": "currentColor",
                "stroke-width": "2.25",
                "stroke-linecap": "round",
                "stroke-linejoin": "round",
                class: "size-5",
                path { "d": "M12 4.5 20 19H4l8-14.5Z" }
                path { "d": "M8.75 14h6.5" }
            }
        }
    }
}

/// What the submit button shows in each state.
fn submit_view_of(state: SubmitState) -> SubmitView {
    match state {
        SubmitState::Sending => SubmitView {
            key: "sending",
            icon: Some(SubmitIcon::Loader),
            label: "Subscribing…".to_string(),
        },
        SubmitState::Sent => SubmitView {
            key: "sent",
            icon: Some(SubmitIcon::Check),
            label: "Subscribed".to_string(),
        },
        SubmitState::Idle => SubmitView {
            key: "idle",
            icon: None,
            label: "Subscribe".to_string(),
        },
    }
}

/// An email field whose button turns into Subscribed.
#[component]
pub fn Dialog09() -> Element {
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
    let subscribe = move |event: FormEvent| {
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
            DialogTrigger { class, "Subscribe to updates" }
            DialogContent { class: "max-w-md",
                div { class: "flex flex-col items-center gap-4",
                    AcmeMark {
                    }
                    DialogHeader { class: "px-8 text-center",
                        DialogTitle { "Never miss a release" }
                        DialogDescription { "One email a month with new features and fixes. Unsubscribe in one click." }
                    }
                }
                form { class: "flex flex-col gap-3", onsubmit: subscribe,
                    div { class: "relative",
                        Input {
                            r#type: "email",
                            autocomplete: "email",
                            aria_label: "Email",
                            placeholder: "you@company.com",
                            class: "peer ps-8",
                            readonly,
                            required: true,
                        }
                        MailIcon { class: "text-muted-foreground/80 pointer-events-none absolute inset-y-0 start-2.5 my-auto size-4 peer-disabled:opacity-50" }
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
                p { class: "text-muted-foreground text-center text-xs",
                    "By subscribing you agree to our"
                    {" "}
                    a { href: "#", class: LINK, "Privacy Policy" }
                    "."
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
