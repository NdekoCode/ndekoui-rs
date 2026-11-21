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

const CONNECTOR: &str = concat!(
    "relative group-data-[state=completed]/step:bg-foreground/10 ",
    "after:bg-primary after:absolute after:inset-0 after:origin-left after:scale-x-0 after:rounded-full after:transition-[scale] after:duration-200 after:ease-out-strong rtl:after:origin-right ",
    "group-data-[state=completed]/step:after:scale-x-100 group-data-[state=completed]/step:after:duration-300",
);

/// The title and description sit before each step.
#[component]
pub fn Stepper13() -> Element {
    rsx! {
        Stepper { default_value: 2, class: "@container",
            for row in STEPS.iter() {
                StepperItem {
                    key: "{row.step}",
                    step: row.step,
                    class: "not-last:flex-1 @max-xl:items-start",
                    StepperTrigger { class: "gap-4 rounded-md @max-xl:flex-col",
                        StepperIndicator {
                        }
                        div { class: "text-center @xl:-order-1 @xl:text-left",
                            StepperTitle { "{row.title}" }
                            StepperDescription { class: "@max-md:hidden", "{row.description}" }
                        }
                    }
                    if row.step < STEPS.len() {
                        StepperSeparator { class: cn(&[CONNECTOR, "@max-xl:mt-3.5 @xl:mx-4"]) }
                    }
                }
            }
        }
    }
}
