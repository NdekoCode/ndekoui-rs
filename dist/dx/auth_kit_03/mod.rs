use dioxus::prelude::*;
use ndekoui_dioxus::icons::UserRoundPlusIcon;

use crate::components::auth_kit_03::parts::done_step::DoneStep;
use crate::components::auth_kit_03::parts::email::email_problem_of;
use crate::components::auth_kit_03::parts::email_field::EmailField;
use crate::components::auth_kit_03::parts::password_field::PasswordField;
use crate::components::auth_kit_03::parts::password_rules::{
    RuleList, StrengthMeter, are_met, level_of, rules_of,
};
use crate::components::auth_kit_03::parts::timing::use_after;
use crate::components::auth_card::{AuthCard, AuthHead, AuthMark, StepSwap, SubmitButton};

const WORK_MS: u64 = 1100;

fn password_problem_of(password: &str, email: &str) -> Option<String> {
    if password.is_empty() {
        return Some("Choose a password".to_string());
    }
    let rules = rules_of(password, email);
    let is_accepted = are_met(&rules);
    if !is_accepted {
        return Some("Meet every rule below first".to_string());
    }
    None
}

fn key_of(is_done: bool) -> &'static str {
    if is_done {
        return "done";
    }
    "form"
}

#[component]
pub fn AuthKit03() -> Element {
    let mut is_done = use_signal(|| false);
    let mut is_creating = use_signal(|| false);
    let mut email = use_signal(String::new);
    let mut email_error = use_signal(|| None::<String>);
    let mut password = use_signal(String::new);
    let mut password_error = use_signal(|| None::<String>);

    let finish = move || {
        is_creating.set(false);
        is_done.set(true);
    };
    use_after(move || *is_creating.read(), WORK_MS, finish);

    let change_email = move |text: String| {
        email.set(text);
        email_error.set(None);
    };
    let change_password = move |text: String| {
        password.set(text);
        password_error.set(None);
    };
    let submit = move |event: FormEvent| {
        event.prevent_default();
        if *is_creating.peek() {
            return;
        }
        let email_problem = email_problem_of(&email.peek());
        let password_problem = password_problem_of(&password.peek(), &email.peek());
        let has_email = email_problem.is_none();
        let has_password = password_problem.is_none();
        email_error.set(email_problem);
        password_error.set(password_problem);
        is_creating.set(has_email && has_password);
    };
    let start_over = move |_: ()| {
        email.set(String::new());
        password.set(String::new());
        is_done.set(false);
    };

    let rules = rules_of(&password.read(), &email.read());
    let level = level_of(&password.read(), &rules);
    let shown_step = match is_done() {
        true => rsx! {
            DoneStep {
                title: "Your account is ready",
                action: "Create another account",
                on_action: start_over,
                "We sent a confirmation to "
                span { class: "text-foreground [overflow-wrap:anywhere]", "{email}" }
                ". You can start before opening it."
            }
        },
        false => rsx! {
            AuthHead {
                mark: rsx! {
                    AuthMark {
                        UserRoundPlusIcon {}
                    }
                },
                title: "Create your Halden account",
                "The rules check themselves off as you type."
            }
            form {
                novalidate: true,
                onsubmit: submit,
                class: "flex flex-col gap-4",
                EmailField {
                    label: "Email",
                    value: email(),
                    error: email_error(),
                    read_only: is_creating(),
                    on_value_change: change_email,
                }
                PasswordField {
                    label: "Password",
                    value: password(),
                    error: password_error(),
                    autocomplete: "new-password",
                    read_only: is_creating(),
                    on_value_change: change_password,
                    StrengthMeter { level }
                }
                RuleList { rules }
                SubmitButton {
                    label: "Create account",
                    working_label: "Creating account",
                    is_working: is_creating(),
                }
            }
        },
    };

    rsx! {
        AuthCard {
            StepSwap { step_key: key_of(is_done()), {shown_step} }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
