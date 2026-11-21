//! The stepper's demo, as `app/kit/_demos/navigation-demos.tsx` draws it in
//! ndekoui.

use dioxus::prelude::*;

use crate::components::ui::stepper::{
    Stepper, StepperDescription, StepperIndicator, StepperItem, StepperSeparator, StepperTitle,
    StepperTrigger,
};

struct OnboardingStep {
    step: usize,
    title: &'static str,
    description: &'static str,
}

const ONBOARDING_STEPS: [OnboardingStep; 4] = [
    OnboardingStep {
        step: 1,
        title: "Account",
        description: "Your name and email",
    },
    OnboardingStep {
        step: 2,
        title: "Workspace",
        description: "Name and web address",
    },
    OnboardingStep {
        step: 3,
        title: "Invite team",
        description: "Add a few teammates",
    },
    OnboardingStep {
        step: 4,
        title: "First project",
        description: "Pick a template",
    },
];

const LAST_STEP: usize = ONBOARDING_STEPS.len();

fn has_next_step(step: usize) -> bool {
    step < LAST_STEP
}

/// Four onboarding steps, the second one active.
#[component]
pub fn StepperDemo() -> Element {
    rsx! {
        Stepper { default_value: 2, class: "@container w-full max-w-3xl",
            for entry in ONBOARDING_STEPS {
                StepperItem {
                    key: "{entry.step}",
                    step: entry.step,
                    class: "not-last:flex-1 @max-xl:items-start",
                    StepperTrigger { class: "rounded-md @max-xl:flex-col",
                        StepperIndicator {}
                        div { class: "text-center @xl:text-left",
                            StepperTitle { "{entry.title}" }
                            StepperDescription { class: "@max-md:hidden", "{entry.description}" }
                        }
                    }
                    if has_next_step(entry.step) {
                        StepperSeparator { class: "@max-xl:mt-3.5 @xl:mx-4" }
                    }
                }
            }
        }
    }
}

pub fn render() -> Element {
    rsx! {
        StepperDemo {}
    }
}
