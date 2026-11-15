//! Animated Size with worst-case content: from nothing to many lines, a word
//! too long for its box, and a label that grows its button past the screen.

use dioxus::prelude::*;

use super::{WorstCase, WorstCasePage, next_step_of};
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const LINE_COUNTS: [usize; 3] = [0, 16, 3];

const NOTES: [&str; 2] = [
    "The release notes moved.",
    "The release notes moved to https://ndekoui.example/releases/2026/november/every-change-of-the-month-in-one-unbroken-address",
];

const ACTIONS: [&str; 2] = ["Save", "Save the 1,284 changes to the shared workspace now"];

fn lines_of(count: usize) -> Vec<String> {
    let mut lines = Vec::with_capacity(count);
    for number in 1..=count {
        let line = format!("Line {number} of the release notes");
        lines.push(line);
    }
    lines
}

#[component]
fn EmptyToManyLines() -> Element {
    let mut step = use_signal(|| 0);
    let count = LINE_COUNTS[step()];
    let lines = lines_of(count);

    let show_next_count = move |_| {
        let current = step();
        let next = next_step_of(current, LINE_COUNTS.len());
        step.set(next);
    };

    rsx! {
        WorstCase { label: "From no line to sixteen lines",
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                onclick: show_next_count,
                "Next count"
            }
            AnimatedSize { class: "w-full max-w-xs",
                ul { class: "text-muted-foreground flex flex-col gap-1 text-[13px]",
                    for line in lines {
                        li { key: "{line}", "{line}" }
                    }
                }
            }
        }
    }
}

#[component]
fn LongUnbrokenWord() -> Element {
    let mut step = use_signal(|| 0);
    let note = NOTES[step()];

    let show_next_note = move |_| {
        let current = step();
        let next = next_step_of(current, NOTES.len());
        step.set(next);
    };

    rsx! {
        WorstCase { label: "A word too long for its box",
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                onclick: show_next_note,
                "Next note"
            }
            AnimatedSize { class: "w-full max-w-xs",
                p { class: "text-muted-foreground text-[13px] leading-relaxed", "{note}" }
            }
        }
    }
}

#[component]
fn LongLabelWidth() -> Element {
    let mut step = use_signal(|| 0);
    let action = ACTIONS[step()];

    let show_next_action = move |_| {
        let current = step();
        let next = next_step_of(current, ACTIONS.len());
        step.set(next);
    };

    rsx! {
        WorstCase { label: "A label that grows its button",
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                onclick: show_next_action,
                "Next action"
            }
            Button { variant: ButtonVariant::Outline,
                AnimatedSize { axis: SizeAxis::Width, r#as: AnimatedSizeAs::Span, "{action}" }
            }
        }
    }
}

#[component]
pub fn AnimatedSizeCases() -> Element {
    rsx! {
        WorstCasePage { title: "Animated Size, worst cases",
            EmptyToManyLines {}
            LongUnbrokenWord {}
            LongLabelWidth {}
        }
    }
}
