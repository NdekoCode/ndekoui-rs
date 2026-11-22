use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronDownIcon, ChevronUpIcon};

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
pub fn Button27() -> Element {
    let mut vote: Signal<Vote> = use_signal(|| 0);
    let score = BASE_SCORE + vote();
    let is_upvoted = vote() == 1;
    let is_downvoted = vote() == -1;
    let score_value = f64::from(score);
    let mut cast_vote = move |cast: Vote| {
        let next_vote = next_vote_of(vote(), cast);
        vote.set(next_vote);
    };
    let upvote = move |_| cast_vote(1);
    let downvote = move |_| cast_vote(-1);
    rsx! {
        div { class: "inline-flex -space-x-px",
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Icon,
                aria_label: "Upvote",
                aria_pressed: "{is_upvoted}",
                onclick: upvote,
                class: SEGMENT,
                ChevronUpIcon {
                }
            }
            span { class: COUNT_SEGMENT,
                span { class: "flex", aria_hidden: "true",
                    MotionNumber { value: score_value }
                }
                span { class: "sr-only",
                    "Score "
                    "{score}"
                }
            }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Icon,
                aria_label: "Downvote",
                aria_pressed: "{is_downvoted}",
                onclick: downvote,
                class: SEGMENT,
                ChevronDownIcon {
                }
            }
        }
    }
}
