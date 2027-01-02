use ndekoui_gpui::prelude::*;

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

pub struct StepStateNote {
    key: Key,
    state: StepState,
}

component!(StepStateNote);

#[allow(dead_code)]
impl StepStateNote {
    #[track_caller]
    pub fn new(state: StepState) -> Self {
        Self {
            key: Key::here(),
            state,
        }
    }
}

impl RenderOnce for StepStateNote {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { state, .. } = self;

        let word = state_word_of(state);
        div().look(Look::new().sr_only()).child(format!(", {word}"))
    }
}
