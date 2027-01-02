use gpui::Role;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::frames::use_running_time;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{PauseIcon, PlayIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::motion_presets::rise_presence_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::timer_ring::{TimerRing, TimerRingSize};

use super::parts::delay::delay_while;
use super::parts::geometry::{degrees_of, rounded};
use super::parts::use_scene_play::use_scene_play;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Chapter {
    label: &'static str,
    caption: &'static str,
    duration_ms: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    x: f64,
    y: f64,
}

#[derive(Clone, Debug, PartialEq)]
struct Chunk {
    id: String,
    row: usize,
    topic: usize,
    home: Place,
    plane: Place,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Hop {
    from: Place,
    to: Place,
    leaves_ms: u64,
    arrives_ms: u64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct SearchResult {
    chunk_id: &'static str,
    document_index: usize,
    chunk_number: u32,
    score: f64,
}

const CHAPTERS: [Chapter; 5] = [
    Chapter {
        label: "Chunk",
        caption: "Each document is cut into chunks small enough to embed",
        duration_ms: 2800.0,
    },
    Chapter {
        label: "Embed",
        caption: "Every chunk becomes a point, and points about one topic land together",
        duration_ms: 3000.0,
    },
    Chapter {
        label: "Index",
        caption: "Each point is linked to its nearest neighbours, so a search can walk",
        duration_ms: 2800.0,
    },
    Chapter {
        label: "Query",
        caption: "The question becomes a point too, and the search walks the links towards it",
        duration_ms: 3800.0,
    },
    Chapter {
        label: "Rank",
        caption: "The closest chunks come back as sources, ranked by how near",
        duration_ms: 3400.0,
    },
];

const CHUNK_CHAPTER: usize = 0;

const EMBED_CHAPTER: usize = 1;

const INDEX_CHAPTER: usize = 2;

const QUERY_CHAPTER: usize = 3;

const RANK_CHAPTER: usize = 4;

const TOPIC_SERIES: [SeriesSlot; 3] = [SeriesSlot::One, SeriesSlot::Two, SeriesSlot::Four];

const TOPIC_CENTRES: [Place; 3] = [
    Place { x: 48.0, y: 19.5 },
    Place { x: 80.0, y: 24.0 },
    Place { x: 62.0, y: 45.0 },
];

const HALO_RADIUS: f64 = 9.5;

const TOPIC_SPREAD: [[Place; 4]; 3] = [
    [
        Place { x: -4.5, y: -2.5 },
        Place { x: 3.5, y: -4.0 },
        Place { x: -1.5, y: 3.5 },
        Place { x: 5.0, y: 2.0 },
    ],
    [
        Place { x: -4.0, y: -3.0 },
        Place { x: 4.0, y: -2.5 },
        Place { x: -2.5, y: 4.0 },
        Place { x: 4.5, y: 3.5 },
    ],
    [
        Place { x: -5.0, y: -1.5 },
        Place { x: 0.5, y: -4.5 },
        Place { x: 4.5, y: 1.0 },
        Place { x: -1.0, y: 4.0 },
    ],
];

const CHUNK_SEATS: [[[usize; 2]; 4]; 3] = [
    [[0, 0], [0, 1], [1, 0], [2, 0]],
    [[1, 1], [1, 2], [0, 2], [2, 1]],
    [[2, 2], [2, 3], [1, 3], [0, 3]],
];

const LINK_SEATS: [[usize; 4]; 15] = [
    [0, 0, 0, 1],
    [0, 0, 0, 2],
    [0, 1, 0, 3],
    [0, 2, 0, 3],
    [1, 0, 1, 1],
    [1, 0, 1, 2],
    [1, 1, 1, 3],
    [1, 2, 1, 3],
    [2, 0, 2, 1],
    [2, 0, 2, 2],
    [2, 1, 2, 3],
    [2, 2, 2, 3],
    [0, 3, 2, 1],
    [0, 1, 1, 0],
    [2, 2, 1, 2],
];

const DOCUMENT_LEFT: f64 = 3.0;

const DOCUMENT_TOPS: [f64; 3] = [3.5, 23.0, 42.5];

const DOCUMENT_WIDTH: f64 = 24.0;

const DOCUMENT_HEIGHT: f64 = 16.5;

const LINE_LEFT: f64 = 5.5;

const FIRST_LINE: f64 = 7.45;

const LINE_PITCH: f64 = 2.0;

const SPLIT_SPREAD: f64 = 1.2;

const SPLIT_MIDDLE: f64 = 1.5;

const SPLIT_AFTER_MS: u64 = 900;

const FLIGHT_STAGGER_MS: u64 = 45;

const LINK_STAGGER_MS: u64 = 70;

const RESULTS_AFTER_MS: u64 = 120;

const RESULT_STAGGER_MS: u64 = 90;

const QUESTION: Place = Place { x: 58.0, y: 52.5 };

const WALK_MS: u64 = 2600;

const WALKER_SHOWS_MS: u64 = 500;

const WALK_EASE: Curve = Curve::Bezier(0.65, 0.0, 0.35, 1.0);

const RESULTS: [SearchResult; 3] = [
    SearchResult {
        chunk_id: "2-1",
        document_index: 2,
        chunk_number: 2,
        score: 0.92,
    },
    SearchResult {
        chunk_id: "0-3",
        document_index: 0,
        chunk_number: 4,
        score: 0.87,
    },
    SearchResult {
        chunk_id: "2-0",
        document_index: 2,
        chunk_number: 1,
        score: 0.81,
    },
];

const DOCUMENTS: [&str; 3] = ["refunds.md", "billing.md", "plans.md"];

const TOPICS: [&str; 3] = ["Refunds", "Invoices", "Plans"];

fn chunk_home_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .absolute()
        .using(|look, vars| look.h(vars.cqw(1.7)).w(vars.cqw(16.0)))
        .translate_y(relative(-0.5))
        .rounded_full()
}

fn link_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.15))
        .absolute()
        .h_px()
        .origin(0.0, 0.5)
        .transition(Moves::MOVE, 300, Curve::OutStrong)
}

