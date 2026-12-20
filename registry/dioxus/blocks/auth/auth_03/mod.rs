pub mod auth_kit;
pub mod data;
pub mod password_parts;

use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{LockIcon, MailIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

use self::auth_kit::{
    AuthFrame, CardHead, ErrorPresence, MarkTile, StepSwap, SubmitButton, SwapLabel, clock_of,
    use_countdown,
};
use self::data::{
    CHANGE_DELAY_MS, EMAIL_PLACEHOLDER, LINK_LIFETIME_MINUTES, RESEND_SECONDS, RESENT_NOTICE_MS,
    SEND_DELAY_MS,
};
use self::password_parts::{
    PasswordField, PasswordRule, PasswordRules, are_rules_met, personal_words_of, rules_of,
};

const ROW: &str = "flex flex-col-reverse gap-3 sm:flex-row sm:items-center sm:justify-between";

const WEAK_PASSWORD: &str = "Meet every rule below to continue";

const MISMATCH: &str = "Type the same password in both fields";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Request,
    Sent,
    Choose,
    Done,
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Request => "request",
        Step::Sent => "sent",
        Step::Choose => "choose",
        Step::Done => "done",
    }
}

/// A dot that is neither the first nor the last character of the domain.
fn has_inner_dot(domain: &str) -> bool {
    let characters: Vec<char> = domain.chars().collect();
    let count = characters.len();
    if count < 3 {
        return false;
    }
    let inner = &characters[1..count - 1];
    inner.contains(&'.')
}

/// Text, an `@`, and a domain with a dot inside, with no space anywhere.
fn is_email_like(text: &str) -> bool {
    let has_space = text.chars().any(char::is_whitespace);
    if has_space {
        return false;
    }
    let Some((local, domain)) = text.split_once('@') else {
        return false;
    };
    let has_no_local = local.is_empty();
    let has_second_at = domain.contains('@');
    if has_no_local || has_second_at {
        return false;
    }
    has_inner_dot(domain)
}

fn email_problem_of(email: &str) -> Option<String> {
    let trimmed = email.trim();
    if trimmed.is_empty() {
        return Some("Enter the email you sign in with".to_string());
    }
    let is_valid = is_email_like(trimmed);
    if !is_valid {
        return Some("Enter an email like name@company.com".to_string());
    }
    None
}

fn resend_label_of(seconds: u32, is_resent: bool) -> String {
    if is_resent {
        return "Link sent again".to_string();
    }
    if seconds > 0 {
        let clock = clock_of(seconds);
        return format!("Send it again in {clock}");
    }
    "Send it again".to_string()
}

