use gpui::{Empty, Role};
use ndekoui_gpui::icons::CheckIcon;
use ndekoui_gpui::prelude::*;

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
    pub series: SeriesSlot,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DoneRange {
    pub id: &'static str,
    pub label: &'static str,
    pub phrase: &'static str,
    pub done: Vec<(&'static str, u32)>,
}

const PILE_WIDTH: f64 = 260.0;

const TILE_GAP: f64 = 2.0;

const ROW_RISE: f64 = 0.9;

const FLOOR_PX: f64 = 3.0;

const HEAP_SPREAD: f64 = 2.6;

const MAX_TILES: usize = 90;

const NUDGE_STEPS: u32 = 5;

const LEAN_STEPS: u32 = 15;

const LEAN_SHIFT: u32 = 4;

const CORNER_SHARE: f64 = 0.28;

const DROP_SPREAD_MS: f64 = 520.0;

const DROP_STEP_MS: f64 = 60.0;

const DRAIN_STEP_MS: f64 = 30.0;

const DRAIN_MS: u64 = 440;

fn tile_look() -> Look {
    Look::new()
        .using(|look, vars| look.gem_plate(vars.color_or("gem", vars.current())))
        .absolute()
        .bottom_0()
        .left_0()
        .flex()
        .items_center()
        .justify_center()
        .transition(Moves::MOVE | Moves::OPACITY, 500, Curve::InOutStrong)
}

fn pile_frame_look() -> Look {
    Look::new()
        .flex()
        .flex_col()
        .items_center()
        .overflow_hidden()
}

fn dropped_in_look() -> Look {
    Look::new().starting(|look| look.translate_y(rems(-9.0)).opacity(0.0))
}

fn drained_look() -> Look {
    Look::new()
        .translate_y(rems(3.0))
        .opacity(0.0)
        .transition_duration(300)
}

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

fn centred_on(bits: u32, steps: u32) -> i64 {
    let half = i64::from(steps / 2);
    let within = i64::from(bits % steps);
    within - half
}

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

fn look_if(is_on: bool, looks: Look) -> Look {
    if is_on {
        return looks;
    }
    Look::new()
}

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

fn tile_style_of(tile: &Tile, is_draining: bool) -> Look {
    let gem = series_color_of(tile.series);
    let size = tile.size;
    let radius = size * CORNER_SHARE;
    let lift = tile.place.y + FLOOR_PX;
    let x = tile.place.x;
    let turn = tile.place.turn;
    let delay = delay_of(&tile.place, tile.index, tile.count, is_draining);
    Look::new()
        .var("gem", gem)
        .w(px(size as f32))
        .h(px(size as f32))
        .rounded(px(radius as f32))
        .translate(px(x as f32), -(px(lift as f32)))
        .rotate(turn as f32)
        .transition_delay(delay as u64)
}

fn tile_look_of(has_dropped: bool, is_draining: bool) -> Look {
    let dropped = look_if(has_dropped, dropped_in_look());
    let drained = look_if(is_draining, drained_look());
    cn([tile_look(), dropped, drained])
}

struct Pile {
    key: Key,
    tiles: Vec<Tile>,
    is_draining: bool,
    has_dropped: bool,
}

component!(Pile);

impl Pile {
    #[track_caller]
    pub fn new(tiles: Vec<Tile>) -> Self {
        Self {
            key: Key::here(),
            tiles,
            is_draining: false,
            has_dropped: false,
        }
    }

    pub fn is_draining(mut self, is_draining: bool) -> Self {
        self.is_draining = is_draining;
        self
    }

    pub fn has_dropped(mut self, has_dropped: bool) -> Self {
        self.has_dropped = has_dropped;
        self
    }
}

impl RenderOnce for Pile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            tiles,
            is_draining,
            has_dropped,
            ..
        } = self;

        let own_tile_look = tile_look_of(has_dropped, is_draining);
        div()
            .look(
                Look::new()
                    .relative()
                    .h_32()
                    .w(rems(16.25))
                    .flex_shrink_0()
                    .overflow_hidden(),
            )
            .data("aria-hidden", true)
            .children(tiles.into_iter().map(|tile| {
                div()
                    .id(tile.key.clone())
                    .look(cn([
                        tile_style_of(&tile, is_draining),
                        own_tile_look.clone(),
                    ]))
                    .when(tile.size >= 22.0, |parent| {
                        parent.child(
                            CheckIcon::new()
                                .look(Look::new().size_3())
                                .stroke_width(2.5),
                        )
                    })
            }))
    }
}

fn range_of(ranges: &[DoneRange], range_id: &str) -> Option<DoneRange> {
    let found = ranges.iter().find(|range| range.id == range_id);
    found.cloned()
}

struct DonePile {
    key: Key,
    projects: Vec<DoneProject>,
    ranges: Vec<DoneRange>,
    range_id: String,
    on_range_change: EventHandler<String>,
    note: Option<String>,
    look: Option<Look>,
}

component!(DonePile);

impl DonePile {
    #[track_caller]
    pub fn new(projects: Vec<DoneProject>, ranges: Vec<DoneRange>) -> Self {
        Self {
            key: Key::here(),
            projects,
            ranges,
            range_id: String::new(),
            on_range_change: Callback::new(|_| {}),
            note: None,
            look: None,
        }
    }

    pub fn range_id(mut self, range_id: impl Into<String>) -> Self {
        self.range_id = range_id.into();
        self
    }

