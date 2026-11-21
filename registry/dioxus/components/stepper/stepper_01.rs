use dioxus::prelude::*;

use crate::components::ui::stepper::{
    Stepper, StepperIndicator, StepperItem, StepperSeparator, StepperTrigger,
};

const STEPS: [usize; 4] = [1, 2, 3, 4];

const CONNECTOR: &str = concat!(
    "relative group-data-[state=completed]/step:bg-foreground/10 ",
    "after:bg-primary after:absolute after:inset-0 after:origin-left after:scale-x-0 after:rounded-full after:transition-[scale] after:duration-200 after:ease-out-strong rtl:after:origin-right ",
    "group-data-[state=completed]/step:after:scale-x-100 group-data-[state=completed]/step:after:duration-300",
);

/// Four numbered steps joined by a line that fills as you move on.
#[component]
pub fn Stepper01() -> Element {
    rsx! {
        Stepper { default_value: 2, class: "max-w-xl",
            for step in STEPS.into_iter() {
                StepperItem { key: "{step}", step, class: "not-last:flex-1",
                    StepperTrigger {
                        StepperIndicator { "{step}" }
                    }
                    if step < STEPS.len() {
                        StepperSeparator { class: CONNECTOR }
                    }
                }
            }
        }
    }
}