fn walk_line_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .absolute()
        .mt_neg_px()
        .h_0p5()
        .origin(0.0, 0.5)
        .rounded_full()
        .transition(Moves::MOVE, 300, Curve::InOutStrong)
}

fn result_row_look() -> Look {
    Look::new()
        .flex()
        .translate_x(rems(-0.375))
        .items_center()
        .gap_1p5()
        .text_size(px(10.0))
        .line_height(rems(1.0))
        .opacity(0.0)
        .transition(Moves::OPACITY | Moves::MOVE, 300, Curve::OutStrong)
        .when_data("shown=true", |look| look.translate_x(px(0.0)).opacity(1.0))
}

fn step_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .w_full()
        .cursor_pointer()
        .rounded(theme().radius_md)
        .py_1()
        .text_left()
        .text_size(px(11.0))
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| {
            look.ring(px(2.0), theme().ring)
                .ring_offset(px(2.0), theme().background)
        })
        .when_data("current=true", |look| look.text_color(theme().foreground))
}

fn seat_place_of(topic: usize, seat: usize) -> Place {
    let centre = TOPIC_CENTRES[topic];
    let spread = TOPIC_SPREAD[topic][seat];
    Place {
        x: centre.x + spread.x,
        y: centre.y + spread.y,
    }
}

fn home_of(document_index: usize, row: usize) -> Place {
    let top = DOCUMENT_TOPS[document_index];
    let first_line = top + FIRST_LINE;
    let row_offset = row as f64 * LINE_PITCH;
    Place {
        x: LINE_LEFT,
        y: first_line + row_offset,
    }
}

fn chunks_of() -> Vec<Chunk> {
    let mut chunks = Vec::new();
    for (document_index, seats) in CHUNK_SEATS.iter().enumerate() {
        for (row, [topic, seat]) in seats.iter().enumerate() {
            chunks.push(Chunk {
                id: format!("{document_index}-{row}"),
                row,
                topic: *topic,
                home: home_of(document_index, row),
                plane: seat_place_of(*topic, *seat),
            });
        }
    }
    chunks
}

fn walk_of() -> [Hop; 3] {
    [
        Hop {
            from: seat_place_of(0, 1),
            to: seat_place_of(0, 3),
            leaves_ms: 800,
            arrives_ms: 1150,
        },
        Hop {
            from: seat_place_of(0, 3),
            to: seat_place_of(2, 1),
            leaves_ms: 1400,
            arrives_ms: 1850,
        },
        Hop {
            from: seat_place_of(2, 1),
            to: seat_place_of(2, 3),
            leaves_ms: 2100,
            arrives_ms: 2450,
        },
    ]
}

