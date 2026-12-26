use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum StepState {
    Done,
    Current,
    Ahead,
}

fn state_word_of(state: StepState) -> &'static str {
    match state {
        StepState::Done => "done",
        StepState::Current => "in progress",
        StepState::Ahead => "to come",
    }
}

pub fn step_state_of(step: u32, done_count: u32) -> StepState {
    if step <= done_count {
        return StepState::Done;
    }
    if step == done_count + 1 {
        return StepState::Current;
    }
    StepState::Ahead
}

pub fn current_step_of(state: StepState) -> Option<&'static str> {
    if state == StepState::Current {
        return Some("step");
    }
    None
}

#[component]
pub fn StepStateNote(state: StepState) -> Element {
    let word = state_word_of(state);
    rsx! {
        span { class: "sr-only", ", {word}" }
    }
}
