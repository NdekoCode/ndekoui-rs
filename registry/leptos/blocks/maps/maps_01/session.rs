use crate::components::core::globe::GlobeLocation;
use crate::components::hooks::use_session::{SessionStep, StepBy};

use super::data::{
    AgentId, LOADS, REGION_COUNT, REGIONS, Region, RegionId, RegionLoad, agent_of, index_of,
    region_of, region_press_of,
};
use super::geo::{is_near_centre_of, region_view_of, route_view_of};

/// What one run carries while it lives in a region: thousands of tokens a
/// minute and cents an hour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunRate {
    pub tokens: i32,
    pub cents: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Handoff {
    pub id: u32,
    pub agent_id: AgentId,
    pub from: RegionId,
    pub to: RegionId,
}

/// What the globe turns to: the region picked last, or the route of the
/// hand-off that just happened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Facing {
    Region { id: RegionId },
    Route { from: RegionId, to: RegionId },
}

#[derive(Clone, PartialEq)]
pub struct ActivityState {
    pub selected_id: RegionId,
    /// The load of each region, in the order of `REGIONS`.
    pub loads: [RegionLoad; REGION_COUNT],
    pub last_handoff: Handoff,
    /// The hand-off whose arc still has to draw itself. `None` while the arc
    /// on the globe is whole.
    pub drawing_id: Option<u32>,
    pub facing: Facing,
    pub next_id: u32,
    /// The last change, said to screen readers.
    pub notice: String,
}

#[derive(Clone, PartialEq)]
pub enum ActivityAction {
    Selected {
        id: RegionId,
    },
    Started {
        region: RegionId,
        rate: RunRate,
    },
    Finished {
        region: RegionId,
        rate: RunRate,
    },
    HandedOff {
        agent_id: AgentId,
        from: RegionId,
        to: RegionId,
        rate: RunRate,
    },
}

type Step = SessionStep<ActivityState, ActivityAction>;

/// The hand-off a round ends on: a new round starts where the last one
/// stopped, so the loop never shows.
const LAST_HANDOFF: Handoff = Handoff {
    id: 1,
    agent_id: AgentId::Coder,
    from: RegionId::UsEast,
    to: RegionId::Europe,
};

pub fn initial() -> ActivityState {
    let next_id = LAST_HANDOFF.id + 1;
    let facing = Facing::Route {
        from: RegionId::UsEast,
        to: RegionId::Europe,
    };
    ActivityState {
        selected_id: RegionId::UsEast,
        loads: LOADS,
        last_handoff: LAST_HANDOFF,
        drawing_id: None,
        facing,
        next_id,
        notice: String::new(),
    }
}

fn slug_of(id: RegionId) -> &'static str {
    let region = region_of(id);
    region.slug
}

/// A route reads the same both ways, so a hand-off back along it needs no
/// turn.
fn route_key_of(from: RegionId, to: RegionId) -> String {
    let mut ends = [slug_of(from), slug_of(to)];
    ends.sort_unstable();
    let joined = ends.join(":");
    format!("route:{joined}")
}

pub fn facing_key_of(facing: &Facing) -> String {
    match *facing {
        Facing::Region { id } => {
            let slug = slug_of(id);
            format!("region:{slug}")
        }
        Facing::Route { from, to } => route_key_of(from, to),
    }
}

pub fn handoff_key_of(handoff: &Handoff) -> String {
    route_key_of(handoff.from, handoff.to)
}

pub fn facing_location_of(facing: &Facing) -> GlobeLocation {
    match *facing {
        Facing::Region { id } => {
            let region = region_of(id);
            region_view_of(region.location)
        }
        Facing::Route { from, to } => {
            let start = region_of(from).location;
            let end = region_of(to).location;
            route_view_of(start, end)
        }
    }
}

fn is_in_both_views(region: &Region, target: GlobeLocation, previous: GlobeLocation) -> bool {
    let is_ahead = is_near_centre_of(region.location, target);
    let was_in_view = is_near_centre_of(region.location, previous);
    is_ahead && was_in_view
}

/// The regions whose marker the globe may draw while it turns from one
/// view to the next: close to the centre of both, so on the front of the
/// sphere and inside the disk the whole way.
pub fn regions_in_view_of(target: GlobeLocation, previous: GlobeLocation) -> Vec<Region> {
    REGIONS
        .iter()
        .filter(|region| is_in_both_views(region, target, previous))
        .copied()
        .collect()
}

/// US East in front, or: the route from Europe to India in front.
pub fn facing_line_of(facing: &Facing) -> String {
    match *facing {
        Facing::Region { id } => {
            let name = region_of(id).name;
            format!("{name} in front")
        }
        Facing::Route { from, to } => {
            let from_name = region_of(from).name;
            let to_name = region_of(to).name;
            format!("the route from {from_name} to {to_name} in front")
        }
    }
}

/// Moves a figure one way or the other, never under zero.
fn shifted(value: i32, amount: i32, sign: i32) -> i32 {
    let change = amount * sign;
    let next = value + change;
    next.max(0)
}

fn load_after(load: RegionLoad, rate: RunRate, sign: i32) -> RegionLoad {
    let runs = shifted(load.runs, 1, sign);
    let tokens = shifted(load.tokens, rate.tokens, sign);
    let cents = shifted(load.cents, rate.cents, sign);
    RegionLoad {
        runs,
        tokens,
        cents,
    }
}