fn is_nearest(chunk_id: &str) -> bool {
    RESULTS.iter().any(|result| result.chunk_id == chunk_id)
}

/// A length in the units of the scene: hundredths of its width.
fn unit(value: f64) -> f32 {
    rounded(value) as f32
}

fn moved_to(place: Place) -> Look {
    let x = unit(place.x);
    let y = unit(place.y);
    Look::new().using(move |look, vars| look.translate(vars.cqw(x), vars.cqw(y)))
}

fn corner_of(place: Place) -> Look {
    let left = unit(place.x);
    let top = unit(place.y);
    Look::new().using(move |look, vars| look.left(vars.cqw(left)).top(vars.cqw(top)))
}

fn document_style_of(document_index: usize) -> Look {
    let left = unit(DOCUMENT_LEFT);
    let top = unit(DOCUMENT_TOPS[document_index]);
    let width = unit(DOCUMENT_WIDTH);
    let height = unit(DOCUMENT_HEIGHT);
    Look::new().using(move |look, vars| {
        look.left(vars.cqw(left))
            .top(vars.cqw(top))
            .w(vars.cqw(width))
            .h(vars.cqw(height))
            .px(vars.cqw(2.5))
            .pt(vars.cqw(1.0))
    })
}

fn format_score(score: f64) -> String {
    format!("{score:.2}")
}

fn result_delay_of(index: usize) -> u64 {
    let stagger = index as u64 * RESULT_STAGGER_MS;
    RESULTS_AFTER_MS + stagger
}

fn segment_style_of(from: Place, to: Place, is_drawn: bool) -> Look {
    let across = to.x - from.x;
    let down = to.y - from.y;
    let width = unit(across.hypot(down));
    let left = unit(from.x);
    let top = unit(from.y);
    let radians = down.atan2(across);
    let angle = unit(degrees_of(radians));
    let scale = if is_drawn { 1.0 } else { 0.0 };
    Look::new()
        .using(move |look, vars| {
            look.left(vars.cqw(left))
                .top(vars.cqw(top))
                .w(vars.cqw(width))
        })
        .rotate(angle)
        .scale_x(scale)
}

fn split_of(is_split: bool, row: usize) -> Look {
    let from_middle = row as f64 - SPLIT_MIDDLE;
    let spread = from_middle * SPLIT_SPREAD;
    let down = if is_split { spread } else { 0.0 };
    moved_to(Place { x: 0.0, y: down })
}

fn place_of_chunk(chunk: &Chunk, is_embedded: bool) -> Place {
    if is_embedded {
        return chunk.plane;
    }
    chunk.home
}

fn next_chapter_of(chapter: usize) -> usize {
    let next = chapter + 1;
    next % CHAPTERS.len()
}

fn chapter_of(index: usize) -> Chapter {
    let found = CHAPTERS.get(index);
    found.copied().unwrap_or(CHAPTERS[0])
}

fn current_step_of(is_current: bool) -> Option<&'static str> {
    if is_current {
        return Some("step");
    }
    None
}

fn play_label_of(is_paused: bool) -> &'static str {
    if is_paused {
        return "Play";
    }
    "Pause"
}

fn step_label_of(chapter: &Chapter, index: usize) -> String {
    let position = index + 1;
    let count = CHAPTERS.len();
    format!("{}, chapter {position} of {count}", chapter.label)
}

struct ChapterRing {
    key: Key,
    duration_ms: f64,
    is_running: bool,
    on_done: EventHandler<()>,
}

component!(ChapterRing);

impl ChapterRing {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            duration_ms: 0.0,
            is_running: false,
            on_done: Callback::new(|_| {}),
        }
    }

    pub fn duration_ms(mut self, duration_ms: f64) -> Self {
        self.duration_ms = duration_ms;
        self
    }

    pub fn is_running(mut self, is_running: bool) -> Self {
        self.is_running = is_running;
        self
    }

    pub fn on_done(mut self, on_done: impl Fn(()) + 'static) -> Self {
        self.on_done = Callback::new(on_done);
        self
    }
}

