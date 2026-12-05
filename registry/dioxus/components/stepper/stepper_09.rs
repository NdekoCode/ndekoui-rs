use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::stepper::{Stepper, StepperIndicator, StepperItem};

const STEPS: [usize; 4] = [1, 2, 3, 4];

const FIRST_STEP: i32 = 1;

const BAR: &str = concat!(
    "bg-foreground/10 data-[state=active]:bg-foreground/10 data-[state=completed]:bg-foreground/10 w-full ",
    "after:bg-primary after:absolute after:inset-0 after:origin-left after:scale-x-0 after:rounded-[inherit] after:transition-[scale] after:duration-200 after:ease-out-strong rtl:after:origin-right ",
    "data-[state=active]:after:scale-x-100 data-[state=active]:after:duration-300 data-[state=completed]:after:scale-x-100 data-[state=completed]:after:duration-300",
);

/// A segmented bar that fills, with the step count under it.
#[component]
pub fn Stepper09() -> Element {
    let mut step = use_signal(|| usize::try_from(FIRST_STEP).unwrap_or_default());
    let is_first_step = step() as i32 == FIRST_STEP;
    let is_last_step = step() >= STEPS.len();
    let step_value = step();
    let text = STEPS.len();
    let step_value_2 = step() as f64;
    let text_2 = STEPS.len();
    let mut move_by = move |step_count: i32| {
        let step_count_offset = isize::try_from(step_count).unwrap_or_default();
        step.with_mut(|current| *current = current.saturating_add_signed(step_count_offset));
    };
    rsx! {
        div { class: "mx-auto flex w-full max-w-xl flex-col gap-8 text-center",
            div { class: "flex flex-col gap-3",
                Stepper { value: step_value, class: "overflow-hidden rounded-full",
                    for item in STEPS.into_iter() {
                        StepperItem { key: "{item}", step: item, class: "flex-1",
                            StepperIndicator { class: cn(&[BAR, "h-2 rounded-none"]),
                                span { class: "sr-only", "{item}" }
                            }
                        }
                    }
                }
                p {
                    class: "text-muted-foreground text-[13px] font-medium tabular-nums",
                    aria_live: "polite",
                    span { class: "sr-only",
                        "Step "
                        "{step()}"
                        " of "
                        "{text}"
                    }
                    span {
                        class: "inline-flex items-baseline",
                        aria_hidden: "true",
                        "Step "
                        MotionNumber { value: step_value_2 }
                        " of "
                        "{text_2}"
                    }
                }
            }
            div { class: "flex justify-center gap-3",
                Button {
                    variant: ButtonVariant::Outline,
                    class: "w-32",
                    onclick: move |_| move_by(-1),
                    disabled: is_first_step,
                    focusable_when_disabled: true,
                    "Previous step"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    class: "w-32",
                    onclick: move |_| move_by(1),
                    disabled: is_last_step,
                    focusable_when_disabled: true,
                    "Next step"
                }
            }
        }
    }
}
