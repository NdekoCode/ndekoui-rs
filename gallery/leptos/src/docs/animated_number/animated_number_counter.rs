//! `app/docs/animated-number/animated-number-counter.tsx` of ndekoui.

use leptos::prelude::*;
use ndekoui_leptos::icons::{MinusIcon, PlusIcon};
use ndekoui_leptos::motion::SpringOptions;

use crate::components::core::animated_number::AnimatedNumber;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const STEP: f64 = 100.0;

#[component]
pub fn AnimatedNumberCounter() -> impl IntoView {
    let value = RwSignal::new(1000.0);

    view! {
        <div class="text-foreground flex w-full items-center justify-center space-x-3">
            <Button variant=ButtonVariant::Outline size=ButtonSize::IconSm attr:aria-label="Decrease by 100" on_click=move |_| value.update(|value| *value -= STEP)>
                <MinusIcon />
            </Button>
            <AnimatedNumber class="inline-flex min-w-[5ch] items-center justify-center text-2xl font-medium" spring_options=SpringOptions::timed(1.0, 0.0) value=value />
            <Button variant=ButtonVariant::Outline size=ButtonSize::IconSm attr:aria-label="Increase by 100" on_click=move |_| value.update(|value| *value += STEP)>
                <PlusIcon />
            </Button>
        </div>
    }
}
