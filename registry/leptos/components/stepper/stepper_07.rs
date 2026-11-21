use leptos::prelude::*;
use ndekoui_leptos::cn;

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

fn row_of(row: &Step) -> impl IntoView + use<> {
    let step = row.step;
    let title = row.title;
    let class = cn(&[BAR, "h-1"]);
    view! {
        <StepperItem step=step class="flex-1">
            <StepperTrigger class="w-full flex-col items-start gap-2 rounded-md">
                <StepperIndicator class=class>
                    <span class="sr-only">{step}</span>
                </StepperIndicator>
                <StepperTitle>{title}</StepperTitle>
            </StepperTrigger>
        </StepperItem>
    }
}

/// Bars with a title under each, clickable to jump to a step.
#[component]
pub fn Stepper07() -> impl IntoView {
    let steps = move || {
        let steps = STEPS.iter().map(row_of);
        steps.collect_view()
    };
    view! { <Stepper default_value=2 class="max-w-xl items-start gap-4">{steps}</Stepper> }
}
