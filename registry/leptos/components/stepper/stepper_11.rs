use leptos::prelude::*;
use ndekoui_leptos::cn;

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

fn row_of(row: &Step) -> impl IntoView + use<> {
    let step = row.step;
    let title = row.title;
    let shows_stepper_separator = step < STEPS.len();
    let stepper_separator = move || {
        shows_stepper_separator.then(|| {
            let class = cn(&[CONNECTOR, "@max-lg:mt-3.5 @lg:mx-4"]);
            view! { <StepperSeparator class=class /> }
        })
    };
    view! {
        <StepperItem step=step class="not-last:flex-1 @max-lg:items-start">
            <StepperTrigger class="rounded-md @max-lg:flex-col">
                <StepperIndicator />
                <div class="text-center @lg:text-left">
                    <StepperTitle>{title}</StepperTitle>
                </div>
            </StepperTrigger>
            {stepper_separator}
        </StepperItem>
    }
}

/// Titles beside each step, stacked under it when space runs out.
#[component]
pub fn Stepper11() -> impl IntoView {
    let steps = move || {
        let steps = STEPS.iter().map(row_of);
        steps.collect_view()
    };
    view! { <Stepper default_value=2 class="@container">{steps}</Stepper> }
}
