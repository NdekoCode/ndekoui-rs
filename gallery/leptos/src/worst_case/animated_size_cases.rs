//! Animated Size with worst-case content: from nothing to many lines, a word
//! too long for its box, and a label that grows its button past the screen.

use leptos::prelude::*;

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
fn EmptyToManyLines() -> impl IntoView {
    let step = RwSignal::new(0);
    let lines = move || {
        let count = LINE_COUNTS[step.get()];
        lines_of(count)
    };

    let show_next_count = move |_| {
        let current = step.get_untracked();
        let next = next_step_of(current, LINE_COUNTS.len());
        step.set(next);
    };

    view! {
        <WorstCase label="From no line to sixteen lines">
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on_click=show_next_count>
                "Next count"
            </Button>
            <AnimatedSize class="w-full max-w-xs">
                <ul class="text-muted-foreground flex flex-col gap-1 text-[13px]">
                    <For each=lines key=|line| line.clone() let:line>
                        <li>{line}</li>
                    </For>
                </ul>
            </AnimatedSize>
        </WorstCase>
    }
}

#[component]
fn LongUnbrokenWord() -> impl IntoView {
    let step = RwSignal::new(0);
    let note = move || NOTES[step.get()];

    let show_next_note = move |_| {
        let current = step.get_untracked();
        let next = next_step_of(current, NOTES.len());
        step.set(next);
    };

    view! {
        <WorstCase label="A word too long for its box">
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on_click=show_next_note>
                "Next note"
            </Button>
            <AnimatedSize class="w-full max-w-xs">
                <p class="text-muted-foreground text-[13px] leading-relaxed">{note}</p>
            </AnimatedSize>
        </WorstCase>
    }
}

#[component]
fn LongLabelWidth() -> impl IntoView {
    let step = RwSignal::new(0);
    let action = move || ACTIONS[step.get()];

    let show_next_action = move |_| {
        let current = step.get_untracked();
        let next = next_step_of(current, ACTIONS.len());
        step.set(next);
    };

    view! {
        <WorstCase label="A label that grows its button">
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on_click=show_next_action>
                "Next action"
            </Button>
            <Button variant=ButtonVariant::Outline>
                <AnimatedSize axis=SizeAxis::Width r#as=AnimatedSizeAs::Span>
                    {action}
                </AnimatedSize>
            </Button>
        </WorstCase>
    }
}

#[component]
pub fn AnimatedSizeCases() -> impl IntoView {
    view! {
        <WorstCasePage title="Animated Size, worst cases">
            <EmptyToManyLines />
            <LongUnbrokenWord />
            <LongLabelWidth />
        </WorstCasePage>
    }
}
