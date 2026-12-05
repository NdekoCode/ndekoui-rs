use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::stepper::{Stepper, StepperIndicator, StepperItem};

const STEPS: [usize; 4] = [1, 2, 3, 4];

const FIRST_STEP: i32 = 1;

const BAR: &str = concat!(
    "bg-foreground/10 data-[state=active]:bg-foreground/10 data-[state=completed]:bg-foreground/10 w-full ",
    "after:bg-primary after:absolute after:inset-0 after:origin-left after:scale-x-0 after:rounded-[inherit] after:transition-[scale] after:duration-200 after:ease-out-strong rtl:after:origin-right ",
    "data-[state=active]:after:scale-x-100 data-[state=active]:after:duration-300 data-[state=completed]:after:scale-x-100 data-[state=completed]:after:duration-300",
);

fn item_of(item: usize) -> impl IntoView + use<> {
    let class = cn(&[BAR, "h-2 rounded-none"]);
    view! {
        <StepperItem step=item class="flex-1">
            <StepperIndicator class=class>
                <span class="sr-only">{item}</span>
            </StepperIndicator>
        </StepperItem>
    }
}

/// A segmented bar that fills, with the step count under it.
#[component]
pub fn Stepper09() -> impl IntoView {
    let step = RwSignal::new(usize::try_from(FIRST_STEP).unwrap_or_default());
    let is_first_step = move || step.get() as i32 == FIRST_STEP;
    let is_last_step = move || step.get() >= STEPS.len();
    let steps = move || {
        let steps = STEPS.into_iter().map(item_of);
        steps.collect_view()
    };
    let step_value = Signal::derive(move || step.get());
    let text = STEPS.len();
    let step_value_2 = Signal::derive(move || step.get() as f64);
    let text_2 = STEPS.len();
    let disabled = Signal::derive(is_first_step);
    let disabled_2 = Signal::derive(is_last_step);
    let move_by = move |step_count: i32| {
        let step_count_offset = isize::try_from(step_count).unwrap_or_default();
        step.update(|current| *current = current.saturating_add_signed(step_count_offset));
    };
    view! {
        <div class="mx-auto flex w-full max-w-xl flex-col gap-8 text-center">
            <div class="flex flex-col gap-3">
                <Stepper value=step_value class="overflow-hidden rounded-full">{steps}</Stepper>
                <p
                    class="text-muted-foreground text-[13px] font-medium tabular-nums"
                    aria-live="polite"
                >
                    <span class="sr-only">"Step " {move || step.get()} " of " {text}</span>
                    <span class="inline-flex items-baseline" aria-hidden="true">
                        "Step "
                        <MotionNumber value=step_value_2 />
                        " of "
                        {text_2}
                    </span>
                </p>
            </div>
            <div class="flex justify-center gap-3">
                <Button
                    variant=ButtonVariant::Outline
                    class="w-32"
                    on_click=move |_| move_by(-1)
                    disabled=disabled
                    focusable_when_disabled=true
                >
                    "Previous step"
                </Button>
                <Button
                    variant=ButtonVariant::Outline
                    class="w-32"
                    on_click=move |_| move_by(1)
                    disabled=disabled_2
                    focusable_when_disabled=true
                >
                    "Next step"
                </Button>
            </div>
        </div>
    }
}
