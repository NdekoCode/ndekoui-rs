use crate::components::lib::agent_run::SeriesSlot;

pub const MAP_TITLE: &str = "Live runs";

/// A region of the map, in the order of `REGIONS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegionId {
    UsWest,
    UsEast,
    SouthAmerica,
    Europe,
    India,
    AsiaPacific,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Region {
    pub id: RegionId,
    pub name: &'static str,
    pub place: &'static str,
    pub latitude: f64,
    pub longitude: f64,
}

pub const REGION_COUNT: usize = 6;

/// From west to east: the order Tab follows across the map.
pub const REGIONS: [Region; REGION_COUNT] = [
    Region {
        id: RegionId::UsWest,
        name: "US West",
        place: "Oregon",
        latitude: 45.6,
        longitude: -121.18,
    },
    Region {
        id: RegionId::UsEast,
        name: "US East",
        place: "Virginia",
        latitude: 38.9,
        longitude: -77.04,
    },
    Region {
        id: RegionId::SouthAmerica,
        name: "South America",
        place: "São Paulo",
        latitude: -23.55,
        longitude: -46.63,
    },
    Region {
        id: RegionId::Europe,
        name: "Europe",
        place: "Frankfurt",
        latitude: 50.11,
        longitude: 8.68,
    },
    Region {
        id: RegionId::India,
        name: "India",
        place: "Mumbai",
        latitude: 19.08,
        longitude: 72.88,
    },
    Region {
        id: RegionId::AsiaPacific,
        name: "Asia Pacific",
        place: "Singapore",
        latitude: 1.35,
        longitude: 103.82,
    },
];

/// The place of a region in `REGIONS`, and in every list kept by region.
pub fn index_of(id: RegionId) -> usize {
    id as usize
}

pub fn region_of(id: RegionId) -> Region {
    let index = index_of(id);
    REGIONS[index]
}

#[derive(Clone, Copy, PartialEq)]
pub struct Route {
    pub id: &'static str,
    pub from: RegionId,
    pub to: RegionId,
}

/// The routes runs are handed along. None crosses the edge of the map.
pub const ROUTES: [Route; 5] = [
    Route {
        id: "us-west:us-east",
        from: RegionId::UsWest,
        to: RegionId::UsEast,
    },
    Route {
        id: "us-east:europe",
        from: RegionId::UsEast,
        to: RegionId::Europe,
    },
    Route {
        id: "us-east:south-america",
        from: RegionId::UsEast,
        to: RegionId::SouthAmerica,
    },
    Route {
        id: "europe:india",
        from: RegionId::Europe,
        to: RegionId::India,
    },
    Route {
        id: "india:asia-pacific",
        from: RegionId::India,
        to: RegionId::AsiaPacific,
    },
];

fn joins(route: &Route, first: RegionId, second: RegionId) -> bool {
    let is_same_way = route.from == first && route.to == second;
    let is_other_way = route.from == second && route.to == first;
    is_same_way || is_other_way
}

/// The route between two regions, whichever way it is listed.
pub fn route_between(first: RegionId, second: RegionId) -> Option<Route> {
    let found = ROUTES
        .iter()
        .find(|candidate| joins(candidate, first, second));
    found.copied()
}

pub fn touches_region(route: &Route, id: Option<RegionId>) -> bool {
    let leaves_it = Some(route.from) == id;
    let reaches_it = Some(route.to) == id;
    leaves_it || reaches_it
}

/// An agent, in the order of `AGENT_IDS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentId {
    Researcher,
    Writer,
    Coder,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Agent {
    pub name: &'static str,
    pub series: SeriesSlot,
}

const AGENTS: [Agent; 3] = [
    Agent {
        name: "Researcher",
        series: SeriesSlot::Two,
    },
    Agent {
        name: "Writer",
        series: SeriesSlot::Three,
    },
    Agent {
        name: "Coder",
        series: SeriesSlot::Five,
    },
];

pub fn agent_of(id: AgentId) -> Agent {
    let index = id as usize;
    AGENTS[index]
}

pub const AGENT_IDS: [AgentId; 3] = [AgentId::Researcher, AgentId::Writer, AgentId::Coder];

/// Runs live in each region when the map opens, in the order of `REGIONS`.
/// Invented, and marked as illustrative.
pub const RUNS: [i32; REGION_COUNT] = [7, 14, 5, 11, 6, 8];
