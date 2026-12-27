use leptos::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::timer_ring::TimerRing;

const RING_SECONDS: f64 = 5.0;

#[component]
pub fn TimerRingDemo() -> impl IntoView {
    let round = RwSignal::new(1_u32);
    let restart = move |_| round.update(|current| *current += 1);

    view! {
        <Button variant=ButtonVariant::Outline on_click=restart>
            "Start again"
            <For
                each=move || [round.get()]
                key=|round| *round
                children=|_| {
                    view! {
                        <TimerRing share=0.0 from=1.0 seconds=RING_SECONDS class="text-primary" />
                    }
                }
            />
        </Button>
    }
}

pub fn render() -> AnyView {
    view! { <TimerRingDemo /> }.into_any()
}
