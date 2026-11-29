use leptos::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::stepper::{
    Stepper, StepperIndicator, StepperItem, StepperOrientation, StepperSeparator,
};

const STEPS: [usize; 4] = [1, 2, 3, 4];

const FIRST_STEP: i32 = 1;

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
            <StepperIndicator />
            {stepper_separator}
        </StepperItem>
    }
}

/// A vertical stepper moved with previous and next buttons.
#[component]
pub fn Stepper15() -> impl IntoView {
    let current_step = RwSignal::new(usize::try_from(FIRST_STEP).unwrap_or_default());
    let is_first_step = move || current_step.get() as i32 == FIRST_STEP;
    let is_finished = move || current_step.get() > STEPS.len();
    let steps = move || {
        let steps = STEPS.into_iter().map(step_of);
        steps.collect_view()
    };
    let current_step_value = Signal::derive(move || current_step.get());
    let disabled = Signal::derive(is_first_step);
    let disabled_2 = Signal::derive(is_finished);
    let go_to_previous_step = move |_| current_step.update(|current| *current -= 1);
    let go_to_next_step = move |_| current_step.update(|current| *current += 1);
    view! {
        <div class="flex flex-col items-center gap-8">
            <Stepper
                value=current_step_value
                on_value_change=move |value: usize| current_step.set(value)
                orientation=StepperOrientation::Vertical
            >
                {steps}
            </Stepper>
            <div class="flex justify-center gap-3">
                <Button
                    variant=ButtonVariant::Outline
                    class="w-32"
                    on_click=go_to_previous_step
                    disabled=disabled
                    focusable_when_disabled=true
                >
                    "Previous step"
                </Button>
                <Button
                    variant=ButtonVariant::Outline
                    class="w-32"
                    on_click=go_to_next_step
                    disabled=disabled_2
                    focusable_when_disabled=true
                >
                    "Next step"
                </Button>
            </div>
        </div>
    }
}
