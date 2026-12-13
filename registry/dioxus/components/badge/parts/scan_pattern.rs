//! The cells of a code drawn from a text, each with the way it falls into
//! the badge under the code and the way it grows back.

use crate::components::lib::seeded::hash_of;

/// The code's modules across and down.
pub const GRID: i32 = 15;

/// An eye is the mark at a corner of a code: a ring of modules round an
/// empty ring and a dot.
const EYE: i32 = 5;

const EYE_MARGIN: i32 = 1;

const DATA_DENSITY_PERCENT: u32 = 50;

/// The padding of the card round the code and the gap under it, in
/// modules: the grains need them to know how far the badge is.
pub const CARD_PADDING: f64 = 1.25;

pub const BADGE_GAP: f64 = 1.25;

/// A grain ends this far into the badge, where the badge hides it.
const SINK: f64 = 0.9;

const LAND_AT: f64 = GRID as f64 + CARD_PADDING + BADGE_GAP + SINK;

/// The longest fall, from the top row, in milliseconds. A nearer grain
/// falls for less, as under gravity.
const FALL_MS: f64 = 700.0;

/// The bottom row sets off first and the top row this long after it.
const POUR_SPAN_MS: f64 = 520.0;

const POUR_JITTER_MS: f64 = 140.0;

/// The cells grow back from the top left corner to the bottom right one in
/// this span.
const GROW_SPAN_MS: f64 = 600.0;

const GROW_JITTER_MS: f64 = 80.0;

/// How far to the middle of the code a grain drifts on its way down, so
/// the cells gather into a stream.
const FUNNEL: f64 = 0.6;

/// One cell of the code and its fall.
#[derive(Clone, Copy, PartialEq)]
pub struct Grain {
    pub col: i32,
    pub row: i32,
    /// How far the grain travels across, in modules, to reach the stream.
    pub fall_x: f64,
    /// How far it travels down, in modules, to reach the badge.
    pub fall_y: f64,
    pub fall_ms: f64,
    /// When it sets off, counted from the moment the code is scanned.
    pub pour_delay_ms: f64,
    /// When it starts to grow back, counted from the moment the code is
    /// ready again.
    pub grow_delay_ms: f64,
}

#[derive(Clone, Copy)]
struct Spot {
    col: i32,
    row: i32,
}

#[derive(Clone, Copy)]
struct Offsets {
    across: i32,
    down: i32,
}

const EYE_CORNERS: [Spot; 3] = [
    Spot { col: 0, row: 0 },
    Spot {
        col: GRID - EYE,
        row: 0,
    },
    Spot {
        col: 0,
        row: GRID - EYE,
    },
];

fn hundredths_of(value: f64) -> f64 {
    let scaled = value * 100.0;
    let rounded = scaled.round();
    rounded / 100.0
}

fn offsets_in(corner: Spot, spot: Spot) -> Offsets {
    Offsets {
        across: spot.col - corner.col,
        down: spot.row - corner.row,
    }
}

fn is_inside_box(offsets: Offsets, from: i32, to: i32) -> bool {
    let is_inside_across = offsets.across >= from && offsets.across < to;
    let is_inside_down = offsets.down >= from && offsets.down < to;
    is_inside_across && is_inside_down
}

fn eye_holding(spot: Spot, margin: i32) -> Option<Spot> {
    let reach = EYE + margin;
    EYE_CORNERS.into_iter().find(|corner| {
        let offsets = offsets_in(*corner, spot);
        is_inside_box(offsets, -margin, reach)
    })
}

fn is_on_eye_ring(offsets: Offsets) -> bool {
    let last = EYE - 1;
    let is_edge_across = offsets.across == 0 || offsets.across == last;
    let is_edge_down = offsets.down == 0 || offsets.down == last;
    is_edge_across || is_edge_down
}

fn is_eye_dot(offsets: Offsets) -> bool {
    let middle = (EYE - 1) / 2;
    let is_middle_across = offsets.across == middle;
    let is_middle_down = offsets.down == middle;
    is_middle_across && is_middle_down
}

fn is_data_module(value: &str, spot: Spot) -> bool {
    let key = format!("{value}:{}:{}", spot.col, spot.row);
    let hash = hash_of(&key);
    let share = (hash >> 11) % 100;
    share < DATA_DENSITY_PERCENT
}

fn is_filled(value: &str, spot: Spot) -> bool {
    let eye = eye_holding(spot, 0);
    if let Some(eye) = eye {
        let offsets = offsets_in(eye, spot);
        let is_ring = is_on_eye_ring(offsets);
        let is_dot = is_eye_dot(offsets);
        return is_ring || is_dot;
    }
    let is_beside_eye = eye_holding(spot, EYE_MARGIN).is_some();
    if is_beside_eye {
        return false;
    }
    is_data_module(value, spot)
}

/// A steady number between 0 and 1 for a spot, so a grain never changes
/// its mind between two renders.
fn jitter_of(value: &str, spot: Spot) -> f64 {
    let key = format!("{value}|{}|{}|grain", spot.col, spot.row);
    let hash = hash_of(&key);
    let thousandths = (hash >> 6) % 1000;
    f64::from(thousandths) / 1000.0
}

fn grain_of(value: &str, spot: Spot) -> Grain {
    let jitter = jitter_of(value, spot);
    let grid = f64::from(GRID);
    let col = f64::from(spot.col);
    let row = f64::from(spot.row);
    let fall_y = LAND_AT - row;
    let middle = grid / 2.0;
    let towards_stream = middle - (col + 0.5);
    let nearness = fall_y / LAND_AT;
    let fall_share = nearness.sqrt();
    let fall_ms = (FALL_MS * fall_share).round();
    let last_row = grid - 1.0;
    let rows_below = (last_row - row) / last_row;
    let pour_by_row = rows_below * POUR_SPAN_MS;
    let pour_jitter = jitter * POUR_JITTER_MS;
    let pour_delay_ms = (pour_by_row + pour_jitter).round();
    let diagonal = (col + row) / (2.0 * last_row);
    let grow_by_place = diagonal * GROW_SPAN_MS;
    let grow_jitter = jitter * GROW_JITTER_MS;
    let grow_delay_ms = (grow_by_place + grow_jitter).round();
    let drift = towards_stream * FUNNEL;
    Grain {
        col: spot.col,
        row: spot.row,
        fall_x: hundredths_of(drift),
        fall_y: hundredths_of(fall_y),
        fall_ms,
        pour_delay_ms,
        grow_delay_ms,
    }
}

/// The cells of a code drawn from a text, each with the way it falls into
/// the badge and the way it grows back. The same text always gives the
/// same code, on the server and in the browser.
pub fn grains_of(value: &str) -> Vec<Grain> {
    let mut grains = Vec::new();
    for row in 0..GRID {
        for col in 0..GRID {
            let spot = Spot { col, row };
            if is_filled(value, spot) {
                grains.push(grain_of(value, spot));
            }
        }
    }
    grains
}
