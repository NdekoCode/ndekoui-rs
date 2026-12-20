pub mod auth_kit;
pub mod data;

use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{MailIcon, ShieldCheckIcon};
use ndekoui_dioxus::use_id;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::otp_field::{OtpField, OtpFieldInput, OtpFieldSeparator};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

use self::auth_kit::{
    AuthFrame, CardHead, ErrorPresence, MarkTile, StepSwap, SubmitButton, SwapLabel, clock_of,
    use_countdown,
};
use self::data::{
    CHECK_DELAY_MS, CODE_LENGTH, CODE_LIFETIME_MINUTES, EMAIL_PLACEHOLDER, PREVIEW_CODE,
    PREVIEW_CODE_LABEL, RESEND_SECONDS, RESENT_NOTICE_MS, SEND_DELAY_MS, WORKSPACE_NAME,
};

const SEPARATOR_AFTER: usize = 2;

const MISMATCH: &str = "That code does not match. Check the latest email or send a new one";

const ROW: &str = "flex flex-col-reverse gap-3 sm:flex-row sm:items-center sm:justify-between";

/// Focuses the first slot inside the form whose id fills `__ID__`.
const FOCUS_FIRST_SLOT: &str = "document.getElementById(__ID__)?.querySelector('input')?.focus()";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Email,
    Code,
    Done,
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Email => "email",
        Step::Code => "code",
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
        return Some("Enter your work email".to_string());
    }
    let is_valid = is_email_like(trimmed);
    if !is_valid {
        return Some("Enter an email like name@company.com".to_string());
    }
    None
}

fn slot_label_of(index: usize) -> String {
    let position = index + 1;
    format!("Digit {position} of {CODE_LENGTH}")
}

fn resend_label_of(seconds: u32, is_resent: bool) -> String {
    if is_resent {
        return "New code sent".to_string();
    }
    if seconds > 0 {
        let clock = clock_of(seconds);
        return format!("Send a new code in {clock}");
    }
    "Send a new code".to_string()
}

fn focus_node(node: Rc<MountedData>) {
    spawn(async move {
        let _ = node.set_focus(true).await;
    });
}

fn focus_first_slot(form_id: &str) {
    let id = format!("{form_id:?}");
    let script = FOCUS_FIRST_SLOT.replace("__ID__", &id);
    document::eval(&script);
}

