//! The status label of ndekoui's Word Roll page, as
//! `app/docs/word-roll/word-roll-status.tsx` draws it: the step of an order,
//! moved back and forth with two buttons.

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ChevronLeftIcon, ChevronRightIcon};

use crate::components::core::word_roll::WordRoll;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

/// One step of an order, with the colour of its dot.
struct OrderStep {
    label: &'static str,
    tone: &'static str,
}

const STEPS: [OrderStep; 5] = [
    OrderStep {
        label: "Order placed",
        tone: "bg-foreground/30",
    },
    OrderStep {
        label: "Order packed",
        tone: "bg-foreground/30",
    },
    OrderStep {
        label: "Order shipped",
        tone: "bg-info",
    },
    OrderStep {
        label: "Out for delivery",
        tone: "bg-info",
    },
    OrderStep {
        label: "Delivered",
        tone: "bg-success",
    },
];

const LAST_STEP: usize = STEPS.len() - 1;

/// The step the example opens on.
const OPENING_STEP: usize = 1;

const DOT: &str = "size-1.5 shrink-0 rounded-full transition-colors duration-200";

fn previous_step_of(step: usize) -> usize {
    step.saturating_sub(1)
}

fn next_step_of(step: usize) -> usize {
    let next = step + 1;
    next.min(LAST_STEP)
}

fn label_of(step: usize) -> String {
    let current = &STEPS[step];
    current.label.to_string()
}

fn dot_class_of(step: usize) -> String {
    let current = &STEPS[step];
    cn(&[DOT, current.tone])
}

/// The value the roll follows, so its words roll down when the order goes
/// back a step.
fn value_of(step: usize) -> f64 {
    step as f64
}

#[component]
pub fn WordRollStatus() -> impl IntoView {
    let step = RwSignal::new(OPENING_STEP);
    let label = Signal::derive(move || label_of(step.get()));
    let value = Signal::derive(move || value_of(step.get()));
    let dot_class = move || dot_class_of(step.get());
    let is_first_step = move || step.get() == 0;
    let is_last_step = move || step.get() == LAST_STEP;

    let go_back = move |_| {
        let previous = previous_step_of(step.get_untracked());
        step.set(previous);
    };

    let go_forward = move |_| {
        let next = next_step_of(step.get_untracked());
        step.set(next);
    };

    view! {
        <div class="bg-card hairline-ring ring-border flex w-full max-w-xs items-center justify-between gap-3 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
            <div class="flex min-w-0 flex-col gap-1">
                <span class="text-muted-foreground text-xs">"Walnut desk lamp"</span>
                <span aria-live="polite" class="flex items-center gap-2 text-[13px] font-medium">
                    <span aria-hidden="true" class=dot_class></span>
                    <WordRoll text=label value=value />
                </span>
            </div>
            <div class="flex items-center gap-1">
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::IconSm
                    disabled=is_first_step
                    focusable_when_disabled=true
                    on_click=go_back
                    attr:aria-label="Previous step"
                >
                    <ChevronLeftIcon />
                </Button>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::IconSm
                    disabled=is_last_step
                    focusable_when_disabled=true
                    on_click=go_forward
                    attr:aria-label="Next step"
                >
                    <ChevronRightIcon />
                </Button>
            </div>
        </div>
    }
}
