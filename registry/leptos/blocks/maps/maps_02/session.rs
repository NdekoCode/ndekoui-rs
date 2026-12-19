use crate::components::hooks::use_session::{SessionStep, StepBy};

use super::data::{AgentId, REGION_COUNT, REGIONS, RUNS, RegionId, agent_of, index_of, region_of};

/// A run on its way from one region to another, drawn as a light along
/// their route.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flight {
    pub id: &'static str,
    pub agent_id: AgentId,
    pub from: RegionId,
    pub to: RegionId,
}

#[derive(Clone, PartialEq)]
pub struct MapState {
    /// Runs live in each region, in the order of `REGIONS`. A run in flight
    /// belongs to none until it lands.
    pub runs: [i32; REGION_COUNT],
    pub flights: Vec<Flight>,
    /// The last flight that landed in each region: a ring answers it there.
    pub landings: [Option<&'static str>; REGION_COUNT],
    /// The marker pinned open, with its routes lit.
    pub selected_id: Option<RegionId>,
    /// The last change, said to screen readers.
    pub notice: String,
}

#[derive(Clone, PartialEq)]
pub enum MapAction {
    Departed { flight: Flight },
    Landed { id: &'static str },
    Started { region: RegionId },
    Finished { region: RegionId },
    Toggled { id: RegionId },
    Cleared,
}

type Step = SessionStep<MapState, MapAction>;

/// How long a light takes along its route. The run lands when it arrives.
pub const FLIGHT_MS: f64 = 1400.0;

pub const LOOP_AFTER_MS: f64 = 2000.0;

pub fn initial() -> MapState {
    MapState {
        runs: RUNS,
        flights: Vec::new(),
        landings: [None; REGION_COUNT],
        selected_id: None,
        notice: String::new(),
    }
}

fn runs_word_of(count: i32) -> String {
    if count == 1 {
        return "1 run".to_string();
    }
    format!("{count} runs")
}

/// Europe, Frankfurt: 12 runs now.
pub fn pinned_line_of(id: RegionId, runs: i32) -> String {
    let region = region_of(id);
    let count = runs_word_of(runs);
    let name = region.name;
    let place = region.place;
    format!("{name}, {place}: {count} now")
}

fn handoff_line_of(flight: &Flight) -> String {
    let agent = agent_of(flight.agent_id).name;
    let from = region_of(flight.from).name;
    let to = region_of(flight.to).name;
    format!("{agent} handed a run from {from} to {to}")
}

/// The control the demonstration presses to pin a region's marker.
pub fn marker_press_of(id: RegionId) -> &'static str {
    match id {
        RegionId::UsWest => "marker-us-west",
        RegionId::UsEast => "marker-us-east",
        RegionId::SouthAmerica => "marker-south-america",
        RegionId::Europe => "marker-europe",
        RegionId::India => "marker-india",
        RegionId::AsiaPacific => "marker-asia-pacific",
    }
}

fn with_runs(runs: &[i32; REGION_COUNT], id: RegionId, change: i32) -> [i32; REGION_COUNT] {
    let index = index_of(id);
    let shifted = runs[index] + change;
    let count = shifted.max(0);
    let mut changed = *runs;
    changed[index] = count;
    changed
}

fn with_region_runs(state: &MapState, id: RegionId, change: i32) -> MapState {
    let runs = with_runs(&state.runs, id, change);
    MapState {
        runs,
        ..state.clone()
    }
}

fn departed(state: &MapState, flight: &Flight) -> MapState {
    let is_flying = state
        .flights
        .iter()
        .any(|candidate| candidate.id == flight.id);
    if is_flying {
        return state.clone();
    }
    let runs = with_runs(&state.runs, flight.from, -1);
    let mut flights = state.flights.clone();
    flights.push(*flight);
    MapState {
        runs,
        flights,
        ..state.clone()
    }
}

fn landed(state: &MapState, id: &str) -> MapState {
    let flight = state.flights.iter().find(|candidate| candidate.id == id);
    let Some(flight) = flight.copied() else {
        return state.clone();
    };
    let runs = with_runs(&state.runs, flight.to, 1);
    let flights = state
        .flights
        .iter()
        .filter(|candidate| candidate.id != id)
        .copied()
        .collect();
    let mut landings = state.landings;
    let landing_index = index_of(flight.to);
    landings[landing_index] = Some(flight.id);
    let notice = handoff_line_of(&flight);
    MapState {
        runs,
        flights,
        landings,
        notice,
        ..state.clone()
    }
}

fn toggled(state: &MapState, id: RegionId) -> MapState {
    if state.selected_id == Some(id) {
        return MapState {
            selected_id: None,
            notice: String::new(),
            ..state.clone()
        };
    }
    let index = index_of(id);
    let notice = pinned_line_of(id, state.runs[index]);
    MapState {
        selected_id: Some(id),
        notice,
        ..state.clone()
    }
}

pub fn reducer(state: &MapState, action: &MapAction) -> MapState {
    match action {
        MapAction::Departed { flight } => departed(state, flight),
        MapAction::Landed { id } => landed(state, id),
        MapAction::Started { region } => with_region_runs(state, *region, 1),
        MapAction::Finished { region } => with_region_runs(state, *region, -1),
        MapAction::Toggled { id } => toggled(state, *id),
        MapAction::Cleared => MapState {
            selected_id: None,
            notice: String::new(),
            ..state.clone()
        },
    }
}

/// Every live run, those in flight included: a hand-off moves a run, it
/// does not end it.
pub fn total_runs_of(state: &MapState) -> i32 {
    let mut total = state.flights.len() as i32;
    for region in REGIONS {
        let index = index_of(region.id);
        total += state.runs[index];
    }
    total
}

const fn flight_of(id: &'static str, agent_id: AgentId, from: RegionId, to: RegionId) -> Flight {
    Flight {
        id,
        agent_id,
        from,
        to,
    }
}

fn departs(after: f64, flight: Flight) -> Step {
    SessionStep::new(after, MapAction::Departed { flight })
}

fn lands(after: f64, flight: Flight) -> Step {
    let id = flight.id;
    SessionStep::new(after, MapAction::Landed { id })
}

/// The demonstration pins a marker open, or closes the one it pinned.
fn points(after: f64, id: RegionId) -> Step {
    let press = marker_press_of(id);
    SessionStep::new(after, MapAction::Toggled { id })
        .by(StepBy::Demo)
        .press(press)
}

const EAST_TO_EUROPE: Flight = flight_of(
    "east-europe",
    AgentId::Researcher,
    RegionId::UsEast,
    RegionId::Europe,
);

const EUROPE_TO_INDIA: Flight = flight_of(
    "europe-india",
    AgentId::Coder,
    RegionId::Europe,
    RegionId::India,
);

const WEST_TO_EAST: Flight = flight_of(
    "west-east",
    AgentId::Writer,
    RegionId::UsWest,
    RegionId::UsEast,
);

const INDIA_TO_ASIA: Flight = flight_of(
    "india-asia",
    AgentId::Researcher,
    RegionId::India,
    RegionId::AsiaPacific,
);

const EAST_TO_SOUTH: Flight = flight_of(
    "east-south",
    AgentId::Coder,
    RegionId::UsEast,
    RegionId::SouthAmerica,
);

const SOUTH_TO_EAST: Flight = flight_of(
    "south-east",
    AgentId::Writer,
    RegionId::SouthAmerica,
    RegionId::UsEast,
);

/// Two flights overlap once, and every run that leaves a region is made up
/// by one that arrives or starts there, so the map ends the round as it
/// began it.
pub fn script() -> Vec<Step> {
    vec![
        departs(1400.0, EAST_TO_EUROPE),
        lands(FLIGHT_MS, EAST_TO_EUROPE),
        points(600.0, RegionId::Europe),
        departs(1200.0, EUROPE_TO_INDIA),
        departs(700.0, WEST_TO_EAST),
        lands(700.0, EUROPE_TO_INDIA),
        lands(700.0, WEST_TO_EAST),
        points(900.0, RegionId::India),
        departs(1100.0, INDIA_TO_ASIA),
        lands(FLIGHT_MS, INDIA_TO_ASIA),
        departs(800.0, EAST_TO_SOUTH),
        lands(FLIGHT_MS, EAST_TO_SOUTH),
        departs(700.0, SOUTH_TO_EAST),
        lands(FLIGHT_MS, SOUTH_TO_EAST),
        SessionStep::new(
            600.0,
            MapAction::Finished {
                region: RegionId::AsiaPacific,
            },
        ),
        SessionStep::new(
            800.0,
            MapAction::Started {
                region: RegionId::UsWest,
            },
        ),
        points(800.0, RegionId::India),
    ]
}

/// Under reduced motion every route is drawn and still, with Europe pinned
/// open to show its routes.
pub fn resting() -> MapState {
    MapState {
        selected_id: Some(RegionId::Europe),
        ..initial()
    }
}