fn match_rule_of(password: &str, confirmation: &str) -> PasswordRule {
    let has_confirmation = !confirmation.is_empty();
    let is_same = password == confirmation;
    let is_match = has_confirmation && is_same;
    PasswordRule {
        id: "match",
        label: "Both fields match".to_string(),
        is_met: is_match,
    }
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

/// Reset a password: an email, a link sent to it with a countdown before it
/// can be sent again, then a new password typed twice whose rules tick as it
/// is typed.
#[component]
pub fn Auth03() -> Element {
    let mut step = use_signal(|| Step::Request);
    let mut has_moved = use_signal(|| false);
    let mut email = use_signal(String::new);
    let mut email_error = use_signal(|| None::<String>);
    let mut is_sending = use_signal(|| false);
    let mut is_resent = use_signal(|| false);
    let mut password = use_signal(String::new);
    let mut confirmation = use_signal(String::new);
    let mut password_error = use_signal(|| None::<String>);
    let mut confirmation_error = use_signal(|| None::<String>);
    let mut is_changing = use_signal(|| false);
    let mut countdown = use_countdown();
    let mut email_node = use_signal(|| None::<Rc<MountedData>>);
    let password_node = use_signal(|| None::<Rc<MountedData>>);
    let confirmation_node = use_signal(|| None::<Rc<MountedData>>);
    let current_step = step();
    let typed_email = email();
    let typed_password = password();
    let typed_confirmation = confirmation();
    let trimmed_email = typed_email.trim().to_string();
    let has_email_error = email_error.read().is_some();
    let sending = is_sending();
    let changing = is_changing();
    let resend_seconds = countdown();
    let is_resend_waiting = resend_seconds > 0;
    let was_resent = is_resent();
    let resend_label = resend_label_of(resend_seconds, was_resent);
    let personal_words = personal_words_of("", &typed_email);
    let password_rules = rules_of(&typed_password, &personal_words);
    let match_rule = match_rule_of(&typed_password, &typed_confirmation);
    let is_match = match_rule.is_met;
    let is_password_ready = are_rules_met(&password_rules);
    let mut rules = password_rules;
    rules.push(match_rule);

    // The link is sent a moment after Send reset link.
    use_cleanup_effect(move || {
        if !is_sending() {
            return;
        }
        let send = move || {
            is_sending.set(false);
            step.set(Step::Sent);
            has_moved.set(true);
            countdown.set(RESEND_SECONDS);
        };
        let timer = start_timeout(send, SEND_DELAY_MS);
        on_cleanup(move || timer.clear());
    });

    // The password changes a moment after Change password.
    use_cleanup_effect(move || {
        if !is_changing() {
            return;
        }
        let change = move || {
            is_changing.set(false);
            password.set(String::new());
            confirmation.set(String::new());
            step.set(Step::Done);
        };
        let timer = start_timeout(change, CHANGE_DELAY_MS);
        on_cleanup(move || timer.clear());
    });

    // Link sent again reads for a moment, then the countdown shows.
    use_cleanup_effect(move || {
        if !is_resent() {
            return;
        }
        let settle = move || is_resent.set(false);
        let timer = start_timeout(settle, RESENT_NOTICE_MS);
        on_cleanup(move || timer.clear());
    });

    let change_email = move |value: String| {
        email.set(value);
        email_error.set(None);
    };
    let mount_email = move |event: MountedEvent| {
        let node = event.data();
        email_node.set(Some(node.clone()));
        // A person who comes back to this step lands in the field.
        if *has_moved.peek() {
            focus_node(node);
        }
    };
    let request_link = move |event: FormEvent| {
        event.prevent_default();
        if *is_sending.peek() {
            return;
        }
        let problem = email_problem_of(&email.peek());
        let has_problem = problem.is_some();
        email_error.set(problem);
        if has_problem {
            focus_kept(email_node);
            return;
        }
        is_sending.set(true);
    };
    let resend_link = move |_| {
        is_resent.set(true);
        countdown.set(RESEND_SECONDS);
    };
    let switch_email = move |_| {
        step.set(Step::Request);
        has_moved.set(true);
    };
    let open_link = move |_| {
        password_error.set(None);
        confirmation_error.set(None);
        step.set(Step::Choose);
        has_moved.set(true);
    };
    let change_password = move |value: String| {
        password.set(value);
        password_error.set(None);
    };
    let change_confirmation = move |value: String| {
        confirmation.set(value);
        confirmation_error.set(None);
    };
    let change_password_now = move |event: FormEvent| {
        event.prevent_default();
        if *is_changing.peek() {
            return;
        }
        if !is_password_ready {
            let problem = WEAK_PASSWORD.to_string();
            password_error.set(Some(problem));
            focus_kept(password_node);
            return;
        }
        if !is_match {
            let problem = MISMATCH.to_string();
            confirmation_error.set(Some(problem));
            focus_kept(confirmation_node);
            return;
        }
        is_changing.set(true);
    };
    let start_over = move |_| {
        email.set(String::new());
        step.set(Step::Request);
        has_moved.set(true);
    };

    let shown_step = match current_step {
        Step::Request => rsx! {
            CardHead {
                mark: rsx! {
                    MarkTile {
                        LockIcon { class: "size-5" }
                    }
                },
                title: "Reset your password",
                "Enter the email you sign in with and we send a link to choose a new password."
            }
            form {
                novalidate: true,
                onsubmit: request_link,
                class: "flex flex-col gap-5",
                Field { invalid: has_email_error, class: "gap-0",
                    FieldLabel { class: "mb-1.5", "Email" }
                    Input {
                        r#type: "email",
                        inputmode: "email",
                        autocomplete: "email",
                        placeholder: EMAIL_PLACEHOLDER,
                        readonly: sending,
                        value: typed_email,
                        on_value_change: change_email,
                        onmounted: mount_email,
                    }
                    ErrorPresence { error: email_error() }
                }
                div { class: ROW,
                    p { class: "text-muted-foreground text-xs",
                        "The link works for {LINK_LIFETIME_MINUTES} minutes"
                    }
                    SubmitButton {
                        label: "Send reset link",
                        working_label: "Sending link",
                        is_working: sending,
                    }
                }
            }
        },
        Step::Sent => rsx! {
            CardHead {
                mark: rsx! {
                    MarkTile {
                        MailIcon { class: "size-5" }
                    }
                },
                title: "Check your email",
                auto_focus_title: true,
                "If an account uses "
                span { class: "text-foreground font-medium break-all", "{trimmed_email}" }
                ", a reset link is on its way. It works for {LINK_LIFETIME_MINUTES} minutes."
            }
            p { class: "bg-foreground/[0.03] text-muted-foreground rounded-lg px-3 py-2 text-xs",
                "This preview sends no email. Open the link from here instead."
            }
            div { class: "flex flex-col gap-3",
                div { class: ROW,
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        disabled: is_resend_waiting,
                        onclick: resend_link,
                        class: "text-muted-foreground self-center sm:self-auto",
                        SwapLabel { text: resend_label }
                    }
                    Button {
                        size: ButtonSize::Lg,
                        onclick: open_link,
                        class: "w-full sm:w-auto",
                        "Open the reset link"
                    }
                }
                Button {
                    variant: ButtonVariant::Link,
                    onclick: switch_email,
                    class: "h-auto self-center px-0 text-xs sm:self-start",
                    "Use another email"
                }
            }
        },
        Step::Choose => rsx! {
            CardHead {
                mark: rsx! {
                    MarkTile {
                        LockIcon { class: "size-5" }
                    }
                },
                title: "Choose a new password",
                "For "
                span { class: "text-foreground font-medium break-all", "{trimmed_email}" }
                ". Other devices sign out once it changes."
            }
            form {
                novalidate: true,
                onsubmit: change_password_now,
                class: "flex flex-col gap-5",
                PasswordField {
                    label: "New password",
                    value: typed_password,
                    auto_complete: "new-password",
                    error: password_error(),
                    input_node: password_node,
                    auto_focus: true,
                    read_only: changing,
                    on_value_change: change_password,
                    PasswordRules { rules }
                }
                PasswordField {
                    label: "Type it again",
                    value: typed_confirmation,
                    auto_complete: "new-password",
                    error: confirmation_error(),
                    input_node: confirmation_node,
                    read_only: changing,
                    on_value_change: change_confirmation,
                }
                SubmitButton {
                    label: "Change password",
                    working_label: "Changing password",
                    is_working: changing,
                }
            }
        },
        Step::Done => rsx! {
            CardHead {
                mark: rsx! {
                    StatusOrb { tone: StatusOrbTone::Success }
                },
                title: "Password changed",
                auto_focus_title: true,
                "Your other devices are signed out. Sign in again with the new password."
            }
            div { class: "flex justify-end",
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Lg,
                    onclick: start_over,
                    "Start over"
                }
            }
        },
    };

    rsx! {
        AuthFrame { footer: "For your safety, this page never says whether an account uses an address",
            StepSwap { step_key: key_of(current_step), {shown_step} }
        }
    }
}
