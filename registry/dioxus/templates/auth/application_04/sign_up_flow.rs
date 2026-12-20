use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{MailIcon, UserRoundPlusIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

use super::auth_kit::{CardHead, ErrorPresence, MarkTile, StepSwap, SubmitButton};
use super::data::{CREATE_DELAY_MS, EMAIL_PLACEHOLDER, LINK_LIFETIME_HOURS, PRODUCT_NAME};
use super::email_check::email_problem_of;
use super::password_parts::{
    PasswordField, PasswordRules, are_rules_met, personal_words_of, rules_of,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Form,
    Confirm,
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Form => "form",
        Step::Confirm => "confirm",
    }
}

fn sign_up_email_problem_of(email: &str) -> Option<String> {
    email_problem_of(email, "Enter your work email")
}

fn name_problem_of(name: &str) -> Option<String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Some("Enter your name as teammates will see it".to_string());
    }
    None
}

fn password_problem_of(is_password_ready: bool) -> Option<String> {
    if is_password_ready {
        return None;
    }
    Some("Meet every rule below to continue".to_string())
}

fn focus_node(node: Rc<MountedData>) {
    spawn(async move {
        let _ = node.set_focus(true).await;
    });
}

/// Puts the focus in the field whose node `kept` holds, once it is drawn.
fn focus_kept(kept: Signal<Option<Rc<MountedData>>>) {
    let node = kept.peek().clone();
    let Some(node) = node else {
        return;
    };
    focus_node(node);
}

/// Create an account: a name, a work email and a password whose rules tick
/// as it is typed, then a step that asks to confirm the email.
#[component]
pub fn SignUpFlow(starts_focused: bool, on_sign_in: EventHandler<()>) -> Element {
    let mut step = use_signal(|| Step::Form);
    let mut has_moved = use_signal(|| starts_focused);
    let mut name = use_signal(String::new);
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut name_error = use_signal(|| None::<String>);
    let mut email_error = use_signal(|| None::<String>);
    let mut password_error = use_signal(|| None::<String>);
    let mut is_creating = use_signal(|| false);
    let mut name_node = use_signal(|| None::<Rc<MountedData>>);
    let mut email_node = use_signal(|| None::<Rc<MountedData>>);
    let password_node = use_signal(|| None::<Rc<MountedData>>);
    let current_step = step();
    let typed_name = name();
    let typed_email = email();
    let typed_password = password();
    let personal_words = personal_words_of(&typed_name, &typed_email);
    let rules = rules_of(&typed_password, &personal_words);
    let is_password_ready = are_rules_met(&rules);
    let trimmed_email = typed_email.trim().to_string();
    let has_name_error = name_error.read().is_some();
    let has_email_error = email_error.read().is_some();
    let creating = is_creating();

    // The account is created a moment after Create account.
    use_cleanup_effect(move || {
        if !is_creating() {
            return;
        }
        let create = move || {
            is_creating.set(false);
            password.set(String::new());
            step.set(Step::Confirm);
            has_moved.set(true);
        };
        let timer = start_timeout(create, CREATE_DELAY_MS);
        on_cleanup(move || timer.clear());
    });

    let change_name = move |value: String| {
        name.set(value);
        name_error.set(None);
    };
    let change_email = move |value: String| {
        email.set(value);
        email_error.set(None);
    };
    let change_password = move |value: String| {
        password.set(value);
        password_error.set(None);
    };
    let mount_name = move |event: MountedEvent| {
        let node = event.data();
        name_node.set(Some(node.clone()));
        // A person who comes back to this step lands in the field.
        if *has_moved.peek() {
            focus_node(node);
        }
    };
    let mount_email = move |event: MountedEvent| email_node.set(Some(event.data()));
    let submit = move |event: FormEvent| {
        event.prevent_default();
        if *is_creating.peek() {
            return;
        }
        let name_problem = name_problem_of(&name.peek());
        let email_problem = sign_up_email_problem_of(&email.peek());
        let password_problem = password_problem_of(is_password_ready);
        let has_name_problem = name_problem.is_some();
        let has_email_problem = email_problem.is_some();
        let has_password_problem = password_problem.is_some();
        name_error.set(name_problem);
        email_error.set(email_problem);
        password_error.set(password_problem);
        // The first field with a problem, in the form's order, takes the focus.
        if has_name_problem {
            focus_kept(name_node);
            return;
        }
        if has_email_problem {
            focus_kept(email_node);
            return;
        }
        if has_password_problem {
            focus_kept(password_node);
            return;
        }
        is_creating.set(true);
    };
    let switch_email = move |_| {
        step.set(Step::Form);
        has_moved.set(true);
    };

    let shown_step = match current_step {
        Step::Form => rsx! {
            CardHead {
                mark: rsx! {
                    MarkTile {
                        UserRoundPlusIcon { class: "size-5" }
                    }
                },
                title: "Create your {PRODUCT_NAME} account",
                "Start a workspace for your team. You can invite people once it is ready."
            }
            form {
                novalidate: true,
                onsubmit: submit,
                class: "flex flex-col gap-5",
                Field { invalid: has_name_error, class: "gap-0",
                    FieldLabel { class: "mb-1.5", "Full name" }
                    Input {
                        autocomplete: "name",
                        placeholder: "Amara Okafor",
                        readonly: creating,
                        value: typed_name,
                        on_value_change: change_name,
                        onmounted: mount_name,
                    }
                    ErrorPresence { error: name_error() }
                }
                Field { invalid: has_email_error, class: "gap-0",
                    FieldLabel { class: "mb-1.5", "Work email" }
                    Input {
                        r#type: "email",
                        inputmode: "email",
                        autocomplete: "email",
                        placeholder: EMAIL_PLACEHOLDER,
                        readonly: creating,
                        value: typed_email,
                        on_value_change: change_email,
                        onmounted: mount_email,
                    }
                    ErrorPresence { error: email_error() }
                }
                PasswordField {
                    label: "Password",
                    value: typed_password,
                    auto_complete: "new-password",
                    error: password_error(),
                    input_node: password_node,
                    read_only: creating,
                    on_value_change: change_password,
                    PasswordRules { rules }
                }
                SubmitButton {
                    label: "Create account",
                    working_label: "Creating account",
                    is_working: creating,
                }
            }
            p { class: "text-muted-foreground text-xs",
                "Already have an account? "
                Button {
                    variant: ButtonVariant::Link,
                    onclick: move |_| on_sign_in.call(()),
                    class: "h-auto px-0 text-xs",
                    "Sign in"
                }
            }
        },
        Step::Confirm => rsx! {
            CardHead {
                mark: rsx! {
                    MarkTile {
                        MailIcon { class: "size-5" }
                    }
                },
                title: "Confirm your email",
                auto_focus_title: true,
                "We sent a link to "
                span { class: "text-foreground font-medium break-all", "{trimmed_email}" }
                ". Open it within {LINK_LIFETIME_HOURS} hours to finish creating your account."
            }
            p { class: "bg-foreground/[0.03] text-muted-foreground rounded-lg px-3 py-2 text-xs",
                "This preview sends no email and keeps no password"
            }
            div { class: "flex flex-col-reverse gap-3 sm:flex-row sm:items-center sm:justify-between",
                Button {
                    variant: ButtonVariant::Link,
                    onclick: move |_| on_sign_in.call(()),
                    class: "h-auto self-center px-0 text-xs sm:self-auto",
                    "Back to sign in"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Lg,
                    onclick: switch_email,
                    "Use another email"
                }
            }
        },
    };

    rsx! {
        StepSwap { step_key: key_of(current_step), {shown_step} }
    }
}
