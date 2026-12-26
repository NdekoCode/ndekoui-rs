use crate::components::hooks::use_session::{SessionStep, StepBy};

#[derive(Clone, PartialEq)]
pub struct HeaderState {
    pub tab: &'static str,
    pub scroll_top: f64,
    pub scroll_request: u32,
}

#[derive(Clone, PartialEq)]
pub enum HeaderAction {
    TabPicked { tab: &'static str },
    ScrolledTo { top: f64 },
}

type Step = SessionStep<HeaderState, HeaderAction>;

pub fn initial() -> HeaderState {
    HeaderState {
        tab: "overview",
        scroll_top: 0.0,
        scroll_request: 0,
    }
}

pub fn reducer(state: &HeaderState, action: &HeaderAction) -> HeaderState {
    match action {
        HeaderAction::TabPicked { tab } => HeaderState {
            tab,
            ..state.clone()
        },
        HeaderAction::ScrolledTo { top } => HeaderState {
            scroll_top: *top,
            scroll_request: state.scroll_request + 1,
            ..state.clone()
        },
    }
}

const READ_DOWN_TO: f64 = 320.0;

fn scrolled_to(after: f64, top: f64) -> Step {
    SessionStep::new(after, HeaderAction::ScrolledTo { top }).by(StepBy::Demo)
}

fn tab_picked(after: f64, control: &'static str, tab: &'static str) -> Step {
    SessionStep::new(after, HeaderAction::TabPicked { tab })
        .by(StepBy::Demo)
        .press(control)
}

pub fn script() -> Vec<Step> {
    vec![
        scrolled_to(1600.0, READ_DOWN_TO),
        scrolled_to(2800.0, 0.0),
        tab_picked(1500.0, "tab-tasks", "tasks"),
        tab_picked(1900.0, "tab-overview", "overview"),
    ]
}

pub fn resting() -> HeaderState {
    initial()
}

pub const LOOP_AFTER_MS: f64 = 2200.0;
