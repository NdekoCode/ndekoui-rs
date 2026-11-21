use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::stepper::{
    Stepper, StepperDescription, StepperIndicator, StepperItem, StepperSeparator, StepperTitle,
    StepperTrigger,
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

const SEPARATOR: &str = "absolute inset-x-0 top-3 left-[calc(50%+0.75rem+0.125rem)] -order-1 m-0 -translate-y-1/2 group-data-[orientation=horizontal]/stepper:w-[calc(100%-1.5rem-0.25rem)] group-data-[orientation=horizontal]/stepper:flex-none";

const CONNECTOR: &str = concat!(
    "relative group-data-[state=completed]/step:bg-foreground/10 ",
    "after:bg-primary after:absolute after:inset-0 after:origin-left after:scale-x-0 after:rounded-full after:transition-[scale] after:duration-200 after:ease-out-strong rtl:after:origin-right ",
    "group-data-[state=completed]/step:after:scale-x-100 group-data-[state=completed]/step:after:duration-300",
);

/// A title and a description centred under each step.
#[component]
pub fn Stepper10() -> Element {
    rsx! {
        Stepper { default_value: 2,
            for row in STEPS.iter() {
                StepperItem {
                    key: "{row.step}",
                    step: row.step,
                    class: "relative flex-1 flex-col!",
                    StepperTrigger { class: "flex-col gap-3 rounded-md text-center",
                        StepperIndicator {
                        }
                        div { class: "flex flex-col gap-0.5 px-2",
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
