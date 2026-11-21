use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ChevronLeftIcon, ChevronRightIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::stepper::{Stepper, StepperIndicator, StepperItem};

const STEPS: [usize; 4] = [1, 2, 3, 4];

const FIRST_STEP: i32 = 1;

const BAR: &str = concat!(
    "bg-foreground/10 data-[state=active]:bg-foreground/10 data-[state=completed]:bg-foreground/10 w-full ",
    "after:bg-primary after:absolute after:inset-0 after:origin-left after:scale-x-0 after:rounded-[inherit] after:transition-[scale] after:duration-200 after:ease-out-strong rtl:after:origin-right ",
    "data-[state=active]:after:scale-x-100 data-[state=active]:after:duration-300 data-[state=completed]:after:scale-x-100 data-[state=completed]:after:duration-300",
);

fn step_of(step: usize) -> impl IntoView + use<> {
    let class = cn(&[BAR, "h-1"]);
    view! {
        <StepperItem step=step class="flex-1">
            <StepperIndicator class=class>
                <span class="sr-only">{step}</span>
            </StepperIndicator>
        </StepperItem>
    }
}

/// Progress bars between two arrow buttons.
#[component]
pub fn Stepper08() -> impl IntoView {
    let current_step = RwSignal::new(2);
    let is_first_step = move || current_step.get() as i32 == FIRST_STEP;
    let is_last_step = move || current_step.get() == STEPS.len();
    let steps = move || {
        let steps = STEPS.into_iter().map(step_of);
        steps.collect_view()
    };
    let disabled = Signal::derive(is_first_step);
    let current_step_value = Signal::derive(move || current_step.get());
    let disabled_2 = Signal::derive(is_last_step);
    let go_to_previous_step = move |_| current_step.update(|current| *current -= 1);
    let go_to_next_step = move |_| current_step.update(|current| *current += 1);
    view! {
        <div class="mx-auto flex w-full max-w-xl items-center gap-2">
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Icon
                on_click=go_to_previous_step
                disabled=disabled
                focusable_when_disabled=true
                attr:aria-label="Previous step"
            >
                <ChevronLeftIcon />
            </Button>
            <Stepper
                value=current_step_value
                on_value_change=move |value: usize| current_step.set(value)
                class="gap-1"
            >
                {steps}
            </Stepper>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Icon
                on_click=go_to_next_step
                disabled=disabled_2
                focusable_when_disabled=true
                attr:aria-label="Next step"
            >
                <ChevronRightIcon />
            </Button>
        </div>
    }
}
