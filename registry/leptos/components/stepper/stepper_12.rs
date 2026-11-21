use leptos::prelude::*;
use ndekoui_leptos::cn;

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

fn row_of(row: &Step) -> impl IntoView + use<> {
    let step = row.step;
    let title = row.title;
    let description = row.description;
    let shows_stepper_separator = step < STEPS.len();
    let stepper_separator = move || {
        shows_stepper_separator.then(|| {
            let class = cn(&[CONNECTOR, "@max-xl:mt-3.5 @xl:mx-4"]);
            view! { <StepperSeparator class=class /> }
        })
    };
    view! {
        <StepperItem step=step class="not-last:flex-1 @max-xl:items-start">
            <StepperTrigger class="rounded-md @max-xl:flex-col">
                <StepperIndicator />
                <div class="text-center @xl:text-left">
                    <StepperTitle>{title}</StepperTitle>
                    <StepperDescription class="@max-md:hidden">{description}</StepperDescription>
                </div>
            </StepperTrigger>
            {stepper_separator}
        </StepperItem>
    }
}

/// A title and a description beside each step.
#[component]
pub fn Stepper12() -> impl IntoView {
    let steps = move || {
        let steps = STEPS.iter().map(row_of);
        steps.collect_view()
    };
    view! { <Stepper default_value=2 class="@container">{steps}</Stepper> }
}
