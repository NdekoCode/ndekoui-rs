use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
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
pub fn StepMark(
    #[prop(into)] state: Signal<StepState>,
    #[prop(into)] is_moving: Signal<bool>,
) -> impl IntoView {
    let look = Memo::new(move |_| (state.get(), is_moving.get()));
    let glyph = move || {
        let (state, is_moving) = look.get();
        match state {
            StepState::Ahead => view! { <CircleDashedIcon /> }.into_any(),
            StepState::Active if is_moving => view! { <LoaderCircleIcon class=TURN /> }.into_any(),
            StepState::Active => view! { <PauseIcon /> }.into_any(),
            StepState::Waiting => view! { <HandIcon /> }.into_any(),
            StepState::Done => view! { <CheckIcon /> }.into_any(),
            StepState::Skipped => view! { <BanIcon /> }.into_any(),
        }
    };
    view! {
        <span aria-hidden="true" class=move || cn(&[MARK, look_of(state.get())])>
            {glyph}
        </span>
    }
}

#[component]
pub fn RunMark(#[prop(into)] state: Signal<RunState>) -> impl IntoView {
    let state = Signal::derive(move || step_state_of(state.get()));
    view! { <StepMark state=state is_moving=true /> }
}
