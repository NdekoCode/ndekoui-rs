use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::stepper::{
    Stepper, StepperIndicator, StepperItem, StepperTitle, StepperTrigger,
};

struct Step {
    step: usize,
    title: &'static str,
}

const STEPS: [Step; 4] = [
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
    Step {
        step: 4,
        title: "Choose plan",
    },
];

const BAR: &str = concat!(
    "bg-foreground/10 data-[state=active]:bg-foreground/10 data-[state=completed]:bg-foreground/10 w-full ",
    "after:bg-primary after:absolute after:inset-0 after:origin-left after:scale-x-0 after:rounded-[inherit] after:transition-[scale] after:duration-200 after:ease-out-strong rtl:after:origin-right ",
    "data-[state=active]:after:scale-x-100 data-[state=active]:after:duration-300 data-[state=completed]:after:scale-x-100 data-[state=completed]:after:duration-300",
);

/// Bars with a title under each, clickable to jump to a step.
#[component]
pub fn Stepper07() -> Element {
    rsx! {
        Stepper { default_value: 2, class: "max-w-xl items-start gap-4",
            for row in STEPS.iter() {
                StepperItem { key: "{row.step}", step: row.step, class: "flex-1",
                    StepperTrigger { class: "w-full flex-col items-start gap-2 rounded-md",
                        StepperIndicator { class: cn(&[BAR, "h-1"]),
                            span { class: "sr-only", "{row.step}" }
                        }
                        StepperTitle { "{row.title}" }
                    }
                }
            }
        }
    }
}