impl RenderOnce for ChapterRing {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            duration_ms,
            is_running,
            on_done,
            ..
        } = self;

        let is_done = use_hook(window, cx, || CopyValue::new(false));
        let elapsed_ms = use_running_time(window, cx, is_running);
        let ends_now = elapsed_ms >= duration_ms && !is_done.get();
        if ends_now {
            is_done.set(true);
            spawn(async move { on_done.call(()) });
        }
        TimerRing::new()
            .look(Look::new().text_color(theme().primary))
            .size(TimerRingSize::Around)
            .from(0.0)
            .share(1.0)
            .seconds(duration_ms / 1000.0)
            .is_running(is_running)
    }
}

struct ChapterStep {
    key: Key,
    index: usize,
    chapter: usize,
    on_jump: EventHandler<usize>,
}

component!(ChapterStep);

impl ChapterStep {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            index: 0,
            chapter: 0,
            on_jump: Callback::new(|_| {}),
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn chapter(mut self, chapter: usize) -> Self {
        self.chapter = chapter;
        self
    }

    pub fn on_jump(mut self, on_jump: impl Fn(usize) + 'static) -> Self {
        self.on_jump = Callback::new(on_jump);
        self
    }
}

impl RenderOnce for ChapterStep {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            index,
            chapter,
            on_jump,
            ..
        } = self;

        let item = chapter_of(index);
        let is_current = index == chapter;
        let label = step_label_of(&item, index);
        let name = item.label;
        div().look(Look::new().min_w_0()).child(
            html::button()
                .look(step_button_look())
                .when_some(current_step_of(is_current), |parent, text| {
                    parent.aria_current(text)
                })
                .aria_label(label)
                .data("current=true", is_current)
                .on_click(move |_| on_jump.call(index))
                .child(div().look(Look::new().truncate()).child(name)),
        )
    }
}

struct ChunkMark {
    key: Key,
    chunk: Chunk,
    order: usize,
    chapter: usize,
}

component!(ChunkMark);

impl ChunkMark {
    #[track_caller]
    pub fn new(chunk: Chunk) -> Self {
        Self {
            key: Key::here(),
            chunk,
            order: 0,
            chapter: 0,
        }
    }

    pub fn order(mut self, order: usize) -> Self {
        self.order = order;
        self
    }

    pub fn chapter(mut self, chapter: usize) -> Self {
        self.chapter = chapter;
        self
    }
}

impl RenderOnce for ChunkMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            chunk,
            order,
            chapter,
            ..
        } = self;

        let is_split = chapter == CHUNK_CHAPTER;
        let is_embedded = chapter >= EMBED_CHAPTER;
        let is_queried = chapter >= QUERY_CHAPTER;
        let is_asked = chapter == QUERY_CHAPTER;
        let is_match = is_nearest(&chunk.id);
        let is_marked = is_queried && is_match;
        let place = place_of_chunk(&chunk, is_embedded);
        let color = series_color_of(TOPIC_SERIES[chunk.topic]);
        let flight_delay_ms = order as u64 * FLIGHT_STAGGER_MS;
        let flight_delay = delay_while(is_embedded, flight_delay_ms);
        let flight_style = cn([moved_to(place), flight_delay]);
        let split = split_of(is_split, chunk.row);
        let split_delay = delay_while(is_split, SPLIT_AFTER_MS);
        let split_style = cn([split, split_delay]);
        let dot_style = Look::new().bg(color);
        let ring_style = delay_while(is_asked, WALK_MS);
        div()
            .look(cn([
                flight_style,
                Look::new().absolute().top_0().left_0().transition(
                    Moves::MOVE,
                    700,
                    Curve::InOutStrong,
                ),
            ]))
            .child(
                div()
                    .look(cn([
                        split_style,
                        Look::new().absolute().top_0().left_0().transition(
                            Moves::MOVE,
                            500,
                            Curve::OutStrong,
                        ),
                    ]))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.2))
                                    .absolute()
                                    .top_0()
                                    .left_0()
                                    .using(|look, vars| look.h(vars.cqw(1.7)).w(vars.cqw(16.0)))
                                    .origin(0.0, 0.5)
                                    .translate_y(relative(-0.5))
                                    .rounded_full()
                                    .transition(Moves::OPACITY | Moves::MOVE, 500, Curve::OutStrong)
                                    .when_data("embedded=true", |look| {
                                        look.scale_x(0.12).opacity(0.0)
                                    }),
                            )
                            .data("embedded=true", is_embedded),
                    ),
            )
            .child(
                div()
                    .look(cn([
                        dot_style,
                        Look::new()
                            .absolute()
                            .top_0()
                            .left_0()
                            .using(|look, vars| look.size(vars.cqw(2.0)))
                            .translate(relative(-0.5), relative(-0.5))
                            .scale(0.5)
                            .rounded_full()
                            .opacity(0.0)
                            .transition(Moves::OPACITY | Moves::MOVE, 500, Curve::OutStrong)
                            .when_data("embedded=true", |look| look.scale(1.0).opacity(1.0)),
                    ]))
                    .data("embedded=true", is_embedded),
            )
            .child(
                div()
                    .look(cn([
                        ring_style,
                        Look::new()
                            .ring(px(1.5), theme().primary)
                            .absolute()
                            .top_0()
                            .left_0()
                            .using(|look, vars| look.size(vars.cqw(4.2)))
                            .translate(relative(-0.5), relative(-0.5))
                            .scale(0.75)
                            .rounded_full()
                            .opacity(0.0)
                            .transition(Moves::OPACITY | Moves::MOVE, 300, Curve::OutStrong)
                            .when_data("marked=true", |look| look.scale(1.0).opacity(1.0)),
                    ]))
                    .data("marked=true", is_marked),
            )
    }
}

