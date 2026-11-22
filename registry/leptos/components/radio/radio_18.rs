use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

const SCORES: [&str; 6] = ["0", "1", "2", "3", "4", "5"];

const SCORE_SEGMENT: &str = concat!(
    "relative flex h-8 flex-1 cursor-pointer items-center justify-center bg-card text-[13px] font-medium text-foreground tabular-nums shadow-[0_1px_2px_rgb(0_0_0/0.05)] hairline-ring ring-foreground/12 transition-[box-shadow,color] duration-150 ",
    "first:rounded-s-full last:rounded-e-full ",
    "has-data-checked:z-10 has-data-checked:text-primary-ink has-data-checked:ring-primary/45 ",
    "has-focus-visible:z-10 has-focus-visible:ring-[3px] has-focus-visible:ring-ring/25",
);

fn score_of(score: &'static str) -> impl IntoView + use<> {
    view! {
        <label class=SCORE_SEGMENT>
            <RadioGroupItem value=score class="sr-only" />
            {score}
        </label>
    }
}

/// A joined scale from 0 to 5 with its two ends named below.
#[component]
pub fn Radio18() -> impl IntoView {
    let caption_id = use_id();
    let scores = move || {
        let scores = SCORES.into_iter().map(score_of);
        scores.collect_view()
    };
    view! {
        <div class="flex w-full flex-col gap-3">
            <span
                id=caption_id.clone()
                class="text-foreground text-[13px] leading-none font-medium"
            >
                "How likely are you to recommend us?"
            </span>
            <RadioGroup attr:aria-labelledby=caption_id.clone() class="flex gap-0 -space-x-px">
                {scores}
            </RadioGroup>
            <div class="text-muted-foreground flex justify-between text-xs">
                <span>"Not likely"</span>
                <span>"Very likely"</span>
            </div>
        </div>
    }
}
