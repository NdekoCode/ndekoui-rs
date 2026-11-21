use leptos::prelude::*;

use crate::components::ui::stepper::{
    Stepper, StepperIndicator, StepperItem, StepperSeparator, StepperTrigger,
};

const STEPS: [usize; 4] = [1, 2, 3, 4];

const CONNECTOR: &str = concat!(
    "relative group-data-[state=completed]/step:bg-foreground/10 ",
    "after:bg-primary after:absolute after:inset-0 after:origin-left after:scale-x-0 after:rounded-full after:transition-[scale] after:duration-200 after:ease-out-strong rtl:after:origin-right ",
    "group-data-[state=completed]/step:after:scale-x-100 group-data-[state=completed]/step:after:duration-300",
);

fn step_of(step: usize) -> impl IntoView + use<> {
    let shows_stepper_separator = step < STEPS.len();
    let stepper_separator = move || {
        shows_stepper_separator.then(|| {
            view! { <StepperSeparator class=CONNECTOR /> }
        })
    };
    view! {
        <StepperItem step=step class="not-last:flex-1">
            <StepperTrigger>
                <StepperIndicator>{step}</StepperIndicator>
            </StepperTrigger>
            {stepper_separator}
        </StepperItem>
    }
}

/// Four numbered steps joined by a line that fills as you move on.
#[component]
pub fn Stepper01() -> impl IntoView {
    let steps = move || {
        let steps = STEPS.into_iter().map(step_of);
        steps.collect_view()
    };
    view! { <Stepper default_value=2 class="max-w-xl">{steps}</Stepper> }
}