struct Caption {
    key: Key,
    chapter: usize,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(Caption);

impl Caption {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            chapter: 0,
            presence,
            motion,
        }
    }

    pub fn chapter(mut self, chapter: usize) -> Self {
        self.chapter = chapter;
        self
    }
}

impl RenderOnce for Caption {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            chapter,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let caption = chapter_of(chapter).caption;
        div()
            .look(cn([
                Look::new()
                    .text_color(theme().muted_foreground)
                    .text_size(px(13.0))
                    .line_height(rems(1.25))
                    .balance(),
                presence.look(),
            ]))
            .child(caption)
            .carried(presence)
    }
}

fn topic_view(topic: usize, centre: Place, is_embedded: bool) -> AnyElement {
    let color = series_color_of(TOPIC_SERIES[topic]);
    let halo_size = unit(HALO_RADIUS * 2.0);
    let halo_top = unit(-HALO_RADIUS);
    let halo_style = Look::new()
        .bg(color)
        .using(move |look, vars| look.size(vars.cqw(halo_size)));
    let label_style = Look::new().using(move |look, vars| look.top(vars.cqw(halo_top)));
    let label = TOPICS[topic];
    div()
        .id(topic)
        .look(cn([
            moved_to(centre),
            Look::new()
                .absolute()
                .top_0()
                .left_0()
                .opacity(0.0)
                .transition(Moves::OPACITY, 500, Curve::OutStrong)
                .when_data("shown=true", |look| look.opacity(1.0).transition_delay(300)),
        ]))
        .data("shown=true", is_embedded)
        .child(
            div().look(cn([
                halo_style,
                Look::new()
                    .absolute()
                    .top_0()
                    .left_0()
                    .translate(relative(-0.5), relative(-0.5))
                    .rounded_full()
                    .opacity(0.1),
            ])),
        )
        .child(
            div()
                .look(cn([
                    label_style,
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .absolute()
                        .left_0()
                        .translate(relative(-0.5), relative(-1.0))
                        .pb_0p5()
                        .text_size(px(10.0))
                        .line_height(rems(0.75))
                        .whitespace_nowrap(),
                ]))
                .child(label),
        )
        .into_any_element()
}

fn document_view(index: usize, name: &str) -> AnyElement {
    let style = document_style_of(index);
    div()
        .id(index)
        .look(cn([
            style,
            Look::new()
                .bg(theme().card)
                .ring(theme().hairline, theme().border)
                .absolute()
                .rounded(theme().radius_md)
                .shadow_css(&[
                    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))
                ]),
        ]))
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .truncate()
                        .text_size(px(10.0))
                        .line_height(rems(0.75)),
                )
                .child(name.to_string()),
        )
        .into_any_element()
}

