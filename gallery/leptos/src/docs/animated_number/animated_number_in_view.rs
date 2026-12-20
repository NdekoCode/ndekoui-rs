//! `app/docs/animated-number/animated-number-in-view.tsx` of ndekoui.

use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::motion::SpringOptions;
use ndekoui_leptos::visibility::use_seen;

use crate::components::core::animated_number::AnimatedNumber;

const TARGET_VALUE: f64 = 10_000.0;

fn value_of(is_seen: bool) -> f64 {
    if is_seen {
        return TARGET_VALUE;
    }
    0.0
}

#[component]
pub fn AnimatedNumberInView() -> impl IntoView {
    let node = NodeRef::<Div>::new();
    let is_seen = use_seen(node);
    let value = Signal::derive(move || value_of(is_seen.get()));

    view! {
        <div class="flex w-full items-center justify-center" node_ref=node>
            <AnimatedNumber class="text-foreground inline-flex items-center text-2xl font-medium" spring_options=SpringOptions::timed(10.0, 0.0) value=value />
        </div>
    }
}
