//! `app/docs/animated-number/animated-number-basic.tsx` of ndekoui.

use leptos::prelude::*;
use ndekoui_leptos::icons::StarIcon;
use ndekoui_leptos::motion::SpringOptions;

use crate::components::core::animated_number::AnimatedNumber;

const STAR_COUNT: f64 = 2082.0;

#[component]
pub fn AnimatedNumberBasic() -> impl IntoView {
    let value = RwSignal::new(0.0);
    Effect::new(move |_| {
        request_animation_frame(move || {
            value.try_set(STAR_COUNT);
        });
    });

    view! {
        <div class="text-foreground flex w-full items-center justify-center">
            <StarIcon class="text-muted-foreground mr-2 size-4" />
            <AnimatedNumber class="inline-flex items-center text-2xl font-medium" spring_options=SpringOptions::timed(2.0, 0.0) value=value />
        </div>
    }
}
