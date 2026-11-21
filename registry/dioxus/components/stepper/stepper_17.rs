use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::stepper::{
    Stepper, StepperDescription, StepperIndicator, StepperItem, StepperOrientation,
    StepperSeparator, StepperTitle, StepperTrigger,
};

struct Step {
    step: usize,
    title: &'static str,
    description: &'static str,
}

const STEPS: [Step; 3] = [
    Step {
        step: 1,
        title: "Account",
        description: "Your name and email",
    },
    Step {
        step: 2,
        title: "Workspace",
        description: "Name and web address",
    },
    Step {
        step: 3,
        title: "Invite team",
        description: "Add a few teammates",
    },
];

const SEPARATOR: &str = "absolute inset-y-0 top-[calc(1.5rem+0.125rem)] left-3 -order-1 m-0 -translate-x-1/2 group-data-[orientation=horizontal]/stepper:w-[calc(100%-1.5rem-0.25rem)] group-data-[orientation=horizontal]/stepper:flex-none group-data-[orientation=vertical]/stepper:h-[calc(100%-1.5rem-0.25rem)]";

const CONNECTOR: &str = concat!(
    "relative group-data-[state=completed]/step:bg-foreground/10 ",
    "after:bg-primary after:absolute after:inset-0 after:origin-top after:scale-y-0 after:rounded-full after:transition-[scale] after:duration-200 after:ease-out-strong ",
    "group-data-[state=completed]/step:after:scale-y-100 group-data-[state=completed]/step:after:duration-300",
);

/// A title and a description beside each vertical step.
#[component]
pub fn Stepper17() -> Element {
    rsx! {
        Stepper { default_value: 2, orientation: StepperOrientation::Vertical,
            for row in STEPS.iter() {
                StepperItem {
                    key: "{row.step}",
                    step: row.step,
                    class: "relative items-start not-last:flex-1",
                    StepperTrigger { class: "items-start rounded-md pb-12 last:pb-0",
                        StepperIndicator {
                        }
                        div { class: "mt-0.5 flex flex-col gap-0.5 px-2 text-left",
                            StepperTitle { "{row.title}" }
                            StepperDescription { "{row.description}" }
                        }
                    }
                    if row.step < STEPS.len() {
                        StepperSeparator { class: cn(&[CONNECTOR, SEPARATOR]) }
                    }
                }
            }
        }
    }
}
