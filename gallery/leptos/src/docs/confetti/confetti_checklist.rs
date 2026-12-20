//! The checklist of ndekoui's Confetti page, as
//! `app/docs/confetti/confetti-checklist.tsx` draws it.

use leptos::html::Ul;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use ndekoui_leptos::use_id;
use web_sys::Element;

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

fn celebrate(list: NodeRef<Ul>) {
    let element = list.get_untracked();
    let origin = element.map(|list| list.unchecked_into::<Element>());
    confetti(ConfettiOptions {
        origin,
        particle_count: 80,
        spread: 80.0,
        ..ConfettiOptions::default()
    });
}

#[component]
pub fn ConfettiChecklist() -> impl IntoView {
    let done = RwSignal::new(vec![STEPS[0]]);
    let list = NodeRef::<Ul>::new();
    let base_id = use_id();
    let remaining = move || STEPS.len() - done.with(Vec::len);
    let toggle = move |step: &'static str, is_checked: bool| {
        let next = done.with_untracked(|done| done_after(done, step, is_checked));
        let is_complete = next.len() == STEPS.len();
        let has_finished = is_checked && is_complete;
        done.set(next);
        if has_finished {
            celebrate(list);
        }
    };
    let rows = STEPS.iter().enumerate().map(|(index, step)| {
        let step: &'static str = step;
        let id = format!("{base_id}-{index}");
        let is_checked = Signal::derive(move || done.with(|done| done.contains(&step)));
        view! {
            <li class="flex items-center gap-2">
                <Checkbox
                    id=id.clone()
                    checked=is_checked
                    on_checked_change=move |checked: bool| toggle(step, checked)
                />
                <Label attr:r#for=id class="text-[13px] font-normal">
                    {step}
                </Label>
            </li>
        }
    });

    view! {
        <div class="bg-card hairline-ring ring-border w-full max-w-xs rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
            <div class="flex items-baseline justify-between">
                <h3 class="text-sm font-medium">"Set up your workspace"</h3>
                <span aria-live="polite" class="text-muted-foreground text-xs tabular-nums">
                    {move || remaining_label_of(remaining())}
                </span>
            </div>
            <ul node_ref=list class="mt-3 flex flex-col gap-2.5">
                {rows.collect_view()}
            </ul>
        </div>
    }
}
