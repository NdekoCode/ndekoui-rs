use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CircleCheckIcon, MailIcon, XIcon};
use ndekoui_dioxus::toast::{self, ToastOptions};

use crate::components::auth_kit_44::parts::account_kit::{ENTER, email_problem_of};
use crate::components::auth_card::{ErrorPresence, clock_of, use_countdown};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::field::Field;
use crate::components::input::Input;

const RESEND_SECONDS: u32 = 30;

const FIRST_EMAIL: &str = "ines@fernhollow.example";

const BANNER: &str = "hairline-ring w-full min-w-0 max-w-2xl rounded-xl p-3 text-[13px] transition-colors duration-200 sm:ps-4";

const LAYOUT: &str = "flex flex-wrap items-center gap-x-4 gap-y-3";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Waiting,
    Editing,
    Verified,
    Closed,
}

fn tone_of(phase: Phase) -> &'static str {
    match phase {
        Phase::Verified => "bg-success/10 ring-success/20",
        Phase::Closed => "bg-foreground/[0.03] ring-border",
        _ => "bg-primary/[0.06] ring-primary/20",
    }
}

fn resend_label_of(seconds: u32) -> String {
    if seconds == 0 {
        return "Send again".to_string();
    }
    format!("Send again in {}", clock_of(seconds))
}

fn focus_mounted(event: MountedEvent) {
    spawn(async move {
        let _ = event.set_focus(true).await;
    });
}

#[component]
pub fn AuthKit44() -> Element {
    let mut phase = use_signal(|| Phase::Waiting);
    let mut email = use_signal(|| FIRST_EMAIL.to_string());
    let mut draft = use_signal(|| FIRST_EMAIL.to_string());
    let mut error = use_signal(|| None::<String>);
    let mut seconds = use_countdown();
    let left = seconds();
    let has_error = error.read().is_some();
    let send_again = move |_: MouseEvent| {
        seconds.set(RESEND_SECONDS);
        toast::success("A new link is on its way", ToastOptions::new());
    };
    let edit = move |_: MouseEvent| {
        let current = email.peek().clone();
        draft.set(current);
        error.set(None);
        phase.set(Phase::Editing);
    };
    let save = move |event: FormEvent| {
        event.prevent_default();
        let problem = email_problem_of(&draft.peek());
        let has_problem = problem.is_some();
        error.set(problem);
        if has_problem {
            return;
        }
        let next = draft.peek().trim().to_lowercase();
        email.set(next);
        seconds.set(RESEND_SECONDS);
        phase.set(Phase::Waiting);
    };
    let cancel_on_escape = move |event: KeyboardEvent| {
        if event.key() == Key::Escape {
            phase.set(Phase::Waiting);
        }
    };
    let content = match phase() {
        Phase::Waiting => rsx! {
            div { class: LAYOUT,
                MailIcon { class: "text-primary-ink size-4 shrink-0" }
                p { class: "min-w-0 flex-1 basis-60 text-pretty",
                    span { class: "font-medium", "Verify your email. " }
                    span { class: "text-muted-foreground",
                        "Open the link we sent to "
                        span { class: "text-foreground [overflow-wrap:anywhere]", "{email}" }
                    }
                }
                div { class: "flex flex-wrap items-center gap-1",
                    Button { variant: ButtonVariant::Ghost, size: ButtonSize::Sm, onclick: edit, "Change email" }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        class: "tabular-nums",
                        disabled: left > 0,
                        onclick: send_again,
                        {resend_label_of(left)}
                    }
                    Button {
                        size: ButtonSize::Sm,
                        class: "rounded-md",
                        onclick: move |_| phase.set(Phase::Verified),
                        "I opened it"
                    }
                }
            }
        },
        Phase::Editing => rsx! {
            form { novalidate: true, onsubmit: save, class: cn(&["flex flex-wrap items-start gap-2", ENTER]),
                Field { invalid: has_error, class: "min-w-0 flex-1 basis-60 gap-0",
                    Input {
                        r#type: "email",
                        aria_label: "New email",
                        autocomplete: "email",
                        value: draft(),
                        on_value_change: move |value: String| {
                            draft.set(value);
                            error.set(None);
                        },
                        onkeydown: cancel_on_escape,
                        onmounted: focus_mounted,
                    }
                    ErrorPresence { error: error() }
                }
                Button { r#type: "submit", "Send the link" }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| phase.set(Phase::Waiting),
                    "Cancel"
                }
            }
        },
        Phase::Verified => rsx! {
            div { class: cn(&[LAYOUT, ENTER]),
                CircleCheckIcon { class: "text-success-foreground size-4 shrink-0" }
                p { class: "min-w-0 flex-1 basis-40 text-pretty",
                    span { class: "font-medium", "Email verified. " }
                    span { class: "text-muted-foreground", "You can now invite people and publish." }
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: "Close",
                    onclick: move |_| phase.set(Phase::Closed),
                    XIcon { class: "size-4" }
                }
            }
        },
        Phase::Closed => rsx! {
            div { class: cn(&[LAYOUT, ENTER]),
                p { class: "text-muted-foreground min-w-0 flex-1 text-pretty", "The banner is gone for good once the email is verified." }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: move |_| phase.set(Phase::Waiting),
                    "Show it again"
                }
            }
        },
    };
    rsx! {
        section { "aria-label": "Email verification", "aria-live": "polite", class: cn(&[BANNER, tone_of(phase())]),
            {content}
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
