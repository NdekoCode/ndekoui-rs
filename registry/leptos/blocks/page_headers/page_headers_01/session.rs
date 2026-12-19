use crate::components::hooks::use_session::{SessionStep, StepBy};

#[derive(Clone, PartialEq)]
pub struct HeaderState {
    pub tab: &'static str,
    /// Where the demonstration asks the frame to scroll. A person scrolls the frame directly.
    pub scroll_top: f64,
    /// Counts the requests, so asking twice for the same place still scrolls.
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

/// Far enough for the title to pass under the bar, short enough to stay inside the shortest tab.
const READ_DOWN_TO: f64 = 320.0;

fn scrolled_to(after: f64, top: f64) -> Step {
    SessionStep::new(after, HeaderAction::ScrolledTo { top }).by(StepBy::Demo)
}

fn tab_picked(after: f64, control: &'static str, tab: &'static str) -> Step {
    SessionStep::new(after, HeaderAction::TabPicked { tab })
        .by(StepBy::Demo)
        .press(control)
}

/// A person reads down the overview until the header folds into its bar, comes back up, glances at
/// the tasks and returns to the overview: the round ends where it began.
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
