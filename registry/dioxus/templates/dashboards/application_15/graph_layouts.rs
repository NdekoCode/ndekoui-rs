use std::collections::HashMap;
use std::f64::consts::PI;

use crate::components::lib::seeded::hash_of;

use super::data::{ACCOUNTS, contacts_of};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LayoutId {
    Cluster,
    Rings,
    Grid,
    Orbit,
    Radial,
}

impl LayoutId {
    /// The layout's value in the segmented control.
    pub fn value(self) -> &'static str {
        match self {
            Self::Cluster => "cluster",
            Self::Rings => "rings",
            Self::Grid => "grid",
            Self::Orbit => "orbit",
            Self::Radial => "radial",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayoutOption {
    pub value: LayoutId,
    pub label: &'static str,
}

pub const LAYOUT_OPTIONS: [LayoutOption; 5] = [
    LayoutOption {
        value: LayoutId::Cluster,
        label: "Cluster",
    },
    LayoutOption {
        value: LayoutId::Rings,
        label: "Rings",
    },
    LayoutOption {
        value: LayoutId::Grid,
        label: "Grid",
    },
    LayoutOption {
        value: LayoutId::Orbit,
        label: "Orbit",
    },
    LayoutOption {
        value: LayoutId::Radial,
        label: "Radial",
    },
];

pub const LAYOUT_IDS: [LayoutId; 5] = [
    LayoutId::Cluster,
    LayoutId::Rings,
    LayoutId::Grid,
    LayoutId::Orbit,
    LayoutId::Radial,
];

/// The size of the stage, React's `Box` (renamed: `Box` is Rust's heap pointer).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StageBox {
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Guide {
    Ellipse { x: f64, y: f64, rx: f64, ry: f64 },
    Line { x1: f64, y1: f64, x2: f64, y2: f64 },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Arrangement {
    pub places: HashMap<&'static str, Place>,
    pub guides: Vec<Guide>,
}

/// The room kept round the nodes, so no node touches the edge of the stage.
pub const STAGE_PAD_PX: f64 = 22.0;

const DEGREE: f64 = PI / 180.0;

const FULL_TURN: f64 = 360.0;

fn clamp(value: f64, min: f64, max: f64) -> f64 {
    let at_least_min = value.max(min);
    at_least_min.min(max)
}

/// The same node always lands on the same offset, so a layout never shuffles between two renders.
fn jitter_of(seed: &str, span: f64) -> f64 {
    let hash = hash_of(seed);
    let thousandth = hash % 1000;
    let share = f64::from(thousandth) / 1000.0;
    let centred = share * 2.0 - 1.0;
    centred * span
}

fn point_on_ellipse(center: Place, rx: f64, ry: f64, degrees: f64) -> Place {
    let angle = degrees * DEGREE;
    let offset_x = rx * angle.cos();
    let offset_y = ry * angle.sin();
    Place {
        x: center.x + offset_x,
        y: center.y + offset_y,
    }
}

fn ellipse_guide(center: Place, rx: f64, ry: f64) -> Guide {
    Guide::Ellipse {
        x: center.x,
        y: center.y,
        rx,
        ry,
    }
}

struct Radii {
    rx: f64,
    ry: f64,
}

/// A wide stage gets wide rings, up to twice as wide as tall, so the room beside the rings is used.
fn radii_of(inner: StageBox) -> Radii {
    let ry = inner.height / 2.0;
    let widest = ry * 2.0;
    let half_width = inner.width / 2.0;
    let rx = half_width.min(widest);
    Radii { rx, ry }
}

fn center_of(inner: StageBox) -> Place {
    Place {
        x: inner.width / 2.0,
        y: inner.height / 2.0,
    }
}

fn side_of(slot: usize) -> f64 {
    if slot == 0 {
        return -1.0;
    }
    1.0
}

fn degrees_of_account(index: usize, first: f64) -> f64 {
    let account_count = ACCOUNTS.len() as f64;
    let side_turn = FULL_TURN / account_count;
    let turn = index as f64 * side_turn;
    first + turn
}

/// Under this width the clusters stand two across and three down, so each keeps room for its
/// contacts.
const NARROW_CLUSTER_PX: f64 = 360.0;

const CLUSTER_ANGLES: [f64; 2] = [145.0, 35.0];

struct Grid {
    columns: usize,
    rows: usize,
}

fn cluster_grid_of(inner: StageBox) -> Grid {
    if inner.width < NARROW_CLUSTER_PX {
        return Grid {
            columns: 2,
            rows: 3,
        };
    }
    Grid {
        columns: 3,
        rows: 2,
    }
}

fn cluster_of(inner: StageBox) -> Arrangement {
    let Grid { columns, rows } = cluster_grid_of(inner);
    let cell_width = inner.width / columns as f64;
    let cell_height = inner.height / rows as f64;
    let room = cell_width.min(cell_height);
    let spread = clamp(room * 0.34, 38.0, 46.0);
    let territory = spread + 18.0;
    let mut places = HashMap::new();
    let mut guides = Vec::new();
    for (index, account) in ACCOUNTS.iter().enumerate() {
        let column = index % columns;
        let row = index / columns;
        let seed_x = format!("{}-x", account.id);
        let seed_y = format!("{}-y", account.id);
        let drift_x = jitter_of(&seed_x, cell_width * 0.05);
        let drift_y = jitter_of(&seed_y, cell_height * 0.04);
        let cell_x = (column as f64 + 0.5) * cell_width;
        let cell_y = (row as f64 + 0.5) * cell_height;
        let lift = spread * 0.3;
        let home = Place {
            x: cell_x + drift_x,
            y: cell_y + drift_y - lift,
        };
        places.insert(account.id, home);
        for (slot, contact) in contacts_of(account.id).into_iter().enumerate() {
            let Some(angle) = CLUSTER_ANGLES.get(slot) else {
                continue;
            };
            let turn = jitter_of(contact.id, 9.0);
            let degrees = angle + turn;
            let place = point_on_ellipse(home, spread, spread, degrees);
            places.insert(contact.id, place);
        }
        let middle = Place {
            x: home.x,
            y: home.y + spread * 0.33,
        };
        guides.push(ellipse_guide(middle, territory, territory));
    }
    Arrangement { places, guides }
}

const RING_SLOT_TURN: f64 = 14.0;

fn rings_of(inner: StageBox) -> Arrangement {
    let center = center_of(inner);
    let Radii { rx, ry } = radii_of(inner);
    let inner_rx = rx * 0.5;
    let inner_ry = ry * 0.5;
    let mut places = HashMap::new();
    for (index, account) in ACCOUNTS.iter().enumerate() {
        let degrees = degrees_of_account(index, -90.0);
        let home = point_on_ellipse(center, inner_rx, inner_ry, degrees);
        places.insert(account.id, home);
        for (slot, contact) in contacts_of(account.id).into_iter().enumerate() {
            let turn = side_of(slot) * RING_SLOT_TURN;
            let outer = point_on_ellipse(center, rx, ry, degrees + turn);
            places.insert(contact.id, outer);
        }
    }
    let guides = vec![
        ellipse_guide(center, inner_rx, inner_ry),
        ellipse_guide(center, rx, ry),
    ];
    Arrangement { places, guides }
}

const GRID_COLUMN_SHARES: [f64; 3] = [0.14, 0.5, 0.86];

fn grid_of(inner: StageBox) -> Arrangement {
    let row_height = inner.height / ACCOUNTS.len() as f64;
    let mut places = HashMap::new();
    for (index, account) in ACCOUNTS.iter().enumerate() {
        let y = (index as f64 + 0.5) * row_height;
        let account_x = inner.width * GRID_COLUMN_SHARES[0];
        places.insert(account.id, Place { x: account_x, y });
        for (slot, contact) in contacts_of(account.id).into_iter().enumerate() {
            let Some(share) = GRID_COLUMN_SHARES.get(slot + 1) else {
                continue;
            };
            let x = inner.width * share;
            places.insert(contact.id, Place { x, y });
        }
    }
    Arrangement {
        places,
        guides: Vec::new(),
    }
}

const SATELLITE_TURN: f64 = 50.0;

fn orbit_of(inner: StageBox) -> Arrangement {
    let center = center_of(inner);
    let Radii { rx, ry } = radii_of(inner);
    let orbit_rx = rx * 0.68;
    let orbit_ry = ry * 0.68;
    let satellite = clamp(ry * 0.34, 40.0, 48.0);
    let mut places = HashMap::new();
    let mut guides = vec![ellipse_guide(center, orbit_rx, orbit_ry)];
    for (index, account) in ACCOUNTS.iter().enumerate() {
        let degrees = degrees_of_account(index, -90.0);
        let home = point_on_ellipse(center, orbit_rx, orbit_ry, degrees);
        places.insert(account.id, home);
        guides.push(ellipse_guide(home, satellite, satellite));
        for (slot, contact) in contacts_of(account.id).into_iter().enumerate() {
            let turn = side_of(slot) * SATELLITE_TURN;
            let place = point_on_ellipse(home, satellite, satellite, degrees + turn);
            places.insert(contact.id, place);
        }
    }
    Arrangement { places, guides }
}

const RADIAL_FIRST_DEGREES: f64 = -60.0;

const RADIAL_SLOT_TURN: f64 = 11.0;

fn radial_of(inner: StageBox) -> Arrangement {
    let center = center_of(inner);
    let Radii { rx, ry } = radii_of(inner);
    let near_rx = rx * 0.4;
    let near_ry = ry * 0.4;
    let mut places = HashMap::new();
    let mut guides = Vec::new();
    for (index, account) in ACCOUNTS.iter().enumerate() {
        let degrees = degrees_of_account(index, RADIAL_FIRST_DEGREES);
        let near = point_on_ellipse(center, near_rx, near_ry, degrees);
        let far = point_on_ellipse(center, rx, ry, degrees);
        places.insert(account.id, near);
        guides.push(Guide::Line {
            x1: center.x,
            y1: center.y,
            x2: far.x,
            y2: far.y,
        });
        for (slot, contact) in contacts_of(account.id).into_iter().enumerate() {
            let turn = side_of(slot) * RADIAL_SLOT_TURN;
            let outer = point_on_ellipse(center, rx, ry, degrees + turn);
            places.insert(contact.id, outer);
        }
    }
    Arrangement { places, guides }
}

fn arranged(layout: LayoutId, inner: StageBox) -> Arrangement {
    match layout {
        LayoutId::Cluster => cluster_of(inner),
        LayoutId::Rings => rings_of(inner),
        LayoutId::Grid => grid_of(inner),
        LayoutId::Orbit => orbit_of(inner),
        LayoutId::Radial => radial_of(inner),
    }
}

fn shifted_guide(guide: &Guide) -> Guide {
    match *guide {
        Guide::Ellipse { x, y, rx, ry } => Guide::Ellipse {
            x: x + STAGE_PAD_PX,
            y: y + STAGE_PAD_PX,
            rx,
            ry,
        },
        Guide::Line { x1, y1, x2, y2 } => Guide::Line {
            x1: x1 + STAGE_PAD_PX,
            y1: y1 + STAGE_PAD_PX,
            x2: x2 + STAGE_PAD_PX,
            y2: y2 + STAGE_PAD_PX,
        },
    }
}

fn shifted_place(place: &Place) -> Place {
    Place {
        x: place.x + STAGE_PAD_PX,
        y: place.y + STAGE_PAD_PX,
    }
}

pub fn arrangement_of(layout: LayoutId, stage: StageBox) -> Arrangement {
    let room = STAGE_PAD_PX * 2.0;
    let inner_width = stage.width - room;
    let inner_height = stage.height - room;
    let inner = StageBox {
        width: inner_width.max(1.0),
        height: inner_height.max(1.0),
    };
    let raw = arranged(layout, inner);
    let shifted = raw
        .places
        .iter()
        .map(|(id, place)| (*id, shifted_place(place)));
    let places = shifted.collect();
    let guides = raw.guides.iter().map(shifted_guide).collect();
    Arrangement { places, guides }
}

pub fn layout_name_of(layout: LayoutId) -> &'static str {
    let option = LAYOUT_OPTIONS
        .iter()
        .find(|candidate| candidate.value == layout);
    let Some(option) = option else {
        return "";
    };
    option.label
}
