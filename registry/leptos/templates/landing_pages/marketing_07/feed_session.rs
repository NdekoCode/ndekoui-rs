use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy};

use super::data::{FEED_EVENTS, FEED_START_CENTS, FEED_VISIBLE, FeedEvent, YOUR_SHARE};

#[derive(Clone, Copy, PartialEq)]
pub struct FeedState {
    /// How many payments of the month have come in.
    pub arrived: usize,
    pub open_id: Option<&'static str>,
}

#[derive(Clone, Copy)]
pub enum FeedAction {
    Arrived,
    Toggled { id: &'static str },
}

type Step = SessionStep<FeedState, FeedAction>;

const INITIAL: FeedState = FeedState {
    arrived: 2,
    open_id: None,
};

const RESTING: FeedState = FeedState {
    arrived: 4,
    open_id: None,
};

const ARRIVAL_MS: f64 = 2300.0;

const LOOP_AFTER_MS: f64 = 3200.0;

fn arrived(state: &FeedState) -> FeedState {
    let next = state.arrived + 1;
    let arrived = next.min(FEED_EVENTS.len());
    FeedState { arrived, ..*state }
}

/// Opens the row, or closes it when it is the open one.
fn toggled(state: &FeedState, id: &'static str) -> FeedState {
    let is_open = state.open_id == Some(id);
    if is_open {
        return FeedState {
            open_id: None,
            ..*state
        };
    }
    FeedState {
        open_id: Some(id),
        ..*state
    }
}

fn reducer(state: &FeedState, action: &FeedAction) -> FeedState {
    match action {
        FeedAction::Arrived => arrived(state),
        FeedAction::Toggled { id } => toggled(state, id),
    }
}

/// The payments in, newest first, at most `FEED_VISIBLE` of them.
pub fn shown_events_of(state: &FeedState) -> Vec<FeedEvent> {
    let arrived = &FEED_EVENTS[..state.arrived];
    let hidden = arrived.len().saturating_sub(FEED_VISIBLE);
    let latest = &arrived[hidden..];
    let newest_first = latest.iter().rev();
    newest_first.cloned().collect()
}

pub fn spent_cents_of(state: &FeedState) -> u32 {
    let arrived = &FEED_EVENTS[..state.arrived];
    let mut total = FEED_START_CENTS;
    for event in arrived {
        total += event.amount_cents;
    }
    total
}

pub fn your_share_cents_of(state: &FeedState) -> f64 {
    let spent = f64::from(spent_cents_of(state));
    let share = spent * YOUR_SHARE;
    share.round()
}

/// The month's other payments come in one by one.
fn arrival_steps() -> Vec<Step> {
    let remaining = FEED_EVENTS.len() - INITIAL.arrived;
    let mut steps = Vec::new();
    for _ in 0..remaining {
        let step = SessionStep::new(ARRIVAL_MS, FeedAction::Arrived).by(StepBy::Demo);
        steps.push(step);
    }
    steps
}

pub fn session() -> SessionConfig<FeedState, FeedAction> {
    SessionConfig::new(reducer, INITIAL, RESTING, arrival_steps(), LOOP_AFTER_MS)
}
