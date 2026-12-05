use dioxus::prelude::*;
use ndekoui_dioxus::effect::start_timeout;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::stepper::{Stepper, StepperIndicator, StepperItem, StepperSeparator};

const STEPS: [usize; 4] = [1, 2, 3, 4];

const FIRST_STEP: i32 = 1;

const SAVE_DELAY_MS: u64 = 1000;

const CONNECTOR: &str = concat!(
    "relative group-data-[state=completed]/step:bg-foreground/10 ",
    "after:bg-primary after:absolute after:inset-0 after:origin-left after:scale-x-0 after:rounded-full after:transition-[scale] after:duration-200 after:ease-out-strong rtl:after:origin-right ",
    "group-data-[state=completed]/step:after:scale-x-100 group-data-[state=completed]/step:after:duration-300",
);

/// The current step shows a spinner while the next one is saved.
#[component]
pub fn Stepper05() -> Element {
    let mut current_step = use_signal(|| 2);
    let mut is_loading = use_signal(|| false);
    let is_first_step = current_step() as i32 == FIRST_STEP;
    let is_finished = current_step() > STEPS.len();
    let cannot_go_back = is_first_step || is_loading();
    let cannot_go_forward = is_finished || is_loading();
    let current_step_value = current_step();
    let go_to_previous_step = move |_| current_step.with_mut(|current| *current -= 1);
    let finish_loading = move || {
        current_step.with_mut(|current| *current += 1);
        is_loading.set(false);
    };
    let go_to_next_step = move |_| {
        is_loading.set(true);
        start_timeout(finish_loading, SAVE_DELAY_MS);
    };
    rsx! {
        div { class: "mx-auto flex w-full max-w-xl flex-col gap-8",
            Stepper {
                value: current_step_value,
                on_value_change: move |value: usize| current_step.set(value),
                for step in STEPS.into_iter() {
                    StepperItem {
                        key: "{step}",
                        step,
                        class: "not-last:flex-1",
                        loading: is_loading(),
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
                    disabled: cannot_go_back,
                    focusable_when_disabled: true,
                    "Previous step"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    class: "w-32",
                    onclick: go_to_next_step,
                    disabled: cannot_go_forward,
                    focusable_when_disabled: true,
                    "Next step"
                }
            }
        }
    }
}
