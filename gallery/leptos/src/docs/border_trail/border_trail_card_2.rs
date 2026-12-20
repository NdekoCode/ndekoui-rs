//! The build card of ndekoui's Border Trail page, as
//! `app/docs/border-trail/border-trail-card-2.tsx` draws it: three laps of
//! the light once the checks run.

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::motion::CubicBezier;

use crate::components::core::border_trail::{BorderTrail, BorderTrailTransition};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

/// The trail goes once it has faded out.
const FADE_MS: u64 = 300;

const CHECK_LAPS: BorderTrailTransition = BorderTrailTransition {
    duration: 4.0,
    ease: CubicBezier::new(0.0, 0.5, 0.8, 0.5),
    repeat: Some(2),
};

const TRAIL_CLASS: &str =
    "from-success/20 via-success to-success/20 bg-linear-to-l transition-opacity duration-300";

fn opacity_class_of(is_loading: bool) -> &'static str {
    if is_loading {
        return "opacity-100";
    }
    "opacity-0"
}

#[component]
pub fn BorderTrailCard2() -> impl IntoView {
    let is_loading = RwSignal::new(false);
    let is_visible = RwSignal::new(true);

    let finish = move |()| {
        is_loading.set(false);
        start_timeout(
            move || {
                let _ = is_visible.try_set(false);
            },
            FADE_MS,
        );
    };

    let load = move |_| {
        is_loading.set(true);
        is_visible.set(true);
    };

    let trail_class = Signal::derive(move || {
        let opacity_class = opacity_class_of(is_loading.get());
        cn(&[TRAIL_CLASS, opacity_class])
    });

    view! {
        <div class="bg-card hairline-ring ring-border relative h-[200px] w-[300px] rounded-xl px-4 py-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
            <Show when=move || is_visible.get()>
                <BorderTrail
                    class=trail_class
                    size=120.0
                    transition=CHECK_LAPS
                    on_animation_complete=Callback::new(finish)
                />
            </Show>
            <div class="flex h-full flex-col justify-between">
                <div class="flex flex-col">
                    <span class="text-foreground text-sm font-medium">"Preview build"</span>
                    <span class="text-muted-foreground text-xs">
                        "Branch feat/onboarding-checklist"
                    </span>
                </div>
                <div class="flex justify-end">
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        on_click=Callback::new(load)
                    >
                        "Run checks"
                    </Button>
                </div>
            </div>
        </div>
    }
}
