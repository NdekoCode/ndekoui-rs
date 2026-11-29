use dioxus::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::stepper::{
    Stepper, StepperIndicator, StepperItem, StepperOrientation, StepperSeparator,
};

const STEPS: [usize; 4] = [1, 2, 3, 4];

const FIRST_STEP: i32 = 1;

const CONNECTOR: &str = concat!(
    "relative group-data-[state=completed]/step:bg-foreground/10 ",
    "after:bg-primary after:absolute after:inset-0 after:origin-top after:scale-y-0 after:rounded-full after:transition-[scale] after:duration-200 after:ease-out-strong ",
    "group-data-[state=completed]/step:after:scale-y-100 group-data-[state=completed]/step:after:duration-300",
);

/// A vertical stepper moved with previous and next buttons.
#[component]
pub fn Stepper15() -> Element {
    let mut current_step = use_signal(|| usize::try_from(FIRST_STEP).unwrap_or_default());
    let is_first_step = current_step() as i32 == FIRST_STEP;
    let is_finished = current_step() > STEPS.len();
    let current_step_value = current_step();
    let go_to_previous_step = move |_| current_step.with_mut(|current| *current -= 1);
    let go_to_next_step = move |_| current_step.with_mut(|current| *current += 1);
    rsx! {
        div { class: "flex flex-col items-center gap-8",
            Stepper {
                value: current_step_value,
                on_value_change: move |value: usize| current_step.set(value),
                orientation: StepperOrientation::Vertical,
                for step in STEPS.into_iter() {
                    StepperItem { key: "{step}", step, class: "not-last:flex-1",
                        StepperIndicator {
                        }
                        if step < STEPS.len() {
                            StepperSeparator { class: CONNECTOR }
                        }
                    }
                }
            }
            div { class: "flex justify-center gap-3",
                Button {
                    variant: ButtonVariant::Outline,
                    class: "w-32",
                    onclick: go_to_previous_step,
                    disabled: is_first_step,
                    focusable_when_disabled: true,
                    "Previous step"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    class: "w-32",
                    onclick: go_to_next_step,
                    disabled: is_finished,
                    focusable_when_disabled: true,
                    "Next step"
                }
            }
        }
    }
}