    pub fn on_range_change(mut self, on_range_change: impl Fn(String) + 'static) -> Self {
        self.on_range_change = Callback::new(on_range_change);
        self
    }

    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for DonePile {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            projects,
            ranges,
            range_id,
            on_range_change,
            note,
            look,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let shown_id = use_signal(window, cx, || range_id.clone());
        let has_dropped = use_signal(window, cx, || false);
        let timeouts = use_timeouts(window, cx);
        let current_shown = shown_id();
        let is_draining = range_id != current_shown;
        let reduces_motion = should_reduce_motion();
        use_reactive_effect(
            window,
            cx,
            (is_draining, range_id.clone(), reduces_motion),
            {
                let has_dropped = has_dropped.clone();
                move |(is_draining, range_id, reduces_motion)| {
                    timeouts.clear_all();
                    if !is_draining {
                        return;
                    }
                    let wait = drain_time_of(reduces_motion);
                    let target = range_id.clone();
                    let land = {
                        let has_dropped = has_dropped.clone();
                        let shown_id = shown_id.clone();
                        move || {
                            shown_id.set(target);
                            has_dropped.set(true);
                        }
                    };
                    timeouts.schedule(land, wait);
                }
            },
        );
        let Some(shown) = range_of(&ranges, &current_shown) else {
            return Empty.into_any_element();
        };
        let total = total_of(&shown, &projects);
        let series = tile_series_of(&shown, &projects);
        let tiles = tiles_of(shown.id, &series);
        let segments: Vec<Segment> = ranges
            .iter()
            .map(|range| Segment::new(range.id, range.label))
            .collect();
        let caller_looks = look.unwrap_or_default();
        let looks = cn([Look::new().container().w_full().gap_4().p_5(), caller_looks]);
        let total_value = f64::from(total);
        let task_word = task_word_of(total);
        Card::new()
            .look(looks)
            .role(Role::Group)
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_x_3()
                            .gap_y_2(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().items_baseline().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Done"),
                            )
                            .when_some(note, |parent, text| {
                                parent.child(
                                    SampleNote::new().look(Look::new().truncate()).text(text),
                                )
                            }),
                    )
                    .child(
                        Segments::new()
                            .look(Look::new().below_container(px(288.0), |look| look.w_full()))
                            .value(range_id)
                            .segments(segments)
                            .on_value_change(move |event| on_range_change.call(event))
                            .label("Range"),
                    ),
            )
            .child(
                div()
                    .look(pile_frame_look())
                    .child(
                        Pile::new(tiles)
                            .is_draining(is_draining)
                            .has_dropped(has_dropped()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .hairline_t()
                                    .border_color(theme().foreground.opacity(0.15))
                                    .flex()
                                    .w_full()
                                    .flex_wrap()
                                    .items_baseline()
                                    .justify_center()
                                    .gap_x_1p5()
                                    .pt_3()
                                    .text_size(px(13.0)),
                            )
                            .child(
                                MotionNumber::new()
                                    .look(
                                        Look::new()
                                            .text_size(px(28.0))
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .value(total_value),
                            )
                            .child(div().child(task_word))
                            .child(
                                WordRoll::new()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .text(shown.phrase),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .justify_center()
                            .gap_x_4()
                            .gap_y_1(),
                    )
                    .role(Role::List)
                    .children(projects.iter().map(|project| {
                        LegendRow::new(project.clone())
                            .key(project.id)
                            .count(done_of(&shown, project.id))
                    })),
            )
            .into_any_element()
    }
}

struct LegendRow {
    key: Key,
    project: DoneProject,
    count: u32,
}

component!(LegendRow);

impl LegendRow {
    #[track_caller]
    pub fn new(project: DoneProject) -> Self {
        Self {
            key: Key::here(),
            project,
            count: 0,
        }
    }

    pub fn count(mut self, count: u32) -> Self {
        self.count = count;
        self
    }
}

impl RenderOnce for LegendRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { project, count, .. } = self;

        let color = series_color_of(project.series);
        let dot_style = Look::new().bg(color);
        div()
            .look(
                Look::new()
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(
                div()
                    .look(cn([dot_style, Look::new().size_2().rounded_full()]))
                    .data("aria-hidden", true),
            )
            .child(project.name)
            .child(
                div()
                    .look(Look::new().text_color(theme().muted_foreground).tabular())
                    .child(count.to_string()),
            )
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

pub struct Card09 {
    key: Key,
}

component!(Card09);
ndekoui_gpui::default_new!(Card09);

#[allow(dead_code)]
impl Card09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Card09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let range_id = use_signal(window, cx, || FIRST_RANGE_ID.to_string());
        let demo = use_card_demo(
            window,
            cx,
            vec![
                AutoplayStep::new(2600.0, {
                    let range_id = range_id.clone();
                    move || range_id.set("month".to_string())
                }),
                AutoplayStep::new(3400.0, {
                    let range_id = range_id.clone();
                    move || range_id.set("today".to_string())
                }),
                AutoplayStep::new(3000.0, {
                    let range_id = range_id.clone();
                    move || range_id.set(FIRST_RANGE_ID.to_string())
                }),
            ],
            AutoplayOptions::new().loop_after(600.0),
        );
        let current = range_id();
        let announcement = announcement_of(&current);
        let is_autoplaying = demo.is_autoplaying();
        let message = spoken_unless(is_autoplaying, &announcement).to_string();
        div()
            .look(cn([
                Look::new().min_h_72().w_full().max_w(rems(22.0)),
                Look::new().min_h(demo.kept.min_height()),
            ]))
            .child(
                DonePile::new(projects(), ranges())
                    .range_id(current)
                    .on_range_change(move |next: String| range_id.set(next))
                    .note("Illustrative"),
            )
            .child(LiveRegion::new().message(message))
            .child(demo.autoplay.probe())
            .child(demo.kept.probe())
    }
}
