use dioxus::prelude::*;
use ndekoui_dioxus::icons::CheckIcon;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::motion_number::MotionNumber;
use crate::components::motion_word_roll::WordRoll;
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::use_timeouts::use_timeouts;
use crate::components::agent_run::{SeriesSlot, series_color_of};
use crate::components::demonstration::spoken_unless;
use crate::components::seeded::hash_of;
use crate::components::card::Card;
use crate::components::live_region::LiveRegion;
use crate::components::segments::{Segment, Segments};

use self::parts::sample_note::SampleNote;
use self::parts::use_card_demo::use_card_demo;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DoneProject {
    pub id: &'static str,
    pub name: &'static str,
    /// The colour of the project's tiles and of its dot in the legend.
    pub series: SeriesSlot,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DoneRange {
    pub id: &'static str,
    /// The word on the switch, and the words that end the headline:
    /// "Week", "this week".
    pub label: &'static str,
    pub phrase: &'static str,
    /// Tasks done per project id over the range.
    pub done: Vec<(&'static str, u32)>,
}

const PILE_WIDTH: f64 = 260.0;

const TILE_GAP: f64 = 2.0;

/// A row sits a little into the one under it, the way loose tiles settle.
const ROW_RISE: f64 = 0.9;

/// Rotated tiles dip under their own base line: the pile rests this far
/// above the floor so no corner is cut.
const FLOOR_PX: f64 = 3.0;

/// A wider heap for more tiles: its first row grows with the square root
/// of the count.
const HEAP_SPREAD: f64 = 2.6;

/// A month of a busy team would bury the card: the heap stops growing
/// here, the headline keeps the real count.
const MAX_TILES: usize = 90;

/// A tile shifts by up to 2px and leans by up to 7 degrees.
const NUDGE_STEPS: u32 = 5;

const LEAN_STEPS: u32 = 15;

const LEAN_SHIFT: u32 = 4;

const CORNER_SHARE: f64 = 0.28;

const DROP_SPREAD_MS: f64 = 520.0;

const DROP_STEP_MS: f64 = 60.0;

const DRAIN_STEP_MS: f64 = 30.0;

const DRAIN_MS: u64 = 440;

const TILE: &str = "gem-plate absolute bottom-0 left-0 flex items-center justify-center transition-[translate,opacity] duration-500 ease-(--ease-in-out-strong)";

/// The heap is laid out on a fixed width: a narrow card shows its middle,
/// where every tile lands, and clips the empty sides.
const PILE_FRAME: &str = "flex flex-col items-center overflow-hidden";

const DROPPED_IN: &str = "starting:-translate-y-36 starting:opacity-0";

const DRAINED: &str = "translate-y-12 opacity-0 duration-300";

#[derive(Clone, Copy, Debug, PartialEq)]
struct TilePlace {
    x: f64,
    y: f64,
    turn: i64,
    row: usize,
}

fn tile_size_of(count: usize) -> f64 {
    if count <= 6 {
        return 30.0;
    }
    if count <= 24 {
        return 22.0;
    }
    if count <= 48 {
        return 16.0;
    }
    12.0
}

fn first_row_of(count: usize, size: f64) -> usize {
    let step = size + TILE_GAP;
    let most_columns = (PILE_WIDTH / step).floor();
    let tile_count = count as f64;
    let scaled = tile_count * HEAP_SPREAD;
    let spread = scaled.sqrt();
    let wanted = spread.ceil();
    let fitting = wanted.min(most_columns);
    let at_least_one = fitting.max(1.0);
    at_least_one as usize
}

/// A whole number spread evenly around zero: 5 steps give -2 to 2.
fn centred_on(bits: u32, steps: u32) -> i64 {
    let half = i64::from(steps / 2);
    let within = i64::from(bits % steps);
    within - half
}

/// A tile leans and shifts by a few pixels drawn from its place, the same
/// on the server and in the browser.
fn place_of(count: usize, row: usize, column: usize, row_start: f64, size: f64) -> TilePlace {
    let key = format!("{count}-{row}-{column}");
    let seed = hash_of(&key);
    let lean_bits = seed >> LEAN_SHIFT;
    let nudge = centred_on(seed, NUDGE_STEPS);
    let turn = centred_on(lean_bits, LEAN_STEPS);
    let step = size + TILE_GAP;
    let column_number = column as f64;
    let offset = column_number * step;
    let rise = size * ROW_RISE;
    let in_row = row_start + offset;
    let shift = nudge as f64;
    let x = in_row + shift;
    let row_number = row as f64;
    let y = row_number * rise;
    TilePlace { x, y, turn, row }
}

/// Where each tile of a heap rests, worked out once from the count: rows
/// centred on the floor, each one tile shorter than the row under it.
/// Nothing is simulated while the tiles fall.
fn pile_of(count: usize, size: f64) -> Vec<TilePlace> {
    let mut places = Vec::new();
    let step = size + TILE_GAP;
    let mut row_length = first_row_of(count, size);
    let mut row = 0;
    let mut left = count;
    while left > 0 {
        let in_row = row_length.min(left);
        let tiles_in_row = in_row as f64;
        let span = tiles_in_row * step;
        let row_width = span - TILE_GAP;
        let free = PILE_WIDTH - row_width;
        let row_start = free / 2.0;
        for column in 0..in_row {
            let place = place_of(count, row, column, row_start, size);
            places.push(place);
        }
        let shorter = row_length.saturating_sub(1);
        left -= in_row;
        row += 1;
        row_length = shorter.max(1);
    }
    places
}

fn done_of(range: &DoneRange, project_id: &str) -> u32 {
    let found = range.done.iter().find(|(id, _)| *id == project_id);
    let count = found.map(|(_, count)| *count);
    count.unwrap_or(0)
}

fn total_of(range: &DoneRange, projects: &[DoneProject]) -> u32 {
    let mut total = 0;
    for project in projects {
        total += done_of(range, project.id);
    }
    total
}

/// One series per tile, the projects taking turns, so the heap mixes their
/// colours the way a week mixes their tasks.
fn tile_series_of(range: &DoneRange, projects: &[DoneProject]) -> Vec<SeriesSlot> {
    let mut left: Vec<u32> = projects
        .iter()
        .map(|project| done_of(range, project.id))
        .collect();
    let mut series = Vec::new();
    let mut has_left = true;
    while has_left {
        if series.len() >= MAX_TILES {
            break;
        }
        has_left = false;
        for (index, project) in projects.iter().enumerate() {
            if left[index] > 0 {
                left[index] -= 1;
                series.push(project.series);
                has_left = true;
            }
        }
    }
    series.truncate(MAX_TILES);
    series
}

fn drop_delay_of(index: usize, count: usize) -> f64 {
    let at_least_one = count.max(1);
    let tiles = at_least_one as f64;
    let even = DROP_SPREAD_MS / tiles;
    let step = even.min(DROP_STEP_MS);
    let position = index as f64;
    position * step
}

fn delay_of(place: &TilePlace, index: usize, count: usize, is_draining: bool) -> f64 {
    if is_draining {
        let row_number = place.row as f64;
        return row_number * DRAIN_STEP_MS;
    }
    drop_delay_of(index, count)
}

fn task_word_of(count: u32) -> &'static str {
    if count == 1 {
        return "task done";
    }
    "tasks done"
}

fn drain_time_of(should_reduce_motion: bool) -> u64 {
    if should_reduce_motion {
        return 0;
    }
    DRAIN_MS
}

fn class_if(is_on: bool, classes: &'static str) -> &'static str {
    if is_on {
        return classes;
    }
    ""
}

/// One tile of a heap, where it rests.
#[derive(Clone, Debug, PartialEq)]
struct Tile {
    key: String,
    index: usize,
    count: usize,
    size: f64,
    place: TilePlace,
    series: SeriesSlot,
}

fn tiles_of(range_id: &str, series: &[SeriesSlot]) -> Vec<Tile> {
    let count = series.len();
    let size = tile_size_of(count);
    let places = pile_of(count, size);
    let mut tiles = Vec::new();
    for (index, place) in places.into_iter().enumerate() {
        let key = format!("{range_id}-{index}");
        let slot = series[index];
        let tile = Tile {
            key,
            index,
            count,
            size,
            place,
            series: slot,
        };
        tiles.push(tile);
    }
    tiles
}

fn tile_style_of(tile: &Tile, is_draining: bool) -> String {
    let gem = series_color_of(tile.series);
    let size = tile.size;
    let radius = size * CORNER_SHARE;
    let lift = tile.place.y + FLOOR_PX;
    let x = tile.place.x;
    let turn = tile.place.turn;
    let delay = delay_of(&tile.place, tile.index, tile.count, is_draining);
    format!(
        "--gem:{gem};width:{size}px;height:{size}px;border-radius:{radius}px;transform:translate({x}px, -{lift}px) rotate({turn}deg);transition-delay:{delay}ms"
    )
}

fn tile_class_of(has_dropped: bool, is_draining: bool) -> String {
    let dropped = class_if(has_dropped, DROPPED_IN);
    let drained = class_if(is_draining, DRAINED);
    cn(&[TILE, dropped, drained])
}

/// The heap of tiles of the range shown. The tiles fall away through the
/// floor before the next range lands; the heap the card starts with is
/// there and does not fall in.
#[component]
fn Pile(tiles: Vec<Tile>, is_draining: bool, has_dropped: bool) -> Element {
    let tile_class = tile_class_of(has_dropped, is_draining);
    rsx! {
        div {
            "aria-hidden": "true",
            class: "relative h-32 w-[16.25rem] shrink-0 overflow-hidden",
            for tile in tiles {
                span {
                    key: "{tile.key}",
                    style: tile_style_of(&tile, is_draining),
                    class: tile_class.clone(),
                    if tile.size >= 22.0 {
                        CheckIcon { stroke_width: 2.5, class: "size-3" }
                    }
                }
            }
        }
    }
}

fn range_of(ranges: &[DoneRange], range_id: &str) -> Option<DoneRange> {
    let found = ranges.iter().find(|range| range.id == range_id);
    found.cloned()
}

/// The tasks a team finished over a range, as a heap of tiles in the
/// colours of their projects. A switch picks the range: the heap drains
/// through the floor and the next one falls in.
#[component]
fn DonePile(
    projects: Vec<DoneProject>,
    ranges: Vec<DoneRange>,
    #[props(into)] range_id: String,
    on_range_change: EventHandler<String>,
    /// Says the counts are made up. Leave it out for real counts.
    #[props(into)]
    note: Option<String>,
    #[props(into)] class: Option<String>,
) -> Element {
    let title_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut shown_id = use_signal(|| range_id.clone());
    let mut has_dropped = use_signal(|| false);
    let timeouts = use_timeouts();
    let current_shown = shown_id();
    let is_draining = range_id != current_shown;
    let reduces_motion = should_reduce_motion();
    // Effects run after mount, and never on the server.
    use_effect(use_reactive!(|is_draining, range_id, reduces_motion| {
        timeouts.clear_all();
        if !is_draining {
            return;
        }
        let wait = drain_time_of(reduces_motion);
        let target = range_id.clone();
        let land = move || {
            shown_id.set(target);
            has_dropped.set(true);
        };
        timeouts.schedule(land, wait);
    }));
    let Some(shown) = range_of(&ranges, &current_shown) else {
        return rsx! {};
    };
    let total = total_of(&shown, &projects);
    let series = tile_series_of(&shown, &projects);
    let tiles = tiles_of(shown.id, &series);
    let segments: Vec<Segment> = ranges
        .iter()
        .map(|range| Segment::new(range.id, range.label))
        .collect();
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&["@container w-full gap-4 p-5", &caller_classes]);
    let labelled_by = title_id.clone();
    let total_value = f64::from(total);
    let task_word = task_word_of(total);
    rsx! {
        Card { role: "group", aria_labelledby: labelled_by, class: classes,
            div { class: "flex flex-wrap items-center justify-between gap-x-3 gap-y-2",
                div { class: "flex min-w-0 items-baseline gap-2",
                    h3 { id: title_id, class: "text-sm font-medium", "Done" }
                    if let Some(text) = note {
                        SampleNote { text, class: "truncate" }
                    }
                }
                Segments {
                    value: range_id,
                    segments,
                    on_value_change: on_range_change,
                    label: "Range",
                    class: "@max-2xs:w-full",
                }
            }
            div { class: PILE_FRAME,
                Pile { tiles, is_draining, has_dropped: has_dropped() }
                p { class: "hairline-t border-foreground/15 flex w-full flex-wrap items-baseline justify-center gap-x-1.5 pt-3 text-[13px]",
                    MotionNumber {
                        value: total_value,
                        class: "text-[28px] leading-8 font-semibold",
                    }
                    span { "{task_word}" }
                    WordRoll { text: shown.phrase, class: "text-muted-foreground" }
                }
            }
            ul { class: "flex flex-wrap justify-center gap-x-4 gap-y-1",
                for project in projects.iter() {
                    LegendRow {
                        key: "{project.id}",
                        project: project.clone(),
                        count: done_of(&shown, project.id),
                    }
                }
            }
        }
    }
}

#[component]
fn LegendRow(project: DoneProject, count: u32) -> Element {
    let color = series_color_of(project.series);
    let dot_style = format!("background-color:{color}");
    rsx! {
        li { class: "flex items-center gap-1.5 text-xs",
            span {
                "aria-hidden": "true",
                style: dot_style,
                class: "size-2 rounded-full",
            }
            "{project.name}"
            span { class: "text-muted-foreground tabular-nums", "{count}" }
        }
    }
}

fn projects() -> Vec<DoneProject> {
    vec![
        DoneProject {
            id: "website",
            name: "Website",
            series: SeriesSlot::One,
        },
        DoneProject {
            id: "mobile",
            name: "Mobile app",
            series: SeriesSlot::Two,
        },
        DoneProject {
            id: "billing",
            name: "Billing",
            series: SeriesSlot::Three,
        },
    ]
}

fn ranges() -> Vec<DoneRange> {
    vec![
        DoneRange {
            id: "today",
            label: "Today",
            phrase: "today",
            done: vec![("website", 2), ("mobile", 2), ("billing", 1)],
        },
        DoneRange {
            id: "week",
            label: "Week",
            phrase: "this week",
            done: vec![("website", 7), ("mobile", 6), ("billing", 4)],
        },
        DoneRange {
            id: "month",
            label: "Month",
            phrase: "this month",
            done: vec![("website", 26), ("mobile", 21), ("billing", 15)],
        },
    ]
}

const FIRST_RANGE_ID: &str = "week";

fn announcement_of(range_id: &str) -> String {
    let all = ranges();
    let Some(range) = range_of(&all, range_id) else {
        return String::new();
    };
    let total = total_of(&range, &projects());
    let word = task_word_of(total);
    format!("{total} {word} {}", range.phrase)
}

/// A heap of finished tasks: each range drains the heap through the floor
/// and drops a new one in, tile by tile, in the colours of the projects.
/// The demonstration walks through the ranges.
#[component]
pub fn Card09() -> Element {
    let mut range_id = use_signal(|| FIRST_RANGE_ID.to_string());
    let demo = use_card_demo(
        vec![
            AutoplayStep::new(2600.0, move || range_id.set("month".to_string())),
            AutoplayStep::new(3400.0, move || range_id.set("today".to_string())),
            AutoplayStep::new(3000.0, move || range_id.set(FIRST_RANGE_ID.to_string())),
        ],
        AutoplayOptions::new().loop_after(600.0),
    );
    let current = range_id();
    let announcement = announcement_of(&current);
    let is_autoplaying = demo.is_autoplaying();
    let message = spoken_unless(is_autoplaying, &announcement).to_string();
    rsx! {
        div {
            class: "min-h-[18rem] w-full max-w-[22rem]",
            "data-ndekoui-autoplay": demo.autoplay_mark(),
            "data-ndekoui-kept-height": demo.kept_mark(),
            onmounted: move |event| demo.on_mounted(event),
            DonePile {
                projects: projects(),
                ranges: ranges(),
                range_id: current,
                on_range_change: move |next: String| range_id.set(next),
                note: "Illustrative",
            }
            LiveRegion { message }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
