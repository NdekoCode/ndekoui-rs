use dioxus::prelude::*;
use ndekoui_dioxus::icons::{KeyIcon, MailIcon};
use ndekoui_dioxus::toast::{self, ToastOptions};

use crate::components::auth_kit_11::parts::email::email_problem_of;
use crate::components::auth_kit_11::parts::email_field::EmailField;
use crate::components::auth_kit_11::parts::resend_action::ResendAction;
use crate::components::auth_kit_11::parts::step_action::StepAction;
use crate::components::auth_kit_11::parts::timing::use_after;
use crate::components::auth_card::{AuthCard, AuthHead, AuthMark, StepSwap, SubmitButton};
use crate::components::status_orb::{StatusOrb, StatusOrbTone};

const WORK_MS: u64 = 1000;

const CHECKS: [&str; 3] = [
    "Look in the spam folder",
    "Try the address on your last invoice",
    "Ask your administrator if you use single sign-on",
];

fn key_of(is_sent: bool) -> &'static str {
    if is_sent {
        return "sent";
    }
    "form"
}

#[component]
pub fn AuthKit11() -> Element {
    let mut is_sent = use_signal(|| false);
    let mut is_sending = use_signal(|| false);
    let mut has_moved = use_signal(|| false);
    let mut email = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let finish = move || {
        is_sending.set(false);
        is_sent.set(true);
    };
    use_after(move || *is_sending.read(), WORK_MS, finish);

    let change_email = move |text: String| {
        email.set(text);
        error.set(None);
    };
    let submit = move |event: FormEvent| {
        event.prevent_default();
        if *is_sending.peek() {
            return;
        }
        let problem = email_problem_of(&email.peek());
        let is_ready = problem.is_none();
        error.set(problem);
        is_sending.set(is_ready);
    };
    let resend = move |_: ()| {
        toast::success("Another email would be on its way", ToastOptions::new());
    };
    let change_address = move |_: ()| {
        has_moved.set(true);
        is_sent.set(false);
    };
    let leave = move |_: ()| {
        toast::message("The sign in screen would open here", ToastOptions::new());
    };

    let shown_step = match is_sent() {
        true => rsx! {
            div { role: "status",
                AuthHead {
                    mark: rsx! {
                        StatusOrb {
                            tone: StatusOrbTone::Info,
                            glyph: rsx! {
                                MailIcon {}
                            },
                        }
                    },
                    title: "Check your inbox",
                    "If an account uses "
                    span { class: "text-foreground [overflow-wrap:anywhere]", "{email}" }
                    ", a reset link is on its way. We say the same thing for every address, so nobody can test who has an account."
                }
            }
            div { class: "bg-foreground/[0.03] rounded-lg p-4 text-[13px]",
                h3 { class: "font-medium", "Nothing after a few minutes" }
                ul { class: "text-muted-foreground mt-2 flex list-disc flex-col gap-1 ps-4",
                    for check in CHECKS {
                        li { key: "{check}", "{check}" }
                    }
                }
            }
            div { class: "flex flex-col gap-2",
                ResendAction { label: "Send it again", on_resend: resend }
                StepAction { is_quiet: true, on_action: change_address, "Use another email" }
            }
        },
        false => rsx! {
            AuthHead {
                mark: rsx! {
                    AuthMark {
                        KeyIcon {}
                    }
                },
                title: "Forgot your password",
                "Tell us your email and we send a link to choose a new one."
            }
            form {
                novalidate: true,
                onsubmit: submit,
                class: "flex flex-col gap-4",
                EmailField {
                    label: "Email",
                    value: email(),
                    error: error(),
                    read_only: is_sending(),
                    auto_focus: *has_moved.peek(),
                    on_value_change: change_email,
                }
                SubmitButton {
                    label: "Send reset link",
                    working_label: "Sending link",
                    is_working: is_sending(),
                }
                StepAction { is_quiet: true, on_action: leave, "Back to sign in" }
            }
        },
    };

    rsx! {
        AuthCard {
            StepSwap { step_key: key_of(is_sent()), {shown_step} }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
