pub mod data;
pub mod parts;
pub mod password_field;
pub mod rules;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{BookOpenIcon, MailIcon};

use crate::components::ui::auth_card::{
    AuthCard, AuthHead, AuthMark, StepSwap, SubmitButton, SwapLabel,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

use self::data::{
    CHECK_MS, KNOWN_EMAIL, MISMATCH, PREVIEW_PASSWORD, PRODUCT_NAME, Stage, stage_for,
};
use self::parts::{PreviewNote, TextField, focus_problem, focus_title, use_delay};
use self::password_field::{PasswordField, RuleList};
use self::rules::{email_problem_of, password_problem_of, required_problem_of};

#[component]
fn EmailChip(email: String, is_locked: bool, on_change: EventHandler<()>) -> Element {
    rsx! {
        div { class: "bg-foreground/[0.04] flex items-center gap-2 rounded-lg py-1 pr-1 pl-3",
            MailIcon { class: "text-muted-foreground size-4 shrink-0" }
            span { class: "min-w-0 flex-1 truncate text-[13px] font-medium", "{email}" }
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                disabled: is_locked,
                aria_label: "Change email",
                onclick: move |_| on_change.call(()),
                "Change"
            }
        }
    }
}

#[component]
pub fn Auth07() -> Element {
    let mut stage = use_signal(|| Stage::Email);
    let mut has_moved = use_signal(|| false);
    let mut is_checking = use_signal(|| false);
    let email = use_signal(String::new);
    let mut email_error = use_signal(|| None::<String>);
    let name = use_signal(String::new);
    let mut name_error = use_signal(|| None::<String>);
    let mut password = use_signal(String::new);
    let mut password_error = use_signal(|| None::<String>);

    use_delay(is_checking, CHECK_MS, move || {
        is_checking.set(false);
        has_moved.set(true);
        let current = *stage.peek();
        match current {
            Stage::Email => {
                let next = stage_for(&email.peek());
                stage.set(next);
            }
            Stage::Known => {
                let is_right = *password.peek() == PREVIEW_PASSWORD;
                if is_right {
                    stage.set(Stage::SignedIn);
                    focus_title();
                    return;
                }
                password_error.set(Some(MISMATCH.to_string()));
                focus_problem();
            }
            Stage::New => {
                stage.set(Stage::Created);
                focus_title();
            }
            Stage::SignedIn | Stage::Created => {}
        }
    });

    let submit = move |event: FormEvent| {
        event.prevent_default();
        if is_checking() {
            return;
        }
        let current = *stage.peek();
        let has_problem = match current {
            Stage::Email => {
                let problem = email_problem_of(&email.peek());
                email_error.set(problem.clone());
                problem.is_some()
            }
            Stage::Known => {
                let problem = required_problem_of(&password.peek(), "Enter your password");
                password_error.set(problem.clone());
                problem.is_some()
            }
            _ => {
                let name_problem = required_problem_of(&name.peek(), "Enter your name");
                let password_problem = password_problem_of(&password.peek());
                let has_name_problem = name_problem.is_some();
                let has_password_problem = password_problem.is_some();
                name_error.set(name_problem);
                password_error.set(password_problem);
                has_name_problem || has_password_problem
            }
        };
        if has_problem {
            focus_problem();
            return;
        }
        is_checking.set(true);
    };

    let mut back_to_email = move || {
        password.set(String::new());
        password_error.set(None);
        name_error.set(None);
        stage.set(Stage::Email);
    };

    let current = stage();
    let shown_email = email.read().trim().to_string();
    let takes_focus = *has_moved.peek();

    let fields = match current {
        Stage::Email => rsx! {
            TextField {
                label: "Email",
                kind: "email",
                autocomplete: "username",
                placeholder: "name@company.com",
                value: email,
                error: email_error,
                read_only: is_checking(),
                takes_focus,
            }
            SubmitButton {
                label: "Continue",
                working_label: "Looking you up",
                is_working: is_checking(),
            }
            PreviewNote { text: "For an account that exists, use", secret: KNOWN_EMAIL }
        },
        Stage::Known => rsx! {
            EmailChip {
                email: shown_email.clone(),
                is_locked: is_checking(),
                on_change: move |_| back_to_email(),
            }
            PasswordField {
                value: password,
                error: password_error,
                read_only: is_checking(),
                takes_focus: true,
            }
            SubmitButton {
                label: "Sign in",
                working_label: "Signing in",
                is_working: is_checking(),
            }
            PreviewNote { text: "The password in this preview is", secret: PREVIEW_PASSWORD }
        },
        Stage::New => rsx! {
            EmailChip {
                email: shown_email.clone(),
                is_locked: is_checking(),
                on_change: move |_| back_to_email(),
            }
            TextField {
                label: "Your name",
                autocomplete: "name",
                placeholder: "Oriane Veldt",
                value: name,
                error: name_error,
                read_only: is_checking(),
                takes_focus: true,
            }
            PasswordField {
                label: "Choose a password",
                autocomplete: "new-password",
                value: password,
                error: password_error,
                read_only: is_checking(),
            }
            RuleList { password }
            SubmitButton {
                label: "Create account",
                working_label: "Creating account",
                is_working: is_checking(),
            }
        },
        Stage::SignedIn | Stage::Created => rsx! {
            Button {
                r#type: "button",
                variant: ButtonVariant::Outline,
                size: ButtonSize::Lg,
                class: "w-full",
                onclick: move |_| back_to_email(),
                "Sign out"
            }
        },
    };

    let mark = rsx! {
        if current.is_settled() {
            StatusOrb { tone: StatusOrbTone::Success }
        } else {
            AuthMark { BookOpenIcon {} }
        }
    };

    rsx! {
        main {
            "data-auth-page": "true",
            class: "bg-sidebar text-foreground flex min-h-dvh w-full flex-col items-center justify-center gap-6 px-4 py-10",
            LiveRegion { message: current.title() }
            AuthCard {
                footer: rsx! {
                    SwapLabel { text: current.footer() }
                },
                AuthHead { mark, title: current.title(), "{current.line()}" }
                form { novalidate: true, onsubmit: submit,
                    StepSwap { step_key: current.key(),
                        div { class: "flex flex-col gap-4", {fields} }
                    }
                }
            }
            p { class: "text-muted-foreground text-xs", "{PRODUCT_NAME} keeps your notes on servers you choose." }
        }
    }
}