fn home_view(chunk: &Chunk) -> AnyElement {
    let style = corner_of(chunk.home);
    let id = &chunk.id;
    div()
        .id(id.to_string())
        .look(cn([style, chunk_home_look()]))
        .into_any_element()
}

fn link_view(index: usize, seats: [usize; 4], is_indexed: bool) -> AnyElement {
    let [from_topic, from_seat, to_topic, to_seat] = seats;
    let from = seat_place_of(from_topic, from_seat);
    let to = seat_place_of(to_topic, to_seat);
    let draw_delay_ms = index as u64 * LINK_STAGGER_MS;
    let segment = segment_style_of(from, to, is_indexed);
    let delay = delay_while(is_indexed, draw_delay_ms);
    let style = cn([segment, delay]);
    div()
        .id(format!("{from_topic}{from_seat}{to_topic}{to_seat}"))
        .look(cn([style, link_look()]))
        .into_any_element()
}

fn walk_line_view(hop: Hop, is_queried: bool, is_asked: bool) -> AnyElement {
    let segment = segment_style_of(hop.from, hop.to, is_queried);
    let delay = delay_while(is_asked, hop.leaves_ms);
    let style = cn([segment, delay]);
    let key = hop.leaves_ms;
    div()
        .id(key)
        .look(cn([style, walk_line_look()]))
        .into_any_element()
}

fn result_view(index: usize, result: SearchResult, is_ranked: bool) -> AnyElement {
    let delay_ms = result_delay_of(index);
    let style = delay_while(is_ranked, delay_ms);
    let position = index + 1;
    let document = DOCUMENTS[result.document_index];
    let chunk_number = result.chunk_number;
    let score = format_score(result.score);
    let key = result.chunk_id;
    div()
        .id(key)
        .look(cn([style, result_row_look()]))
        .data("shown=true", is_ranked)
        .child(
            div()
                .look(Look::new().text_color(theme().muted_foreground).tabular())
                .child(position.to_string()),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .min_w_0()
                        .flex_1()
                        .truncate()
                        .font_weight(FontWeight::MEDIUM),
                )
                .child(document),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .hidden()
                        .at_container(px(448.0), |look| look.block()),
                )
                .child(format!("chunk {chunk_number}")),
        )
        .child(div().look(Look::new().tabular()).child(score))
        .into_any_element()
}

fn walker_view(place: Place) -> impl IntoElement {
    let at = Look::new().absolute().top_0().left_0();
    div().look(cn([moved_to(place), at])).child(
        div().look(
            Look::new()
                .ring(px(2.0), theme().primary)
                .absolute()
                .top_0()
                .left_0()
                .using(|look, vars| look.size(vars.cqw(3.2)))
                .translate(relative(-0.5), relative(-0.5))
                .rounded_full(),
        ),
    )
}

fn between(from: Place, to: Place, share: f64) -> Place {
    let across = to.x - from.x;
    let down = to.y - from.y;
    Place {
        x: from.x + across * share,
        y: from.y + down * share,
    }
}

/// Where the ring of the search stands: it waits on each point, then hops to the next.
fn walker_place_at(time: f64) -> Place {
    let walk = walk_of();
    let mut place = walk[0].from;
    for hop in walk {
        let leaves = hop.leaves_ms as f64;
        let arrives = hop.arrives_ms as f64;
        let passed = (time - leaves) / (arrives - leaves);
        let has_left = passed > 0.0;
        if !has_left {
            return place;
        }
        let share = WALK_EASE.ease(passed.min(1.0) as f32);
        place = between(hop.from, hop.to, f64::from(share));
    }
    place
}

struct Walker {
    key: Key,
    is_running: bool,
}

component!(Walker);

impl Walker {
    #[track_caller]
    fn new(is_running: bool) -> Self {
        Self {
            key: Key::here(),
            is_running,
        }
    }
}

impl RenderOnce for Walker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let time = use_running_time(window, cx, self.is_running);
        let is_shown = time >= WALKER_SHOWS_MS as f64;
        let place = walker_place_at(time);
        div()
            .absolute()
            .top_0()
            .left_0()
            .when(is_shown, |parent| parent.child(walker_view(place)))
    }
}

struct VectorSearch {
    key: Key,
}

