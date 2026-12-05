use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::stepper::{Stepper, StepperIndicator, StepperItem, StepperSeparator};

const STEPS: [usize; 4] = [1, 2, 3, 4];

const FIRST_STEP: i32 = 1;

const SAVE_DELAY_MS: u64 = 1000;

const CONNECTOR: &str = concat!(
    "relative group-data-[state=completed]/step:bg-foreground/10 ",
    "after:bg-primary after:absolute after:inset-0 after:origin-left after:scale-x-0 after:rounded-full after:transition-[scale] after:duration-200 after:ease-out-strong rtl:after:origin-right ",
    "group-data-[state=completed]/step:after:scale-x-100 group-data-[state=completed]/step:after:duration-300",
);

fn step_of(step: usize, is_loading: RwSignal<bool>) -> impl IntoView + use<> {
    let loading = Signal::derive(move || is_loading.get());
    let shows_stepper_separator = step < STEPS.len();
    let stepper_separator = move || {
        shows_stepper_separator.then(|| {
            view! { <StepperSeparator class=CONNECTOR /> }
        })
    };
    view! {
        <StepperItem step=step class="not-last:flex-1" loading=loading>
            <StepperIndicator />
            {stepper_separator}
        </StepperItem>
    }
}

/// The current step shows a spinner while the next one is saved.
#[component]
pub fn Stepper05() -> impl IntoView {
    let current_step = RwSignal::new(2);
    let is_loading = RwSignal::new(false);
    let is_first_step = move || current_step.get() as i32 == FIRST_STEP;
    let is_finished = move || current_step.get() > STEPS.len();
    let cannot_go_back = move || is_first_step() || is_loading.get();
    let cannot_go_forward = move || is_finished() || is_loading.get();
    let steps = {
        move || {
            let steps = STEPS.into_iter().map(|entry| step_of(entry, is_loading));
            steps.collect_view()
        }
    };
    let current_step_value = Signal::derive(move || current_step.get());
    let disabled = Signal::derive(cannot_go_back);
    let disabled_2 = Signal::derive(cannot_go_forward);
    let go_to_previous_step = move |_| current_step.update(|current| *current -= 1);
    let finish_loading = move || {
        current_step.update(|current| *current += 1);
        is_loading.set(false);
    };
    let go_to_next_step = move |_| {
        is_loading.set(true);
        start_timeout(finish_loading, SAVE_DELAY_MS);
    };
    view! {
        <div class="mx-auto flex w-full max-w-xl flex-col gap-8">
            <Stepper
                value=current_step_value
                on_value_change=move |value: usize| current_step.set(value)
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
