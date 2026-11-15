use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronDownIcon, ChevronUpIcon};

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const BASE_SCORE: i32 = 235;

const SEGMENT: &str = "rounded-none first:rounded-s-full last:rounded-e-full focus-visible:z-10 aria-pressed:text-primary-ink";

const COUNT_SEGMENT: &str = concat!(
    "flex items-center px-3 text-[13px] font-medium tabular-nums ",
    "bg-card shadow-[0_1px_2px_rgb(0_0_0/0.05)] hairline-ring ring-foreground/12 ",
    "dark:bg-foreground/[0.04] dark:ring-foreground/15",
);

type Vote = i32;

fn next_vote_of(current_vote: Vote, cast_vote: Vote) -> Vote {
    if current_vote == cast_vote {
        return 0;
    }
    cast_vote
}

/// Upvote and downvote joined around a score.
#[component]
pub fn Button27() -> impl IntoView {
    let vote: RwSignal<Vote> = RwSignal::new(0);
    let score = move || BASE_SCORE + vote.get();
    let is_upvoted = move || vote.get() == 1;
    let is_downvoted = move || vote.get() == -1;
    let score_value = Signal::derive(move || f64::from(score()));
    let cast_vote = move |cast: Vote| {
        let next_vote = next_vote_of(vote.get_untracked(), cast);
        vote.set(next_vote);
    };
    let upvote = move |_| cast_vote(1);
    let downvote = move |_| cast_vote(-1);
    view! {
        <div class="inline-flex -space-x-px">
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Icon
                attr:aria-label="Upvote"
                attr:aria-pressed=move || is_upvoted().to_string()
                on_click=upvote
                class=SEGMENT
            >
                <ChevronUpIcon />
            </Button>
            <span class=COUNT_SEGMENT>
                <span class="flex" aria-hidden="true">
                    <MotionNumber value=score_value />
                </span>
                <span class="sr-only">"Score " {score}</span>
            </span>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Icon
                attr:aria-label="Downvote"
                attr:aria-pressed=move || is_downvoted().to_string()
                on_click=downvote
                class=SEGMENT
            >
                <ChevronDownIcon />
            </Button>
        </div>
    }
}