component!(VectorSearch);

impl VectorSearch {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for VectorSearch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let play = use_scene_play(window, cx);
        let chapter = use_signal(window, cx, || RANK_CHAPTER);
        let round = use_signal(window, cx, || 0_u32);
        let is_paused = use_signal(window, cx, || false);
        let has_taken_over = use_signal(window, cx, || false);
        let current = chapter();
        let paused = is_paused();
        let is_still = play.is_still;
        let is_running = play.is_playing && !paused;
        let is_embedded = current >= EMBED_CHAPTER;
        let is_indexed = current >= INDEX_CHAPTER;
        let is_queried = current >= QUERY_CHAPTER;
        let is_asked = current == QUERY_CHAPTER;
        let is_ranked = current >= RANK_CHAPTER;
        let is_walking = is_asked && !is_still;
        let is_at_rest = is_queried && !is_walking;
        let walk_round = round();
        let advance = use_callback(window, cx, {
            let chapter = chapter.clone();
            move |()| {
                chapter.with_mut(|shown| *shown = next_chapter_of(*shown));
            }
        });
        let jump_to = use_callback(window, cx, {
            let has_taken_over = has_taken_over.clone();
            move |index: usize| {
                chapter.set(index);
                round.with_mut(|count| *count += 1);
                has_taken_over.set(true);
            }
        });
        let toggle_pause = {
            let has_taken_over = has_taken_over.clone();
            move || {
                is_paused.with_mut(|value| *value = !*value);
                has_taken_over.set(true);
            }
        };
        let caption_list = use_presence_list(
            window,
            cx,
            &[current],
            |index: &usize| *index,
            PresenceMode::Wait,
        );
        let caption_rows = caption_list.rows();
        let presence_motion = rise_presence_of(is_still);
        let shown = chapter_of(current);
        let caption = shown.caption;
        let is_demonstrating = !has_taken_over();
        let announcement = spoken_unless(is_demonstrating, caption).to_string();
        let chunks = chunks_of();
        let hops = walk_of();
        let walk_end = hops[2].to;
        let play_label = play_label_of(paused);
        let topic_views = TOPIC_CENTRES
            .iter()
            .enumerate()
            .map(|(topic, centre)| topic_view(topic, *centre, is_embedded));
        let document_views = DOCUMENTS
            .iter()
            .enumerate()
            .map(|(index, name)| document_view(index, name));
        let home_views = chunks.iter().map(home_view);
        let link_views = LINK_SEATS
            .iter()
            .enumerate()
            .map(|(index, seats)| link_view(index, *seats, is_indexed));
        let walk_views = hops
            .into_iter()
            .map(|hop| walk_line_view(hop, is_queried, is_asked));
        let result_views = RESULTS
            .into_iter()
            .enumerate()
            .map(|(index, result)| result_view(index, result, is_ranked));
        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(34.0))
                    .flex_col()
                    .gap_3(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .container()
                            .relative()
                            .aspect_ratio(16.0 / 10.0)
                            .w_full(),
                    )
                    .child(
                        div().look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.03))
                                .absolute()
                                .using(|look, vars| {
                                    look.top(vars.cqw(3.5))
                                        .left(vars.cqw(30.0))
                                        .h(vars.cqw(55.5))
                                        .w(vars.cqw(67.0))
                                })
                                .rounded(theme().radius_lg),
                        ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .absolute()
                                    .using(|look, vars| {
                                        look.top(vars.cqw(5.0)).right(vars.cqw(4.5))
                                    })
                                    .text_size(px(10.0))
                                    .line_height(rems(0.75)),
                            )
                            .child("Vector space"),
                    )
                    .children(topic_views)
                    .children(document_views)
                    .children(home_views)
                    .children(link_views)
                    .children(walk_views)
                    .children(chunks.iter().enumerate().map(|(order, chunk)| {
                        ChunkMark::new(chunk.clone())
                            .key(chunk.id.clone())
                            .order(order)
                            .chapter(current)
                    }))
                    .child(
                        div()
                            .look(cn([
                                moved_to(QUESTION),
                                Look::new()
                                    .absolute()
                                    .top_0()
                                    .left_0()
                                    .opacity(0.0)
                                    .transition(Moves::OPACITY, 300, Curve::OutStrong)
                                    .when_data("shown=true", |look| look.opacity(1.0)),
                            ]))
                            .data("shown=true", is_queried)
                            .child(
                                div().look(
                                    Look::new()
                                        .bg(theme().primary)
                                        .ring(px(3.0), theme().primary.opacity(0.25))
                                        .absolute()
                                        .top_0()
                                        .left_0()
                                        .using(|look, vars| look.size(vars.cqw(2.4)))
                                        .translate(relative(-0.5), relative(-0.5))
                                        .rounded_full(),
                                ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().primary_ink)
                                            .absolute()
                                            .top_0()
                                            .using(|look, vars| look.left(vars.cqw(2.6)))
                                            .translate_y(relative(-0.5))
                                            .text_size(px(10.0))
                                            .line_height(rems(0.75))
                                            .font_weight(FontWeight::MEDIUM)
                                            .whitespace_nowrap(),
                                    )
                                    .child("Question"),
                            ),
                    )
                    .when(is_walking, |parent| {
                        parent.child(Walker::new(is_running).key(("walk", walk_round)))
                    })
                    .when(is_at_rest, |parent| parent.child(walker_view(walk_end)))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .surface_raised()
                                    .absolute()
                                    .using(|look, vars| {
                                        look.bottom(vars.cqw(3.5))
                                            .left(vars.cqw(3.0))
                                            .w(vars.cqw(44.0))
                                    })
                                    .max_w(rems(13.0))
                                    .min_w_32()
                                    .translate_y(rems(0.5))
                                    .rounded(theme().radius_lg)
                                    .p_2()
                                    .opacity(0.0)
                                    .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
                                    .when_data("shown=true", |look| {
                                        look.translate_y(px(0.0))
                                            .opacity(1.0)
                                            .transition_duration(300)
                                    }),
                            )
                            .data("shown=true", is_ranked)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .items_baseline()
                                            .justify_between()
                                            .gap_2()
                                            .text_size(px(10.0))
                                            .line_height(rems(0.75)),
                                    )
                                    .child("Top matches")
                                    .child(div().child("Illustrative")),
                            )
                            .child(
                                div()
                                    .look(Look::new().mt_1p5().flex().flex_col().gap_1())
                                    .role(Role::List)
                                    .children(result_views),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().min_h_10().items_start())
                    .children(caption_rows.into_iter().map(|row| {
                        Caption::new(row.presence, presence_motion)
                            .key(row.key)
                            .chapter(row.item)
                    })),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .when(!is_still, |parent| {
                        parent.child(
                            Button::new()
                                .look(Look::new().rounded_full())
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::IconSm)
                                .aria_label(play_label)
                                .on_click(move |_| toggle_pause())
                                .children([(current, walk_round)].into_iter().map(
                                    |(chapter, round)| {
                                        ChapterRing::new()
                                            .key(format!("{chapter}-{round}"))
                                            .duration_ms(shown.duration_ms)
                                            .is_running(is_running)
                                            .on_done({
                                                let advance = advance.clone();
                                                move |event| advance.call(event)
                                            })
                                    },
                                ))
                                .child(Swap::new().swap_key(play_label).content(move || {
                                    Roots::new()
                                        .when(paused, |parent| {
                                            parent.child(PlayIcon::new().look(Look::new().size_3()))
                                        })
                                        .when(!paused, |parent| {
                                            parent
                                                .child(PauseIcon::new().look(Look::new().size_3()))
                                        })
                                })),
                        )
                    })
                    .child(
                        div()
                            .look(Look::new().grid().min_w_0().flex_1().grid_cols(5).gap_1p5())
                            .role(Role::List)
                            .children((0..CHAPTERS.len()).map(|index| {
                                ChapterStep::new()
                                    .key(index)
                                    .index(index)
                                    .chapter(current)
                                    .on_jump({
                                        let jump_to = jump_to.clone();
                                        move |event| jump_to.call(event)
                                    })
                            })),
                    ),
            )
            .child(LiveRegion::new().message(announcement))
            .child(play.probe())
    }
}

pub struct Illustration08 {
    key: Key,
}

component!(Illustration08);
ndekoui_gpui::default_new!(Illustration08);

#[allow(dead_code)]
impl Illustration08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Illustration08 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        VectorSearch::new()
    }
}
