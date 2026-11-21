use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::stepper::{
    Stepper, StepperIndicator, StepperItem, StepperSeparator, StepperTitle, StepperTrigger,
};

struct Step {
    step: usize,
    title: &'static str,
}

const STEPS: [Step; 3] = [
    Step {
        step: 1,
        title: "Account",
    },
    Step {
        step: 2,
        title: "Workspace",
    },
    Step {
        step: 3,
        title: "Invite team",
    },
];

const CONNECTOR: &str = concat!(
    "relative group-data-[state=completed]/step:bg-foreground/10 ",
    "after:bg-primary after:absolute after:inset-0 after:origin-left after:scale-x-0 after:rounded-full after:transition-[scale] after:duration-200 after:ease-out-strong rtl:after:origin-right ",
    "group-data-[state=completed]/step:after:scale-x-100 group-data-[state=completed]/step:after:duration-300",
);

/// Titles beside each step, stacked under it when space runs out.
#[component]
pub fn Stepper11() -> Element {
    rsx! {
        Stepper { default_value: 2, class: "@container",
            for row in STEPS.iter() {
                StepperItem {
                    key: "{row.step}",
                    step: row.step,
                    class: "not-last:flex-1 @max-lg:items-start",
                    StepperTrigger { class: "rounded-md @max-lg:flex-col",
                        StepperIndicator {
                        }
                        div { class: "text-center @lg:text-left",
                            StepperTitle { "{row.title}" }
                        }
                    }
                    if row.step < STEPS.len() {
                        StepperSeparator { class: cn(&[CONNECTOR, "@max-lg:mt-3.5 @lg:mx-4"]) }
                    }
                }
            }
        }
    }
}
