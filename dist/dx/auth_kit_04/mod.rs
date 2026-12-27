use dioxus::prelude::*;
use ndekoui_dioxus::icons::MailIcon;
use ndekoui_dioxus::toast::{self, ToastOptions};

use crate::components::auth_kit_04::parts::code_check::{CodeCheckField, use_code_check};
use crate::components::auth_kit_04::parts::done_step::DoneStep;
use crate::components::auth_kit_04::parts::email::email_problem_of;
use crate::components::auth_kit_04::parts::email_field::EmailField;
use crate::components::auth_kit_04::parts::preview_note::PreviewNote;
use crate::components::auth_kit_04::parts::resend_action::ResendAction;
use crate::components::auth_kit_04::parts::step_action::StepAction;
use crate::components::auth_card::{AuthCard, AuthHead, AuthMark, StepSwap, SubmitButton};

const PREVIEW_CODE: &str = "482913";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Code,
    Email,
    Done,
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Code => "code",
        Step::Email => "email",
        Step::Done => "done",
    }
}

#[component]
pub fn AuthKit04() -> Element {
    let mut step = use_signal(|| Step::Code);
    let mut has_moved = use_signal(|| false);
    let mut email = use_signal(|| "ravi.osei@halden.example".to_string());
    let mut draft = use_signal(String::new);
    let mut draft_error = use_signal(|| None::<String>);
    let check = use_code_check(PREVIEW_CODE, move || step.set(Step::Done));

    let open_code = move |_: ()| {
        check.reset();
        has_moved.set(true);
        step.set(Step::Code);
    };
    let submit_code = move |event: FormEvent| {
        event.prevent_default();
        check.submit();
    };
    let resend = move |_: ()| {
        check.reset();
        toast::success("A new code would be on its way", ToastOptions::new());
    };
    let open_email = move |_: ()| {
        draft.set(email.peek().clone());
        draft_error.set(None);
        step.set(Step::Email);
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
        check.reset();
        has_moved.set(true);
        step.set(Step::Code);
    };

    let current = step();
    let shown_step = match current {
        Step::Code => rsx! {
            AuthHead {
                mark: rsx! {
                    AuthMark {
                        MailIcon {}
                    }
                },
                title: "Check your email",
                "We sent a six digit code to "
                span { class: "text-foreground [overflow-wrap:anywhere]", "{email}" }
            }
            form {
                novalidate: true,
                onsubmit: submit_code,
                class: "flex flex-col gap-4",
                CodeCheckField {
                    check,
                    label: "Code",
                    auto_focus: *has_moved.peek(),
                }
                SubmitButton {
                    label: "Confirm code",
                    working_label: "Checking",
                    is_working: check.is_checking(),
                }
            }
            div { class: "flex flex-col gap-2",
                ResendAction { label: "Send a new code", on_resend: resend }
                StepAction { is_quiet: true, on_action: open_email, "Use another email" }
            }
            PreviewNote {
                text: "This preview sends no email. The code it accepts is",
                secret: PREVIEW_CODE,
            }
        },
        Step::Email => rsx! {
            AuthHead { title: "Where should the code go", "The code we already sent stops working." }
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
                    label: "Send code",
                    working_label: "Sending code",
                    is_working: false,
                }
                StepAction { is_quiet: true, on_action: open_code, "Back to the code" }
            }
        },
        Step::Done => rsx! {
            DoneStep { title: "Email confirmed", action: "Start again", on_action: open_code,
                span { class: "[overflow-wrap:anywhere]", "{email}" }
                " now belongs to your account."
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
