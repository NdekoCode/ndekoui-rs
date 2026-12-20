use crate::components::hooks::use_session::{SessionStep, StepBy};

use super::campaign_sort::{SortDirection, SortKey, default_direction_of, sort_sentence_of};
use super::data::{DEMO_CAMPAIGN, PeriodId, campaign_of, period_of};

#[derive(Clone, Debug, PartialEq)]
pub struct MarketingState {
    pub period: PeriodId,
    pub sort_key: SortKey,
    pub sort_direction: SortDirection,
    pub campaign_id: Option<&'static str>,
    pub is_sidebar_open: bool,
    pub spoken: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum MarketingAction {
    PeriodSet(PeriodId),
    Sorted(SortKey),
    CampaignSelected(Option<&'static str>),
    Sidebar(bool),
}

type Step = SessionStep<MarketingState, MarketingAction>;

pub fn initial() -> MarketingState {
    MarketingState {
        period: PeriodId::SixMonths,
        sort_key: SortKey::Leads,
        sort_direction: SortDirection::Desc,
        campaign_id: None,
        is_sidebar_open: false,
        spoken: String::new(),
    }
}

fn flipped_of(direction: SortDirection) -> SortDirection {
    if direction == SortDirection::Asc {
        return SortDirection::Desc;
    }
    SortDirection::Asc
}

/// Pressing the column a table is sorted by turns it round; any other column starts with its
/// own natural order.
fn direction_after(state: &MarketingState, key: SortKey) -> SortDirection {
    if key == state.sort_key {
        return flipped_of(state.sort_direction);
    }
    default_direction_of(key)
}

fn sorted(state: &MarketingState, key: SortKey) -> MarketingState {
    let sort_direction = direction_after(state, key);
    let spoken = sort_sentence_of(key, sort_direction);
    MarketingState {
        sort_key: key,
        sort_direction,
        spoken,
        ..state.clone()
    }
}

fn spoken_selection_of(id: Option<&str>) -> String {
    let Some(id) = id else {
        return String::from("Selection cleared");
    };
    let campaign = campaign_of(id);
    format!("{} selected", campaign.name)
}

pub fn reducer(state: &MarketingState, action: &MarketingAction) -> MarketingState {
    match action {
        MarketingAction::PeriodSet(period) => {
            let months = period_of(*period).months;
            let spoken = format!("Showing the last {months} months");
            MarketingState {
                period: *period,
                spoken,
                ..state.clone()
            }
        }
        MarketingAction::Sorted(key) => sorted(state, *key),
        MarketingAction::CampaignSelected(id) => {
            let spoken = spoken_selection_of(*id);
            MarketingState {
                campaign_id: *id,
                spoken,
                ..state.clone()
            }
        }
        MarketingAction::Sidebar(is_open) => MarketingState {
            is_sidebar_open: *is_open,
            ..state.clone()
        },
    }
}

const PERIOD_GAP_MS: f64 = 3400.0;

/// The control the demonstration presses to find its campaign.
const DEMO_CAMPAIGN_PRESS: &str = "campaign-creator-takeover";

fn period_step(after: f64, period: PeriodId) -> Step {
    let action = MarketingAction::PeriodSet(period);
    SessionStep::new(after, action).by(StepBy::Demo)
}

fn sort_step(after: f64, key: SortKey) -> Step {
    let action = MarketingAction::Sorted(key);
    SessionStep::new(after, action)
        .by(StepBy::Demo)
        .press(key.press())
}

pub fn script() -> Vec<Step> {
    let found = MarketingAction::CampaignSelected(Some(DEMO_CAMPAIGN));
    let select = SessionStep::new(2200.0, found)
        .by(StepBy::Demo)
        .press(DEMO_CAMPAIGN_PRESS);
    vec![
        period_step(2400.0, PeriodId::TwelveMonths),
        period_step(PERIOD_GAP_MS, PeriodId::ThreeMonths),
        period_step(PERIOD_GAP_MS, PeriodId::SixMonths),
        sort_step(2800.0, SortKey::Spend),
        sort_step(2400.0, SortKey::Cost),
        sort_step(2400.0, SortKey::Leads),
        select,
    ]
}

/// Under reduced motion the page rests on six months, sorted by leads, with one campaign found
/// in the table.
pub fn resting() -> MarketingState {
    let mut state = initial();
    for step in script() {
        state = reducer(&state, &step.action);
    }
    MarketingState {
        spoken: String::new(),
        ..state
    }
}

pub const LOOP_AFTER_MS: f64 = 3500.0;
