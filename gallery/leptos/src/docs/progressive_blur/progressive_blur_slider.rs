//! The slider of ndekoui's Progressive Blur page, as
//! `app/docs/progressive-blur/progressive-blur-slider.tsx` draws it: figures
//! blur as they reach the sides.

use leptos::prelude::*;

use crate::components::core::infinite_slider::InfiniteSlider;
use crate::components::core::progressive_blur::{ProgressiveBlur, ProgressiveBlurDirection};

const FIGURES: [u32; 9] = [1, 2, 3, 4, 5, 6, 7, 8, 9];

fn figure_of(figure: u32) -> impl IntoView {
    view! {
        <div class="text-foreground w-32 text-center text-4xl font-medium tabular-nums">
            {figure}
        </div>
    }
}

#[component]
pub fn ProgressiveBlurSlider() -> impl IntoView {
    view! {
        <div class="relative h-[350px] w-full overflow-hidden">
            <InfiniteSlider class="flex h-full w-full items-center">
                {FIGURES.map(figure_of).collect_view()}
            </InfiniteSlider>
            <ProgressiveBlur
                class="pointer-events-none absolute top-0 left-0 h-full w-[200px]"
                direction=ProgressiveBlurDirection::Left
                blur_intensity=1.0
            />
            <ProgressiveBlur
                class="pointer-events-none absolute top-0 right-0 h-full w-[200px]"
                direction=ProgressiveBlurDirection::Right
                blur_intensity=1.0
            />
        </div>
    }
}
