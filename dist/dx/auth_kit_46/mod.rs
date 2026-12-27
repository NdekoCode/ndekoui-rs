use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CheckIcon, ClockIcon, SendIcon, XIcon};
use ndekoui_dioxus::toast::{self, ToastOptions};

use crate::components::auth_kit_46::parts::account_kit::ENTER;
use crate::components::use_timeouts::use_timeouts;
use crate::components::auth_card::{AuthCard, ErrorPresence, StepSwap};
use crate::components::avatar::Avatar;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::company_mark::CompanyMark;
use crate::components::field::{Field, FieldLabel};
use crate::components::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::segments::{Segment, Segments};
use crate::components::textarea::Textarea;

const SEND_MS: u64 = 1000;

const MIN_REASON: usize = 10;

const VIEWER: &str = "viewer";

const EDITOR: &str = "editor";

const MARK: &str = "flex size-6 shrink-0 items-center justify-center rounded-full [&>svg]:size-3.5";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Writing,
    Sending,
    Sent,
    Approved,
    Declined,
}

fn access_segments() -> Vec<Segment> {
    vec![
        Segment::new(VIEWER, "View and comment"),
        Segment::new(EDITOR, "Edit"),
    ]
}

fn access_text_of(access: &str) -> &'static str {
    if access == EDITOR {
        return "edit";
    }
    "view and comment"
}

fn reason_problem_of(reason: &str) -> Option<String> {
    let length = reason.trim().chars().count();
    if length == 0 {
        return Some("Say why you need it, Oskar decides on that".to_string());
    }
    if length < MIN_REASON {
        return Some("A few more words help Oskar decide".to_string());
    }
    None
}

fn step_key_of(phase: Phase) -> &'static str {
    match phase {
        Phase::Writing | Phase::Sending => "form",
        Phase::Sent => "sent",
        Phase::Approved => "approved",
        Phase::Declined => "declined",
    }
}

fn morph_of(phase: Phase) -> MorphState {
    if phase == Phase::Sending {
        return MorphState::Busy;
    }
    MorphState::Idle
}

fn send_labels() -> MorphLabels {
    MorphLabels::new("Ask for access", "Sending", "Sent")
}

fn title_of(phase: Phase) -> &'static str {
    match phase {
        Phase::Writing | Phase::Sending => "Tarn & Ash is private",
        Phase::Sent => "Oskar has your request",
        Phase::Approved => "You can come in",
        Phase::Declined => "Not this time",
    }
}

fn line_of(phase: Phase) -> &'static str {
    match phase {
        Phase::Writing | Phase::Sending => {
            "You are signed in as ines@fernhollow.example. Ask an owner to let you in."
        }
        Phase::Sent => "You get an email as soon as there is an answer.",
        Phase::Approved => "Oskar approved your request. The workspace is in your switcher.",
        Phase::Declined => "Oskar answered: this one closes on Friday, ask me for the next.",
    }
}

fn answer_title_of(phase: Phase) -> &'static str {
    match phase {
        Phase::Approved => "Approved by Oskar Vell",
        Phase::Declined => "Declined by Oskar Vell",
        _ => "Waiting for Oskar Vell",
    }
}

fn answer_tone_of(phase: Phase) -> &'static str {
    match phase {
        Phase::Approved => "bg-success/15 text-success-foreground",
        Phase::Declined => "bg-destructive/10 text-destructive-ink",
        _ => "bg-foreground/[0.06] text-muted-foreground",
    }
}

fn answer_glyph(phase: Phase) -> Element {
    match phase {
        Phase::Approved => rsx! {
            CheckIcon {}
        },
        Phase::Declined => rsx! {
            XIcon {}
        },
        _ => rsx! {
            ClockIcon {}
        },
    }
}

