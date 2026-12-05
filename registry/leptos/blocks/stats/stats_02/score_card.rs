use leptos::prelude::*;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::wash::{Wash, WashShape};

use super::data::SCORE;
use super::score_ring::ScoreRing;

const MAX_SCORE: i32 = 100;

fn shown_of(is_rolled: bool) -> i32 {
    if is_rolled {
        return SCORE.value;
    }
    0
}

#[component]
pub fn ScoreCard(is_rolled: Signal<bool>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let score = move || shown_of(is_rolled.get());
    let aria_label = format!("{}: {} out of {}", SCORE.title, SCORE.value, MAX_SCORE);
    let score_2 = Signal::derive(score);
    let should_reduce_motion_2 = Signal::derive(move || should_reduce_motion.get());
    let score_value = Signal::derive(move || f64::from(score()));
    view! {
        <article
            aria-label=aria_label
            class="surface-brand relative isolate mx-auto flex w-full max-w-72 -rotate-3 flex-col gap-5 rounded-2xl p-5 @4xl:mx-0"
        >
            <Wash shape=WashShape::Top />
            <header class="flex items-baseline justify-between gap-3">
                <h3 class="text-sm font-medium">{SCORE.title}</h3>
                <p class="text-muted-foreground text-xs">{SCORE.period}</p>
            </header>
            <div class="flex items-center gap-4">
                <ScoreRing score=score_2 max=MAX_SCORE should_reduce_motion=should_reduce_motion_2>
                    <span class="flex flex-col items-center leading-none">
                        <MotionNumber value=score_value class="text-4xl font-semibold" />
                        <span class="text-muted-foreground mt-1 text-[11px]">
                            "out of "
                            {MAX_SCORE}
                        </span>
                    </span>
                </ScoreRing>
                <p class="text-muted-foreground text-xs text-pretty">{SCORE.caption}</p>
            </div>
        </article>
    }
}
