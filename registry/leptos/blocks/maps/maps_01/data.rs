use crate::components::core::globe::GlobeLocation;
use crate::components::lib::agent_run::SeriesSlot;

pub const ACTIVITY_TITLE: &str = "Agent activity";

/// A region of the globe, in the order of `REGIONS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegionId {
    UsEast,
    Europe,
    India,
    AsiaPacific,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Region {
    pub id: RegionId,
    /// The id as React writes it, such as `us-east`.
    pub slug: &'static str,
    pub name: &'static str,
    pub place: &'static str,
    pub location: GlobeLocation,
}

pub const REGION_COUNT: usize = 4;

/// Neighbours on the globe sit less than sixty degrees apart, so every arc
/// between them stays above the sphere.
pub const REGIONS: [Region; REGION_COUNT] = [
    Region {
        id: RegionId::UsEast,
        slug: "us-east",
        name: "US East",
        place: "Virginia",
        location: (38.9, -77.04),
    },
    Region {
        id: RegionId::Europe,
        slug: "europe",
        name: "Europe",
        place: "Frankfurt",
        location: (50.11, 8.68),
    },
    Region {
        id: RegionId::India,
        slug: "india",
        name: "India",
        place: "Mumbai",
        location: (19.08, 72.88),
    },
    Region {
        id: RegionId::AsiaPacific,
        slug: "asia-pacific",
        name: "Asia Pacific",
        place: "Singapore",
        location: (1.35, 103.82),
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

/// The control the demonstration presses to pick a region.
pub fn region_press_of(id: RegionId) -> &'static str {
    match id {
        RegionId::UsEast => "region-us-east",
        RegionId::Europe => "region-europe",
        RegionId::India => "region-india",
        RegionId::AsiaPacific => "region-asia-pacific",
    }
}

/// An agent, in the order of `AGENTS`.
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegionLoad {
    pub runs: i32,
    /// Thousands of tokens a minute.
    pub tokens: i32,
    /// Cents an hour, so that sums stay exact.
    pub cents: i32,
}

/// Invented figures, in the order of `REGIONS`. The block marks them as
/// illustrative.
pub const LOADS: [RegionLoad; REGION_COUNT] = [
    RegionLoad {
        runs: 14,
        tokens: 182,
        cents: 940,
    },
    RegionLoad {
        runs: 11,
        tokens: 140,
        cents: 710,
    },
    RegionLoad {
        runs: 6,
        tokens: 71,
        cents: 360,
    },
    RegionLoad {
        runs: 8,
        tokens: 96,
        cents: 490,
    },
];
