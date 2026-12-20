//! The checklist of ndekoui's Confetti page, as
//! `app/docs/confetti/confetti-checklist.tsx` draws it.

use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::core::confetti::{ConfettiOptions, confetti};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

const STEPS: [&str; 3] = [
    "Invite your team",
    "Connect a calendar",
    "Create a first project",
];

fn remaining_label_of(remaining: usize) -> String {
    match remaining {
        0 => "All set".to_string(),
        1 => "1 step left".to_string(),
        _ => format!("{remaining} steps left"),
    }
}

/// `done` with the step in it or out of it.
fn done_after(done: &[&'static str], step: &'static str, is_checked: bool) -> Vec<&'static str> {
    let others = done.iter().copied().filter(|item| *item != step);
    let mut next: Vec<&'static str> = others.collect();
    if is_checked {
        next.push(step);
    }
    next
}

/// Throws a burst from the list that holds the first step's checkbox.
fn celebrate(first_step_id: &str) {
    let origin = format!("ul:has([id=\"{first_step_id}\"])");
    confetti(ConfettiOptions {
        origin: Some(origin),
        particle_count: 80,
        spread: 80.0,
        ..ConfettiOptions::default()
    });
}

#[component]
pub fn ConfettiChecklist() -> Element {
    let done = use_signal(|| vec![STEPS[0]]);
    let base_id = use_id();
    let remaining = STEPS.len() - done.read().len();
    let first_step_id = format!("{base_id}-0");
    let toggle = use_callback(move |(step, is_checked): (&'static str, bool)| {
        let mut done = done;
        let next = done_after(&done.peek(), step, is_checked);
        let is_complete = next.len() == STEPS.len();
        let has_finished = is_checked && is_complete;
        done.set(next);
        if has_finished {
            celebrate(&first_step_id);
        }
    });

    rsx! {
        div { class: "bg-card hairline-ring ring-border w-full max-w-xs rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            div { class: "flex items-baseline justify-between",
                h3 { class: "text-sm font-medium", "Set up your workspace" }
                span {
                    aria_live: "polite",
                    class: "text-muted-foreground text-xs tabular-nums",
                    {remaining_label_of(remaining)}
                }
            }
            ul { class: "mt-3 flex flex-col gap-2.5",
                for (index , step) in STEPS.into_iter().enumerate() {
                    li { key: "{step}", class: "flex items-center gap-2",
                        Checkbox {
                            id: "{base_id}-{index}",
                            checked: done.read().contains(&step),
                            on_checked_change: move |checked: bool| toggle.call((step, checked)),
                        }
                        Label { r#for: "{base_id}-{index}", class: "text-[13px] font-normal", {step} }
                    }
                }
            }
        }
    }
}