/// Sign in without a password: an email, then the 6-digit code sent to it,
/// with a countdown before a new code can be sent.
#[component]
pub fn Auth01() -> Element {
    let mut step = use_signal(|| Step::Email);
    let mut has_moved = use_signal(|| false);
    let mut email = use_signal(String::new);
    let mut email_error = use_signal(|| None::<String>);
    let mut is_sending = use_signal(|| false);
    let mut code = use_signal(String::new);
    let mut code_error = use_signal(|| None::<String>);
    let mut checking_code = use_signal(|| None::<String>);
    let mut is_resent = use_signal(|| false);
    let mut countdown = use_countdown();
    let mut email_node = use_signal(|| None::<Rc<MountedData>>);
    let code_form_id = use_id();
    let current_step = step();
    let trimmed_email = email.read().trim().to_string();
    let has_email_error = email_error.read().is_some();
    let has_code_error = code_error.read().is_some();
    let is_checking = checking_code.read().is_some();
    let resend_seconds = countdown();
    let is_resend_waiting = resend_seconds > 0;
    let was_resent = is_resent();
    let resend_label = resend_label_of(resend_seconds, was_resent);

    // The code is sent a moment after Send code.
    use_cleanup_effect(move || {
        if !is_sending() {
            return;
        }
        let send = move || {
            is_sending.set(false);
            code.set(String::new());
            code_error.set(None);
            step.set(Step::Code);
            has_moved.set(true);
            countdown.set(RESEND_SECONDS);
        };
        let timer = start_timeout(send, SEND_DELAY_MS);
        on_cleanup(move || timer.clear());
    });

    // The code is checked a moment after it is complete.
    use_cleanup_effect(move || {
        let Some(checking) = checking_code() else {
            return;
        };
        let check = move || {
            let is_right = checking == PREVIEW_CODE;
            checking_code.set(None);
            if is_right {
                step.set(Step::Done);
                return;
            }
            code_error.set(Some(MISMATCH.to_string()));
        };
        let timer = start_timeout(check, CHECK_DELAY_MS);
        on_cleanup(move || timer.clear());
    });

    // New code sent reads for a moment, then the countdown shows.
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
    let submit_email = move |event: FormEvent| {
        event.prevent_default();
        if *is_sending.peek() {
            return;
        }
        let problem = email_problem_of(&email.peek());
        let has_problem = problem.is_some();
        email_error.set(problem);
        if has_problem {
            let node = email_node.peek().clone();
            if let Some(node) = node {
                focus_node(node);
            }
            return;
        }
        is_sending.set(true);
    };
    let change_code = move |value: String| {
        code.set(value);
        code_error.set(None);
    };
    let complete_code = move |value: String| checking_code.set(Some(value));
    let submit_code = move |event: FormEvent| {
        event.prevent_default();
        if checking_code.peek().is_some() {
            return;
        }
        let is_complete = code.peek().len() == CODE_LENGTH;
        if !is_complete {
            let problem = format!("Enter the {CODE_LENGTH} digits from the email");
            code_error.set(Some(problem));
            return;
        }
        let typed = code.peek().clone();
        checking_code.set(Some(typed));
    };
    let resend_code = move |_| {
        code.set(String::new());
        code_error.set(None);
        is_resent.set(true);
        countdown.set(RESEND_SECONDS);
    };
    let switch_email = move |_| {
        step.set(Step::Email);
        has_moved.set(true);
    };
    let sign_out = move |_| {
        code.set(String::new());
        step.set(Step::Email);
        has_moved.set(true);
    };
    let form_id = code_form_id.clone();
    // The first slot takes the focus when the step opens.
    let mount_code_form = move |_| focus_first_slot(&form_id);

    let shown_step = match current_step {
        Step::Email => rsx! {
            CardHead {
                mark: rsx! {
                    MarkTile {
                        MailIcon { class: "size-5" }
                    }
                },
                title: "Sign in to Tidewell",
                "We email you a 6-digit code, so there is no password to remember."
            }
            form {
                novalidate: true,
                onsubmit: submit_email,
                class: "flex flex-col gap-5",
                Field { invalid: has_email_error, class: "gap-0",
                    FieldLabel { class: "mb-1.5", "Work email" }
                    Input {
                        r#type: "email",
                        inputmode: "email",
                        autocomplete: "email",
                        placeholder: EMAIL_PLACEHOLDER,
                        readonly: is_sending(),
                        value: email(),
                        on_value_change: change_email,
                        onmounted: mount_email,
                    }
                    ErrorPresence { error: email_error() }
                }
                div { class: ROW,
                    p { class: "text-muted-foreground text-xs",
                        "Codes expire after {CODE_LIFETIME_MINUTES} minutes"
                    }
                    SubmitButton {
                        label: "Send code",
                        working_label: "Sending code",
                        is_working: is_sending(),
                    }
                }
            }
        },
        Step::Code => rsx! {
            CardHead {
                mark: rsx! {
                    MarkTile {
                        ShieldCheckIcon { class: "size-5" }
                    }
                },
                title: "Check your email",
                "Enter the code sent to "
                span { class: "text-foreground font-medium break-all", "{trimmed_email}" }
                ". "
                Button {
                    variant: ButtonVariant::Link,
                    onclick: switch_email,
                    class: "h-auto px-0 text-[13px]",
                    "Use another email"
                }
            }
            form {
                id: "{code_form_id}",
                novalidate: true,
                onsubmit: submit_code,
                onmounted: mount_code_form,
                class: "flex flex-col gap-5",
                Field { invalid: has_code_error, class: "gap-0",
                    FieldLabel { class: "mb-1.5", "{CODE_LENGTH}-digit code" }
                    OtpField {
                        length: CODE_LENGTH,
                        value: code(),
                        autocomplete: "one-time-code",
                        read_only: is_checking,
                        on_value_change: change_code,
                        on_value_complete: complete_code,
                        class: "gap-1.5 sm:gap-2",
                        for index in 0..CODE_LENGTH {
                            OtpFieldInput {
                                key: "{index}",
                                aria_label: slot_label_of(index),
                                class: "sm:size-11",
                            }
                            if index == SEPARATOR_AFTER {
                                OtpFieldSeparator {}
                            }
                        }
                    }
                    ErrorPresence { error: code_error() }
                }
                p { class: "bg-foreground/[0.03] text-muted-foreground rounded-lg px-3 py-2 text-xs",
                    "This preview sends no email. The code it accepts is "
                    span { class: "text-foreground font-medium tabular-nums", "{PREVIEW_CODE_LABEL}" }
                }
                div { class: ROW,
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        disabled: is_resend_waiting,
                        onclick: resend_code,
                        class: "text-muted-foreground self-center sm:self-auto",
                        SwapLabel { text: resend_label }
                    }
                    SubmitButton {
                        label: "Sign in",
                        working_label: "Checking",
                        is_working: is_checking,
                    }
                }
            }
        },
        Step::Done => rsx! {
            CardHead {
                mark: rsx! {
                    StatusOrb { tone: StatusOrbTone::Success }
                },
                title: "Signed in",
                auto_focus_title: true,
                span { class: "text-foreground font-medium break-all", "{trimmed_email}" }
                " is signed in to {WORKSPACE_NAME} on this device."
            }
            div { class: ROW,
                p { class: "text-muted-foreground text-xs", "Sessions on this device last 30 days" }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Lg,
                    onclick: sign_out,
                    "Sign out"
                }
            }
        },
    };

    rsx! {
        AuthFrame { footer: "Trouble signing in? A workspace admin can send you a new invitation.",
            StepSwap { step_key: key_of(current_step), {shown_step} }
        }
    }
}
