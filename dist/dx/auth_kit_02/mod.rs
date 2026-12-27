use dioxus::prelude::*;
use ndekoui_dioxus::icons::{BoxIcon, MailIcon};
use ndekoui_dioxus::toast::{self, ToastOptions};

use crate::components::auth_card::{AuthCard, AuthHead, AuthMark, StepSwap, SubmitButton};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chat_motion::Fold;

use crate::components::auth_kit_02::parts::account_chip::AccountChip;
use crate::components::auth_kit_02::parts::done_step::DoneStep;
use crate::components::auth_kit_02::parts::email::email_problem_of;
use crate::components::auth_kit_02::parts::email_field::EmailField;
use crate::components::auth_kit_02::parts::password_field::PasswordField;
use crate::components::auth_kit_02::parts::preview_note::PreviewNote;
use crate::components::auth_kit_02::parts::timing::use_after;

const WORK_MS: u64 = 1000;

const KNOWN_EMAIL: &str = "zola.mbeki@halden.example";

const PREVIEW_PASSWORD: &str = "Harbour-lane-42";

const WRONG: &str = "That password is not right";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Password,
    Email,
    Done,
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Password => "password",
        Step::Email => "email",
        Step::Done => "done",
    }
}

fn name_of(email: &str) -> String {
    if email == KNOWN_EMAIL {
        return "Zola Mbeki".to_string();
    }
    "Halden account".to_string()
}

fn password_problem_of(password: &str) -> Option<String> {
    if password.is_empty() {
        return Some("Enter your password".to_string());
    }
    None
}

#[component]
pub fn AuthKit02() -> Element {
    let mut step = use_signal(|| Step::Password);
    let mut has_moved = use_signal(|| false);
    let mut email = use_signal(|| KNOWN_EMAIL.to_string());
    let mut draft = use_signal(String::new);
    let mut draft_error = use_signal(|| None::<String>);
    let mut password = use_signal(String::new);
    let mut password_error = use_signal(|| None::<String>);
    let mut has_failed = use_signal(|| false);
    let mut is_checking = use_signal(|| false);

    let check = move || {
        is_checking.set(false);
        let is_right = password.peek().as_str() == PREVIEW_PASSWORD;
        if is_right {
            step.set(Step::Done);
            return;
        }
        has_failed.set(true);
        password_error.set(Some(WRONG.to_string()));
    };
    use_after(move || *is_checking.read(), WORK_MS, check);

    let mut open_password = move || {
        password.set(String::new());
        password_error.set(None);
        has_failed.set(false);
        has_moved.set(true);
        step.set(Step::Password);
    };
    let change_password = move |text: String| {
        password.set(text);
        password_error.set(None);
    };
    let submit_password = move |event: FormEvent| {
        event.prevent_default();
        if *is_checking.peek() {
            return;
        }
        let problem = password_problem_of(&password.peek());
        let is_ready = problem.is_none();
        password_error.set(problem);
        is_checking.set(is_ready);
    };
    let change_draft = move |text: String| {
        draft.set(text);
        draft_error.set(None);
    };
    let submit_draft = move |event: FormEvent| {
        event.prevent_default();
        let problem = email_problem_of(&draft.peek());
        let is_ready = problem.is_none();
        draft_error.set(problem);
        if !is_ready {
            return;
        }
        let next = draft.peek().trim().to_string();
        email.set(next);
        open_password();
    };
    let switch_email = move |_: MouseEvent| {
        draft.set(String::new());
        draft_error.set(None);
        step.set(Step::Email);
    };
    let send_link = move |_: MouseEvent| {
        toast::success("A sign in link would be on its way", ToastOptions::new());
    };
    let forgot = move |_: MouseEvent| {
        toast::message("The reset screen would open here", ToastOptions::new());
    };

    let current = step();
    let shown_step = match current {
        Step::Password => rsx! {
            AuthHead {
                mark: rsx! {
                    AuthMark {
                        BoxIcon {}
                    }
                },
                title: "Welcome back",
                "One step left to open your workspace."
            }
            AccountChip { name: name_of(&email.read()), email: email(),
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    disabled: is_checking(),
                    class: "text-primary-ink px-2.5",
                    onclick: switch_email,
                    "Change"
                }
            }
            form {
                novalidate: true,
                onsubmit: submit_password,
                class: "flex flex-col",
                PasswordField {
                    label: "Password",
                    value: password(),
                    error: password_error(),
                    autocomplete: "current-password",
                    read_only: is_checking(),
                    auto_focus: *has_moved.peek(),
                    aside: rsx! {
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Link,
                            class: "h-auto px-0 text-xs",
                            onclick: forgot,
                            "Forgot password"
                        }
                    },
                    on_value_change: change_password,
                }
                SubmitButton {
                    label: "Sign in",
                    working_label: "Checking",
                    is_working: is_checking(),
                    class: "mt-4",
                }
                Fold { open: has_failed(),
                    div { class: "pt-4",
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Lg,
                            class: "w-full",
                            onclick: send_link,
                            MailIcon {}
                            "Email me a sign in link"
                        }
                    }
                }
            }
            PreviewNote { text: "The password this preview accepts is", secret: PREVIEW_PASSWORD }
        },
        Step::Email => rsx! {
            AuthHead {
                title: "Use another email",
                "We look up the account, then ask for its password."
            }
            form {
                novalidate: true,
                onsubmit: submit_draft,
                class: "flex flex-col gap-4",
                EmailField {
                    label: "Email",
                    value: draft(),
                    error: draft_error(),
                    auto_focus: true,
                    on_value_change: change_draft,
                }
                SubmitButton {
                    label: "Continue",
                    working_label: "Continue",
                    is_working: false,
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Lg,
                    onclick: move |_| open_password(),
                    span { class: "min-w-0 truncate", "Back to {email}" }
                }
            }
        },
        Step::Done => rsx! {
            DoneStep {
                title: "You are signed in",
                action: "Sign out",
                on_action: move |_| open_password(),
                span { class: "[overflow-wrap:anywhere]", "{email}" }
                " is active on this device."
            }
        },
    };

    rsx! {
        AuthCard {
            StepSwap { step_key: key_of(current), {shown_step} }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
