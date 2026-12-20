//! The segmented control of ndekoui's Animated Background page, as
//! `app/docs/animated-background/segmented-control.tsx` draws it.

use leptos::prelude::*;
use ndekoui_leptos::motion::{CubicBezier, Transition};

use crate::components::core::animated_background::{
    AnimatedBackground, AnimatedBackgroundItem, AnimatedBackgroundItemAs,
};

const EASE_IN_OUT_STRONG: CubicBezier = CubicBezier::new(0.77, 0.0, 0.175, 1.0);

const TRAVEL: Transition = Transition::tween(0.2, EASE_IN_OUT_STRONG);

const VIEWS: [&str; 4] = ["Day", "Week", "Month", "Year"];

#[component]
pub fn SegmentedControl() -> impl IntoView {
    let views = || {
        VIEWS
            .iter()
            .map(|label| {
                let name = format!("{label} view");
                view! {
                    <AnimatedBackgroundItem
                        id=*label
                        r#as=AnimatedBackgroundItemAs::Button
                        attr:r#type="button"
                        attr:aria-label=name
                        class="text-foreground inline-flex h-7 w-20 items-center justify-center text-center text-[13px] font-medium transition-transform active:scale-[0.98]"
                    >
                        {*label}
                    </AnimatedBackgroundItem>
                }
            })
            .collect_view()
    };
    view! {
        <div class="bg-foreground/[0.05] rounded-lg p-0.5">
            <AnimatedBackground
                default_value="Day"
                class="bg-card hairline-ring ring-foreground/10 dark:bg-foreground/[0.09] dark:ring-foreground/15 rounded-md shadow-[0_1px_2px_rgb(0_0_0/0.08)]"
                transition=TRAVEL
            >
                {views()}
            </AnimatedBackground>
        </div>
    }
}
