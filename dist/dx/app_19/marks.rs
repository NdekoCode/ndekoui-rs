use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    BanIcon, CheckIcon, CircleDashedIcon, HandIcon, LoaderCircleIcon, PauseIcon,
};

use super::model::{RunState, StepState};

const MARK: &str = "relative z-1 flex size-6 shrink-0 items-center justify-center rounded-full transition-colors duration-200 [&_svg]:size-3.5";

const TURN: &str = "animate-spin motion-reduce:animate-none";

fn look_of(state: StepState) -> &'static str {
    match state {
        StepState::Ahead | StepState::Skipped => "bg-foreground/5 text-muted-foreground",
        StepState::Active => "bg-primary/10 text-primary-ink",
        StepState::Waiting => "bg-warning/10 text-warning-foreground",
        StepState::Done => "bg-success/10 text-success-foreground",
    }
}

fn step_state_of(state: RunState) -> StepState {
    match state {
        RunState::Ready | RunState::Paused => StepState::Ahead,
        RunState::Running => StepState::Active,
        RunState::Waiting => StepState::Waiting,
        RunState::Stopped => StepState::Skipped,
        RunState::Done => StepState::Done,
    }
}

#[component]
pub fn StepMark(state: StepState, is_moving: bool) -> Element {
    rsx! {
        span { "aria-hidden": "true", class: cn(&[MARK, look_of(state)]),
            match state {
                StepState::Ahead => rsx! {
                    CircleDashedIcon {}
                },
                StepState::Active if is_moving => rsx! {
                    LoaderCircleIcon { class: TURN }
                },
                StepState::Active => rsx! {
                    PauseIcon {}
                },
                StepState::Waiting => rsx! {
                    HandIcon {}
                },
                StepState::Done => rsx! {
                    CheckIcon {}
                },
                StepState::Skipped => rsx! {
                    BanIcon {}
                },
            }
        }
    }
}

#[component]
pub fn RunMark(state: RunState) -> Element {
    rsx! {
        StepMark { state: step_state_of(state), is_moving: true }
    }
}
