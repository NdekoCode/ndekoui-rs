use crate::components::hooks::use_session::{SessionStep, StepBy};

use super::data::{PeriodId, percent_of, period_of, share_of, usage_of, used_of};

#[derive(Clone, PartialEq)]
pub struct UsageState {
    pub period: PeriodId,
    /// False until the first change: the bars are drawn full when the page
    /// loads and refill only after a change.
    pub has_changed: bool,
    pub spoken: String,
}

#[derive(Clone, PartialEq)]
pub enum UsageAction {
    PeriodPicked(PeriodId),
}

type Step = SessionStep<UsageState, UsageAction>;

pub fn initial() -> UsageState {
    UsageState {
        period: PeriodId::Month,
        has_changed: false,
        spoken: String::new(),
    }
}

fn spoken_period_of(id: PeriodId) -> String {
    let usage = usage_of(id);
    let used = used_of(&usage);
    let share = share_of(f64::from(used), f64::from(usage.limit));
    let percent = percent_of(share);
    let name = period_of(id).spoken;
    format!(
        "Showing {name}: {used} of {} credits used, {percent}%",
        usage.limit
    )
}

fn period_picked(state: &UsageState, period: PeriodId) -> UsageState {
    if state.period == period {
        return state.clone();
    }
    UsageState {
        period,
        has_changed: true,
        spoken: spoken_period_of(period),
    }
}

pub fn reducer(state: &UsageState, action: &UsageAction) -> UsageState {
    match action {
        UsageAction::PeriodPicked(period) => period_picked(state, *period),
    }
}

fn picks(after: f64, period: PeriodId) -> Step {
    SessionStep::new(after, UsageAction::PeriodPicked(period))
        .by(StepBy::Demo)
        .press(period.press())
}

/// The month is where the block rests, so a round ends on it and the next
/// one starts from it.
pub fn script() -> Vec<Step> {
    vec![
        picks(2800.0, PeriodId::Today),
        picks(3000.0, PeriodId::Week),
        picks(3000.0, PeriodId::Month),
    ]
}

pub fn resting() -> UsageState {
    initial()
}

pub const LOOP_AFTER_MS: f64 = 3200.0;
