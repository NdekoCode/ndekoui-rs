use leptos::prelude::*;
use ndekoui_leptos::icons::CheckIcon;
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::seeded::hash_of;
use crate::components::ui::card::Card;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::sample_note::SampleNote;
use super::parts::use_card_demo::use_card_demo;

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

#[component]
fn PileTile(
    tile: Tile,
    #[prop(into)] is_draining: Signal<bool>,
    #[prop(into)] has_dropped: Signal<bool>,
) -> impl IntoView {
    let has_glyph = tile.size >= 22.0;
    let style_tile = tile.clone();
    let style = move || {
        let draining = is_draining.get();
        tile_style_of(&style_tile, draining)
    };
    let classes = move || {
        let has_fallen_in = has_dropped.get();
        let draining = is_draining.get();
        let dropped = class_if(has_fallen_in, DROPPED_IN);
        let drained = class_if(draining, DRAINED);
        cn(&[TILE, dropped, drained])
    };
    view! {
        <span style=style class=classes>
            {has_glyph.then(|| view! { <CheckIcon stroke_width=2.5 class="size-3" /> })}
        </span>
    }
}

/// The heap of tiles of the range shown. The tiles fall away through the
/// floor before the next range lands; the heap the card starts with is
/// there and does not fall in.
#[component]
fn Pile(
    tiles: Memo<Vec<Tile>>,
    #[prop(into)] is_draining: Signal<bool>,
    #[prop(into)] has_dropped: Signal<bool>,
) -> impl IntoView {
    view! {
        <div aria-hidden="true" class="relative h-32 w-[16.25rem] shrink-0 overflow-hidden">
            <For each=move || tiles.get() key=|tile| tile.key.clone() let:tile>
                <PileTile tile=tile is_draining=is_draining has_dropped=has_dropped />
            </For>
        </div>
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
    #[prop(into)] range_id: Signal<String>,
    #[prop(into)] on_range_change: Callback<String>,
    /// Says the counts are made up. Leave it out for real counts.
    #[prop(into, optional)]
    note: Option<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let title_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let shown_id = RwSignal::new(range_id.get_untracked());
    let has_dropped = RwSignal::new(false);
    let is_draining = Signal::derive(move || range_id.get() != shown_id.get());
    let timeouts = use_timeouts();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let target = range_id.get();
        let draining = is_draining.get();
        let reduces_motion = should_reduce_motion.get();
        let wait = drain_time_of(reduces_motion);
        timeouts.clear_all();
        if !draining {
            return;
        }
        let land = move || {
            shown_id.set(target);
            has_dropped.set(true);
        };
        timeouts.schedule(land, wait);
    });
    let ranges = StoredValue::new(ranges);
    let projects = StoredValue::new(projects);
    let found = Memo::new(move |_| {
        let current = shown_id.get();
        ranges.with_value(|all| range_of(all, &current))
    });
    let has_range = move || found.with(Option::is_some);
    let shown = Memo::new(move |_| found.get().unwrap_or_default());
    let total = Memo::new(move |_| {
        let range = shown.get();
        projects.with_value(|all| total_of(&range, all))
    });
    let total_value = Signal::derive(move || f64::from(total.get()));
    let task_word = move || task_word_of(total.get());
    let phrase = Signal::derive(move || shown.with(|range| range.phrase.to_string()));
    let tiles = Memo::new(move |_| {
        shown.with(|range| {
            let series = projects.with_value(|all| tile_series_of(range, all));
            tiles_of(range.id, &series)
        })
    });
    let segments: Vec<Segment> = ranges.with_value(|all| {
        all.iter()
            .map(|range| Segment::new(range.id, range.label))
            .collect()
    });
    let segments = StoredValue::new(segments);
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&["@container w-full gap-4 p-5", &caller_classes])
    };
    let title_id = StoredValue::new(title_id);
    let note = StoredValue::new(note);
    let legend = move || {
        projects.with_value(|all| {
            all.iter()
                .map(|project| {
                    let color = series_color_of(project.series);
                    let dot_style = format!("background-color:{color}");
                    let project_id = project.id;
                    let count = move || shown.with(|range| done_of(range, project_id));
                    view! {
                        <li class="flex items-center gap-1.5 text-xs">
                            <span aria-hidden="true" style=dot_style class="size-2 rounded-full"></span>
                            {project.name}
                            <span class="text-muted-foreground tabular-nums">{count}</span>
                        </li>
                    }
                })
                .collect_view()
        })
    };
    view! {
        <Show when=has_range>
            <Card
                attr:role="group"
                attr:aria-labelledby=title_id.get_value()
                class=Signal::derive(classes)
            >
                <div class="flex flex-wrap items-center justify-between gap-x-3 gap-y-2">
                    <div class="flex min-w-0 items-baseline gap-2">
                        <h3 id=title_id.get_value() class="text-sm font-medium">
                            "Done"
                        </h3>
                        {note
                            .get_value()
                            .map(|text| view! { <SampleNote text=text class="truncate" /> })}
                    </div>
                    <Segments
                        value=range_id
                        segments=segments.get_value()
                        on_value_change=on_range_change
                        label="Range"
                        class="@max-2xs:w-full"
                    />
                </div>
                <div class=PILE_FRAME>
                    <Pile tiles=tiles is_draining=is_draining has_dropped=has_dropped />
                    <p class="hairline-t border-foreground/15 flex w-full flex-wrap items-baseline justify-center gap-x-1.5 pt-3 text-[13px]">
                        <MotionNumber value=total_value class="text-[28px] leading-8 font-semibold" />
                        <span>{task_word}</span>
                        <WordRoll text=phrase class="text-muted-foreground" />
                    </p>
                </div>
                <ul class="flex flex-wrap justify-center gap-x-4 gap-y-1">{legend}</ul>
            </Card>
        </Show>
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
pub fn Card09() -> impl IntoView {
    let range_id = RwSignal::new(FIRST_RANGE_ID.to_string());
    let steps = vec![
        AutoplayStep::new(2600.0, move || range_id.set("month".to_string())),
        AutoplayStep::new(3400.0, move || range_id.set("today".to_string())),
        AutoplayStep::new(3000.0, move || range_id.set(FIRST_RANGE_ID.to_string())),
    ];
    let options = AutoplayOptions::new().loop_after(600.0);
    let demo = use_card_demo(steps, options);
    let change_range = Callback::new(move |next: String| range_id.set(next));
    let message = Signal::derive(move || {
        let is_autoplaying = demo.is_autoplaying.get();
        let announcement = range_id.with(|current| announcement_of(current));
        spoken_unless(is_autoplaying, &announcement).to_string()
    });
    view! {
        <div node_ref=demo.node_ref class="min-h-[18rem] w-full max-w-[22rem]">
            <DonePile
                projects=projects()
                ranges=ranges()
                range_id=range_id
                on_range_change=change_range
                note="Illustrative"
            />
            <LiveRegion message=message />
        </div>
    }
}
