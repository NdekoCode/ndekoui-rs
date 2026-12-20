//! Scattered tiles on both sides of a hero, a few of them lighting up in
//! turn, as `app/_home/tile-field.tsx` draws them.

use leptos::prelude::*;
use ndekoui_leptos::cn;

const COLUMNS: u32 = 8;

const ROWS: u32 = 11;

const SHOWN_BELOW: f64 = 0.34;

const GLOWING_BELOW: f64 = 0.14;

const GLOW_CYCLE_SECONDS: f64 = 7.0;

/// What a tile's glow adds to its side's seed, so it is drawn apart from
/// the tile's presence.
const GLOW_SEED: u32 = 11;

/// How many values the hash can take.
const HASH_RANGE: f64 = 4_294_967_296.0;

#[derive(Clone, Copy)]
enum Side {
    Left,
    Right,
}

impl Side {
    fn seed(self) -> u32 {
        match self {
            Self::Left => 3,
            Self::Right => 7,
        }
    }

    fn mask(self) -> &'static str {
        match self {
            Self::Left => "left-0 mask-r-from-30% mask-b-from-40%",
            Self::Right => "right-0 mask-l-from-30% mask-b-from-40%",
        }
    }
}

struct Tile {
    row: u32,
    column: u32,
    /// When the tile's glow starts, for a tile that glows.
    glow_delay: Option<f64>,
}

/// Integer hash in [0, 1): ndekoui's, with the wrapping products of
/// `Math.imul`, so the tiles fall in the same places.
fn hash_of(first: u32, second: u32, third: u32) -> f64 {
    let mut hash = (first + 1).wrapping_mul(374_761_393);
    hash ^= (second + 1).wrapping_mul(668_265_263);
    hash ^= (third + 1).wrapping_mul(1_274_126_177);
    let shifted = hash >> 13;
    hash = (hash ^ shifted).wrapping_mul(1_274_126_177);
    hash ^= hash >> 16;
    f64::from(hash) / HASH_RANGE
}

fn glow_delay_of(seed: u32, row: u32, column: u32) -> Option<f64> {
    let glow = hash_of(seed + GLOW_SEED, row, column);
    let is_glowing = glow < GLOWING_BELOW;
    if !is_glowing {
        return None;
    }
    Some(glow * GLOW_CYCLE_SECONDS * 6.0)
}

fn tiles_of(side: Side) -> Vec<Tile> {
    let seed = side.seed();
    let mut tiles = Vec::new();
    for row in 0..ROWS {
        for column in 0..COLUMNS {
            let presence = hash_of(seed, row, column);
            let is_shown = presence < SHOWN_BELOW;
            if !is_shown {
                continue;
            }
            tiles.push(Tile {
                row,
                column,
                glow_delay: glow_delay_of(seed, row, column),
            });
        }
    }
    tiles
}

fn placement_of(tile: &Tile) -> String {
    let row = tile.row + 1;
    let column = tile.column + 1;
    format!("grid-row-start:{row};grid-column-start:{column}")
}

fn tile_view_of(tile: Tile) -> impl IntoView {
    let placement = placement_of(&tile);
    let glow = tile.glow_delay.map(|delay| {
        let style = format!("animation-delay:{delay:.2}s");
        view! {
            <span
                style=style
                class="bg-primary/12 ring-primary/25 animate-tile-glow absolute inset-0 rounded-[inherit] opacity-0 ring-1 motion-reduce:hidden"
            ></span>
        }
    });
    view! {
        <span
            style=placement
            class="bg-card/70 hairline-ring ring-foreground/[0.06] dark:ring-foreground/[0.08] relative rounded-[0.7rem] shadow-[0_1px_2px_rgb(0_0_0/0.03)] dark:bg-transparent dark:shadow-none"
        >
            {glow}
        </span>
    }
}

fn side_view_of(side: Side) -> impl IntoView {
    let classes = cn(&[
        "absolute top-0 grid grid-cols-[repeat(8,2.5rem)] grid-rows-[repeat(11,2.5rem)] gap-2",
        side.mask(),
    ]);
    let tiles = tiles_of(side).into_iter().map(tile_view_of);
    view! { <div class=classes>{tiles.collect_view()}</div> }
}

#[component]
pub fn TileField(class: &'static str) -> impl IntoView {
    let classes = cn(&[
        "pointer-events-none absolute inset-x-0 mx-auto hidden max-w-[88rem] lg:block",
        class,
    ]);
    view! {
        <div aria-hidden="true" class=classes>
            {side_view_of(Side::Left)}
            {side_view_of(Side::Right)}
        </div>
    }
}
