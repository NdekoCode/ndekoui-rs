//! Word Roll with worst-case labels: from nothing to a long sentence, a word
//! with no space to break at, a script other than Latin, and a list of
//! labels whose widest sets the width.

use leptos::prelude::*;

use super::{WorstCase, WorstCasePage, next_step_of};
use crate::components::core::word_roll::WordRoll;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const LABELS: [&str; 5] = [
    "",
    "Waiting at the international sorting centre in Rotterdam",
    "Delivered",
    "Tracking-reference-QX9384756102-without-a-single-space",
    "東京の配送センターに到着",
];

const ROUTES: [&str; 2] = [
    "Sent",
    "Sent to the warehouse in Lubumbashi by the night courier",
];

/// The value the roll follows, so its words roll down when the list goes
/// back to its start.
fn value_of(step: usize) -> f64 {
    step as f64
}

fn route_labels() -> Vec<String> {
    let labels = ROUTES.map(String::from);
    Vec::from(labels)
}

#[component]
fn LabelsFromEmpty() -> impl IntoView {
    let step = RwSignal::new(0);
    let label = Signal::derive(move || {
        let current = LABELS[step.get()];
        current.to_string()
    });
    let value = Signal::derive(move || value_of(step.get()));

    let show_next_label = move |_| {
        let current = step.get_untracked();
        let next = next_step_of(current, LABELS.len());
        step.set(next);
    };

    view! {
        <WorstCase label="Empty, long, short, unbroken and non-Latin labels">
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on_click=show_next_label>
                "Next label"
            </Button>
            <span aria-live="polite" class="text-[13px] font-medium">
                <WordRoll text=label value=value />
            </span>
        </WorstCase>
    }
}

#[component]
fn WidestLabel() -> impl IntoView {
    let step = RwSignal::new(0);
    let route = Signal::derive(move || {
        let current = ROUTES[step.get()];
        current.to_string()
    });
    let value = Signal::derive(move || value_of(step.get()));
    let labels = route_labels();

    let show_next_route = move |_| {
        let current = step.get_untracked();
        let next = next_step_of(current, ROUTES.len());
        step.set(next);
    };

    view! {
        <WorstCase label="The widest label sets the width">
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on_click=show_next_route>
                "Next route"
            </Button>
            <span
                aria-live="polite"
                class="bg-muted rounded-md px-2 py-1 text-[13px] font-medium"
            >
                <WordRoll text=route labels=labels value=value />
            </span>
        </WorstCase>
    }
}

#[component]
pub fn WordRollCases() -> impl IntoView {
    view! {
        <WorstCasePage title="Word Roll, worst cases">
            <LabelsFromEmpty />
            <WidestLabel />
        </WorstCasePage>
    }
}
