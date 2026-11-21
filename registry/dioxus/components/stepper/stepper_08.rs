use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ChevronLeftIcon, ChevronRightIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::stepper::{Stepper, StepperIndicator, StepperItem};

const STEPS: [usize; 4] = [1, 2, 3, 4];

const FIRST_STEP: i32 = 1;

const BAR: &str = concat!(
    "bg-foreground/10 data-[state=active]:bg-foreground/10 data-[state=completed]:bg-foreground/10 w-full ",
    "after:bg-primary after:absolute after:inset-0 after:origin-left after:scale-x-0 after:rounded-[inherit] after:transition-[scale] after:duration-200 after:ease-out-strong rtl:after:origin-right ",
    "data-[state=active]:after:scale-x-100 data-[state=active]:after:duration-300 data-[state=completed]:after:scale-x-100 data-[state=completed]:after:duration-300",
);

/// Progress bars between two arrow buttons.
#[component]
pub fn Stepper08() -> Element {
    let mut current_step = use_signal(|| 2);
    let is_first_step = current_step() as i32 == FIRST_STEP;
    let is_last_step = current_step() == STEPS.len();
    let current_step_value = current_step();
    let go_to_previous_step = move |_| current_step.with_mut(|current| *current -= 1);
    let go_to_next_step = move |_| current_step.with_mut(|current| *current += 1);
    rsx! {
        div { class: "mx-auto flex w-full max-w-xl items-center gap-2",
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Icon,
                onclick: go_to_previous_step,
                disabled: is_first_step,
                focusable_when_disabled: true,
                aria_label: "Previous step",
                ChevronLeftIcon {
                }
            }
            Stepper {
                value: current_step_value,
                on_value_change: move |value: usize| current_step.set(value),
                class: "gap-1",
                for step in STEPS.into_iter() {
                    StepperItem { key: "{step}", step, class: "flex-1",
                        StepperIndicator { class: cn(&[BAR, "h-1"]),
                            span { class: "sr-only", "{step}" }
                        }
                    }
                }
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Icon,
                onclick: go_to_next_step,
                disabled: is_last_step,
                focusable_when_disabled: true,
                aria_label: "Next step",
                ChevronRightIcon {
                }
            }
        }
    }
}
