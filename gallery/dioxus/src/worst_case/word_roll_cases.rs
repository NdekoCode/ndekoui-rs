//! Word Roll with worst-case labels: from nothing to a long sentence, a word
//! with no space to break at, a script other than Latin, and a list of
//! labels whose widest sets the width.

use dioxus::prelude::*;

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
fn LabelsFromEmpty() -> Element {
    let mut step = use_signal(|| 0);
    let shown_step = step();
    let label = LABELS[shown_step];
    let value = value_of(shown_step);

    let show_next_label = move |_| {
        let current = step();
        let next = next_step_of(current, LABELS.len());
        step.set(next);
    };

    rsx! {
        WorstCase { label: "Empty, long, short, unbroken and non-Latin labels",
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                onclick: show_next_label,
                "Next label"
            }
            span { "aria-live": "polite", class: "text-[13px] font-medium",
                WordRoll { text: label, value }
            }
        }
    }
}

#[component]
fn WidestLabel() -> Element {
    let mut step = use_signal(|| 0);
    let shown_step = step();
    let route = ROUTES[shown_step];
    let value = value_of(shown_step);
    let labels = route_labels();

    let show_next_route = move |_| {
        let current = step();
        let next = next_step_of(current, ROUTES.len());
        step.set(next);
    };

    rsx! {
        WorstCase { label: "The widest label sets the width",
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                onclick: show_next_route,
                "Next route"
            }
            span {
                "aria-live": "polite",
                class: "bg-muted rounded-md px-2 py-1 text-[13px] font-medium",
                WordRoll { text: route, labels, value }
            }
        }
    }
}

#[component]
pub fn WordRollCases() -> Element {
    rsx! {
        WorstCasePage { title: "Word Roll, worst cases",
            LabelsFromEmpty {}
            WidestLabel {}
        }
    }
}
