use leptos::prelude::*;
use ndekoui_leptos::motion::SpringOptions;

use crate::components::core::spotlight::Spotlight;
use crate::site::logo::NdekoUiLogo;

const QUICK_SPRING: SpringOptions = SpringOptions::timed(0.01, 0.3);

#[component]
pub fn SpotlightBasic() -> impl IntoView {
    view! {
        <div class="hairline-ring ring-border bg-card relative aspect-video h-[200px] rounded-xl">
            <Spotlight
                class="bg-foreground/40 blur-2xl"
                size=64.0
                spring_options=QUICK_SPRING
            />
            <div class="bg-card absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 rounded-lg p-2">
                <NdekoUiLogo />
            </div>
        </div>
    }
}
