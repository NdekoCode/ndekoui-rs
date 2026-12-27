use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{CheckIcon, ClockIcon, LaptopIcon, LoaderCircleIcon, MapPinIcon};

use crate::components::auth_kit_48::parts::account_kit::email_problem_of;
use crate::components::auth_card::{AuthCard, AuthHead, ErrorPresence, StepSwap};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::drawn_check::{DrawnCheck, DrawnCheckTone};
use crate::components::field::{Field, FieldLabel};
use crate::components::input::Input;

const TASK_MS: u64 = 900;

const EMAIL: &str = "ines@fernhollow.example";

const FACT: &str = "flex items-start gap-3 px-3 py-2";

const FACT_ICON: &str = "text-muted-foreground mt-px size-4 shrink-0";

const TASKS: [(&str, &str); 3] = [
    ("Signing that device out", "That device is signed out"),
    ("Closing its open sessions", "Its open sessions are closed"),
    ("Pausing your 2 API keys", "Your 2 API keys are paused"),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Asking,
    Recognised,
    Securing(usize),
    Sent,
}

fn step_key_of(phase: Phase) -> &'static str {
    match phase {
        Phase::Asking => "asking",
        Phase::Recognised => "recognised",
        Phase::Securing(_) => "securing",
        Phase::Sent => "sent",
    }
}

fn done_count_of(phase: Phase) -> usize {
    match phase {
        Phase::Securing(done) => done,
        _ => TASKS.len(),
    }
}

fn next_phase_of(phase: Phase) -> Option<Phase> {
    let Phase::Securing(done) = phase else {
        return None;
    };
    if done >= TASKS.len() {
        return None;
    }
    Some(Phase::Securing(done + 1))
}

fn task_text_of(index: usize, done: usize) -> &'static str {
    let (doing, finished) = TASKS[index];
    if index < done {
        return finished;
    }
    doing
}

fn task_tone_of(index: usize, done: usize) -> &'static str {
    if index <= done {
        return "text-foreground";
    }
    "text-muted-foreground"
}

fn email_mismatch_of(email: &str) -> Option<String> {
    let problem = email_problem_of(email);
    if problem.is_some() {
        return problem;
    }
    let is_same = email.trim().eq_ignore_ascii_case(EMAIL);
    if !is_same {
        return Some("This is not the email of the account".to_string());
    }
    None
}

#[component]
fn SignInFacts() -> Element {
    rsx! {
        dl { class: "bg-foreground/[0.03] flex flex-col rounded-lg py-1.5 text-[13px]",
            div { class: FACT,
                LaptopIcon { class: FACT_ICON }
                dt { class: "sr-only", "Device" }
                dd { "Browser on a Windows computer" }
            }
            div { class: FACT,
                MapPinIcon { class: FACT_ICON }
                dt { class: "sr-only", "Place" }
                dd { class: "text-pretty", "Near Rotterdam, Netherlands" }
            }
            div { class: FACT,
                ClockIcon { class: FACT_ICON }
                dt { class: "sr-only", "Time" }
                dd { class: "tabular-nums", "Today at 03:12, your time" }
            }
        }
    }
}

#[component]
fn TaskList(done: usize) -> Element {
    rsx! {
        ul { "aria-live": "polite", class: "bg-foreground/[0.03] flex flex-col gap-3 rounded-lg p-3 text-[13px]",
            for index in 0..TASKS.len() {
                li { key: "{index}", class: cn(&["flex items-center gap-2.5 transition-colors duration-200", task_tone_of(index, done)]),
                    span { class: "flex size-4 shrink-0 items-center justify-center",
                        if index < done {
                            CheckIcon { class: "text-success-foreground size-4" }
                        } else if index == done {
                            LoaderCircleIcon { class: "text-muted-foreground size-4 animate-spin" }
                        } else {
                            span { class: "bg-foreground/20 size-1.5 rounded-full" }
                        }
                    }
                    {task_text_of(index, done)}
                }
            }
        }
    }
}

#[component]
pub fn AuthKit48() -> Element {
    let mut phase = use_signal(|| Phase::Asking);
    let mut email = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let current = phase();
    let done = done_count_of(current);
    let is_secured = done == TASKS.len();
    let has_error = error.read().is_some();

    use_cleanup_effect(move || {
        let next = next_phase_of(phase());
        let Some(next) = next else {
            return;
        };
        let timer = start_timeout(move || phase.set(next), TASK_MS);
        on_cleanup(move || timer.clear());
    });

    let send = move |event: FormEvent| {
        event.prevent_default();
        let problem = email_mismatch_of(&email.peek());
        let has_problem = problem.is_some();
        error.set(problem);
        if !has_problem {
            phase.set(Phase::Sent);
        }
    };
    let ask_again = move |_: MouseEvent| {
        email.set(String::new());
        error.set(None);
        phase.set(Phase::Asking);
    };
    let step = match current {
        Phase::Asking => rsx! {
            AuthHead { title: "Was this you?",
                "Someone signed in to {EMAIL} on a device we had not seen before."
            }
            SignInFacts {}
            div { class: "flex flex-col gap-2",
                Button { size: ButtonSize::Lg, onclick: move |_| phase.set(Phase::Recognised), "Yes, it was me" }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Lg,
                    onclick: move |_| phase.set(Phase::Securing(0)),
                    "No, secure my account"
                }
            }
        },
        Phase::Recognised => rsx! {
            DrawnCheck { tone: DrawnCheckTone::Success, class: "self-center" }
            div { role: "status", class: "flex flex-col gap-1.5 text-center",
                h2 { class: "text-lg font-semibold text-balance", "Good, nothing changes" }
                p { class: "text-muted-foreground text-[13px] text-pretty",
                    "We remember this device and will not ask about it again."
                }
            }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Lg,
                onclick: move |_| phase.set(Phase::Securing(0)),
                "Wait, it was not me"
            }
        },
        Phase::Securing(_) => rsx! {
            AuthHead { title: "Securing your account", "Then choose a new password, the old one no longer works." }
            TaskList { done }
            form { novalidate: true, onsubmit: send, class: "flex flex-col gap-4",
                Field { invalid: has_error, class: "gap-0",
                    FieldLabel { class: "mb-1.5", "Confirm your email" }
                    Input {
                        r#type: "email",
                        autocomplete: "email",
                        placeholder: EMAIL,
                        value: email(),
                        on_value_change: move |value: String| {
                            email.set(value);
                            error.set(None);
                        },
                    }
                    ErrorPresence { error: error() }
                }
                Button { r#type: "submit", size: ButtonSize::Lg, disabled: !is_secured, "Send me a password link" }
            }
        },
        Phase::Sent => rsx! {
            DrawnCheck { tone: DrawnCheckTone::Success, class: "self-center" }
            div { role: "status", class: "flex flex-col gap-1.5 text-center",
                h2 { class: "text-lg font-semibold text-balance", "Your account is locked down" }
                p { class: "text-muted-foreground text-[13px] text-pretty",
                    "Open the link we sent to {EMAIL} to choose a new password. It works for 30 minutes."
                }
            }
            Button { variant: ButtonVariant::Outline, size: ButtonSize::Lg, onclick: ask_again, "Back to the notice" }
        },
    };
    rsx! {
        AuthCard {
            footer: rsx! { "The place comes from the network address and can be a few cities off." },
            StepSwap { step_key: step_key_of(current), {step} }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
