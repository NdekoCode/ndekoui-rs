use leptos::prelude::*;

use crate::components::ui::stepper::{
    Stepper, StepperIndicator, StepperItem, StepperOrientation, StepperSeparator, StepperTrigger,
};

const STEPS: [usize; 4] = [1, 2, 3, 4];

const CONNECTOR: &str = concat!(
    "relative group-data-[state=completed]/step:bg-foreground/10 ",
    "after:bg-primary after:absolute after:inset-0 after:origin-top after:scale-y-0 after:rounded-full after:transition-[scale] after:duration-200 after:ease-out-strong ",
    "group-data-[state=completed]/step:after:scale-y-100 group-data-[state=completed]/step:after:duration-300",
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
                <StepperIndicator />
            </StepperTrigger>
            {stepper_separator}
        </StepperItem>
    }
}

/// Numbered steps stacked down a vertical line.
#[component]
pub fn Stepper14() -> impl IntoView {
    let steps = move || {
        let steps = STEPS.into_iter().map(step_of);
        steps.collect_view()
    };
    view! { <Stepper default_value=2 orientation=StepperOrientation::Vertical>{steps}</Stepper> }
}