fn with_run(state: &ActivityState, region: RegionId, rate: RunRate, sign: i32) -> ActivityState {
    let index = index_of(region);
    let load = load_after(state.loads[index], rate, sign);
    let mut loads = state.loads;
    loads[index] = load;
    ActivityState {
        loads,
        ..state.clone()
    }
}

pub fn handoff_line_of(handoff: &Handoff) -> String {
    let agent = agent_of(handoff.agent_id).name;
    let from = region_of(handoff.from).name;
    let to = region_of(handoff.to).name;
    format!("{agent} handed a run from {from} to {to}")
}

fn faces_region(facing: &Facing, id: RegionId) -> bool {
    let Facing::Region { id: facing_id } = *facing else {
        return false;
    };
    facing_id == id
}

/// Picking a region turns the globe to it, also when it is already picked
/// and a hand-off turned the globe away.
fn selected(state: &ActivityState, id: RegionId) -> ActivityState {
    let is_picked = state.selected_id == id;
    let is_in_front = faces_region(&state.facing, id);
    if is_picked && is_in_front {
        return state.clone();
    }
    let facing = Facing::Region { id };
    let notice = facing_line_of(&facing);
    ActivityState {
        selected_id: id,
        facing,
        notice,
        ..state.clone()
    }
}

/// A run leaves one region for another: the globe turns to show both, and
/// the arc draws itself.
fn handed_off(
    state: &ActivityState,
    agent_id: AgentId,
    from: RegionId,
    to: RegionId,
    rate: RunRate,
) -> ActivityState {
    let left = with_run(state, from, rate, -1);
    let arrived = with_run(&left, to, rate, 1);
    let handoff = Handoff {
        id: state.next_id,
        agent_id,
        from,
        to,
    };
    let facing = Facing::Route { from, to };
    let next_id = state.next_id + 1;
    let notice = handoff_line_of(&handoff);
    ActivityState {
        last_handoff: handoff,
        drawing_id: Some(handoff.id),
        facing,
        next_id,
        notice,
        ..arrived
    }
}

pub fn reducer(state: &ActivityState, action: &ActivityAction) -> ActivityState {
    match *action {
        ActivityAction::Selected { id } => selected(state, id),
        ActivityAction::Started { region, rate } => with_run(state, region, rate, 1),
        ActivityAction::Finished { region, rate } => with_run(state, region, rate, -1),
        ActivityAction::HandedOff {
            agent_id,
            from,
            to,
            rate,
        } => handed_off(state, agent_id, from, to, rate),
    }
}

pub fn total_runs_of(state: &ActivityState) -> i32 {
    let mut total = 0;
    for region in REGIONS {
        let index = index_of(region.id);
        total += state.loads[index].runs;
    }
    total
}

const SHORT_RUN: RunRate = RunRate {
    tokens: 12,
    cents: 62,
};

const LONG_RUN: RunRate = RunRate {
    tokens: 14,
    cents: 71,
};

const CODE_RUN: RunRate = RunRate {
    tokens: 9,
    cents: 48,
};

fn starts(after: f64, region: RegionId, rate: RunRate) -> Step {
    SessionStep::new(after, ActivityAction::Started { region, rate })
}

fn finishes(after: f64, region: RegionId, rate: RunRate) -> Step {
    SessionStep::new(after, ActivityAction::Finished { region, rate })
}

fn hands_off(after: f64, agent_id: AgentId, from: RegionId, to: RegionId, rate: RunRate) -> Step {
    let action = ActivityAction::HandedOff {
        agent_id,
        from,
        to,
        rate,
    };
    SessionStep::new(after, action)
}

/// The demonstration picks a region from the list.
fn picks(after: f64, id: RegionId) -> Step {
    let press = region_press_of(id);
    SessionStep::new(after, ActivityAction::Selected { id })
        .by(StepBy::Demo)
        .press(press)
}

/// Two hand-offs and one pick: the globe turns three times a round and
/// rests in between. Every run that starts also ends and every hand-off is
/// answered, so each region is back to its first figures when the round
/// ends, facing the same route.
pub fn script() -> Vec<Step> {
    vec![
        starts(1800.0, RegionId::UsEast, SHORT_RUN),
        hands_off(
            1400.0,
            AgentId::Researcher,
            RegionId::Europe,
            RegionId::India,
            LONG_RUN,
        ),
        starts(2600.0, RegionId::AsiaPacific, SHORT_RUN),
        finishes(1400.0, RegionId::UsEast, SHORT_RUN),
        picks(1500.0, RegionId::UsEast),
        hands_off(
            2800.0,
            AgentId::Coder,
            RegionId::UsEast,
            RegionId::Europe,
            CODE_RUN,
        ),
        finishes(1600.0, RegionId::Europe, CODE_RUN),
        starts(1300.0, RegionId::UsEast, CODE_RUN),
        finishes(1300.0, RegionId::AsiaPacific, SHORT_RUN),
        starts(1300.0, RegionId::Europe, LONG_RUN),
        finishes(1300.0, RegionId::India, LONG_RUN),
    ]
}

/// Under reduced motion the globe rests on the route from US East to
/// Europe, its arc drawn, as a round begins and ends.
pub fn resting() -> ActivityState {
    initial()
}

pub const LOOP_AFTER_MS: f64 = 2400.0;