#[component]
fn Progression(phase: Phase, access: String, reason: String) -> Element {
    let wanted = access_text_of(&access);
    rsx! {
        ol { class: "bg-foreground/[0.03] flex flex-col gap-4 rounded-lg p-3 text-[13px]",
            li { class: "flex items-start gap-3",
                span { class: cn(&[MARK, "bg-primary/10 text-primary-ink"]), SendIcon {} }
                div { class: "flex min-w-0 flex-1 flex-col gap-0.5 pt-0.5",
                    span { class: "font-medium", "You asked to {wanted}" }
                    q { class: "text-muted-foreground line-clamp-3 text-xs text-pretty", "{reason}" }
                }
            }
            li { class: "flex items-start gap-3",
                span { class: cn(&[MARK, answer_tone_of(phase)]), {answer_glyph(phase)} }
                span { class: "pt-0.5 font-medium", {answer_title_of(phase)} }
            }
        }
    }
}

#[component]
pub fn AuthKit46() -> Element {
    let mut phase = use_signal(|| Phase::Writing);
    let mut access = use_signal(|| VIEWER.to_string());
    let mut reason = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let timeouts = use_timeouts();
    let current = phase();
    let has_error = error.read().is_some();
    let send = move |_: MouseEvent| {
        let problem = reason_problem_of(&reason.peek());
        let has_problem = problem.is_some();
        error.set(problem);
        if has_problem {
            return;
        }
        phase.set(Phase::Sending);
        timeouts.schedule(move || phase.set(Phase::Sent), SEND_MS);
    };
    let actions = match current {
        Phase::Sent => rsx! {
            div { class: "flex flex-col gap-2",
                Button { variant: ButtonVariant::Outline, size: ButtonSize::Lg, onclick: move |_| phase.set(Phase::Writing), "Take the request back" }
                div { class: "text-muted-foreground flex flex-wrap items-center justify-center gap-1 text-xs",
                    "Answer as Oskar"
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| phase.set(Phase::Approved),
                        "Approve"
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| phase.set(Phase::Declined),
                        "Decline"
                    }
                }
            }
        },
        Phase::Approved => rsx! {
            Button {
                size: ButtonSize::Lg,
                onclick: move |_| {
                    toast::message("Tarn & Ash would open here", ToastOptions::new());
                },
                "Open Tarn & Ash"
            }
        },
        _ => rsx! {
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Lg,
                onclick: move |_| {
                    reason.set(String::new());
                    phase.set(Phase::Writing);
                },
                "Ask again"
            }
        },
    };
    let content = match current {
        Phase::Writing | Phase::Sending => rsx! {
            div { class: "flex flex-col gap-1.5 text-[13px]",
                span { class: "font-medium", "What you need to do" }
                Segments {
                    value: access(),
                    segments: access_segments(),
                    label: "What you need to do",
                    on_value_change: move |value: String| access.set(value),
                }
            }
            Field { invalid: has_error, class: "gap-0",
                FieldLabel { class: "mb-1.5", "Why" }
                Textarea {
                    aria_label: "Why",
                    aria_invalid: has_error,
                    placeholder: "I am drawing the covers of the spring list",
                    class: "min-h-20",
                    value: reason(),
                    on_value_change: move |value: String| {
                        reason.set(value);
                        error.set(None);
                    },
                }
                ErrorPresence { error: error() }
            }
            MorphButton {
                state: morph_of(current),
                labels: send_labels(),
                size: ButtonSize::Lg,
                class: "w-full",
                onclick: send,
            }
        },
        _ => rsx! {
            Progression { phase: current, access: access(), reason: reason() }
            {actions}
        },
    };
    rsx! {
        AuthCard {
            footer: rsx! {
                span { class: "flex items-center justify-center gap-2",
                    Avatar { seed: "Oskar Vell", class: "size-5" }
                    "Oskar Vell owns this workspace"
                }
            },
            CompanyMark { seed: "Tarn & Ash", class: "size-11 rounded-xl" }
            StepSwap { step_key: step_key_of(current),
                div { role: "status", class: cn(&["flex flex-col gap-1.5", ENTER]),
                    h2 { class: "text-lg font-semibold text-balance", {title_of(current)} }
                    p { class: "text-muted-foreground text-[13px] text-pretty", {line_of(current)} }
                }
                {content}
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
