//! `app/docs/sliding-number/sliding-basic.tsx` of ndekoui.

use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;

use crate::components::core::sliding_number::SlidingNumber;

const LAST_VALUE: f64 = 100.0;

const STEP_MS: u64 = 10;

#[component]
pub fn SlidingNumberBasic() -> impl IntoView {
    let value = RwSignal::new(0.0);
    Effect::new(move |_| {
        let current = value.get();
        if current == LAST_VALUE {
            return;
        }
        let timer = start_timeout(move || value.set(current + 1.0), STEP_MS);
        on_cleanup(move || timer.clear());
    });

    view! {
        <div class="text-foreground leading-none" style="font-size:24px;transform:none">
            <div class="inline-flex items-center gap-1 tabular-nums">
                <SlidingNumber value=value />
                "%"
            </div>
        </div>
    }
}
