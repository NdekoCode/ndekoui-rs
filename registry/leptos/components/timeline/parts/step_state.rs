use leptos::prelude::*;

/// Where a step stands against the steps done.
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

/// Where `step` stands once `done_count` steps are done.
pub fn step_state_of(step: u32, done_count: u32) -> StepState {
    if step <= done_count {
        return StepState::Done;
    }
    if step == done_count + 1 {
        return StepState::Current;
    }
    StepState::Ahead
}

/// `step` for the current step's `aria-current`, nothing for the others.
pub fn current_step_of(state: StepState) -> Option<&'static str> {
    if state == StepState::Current {
        return Some("step");
    }
    None
}

/// The colour of the marker says where a step stands: this says it in
/// words for a screen reader.
#[component]
pub fn StepStateNote(#[prop(into)] state: Signal<StepState>) -> impl IntoView {
    let text = move || {
        let word = state_word_of(state.get());
        format!(", {word}")
    };
    view! { <span class="sr-only">{text}</span> }
}
