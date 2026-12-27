use dioxus::prelude::*;
use ndekoui_dioxus::icons::PasswordCheckIcon;
use ndekoui_dioxus::use_id;

use crate::components::auth_kit_12::parts::account_chip::AccountChip;
use crate::components::auth_kit_12::parts::done_step::DoneStep;
use crate::components::auth_kit_12::parts::password_field::PasswordField;
use crate::components::auth_kit_12::parts::password_rules::{RuleList, are_met, rules_of};
use crate::components::auth_kit_12::parts::timing::use_after;
use crate::components::auth_card::{AuthCard, AuthHead, AuthMark, StepSwap, SubmitButton};
use crate::components::chat_motion::Fold;
use crate::components::label::Label;
use crate::components::selected_mark::SelectedMark;
use crate::components::switch::Switch;

const WORK_MS: u64 = 1100;

const NAME: &str = "Theo Marchand";

const EMAIL: &str = "theo.marchand@halden.example";

const MISMATCH: &str = "The two passwords are different";

fn key_of(is_done: bool) -> &'static str {
    if is_done {
        return "done";
    }
    "form"
}

fn password_problem_of(password: &str) -> Option<String> {
    let rules = rules_of(password, EMAIL);
    let is_accepted = are_met(&rules);
    if is_accepted {
        return None;
    }
    Some("Meet every rule below first".to_string())
}

fn repeat_problem_of(password: &str, repeat: &str) -> Option<String> {
    if repeat.is_empty() {
        return Some("Type the password a second time".to_string());
    }
    if password != repeat {
        return Some(MISMATCH.to_string());
    }
    None
}

fn early_problem_of(password: &str, repeat: &str) -> Option<String> {
    let is_on_track = password.starts_with(repeat);
    if is_on_track {
        return None;
    }
    Some(MISMATCH.to_string())
}

fn is_matching(password: &str, repeat: &str) -> bool {
    let has_repeat = !repeat.is_empty();
    has_repeat && password == repeat
}

fn session_line_of(signs_out: bool) -> &'static str {
    if signs_out {
        return "Every other device has been signed out.";
    }
    "Your other devices stay signed in."
}

#[component]
pub fn AuthKit12() -> Element {
    let switch_id = use_id();
    let mut is_done = use_signal(|| false);
    let mut is_saving = use_signal(|| false);
    let mut password = use_signal(String::new);
    let mut password_error = use_signal(|| None::<String>);
    let mut repeat = use_signal(String::new);
    let mut repeat_error = use_signal(|| None::<String>);
    let mut signs_out = use_signal(|| true);
    let finish = move || {
        is_saving.set(false);
        is_done.set(true);
    };
    use_after(move || *is_saving.read(), WORK_MS, finish);

    let change_password = move |text: String| {
        let problem = early_problem_of(&text, &repeat.peek());
        password.set(text);
        password_error.set(None);
        repeat_error.set(problem);
    };
    let change_repeat = move |text: String| {
        let problem = early_problem_of(&password.peek(), &text);
        repeat.set(text);
        repeat_error.set(problem);
    };
    let submit = move |event: FormEvent| {
        event.prevent_default();
        if *is_saving.peek() {
            return;
        }
        let password_problem = password_problem_of(&password.peek());
        let repeat_problem = repeat_problem_of(&password.peek(), &repeat.peek());
        let has_password = password_problem.is_none();
        let has_repeat = repeat_problem.is_none();
        password_error.set(password_problem);
        repeat_error.set(repeat_problem);
        is_saving.set(has_password && has_repeat);
    };
    let start_over = move |_: ()| {
        password.set(String::new());
        repeat.set(String::new());
        is_done.set(false);
    };

    let rules = rules_of(&password.read(), EMAIL);
    let matching = is_matching(&password.read(), &repeat.read());
    let shown_step = match is_done() {
        true => rsx! {
            DoneStep {
                title: "Password changed",
                action: "Change it again",
                on_action: start_over,
                "{session_line_of(signs_out())}"
            }
        },
        false => rsx! {
            AuthHead {
                mark: rsx! {
                    AuthMark {
                        PasswordCheckIcon {}
                    }
                },
                title: "Choose a new password",
                "The old one stops working as soon as you save."
            }
            AccountChip { name: NAME, email: EMAIL }
            form {
                novalidate: true,
                onsubmit: submit,
                class: "flex flex-col gap-4",
                PasswordField {
                    label: "New password",
                    value: password(),
                    error: password_error(),
                    autocomplete: "new-password",
                    read_only: is_saving(),
                    on_value_change: change_password,
                    RuleList { rules, class: "pt-3" }
                }
                PasswordField {
                    label: "Repeat the password",
                    value: repeat(),
                    error: repeat_error(),
                    autocomplete: "new-password",
                    read_only: is_saving(),
                    on_value_change: change_repeat,
                    Fold { open: matching,
                        p {
                            role: "status",
                            class: "text-success-foreground flex items-center gap-1.5 pt-1.5 text-xs",
                            SelectedMark {}
                            "Both passwords match"
                        }
                    }
                }
                div { class: "flex items-center justify-between gap-4",
                    Label { r#for: "{switch_id}", class: "text-[13px] font-normal text-pretty",
                        "Sign out my other devices"
                    }
                    Switch {
                        id: switch_id.clone(),
                        checked: signs_out(),
                        on_checked_change: move |next: bool| signs_out.set(next),
                    }
                }
                SubmitButton {
                    label: "Save new password",
                    working_label: "Saving",
                    is_working: is_saving(),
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
