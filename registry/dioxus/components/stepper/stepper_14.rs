use dioxus::prelude::*;

use crate::components::ui::stepper::{
    Stepper, StepperIndicator, StepperItem, StepperOrientation, StepperSeparator, StepperTrigger,
};

const STEPS: [usize; 4] = [1, 2, 3, 4];

const CONNECTOR: &str = concat!(
    "relative group-data-[state=completed]/step:bg-foreground/10 ",
    "after:bg-primary after:absolute after:inset-0 after:origin-top after:scale-y-0 after:rounded-full after:transition-[scale] after:duration-200 after:ease-out-strong ",
    "group-data-[state=completed]/step:after:scale-y-100 group-data-[state=completed]/step:after:duration-300",
);

/// Numbered steps stacked down a vertical line.
#[component]
pub fn Stepper14() -> Element {
    rsx! {
        Stepper { default_value: 2, orientation: StepperOrientation::Vertical,
            for step in STEPS.into_iter() {
                StepperItem { key: "{step}", step, class: "not-last:flex-1",
                    StepperTrigger { StepperIndicator {
                    } }
                    if step < STEPS.len() {
                        StepperSeparator { class: CONNECTOR }
                    }
                }
            }
        }
    }
}
