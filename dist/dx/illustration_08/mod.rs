use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::icons::{PauseIcon, PlayIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::use_id;

use self::parts::delay::delay_while;
use self::parts::geometry::{degrees_of, rounded};
use self::parts::use_scene_play::use_scene_play;
use crate::components::agent_run::{SeriesSlot, series_color_of};
use crate::components::demonstration::spoken_unless;
use crate::components::motion_presets::rise_presence_of;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chat_motion::Swap;
use crate::components::live_region::LiveRegion;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Chapter {
    label: &'static str,
    caption: &'static str,
    duration_ms: f64,
}

/// A place on the stage, in hundredths of its width on both axes.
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

/// Where the four chunks of a topic sit around its centre.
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

/// For each document, the topic of each of its four chunks and its seat
/// in that topic. A document is mostly about one topic.
const CHUNK_SEATS: [[[usize; 2]; 4]; 3] = [
    [[0, 0], [0, 1], [1, 0], [2, 0]],
    [[1, 1], [1, 2], [0, 2], [2, 1]],
    [[2, 2], [2, 3], [1, 3], [0, 3]],
];

/// Links between seats, as topic and seat on both ends: four inside each
/// topic, then three bridges.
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

/// Cut apart, the four lines of a document sit this much further from
/// each other.
const SPLIT_SPREAD: f64 = 1.2;

/// The middle of a document's four lines, which the split spreads from.
const SPLIT_MIDDLE: f64 = 1.5;

const SPLIT_AFTER_MS: u64 = 900;

const FLIGHT_STAGGER_MS: u64 = 45;

const LINK_STAGGER_MS: u64 = 70;

const RESULTS_AFTER_MS: u64 = 120;

const RESULT_STAGGER_MS: u64 = 90;

const QUESTION: Place = Place { x: 58.0, y: 52.5 };

const WALK_MS: u64 = 2600;

const WALKER_SHOWS_MS: u64 = 500;

const WALK_EASE: &str = "cubic-bezier(0.65, 0, 0.35, 1)";

/// The three chunks nearest the question, nearest first. The scores are
/// illustrative.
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

/// The empty bar is an inline transform, the property the animation
/// writes: a scale utility would multiply with it and keep the bar empty.
const EMPTY_BAR: &str = "transform:scaleX(0)";

const FILL: &str = "bg-primary absolute inset-0 origin-left rounded-full";

const CHUNK_HOME: &str =
    "bg-foreground/[0.06] absolute h-[1.7cqw] w-[16cqw] -translate-y-1/2 rounded-full";

const LINK: &str = "bg-foreground/15 absolute h-px origin-left transition-transform duration-300 ease-(--ease-out-strong)";

const WALK_LINE: &str = "bg-primary absolute -mt-px h-0.5 origin-left rounded-full transition-transform duration-300 ease-(--ease-in-out-strong)";

const RESULT_ROW: &str = "flex -translate-x-1.5 items-center gap-1.5 text-[10px] leading-4 opacity-0 transition-[opacity,translate] duration-300 ease-(--ease-out-strong) data-[shown=true]:translate-x-0 data-[shown=true]:opacity-100";

const STEP_BUTTON: &str = "group/step text-muted-foreground hover:text-foreground data-[current=true]:text-foreground focus-visible:ring-ring focus-visible:ring-offset-background flex w-full cursor-pointer flex-col gap-1.5 rounded-md py-1 text-start text-[11px] leading-4 font-medium transition-colors duration-150 outline-none focus-visible:ring-2 focus-visible:ring-offset-2";

/// Where the scripts take the selector of the scene's root.
const SELECTOR_SLOT: &str = "__SELECTOR__";

const HELD_SLOT: &str = "__HELD__";

const KEYFRAMES_SLOT: &str = "__KEYFRAMES__";

const DURATION_SLOT: &str = "__DURATION__";

/// Where the fill scripts take the mark of the bar they fill.
const MARK_SLOT: &str = "__MARK__";

const RUNNING_SLOT: &str = "__RUNNING__";

const ORDER_SLOT: &str = "__ORDER__";

/// What tells a script its element goes away.
const CLOSE: &str = "close";

/// Pauses every animation of the stage, the scene root's first child, CSS
/// transitions included, or plays again the ones it paused.
const HOLD_STAGE: &str = r#"
const stage = document.querySelector(`__SELECTOR__ > div`);
if (!stage?.getAnimations) {
  return;
}
const isHeld = __HELD__;
for (const animation of stage.getAnimations({ subtree: true })) {
  if (isHeld) {
    animation.pause();
    continue;
  }
  if (animation.playState === "paused") {
    animation.play();
  }
}
"#;

/// Ends every animation of the stage held half way where it was going.
const FINISH_HELD: &str = r#"
const stage = document.querySelector(`__SELECTOR__ > div`);
if (!stage?.getAnimations) {
  return;
}
for (const animation of stage.getAnimations({ subtree: true })) {
  if (animation.playState === "paused") {
    animation.finish();
  }
}
"#;

/// Walks the walker, the stage's last span, through its keyframes; any
/// message cancels the walk.
const WALK: &str = r#"
const walker = document.querySelector(`__SELECTOR__ > div > span:last-of-type`);
if (!walker?.animate) {
  return;
}
const walk = walker.animate(__KEYFRAMES__, { duration: __DURATION__ });
await dioxus.recv();
walk.cancel();
"#;

/// Fills the bar as the browser's own animation, running or paused, and
/// sends `true` once it is full. Any message cancels it.
const START_FILL: &str = r#"
const bar = document.querySelector(`[data-ndekoui-fill="__MARK__"]`);
if (!bar?.animate) {
  return;
}
const fill = bar.animate(
  [{ transform: "scaleX(0)" }, { transform: "scaleX(1)" }],
  { duration: __DURATION__, easing: "linear", fill: "forwards" }
);
fill.pause();
if (__RUNNING__) {
  fill.play();
}
fill.onfinish = () => dioxus.send(true);
bar.__ndekouiFill = fill;
await dioxus.recv();
fill.cancel();
"#;

/// Plays or pauses the fill of the bar where it stopped.
const TURN_FILL: &str = r#"
const bar = document.querySelector(`[data-ndekoui-fill="__MARK__"]`);
bar?.__ndekouiFill?.__ORDER__();
"#;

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

/// The search enters the graph far from the question and follows a link
/// at each step to a point that is nearer.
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

fn length_of(value: f64) -> String {
    let shown = rounded(value);
    format!("{shown}cqw")
}

fn translate_of(place: Place) -> String {
    let x = length_of(place.x);
    let y = length_of(place.y);
    format!("{x} {y}")
}

fn corner_of(place: Place) -> String {
    let left = length_of(place.x);
    let top = length_of(place.y);
    format!("left:{left};top:{top}")
}

fn document_style_of(document_index: usize) -> String {
    let corner = Place {
        x: DOCUMENT_LEFT,
        y: DOCUMENT_TOPS[document_index],
    };
    let place = corner_of(corner);
    let width = length_of(DOCUMENT_WIDTH);
    let height = length_of(DOCUMENT_HEIGHT);
    format!("{place};width:{width};height:{height}")
}

fn format_score(score: f64) -> String {
    format!("{score:.2}")
}

fn result_delay_of(index: usize) -> u64 {
    let stagger = index as u64 * RESULT_STAGGER_MS;
    RESULTS_AFTER_MS + stagger
}

fn drawn_scale_of(is_drawn: bool) -> u8 {
    if is_drawn {
        return 1;
    }
    0
}

/// A line from one place to another that draws itself from its first end.
/// The turn and the growth share one transform, in that order, so the
/// line grows along its own direction.
fn segment_style_of(from: Place, to: Place, is_drawn: bool) -> String {
    let across = to.x - from.x;
    let down = to.y - from.y;
    let length = across.hypot(down);
    let radians = down.atan2(across);
    let degrees = degrees_of(radians);
    let angle = rounded(degrees);
    let scale = drawn_scale_of(is_drawn);
    let corner = corner_of(from);
    let width = length_of(length);
    format!("{corner};width:{width};transform:rotate({angle}deg) scaleX({scale})")
}

fn share_of(time_ms: u64) -> f64 {
    let time = time_ms as f64;
    let whole = WALK_MS as f64;
    let share = time / whole;
    rounded(share)
}

fn keyframe_of(offset: f64, place: Place, opacity: u8) -> String {
    let translate = translate_of(place);
    format!(r#"{{"offset":{offset},"translate":"{translate}","opacity":{opacity}}}"#)
}

fn eased_keyframe_of(offset: f64, place: Place) -> String {
    let translate = translate_of(place);
    format!(r#"{{"offset":{offset},"translate":"{translate}","opacity":1,"easing":"{WALK_EASE}"}}"#)
}

/// The walker fades in on the point where the search enters, then steps
/// from point to point and waits on each. Written as JSON.
fn walk_keyframes_of() -> String {
    let walk = walk_of();
    let start = walk[0].from;
    let last = walk.len() - 1;
    let end = walk[last].to;
    let shows = share_of(WALKER_SHOWS_MS);
    let hidden = keyframe_of(0.0, start, 0);
    let still_hidden = keyframe_of(shows, start, 0);
    let mut frames = vec![hidden, still_hidden];
    for hop in walk {
        let leaves = share_of(hop.leaves_ms);
        frames.push(eased_keyframe_of(leaves, hop.from));
        let arrives = share_of(hop.arrives_ms);
        frames.push(keyframe_of(arrives, hop.to, 1));
    }
    frames.push(keyframe_of(1.0, end, 1));
    let joined = frames.join(",");
    format!("[{joined}]")
}

fn split_of(is_split: bool, row: usize) -> String {
    if !is_split {
        return "0cqw 0cqw".to_string();
    }
    let from_middle = row as f64 - SPLIT_MIDDLE;
    let spread = from_middle * SPLIT_SPREAD;
    let length = length_of(spread);
    format!("0cqw {length}")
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

/// The round the fill of a chapter starts with, while the chapter keeps
/// time: a new round draws a new fill.
fn rounds_of(is_timing: bool, round: u32) -> Vec<u32> {
    if is_timing {
        return vec![round];
    }
    Vec::new()
}

/// The chapter clock is not all that moves: a walk or a flight can still
/// be under way. Paused or off screen, all of it holds where it is, and it
/// goes on from there. Under reduced motion nothing is held: the theme
/// already keeps transitions to fades.
fn hold_stage(selector: &str, should_hold: bool) {
    let held = should_hold.to_string();
    let script = HOLD_STAGE.replace(SELECTOR_SLOT, selector);
    let script = script.replace(HELD_SLOT, &held);
    // The script needs no answer: it runs on its own.
    let _ = document::eval(&script);
}

/// A jump lands on its chapter: whatever was held half way from the
/// chapter before ends where it was going.
fn finish_held(selector: &str) {
    let script = FINISH_HELD.replace(SELECTOR_SLOT, selector);
    // The script needs no answer: it runs on its own.
    let _ = document::eval(&script);
}

fn stop_walk(walking: CopyValue<Option<Eval>>) {
    let mut walking = walking;
    let Ok(mut kept) = walking.try_write() else {
        return;
    };
    let stopped = kept.take();
    drop(kept);
    if let Some(script) = stopped {
        let _ = script.send(CLOSE);
    }
}

fn start_walk(walking: CopyValue<Option<Eval>>, selector: &str) {
    let keyframes = walk_keyframes_of();
    let duration = WALK_MS.to_string();
    let script = WALK.replace(SELECTOR_SLOT, selector);
    let script = script.replace(KEYFRAMES_SLOT, &keyframes);
    let script = script.replace(DURATION_SLOT, &duration);
    let started = document::eval(&script);
    let mut walking = walking;
    walking.set(Some(started));
}

/// Cancels the fill when the chapter that started it goes away.
struct FillWatch {
    watch: Eval,
}

impl Drop for FillWatch {
    fn drop(&mut self) {
        // Any message cancels the fill, and a page already gone has
        // nothing left to cancel.
        let _ = self.watch.send(false);
    }
}

fn order_of(is_running: bool) -> &'static str {
    if is_running {
        return "play";
    }
    "pause"
}

fn turn_fill(mark: &str, is_running: bool) {
    let order = order_of(is_running);
    let script = TURN_FILL.replace(MARK_SLOT, mark);
    let script = script.replace(ORDER_SLOT, order);
    // The script needs no answer: it runs on its own.
    let _ = document::eval(&script);
}

async fn follow_fill(mark: String, duration_ms: f64, is_running: bool, on_done: EventHandler<()>) {
    let duration = duration_ms.to_string();
    let running = is_running.to_string();
    let script = START_FILL.replace(MARK_SLOT, &mark);
    let script = script.replace(DURATION_SLOT, &duration);
    let script = script.replace(RUNNING_SLOT, &running);
    let watch = document::eval(&script);
    let mut fill = FillWatch { watch };
    loop {
        let received = fill.watch.recv::<bool>().await;
        if received.is_err() {
            break;
        }
        on_done.call(());
    }
}

fn mark_once_mounted(mark: &str, is_mounted: bool) -> Option<String> {
    if !is_mounted {
        return None;
    }
    Some(mark.to_string())
}

/// The bar of the chapter that plays is also its clock: it fills once
/// over the length of the chapter and its end starts the next one.
/// Paused, it holds its place and nothing else keeps time.
#[component]
fn ChapterFill(duration_ms: f64, is_running: bool, on_done: EventHandler<()>) -> Element {
    let mark = use_id();
    let mut is_mounted = use_signal(|| false);
    let mut has_started = use_hook(|| CopyValue::new(false));
    let fill_mark = mark_once_mounted(&mark, is_mounted());
    // Effects run after mount, and never on the server.
    use_effect(use_reactive!(|is_running| {
        if !is_mounted() {
            return;
        }
        if has_started.cloned() {
            turn_fill(&mark, is_running);
            return;
        }
        has_started.set(true);
        let started = mark.clone();
        spawn(follow_fill(started, duration_ms, is_running, on_done));
    }));
    rsx! {
        span {
            style: EMPTY_BAR,
            class: FILL,
            "data-ndekoui-fill": fill_mark,
            onmounted: move |_| is_mounted.set(true),
        }
    }
}

/// One chapter of the bar: its name, and its track, full once played,
/// filling while it plays.
#[component]
fn ChapterStep(
    index: usize,
    chapter: usize,
    round: u32,
    is_still: bool,
    is_running: bool,
    on_jump: EventHandler<usize>,
    on_done: EventHandler<()>,
) -> Element {
    let item = chapter_of(index);
    let is_current = index == chapter;
    let is_past = index < chapter;
    let is_held_full = is_current && is_still;
    let is_full = is_past || is_held_full;
    let is_timing = is_current && !is_still;
    let fill_rounds = rounds_of(is_timing, round);
    let label = step_label_of(&item, index);
    let name = item.label;
    let duration_ms = item.duration_ms;
    rsx! {
        li { class: "min-w-0",
            button {
                r#type: "button",
                aria_current: current_step_of(is_current),
                aria_label: label,
                "data-current": "{is_current}",
                onclick: move |_| on_jump.call(index),
                class: STEP_BUTTON,
                span { class: "truncate", "{name}" }
                span { class: "bg-foreground/10 group-hover/step:bg-foreground/15 relative block h-0.5 overflow-hidden rounded-full transition-colors duration-150",
                    if is_full {
                        span { class: "bg-primary absolute inset-0 rounded-full" }
                    }
                    for kept in fill_rounds {
                        ChapterFill {
                            key: "{kept}",
                            duration_ms,
                            is_running,
                            on_done,
                        }
                    }
                }
            }
        }
    }
}

/// A chunk of a document: its line, which splits from the others and
/// flies to its point, the point it becomes, and the ring that marks it
/// as a match.
#[component]
fn ChunkMark(chunk: Chunk, order: usize, chapter: usize) -> Element {
    let is_split = chapter == CHUNK_CHAPTER;
    let is_embedded = chapter >= EMBED_CHAPTER;
    let is_queried = chapter >= QUERY_CHAPTER;
    let is_asked = chapter == QUERY_CHAPTER;
    let is_match = is_nearest(&chunk.id);
    let is_marked = is_queried && is_match;
    let place = place_of_chunk(&chunk, is_embedded);
    let color = series_color_of(TOPIC_SERIES[chunk.topic]);
    let flight_delay_ms = order as u64 * FLIGHT_STAGGER_MS;
    let flight = translate_of(place);
    let flight_delay = delay_while(is_embedded, flight_delay_ms);
    let flight_style = format!("translate:{flight};{flight_delay}");
    let split = split_of(is_split, chunk.row);
    let split_delay = delay_while(is_split, SPLIT_AFTER_MS);
    let split_style = format!("translate:{split};{split_delay}");
    let dot_style = format!("background-color:{color}");
    let ring_style = delay_while(is_asked, WALK_MS);
    rsx! {
        span {
            style: flight_style,
            class: "absolute top-0 left-0 transition-[translate] duration-700 ease-(--ease-in-out-strong)",
            span {
                style: split_style,
                class: "absolute top-0 left-0 transition-[translate] duration-500 ease-(--ease-out-strong)",
                span {
                    "data-embedded": "{is_embedded}",
                    class: "bg-foreground/20 absolute top-0 left-0 h-[1.7cqw] w-[16cqw] origin-left -translate-y-1/2 rounded-full transition-[opacity,scale] duration-500 ease-(--ease-out-strong) data-[embedded=true]:scale-x-[0.12] data-[embedded=true]:opacity-0",
                }
            }
            span {
                "data-embedded": "{is_embedded}",
                style: dot_style,
                class: "absolute top-0 left-0 size-[2cqw] -translate-x-1/2 -translate-y-1/2 scale-50 rounded-full opacity-0 transition-[opacity,scale] duration-500 ease-(--ease-out-strong) data-[embedded=true]:scale-100 data-[embedded=true]:opacity-100",
            }
            span {
                "data-marked": "{is_marked}",
                style: ring_style,
                class: "ring-primary absolute top-0 left-0 size-[4.2cqw] -translate-x-1/2 -translate-y-1/2 scale-75 rounded-full opacity-0 ring-[1.5px] transition-[opacity,scale] duration-300 ease-(--ease-out-strong) data-[marked=true]:scale-100 data-[marked=true]:opacity-100",
            }
        }
    }
}

/// The caption of the chapter that plays, rising in once the one before
/// has left.
#[component]
fn Caption(chapter: usize, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let caption = chapter_of(chapter).caption;
    rsx! {
        p {
            class: "text-muted-foreground text-[13px] leading-5 text-balance",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{caption}"
        }
    }
}

fn topic_view(topic: usize, centre: Place, is_embedded: bool) -> Element {
    let translate = translate_of(centre);
    let color = series_color_of(TOPIC_SERIES[topic]);
    let halo_size = length_of(HALO_RADIUS * 2.0);
    let halo_top = length_of(-HALO_RADIUS);
    let halo_style = format!("background-color:{color};width:{halo_size};height:{halo_size}");
    let label_style = format!("top:{halo_top}");
    let label = TOPICS[topic];
    rsx! {
        span {
            key: "{topic}",
            "data-shown": "{is_embedded}",
            style: "translate:{translate}",
            class: "absolute top-0 left-0 opacity-0 transition-opacity duration-500 ease-(--ease-out-strong) data-[shown=true]:opacity-100 data-[shown=true]:delay-300",
            span {
                style: halo_style,
                class: "absolute top-0 left-0 -translate-x-1/2 -translate-y-1/2 rounded-full opacity-10",
            }
            span {
                style: label_style,
                class: "text-muted-foreground absolute left-0 -translate-x-1/2 -translate-y-full pb-0.5 text-[10px] leading-3 whitespace-nowrap",
                "{label}"
            }
        }
    }
}

fn document_view(index: usize, name: &str) -> Element {
    let style = document_style_of(index);
    rsx! {
        div {
            key: "{index}",
            style,
            class: "bg-card hairline-ring ring-border absolute rounded-md px-[2.5cqw] pt-[1cqw] shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            p { class: "text-muted-foreground truncate text-[10px] leading-3", "{name}" }
        }
    }
}

fn home_view(chunk: &Chunk) -> Element {
    let style = corner_of(chunk.home);
    let id = &chunk.id;
    rsx! {
        span { key: "{id}", style, class: CHUNK_HOME }
    }
}

fn link_view(index: usize, seats: [usize; 4], is_indexed: bool) -> Element {
    let [from_topic, from_seat, to_topic, to_seat] = seats;
    let from = seat_place_of(from_topic, from_seat);
    let to = seat_place_of(to_topic, to_seat);
    let draw_delay_ms = index as u64 * LINK_STAGGER_MS;
    let segment = segment_style_of(from, to, is_indexed);
    let delay = delay_while(is_indexed, draw_delay_ms);
    let style = format!("{segment};{delay}");
    rsx! {
        span {
            key: "{from_topic}{from_seat}{to_topic}{to_seat}",
            style,
            class: LINK,
        }
    }
}

fn walk_line_view(hop: Hop, is_queried: bool, is_asked: bool) -> Element {
    let segment = segment_style_of(hop.from, hop.to, is_queried);
    let delay = delay_while(is_asked, hop.leaves_ms);
    let style = format!("{segment};{delay}");
    let key = hop.leaves_ms;
    rsx! {
        span { key: "{key}", style, class: WALK_LINE }
    }
}

fn result_view(index: usize, result: SearchResult, is_ranked: bool) -> Element {
    let delay_ms = result_delay_of(index);
    let style = delay_while(is_ranked, delay_ms);
    let position = index + 1;
    let document = DOCUMENTS[result.document_index];
    let chunk_number = result.chunk_number;
    let score = format_score(result.score);
    let key = result.chunk_id;
    rsx! {
        li {
            key: "{key}",
            "data-shown": "{is_ranked}",
            style,
            class: RESULT_ROW,
            span { class: "text-muted-foreground tabular-nums", "{position}" }
            span { class: "min-w-0 flex-1 truncate font-medium", "{document}" }
            span { class: "text-muted-foreground hidden @md:inline", "chunk {chunk_number}" }
            span { class: "tabular-nums", "{score}" }
        }
    }
}

/// Retrieval augmented search in five chapters: documents cut into
/// chunks, chunks embedded as points that gather by topic, points linked
/// to their neighbours, a question walking the links towards its nearest
/// points, and the nearest chunks ranked as sources. Each chapter's bar is
/// its clock; a press jumps to a chapter, and the scene holds while paused
/// or off screen.
#[component]
fn VectorSearch() -> Element {
    let play = use_scene_play();
    let mut chapter = use_signal(|| RANK_CHAPTER);
    let mut round = use_signal(|| 0_u32);
    let mut is_paused = use_signal(|| false);
    let mut has_taken_over = use_signal(|| false);
    let walking = use_hook(|| CopyValue::new(None::<Eval>));
    let current = chapter();
    let paused = is_paused();
    let is_still = play.is_still;
    let is_running = play.is_playing && !paused;
    let is_stage_held = !is_running && !is_still;
    let is_embedded = current >= EMBED_CHAPTER;
    let is_indexed = current >= INDEX_CHAPTER;
    let is_queried = current >= QUERY_CHAPTER;
    let is_asked = current == QUERY_CHAPTER;
    let is_ranked = current >= RANK_CHAPTER;
    let is_walking = is_asked && !is_still;
    let walk_round = round();
    let selector = play.selector();
    let walk_selector = selector.clone();
    let hold_selector = selector.clone();
    use_drop(move || stop_walk(walking));
    // Effects run after mount, and never on the server.
    use_effect(use_reactive!(|is_walking, walk_round| {
        let _ = walk_round;
        stop_walk(walking);
        if !is_walking {
            return;
        }
        start_walk(walking, &walk_selector);
    }));
    use_effect(use_reactive!(|is_stage_held| {
        hold_stage(&hold_selector, is_stage_held);
    }));
    let advance = use_callback(move |()| {
        chapter.with_mut(|shown| *shown = next_chapter_of(*shown));
    });
    let jump_to = use_callback(move |index: usize| {
        finish_held(&selector);
        chapter.set(index);
        round.with_mut(|count| *count += 1);
        has_taken_over.set(true);
    });
    let mut toggle_pause = move || {
        is_paused.with_mut(|value| *value = !*value);
        has_taken_over.set(true);
    };
    let caption_list = use_presence_list(&[current], |index: &usize| *index, PresenceMode::Wait);
    let caption_rows = caption_list.rows();
    let presence_motion = rise_presence_of(is_still);
    let caption = chapter_of(current).caption;
    let is_demonstrating = !has_taken_over();
    let announcement = spoken_unless(is_demonstrating, caption).to_string();
    let chunks = chunks_of();
    let hops = walk_of();
    let walk_end = hops[2].to;
    let question = translate_of(QUESTION);
    let walker = translate_of(walk_end);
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
    rsx! {
        div {
            class: "flex w-full max-w-[34rem] flex-col gap-3",
            "data-ndekoui-scene-play": play.mark(),
            onmounted: move |event| play.on_mounted(event),
            div {
                aria_hidden: "true",
                class: "@container relative aspect-[16/10] w-full",
                div { class: "bg-foreground/[0.03] absolute top-[3.5cqw] left-[30cqw] h-[55.5cqw] w-[67cqw] rounded-lg" }
                span { class: "text-muted-foreground absolute top-[5cqw] right-[4.5cqw] text-[10px] leading-3",
                    "Vector space"
                }
                {topic_views}
                {document_views}
                {home_views}
                {link_views}
                {walk_views}
                for (order, chunk) in chunks.iter().enumerate() {
                    ChunkMark {
                        key: "{chunk.id}",
                        chunk: chunk.clone(),
                        order,
                        chapter: current,
                    }
                }
                span {
                    "data-shown": "{is_queried}",
                    style: "translate:{question}",
                    class: "absolute top-0 left-0 opacity-0 transition-opacity duration-300 ease-(--ease-out-strong) data-[shown=true]:opacity-100",
                    span { class: "bg-primary ring-primary/25 absolute top-0 left-0 size-[2.4cqw] -translate-x-1/2 -translate-y-1/2 rounded-full ring-[3px]" }
                    span { class: "text-primary-ink absolute top-0 left-[2.6cqw] -translate-y-1/2 text-[10px] leading-3 font-medium whitespace-nowrap",
                        "Question"
                    }
                }
                span {
                    "data-shown": "{is_queried}",
                    style: "translate:{walker}",
                    class: "absolute top-0 left-0 opacity-0 data-[shown=true]:opacity-100",
                    span { class: "ring-primary absolute top-0 left-0 size-[3.2cqw] -translate-x-1/2 -translate-y-1/2 rounded-full ring-2" }
                }
                div {
                    "data-shown": "{is_ranked}",
                    class: "surface-raised absolute bottom-[3.5cqw] left-[3cqw] w-[44cqw] max-w-52 min-w-32 translate-y-2 rounded-lg p-2 opacity-0 transition-[opacity,translate] duration-200 ease-(--ease-out-strong) data-[shown=true]:translate-y-0 data-[shown=true]:opacity-100 data-[shown=true]:duration-300",
                    p { class: "text-muted-foreground flex items-baseline justify-between gap-2 text-[10px] leading-3",
                        "Top matches"
                        span { "Illustrative" }
                    }
                    ol { class: "mt-1.5 flex flex-col gap-1", {result_views} }
                }
            }
            div { class: "flex min-h-10 items-start",
                for row in caption_rows {
                    Caption {
                        key: "{row.key}",
                        chapter: row.item,
                        presence: row.presence,
                        motion: presence_motion,
                    }
                }
            }
            div { class: "flex items-center gap-2",
                if !is_still {
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        aria_label: play_label,
                        onclick: move |_| toggle_pause(),
                        class: "shrink-0",
                        Swap { swap_key: play_label,
                            if paused {
                                PlayIcon {}
                            }
                            if !paused {
                                PauseIcon {}
                            }
                        }
                    }
                }
                ol { class: "grid min-w-0 flex-1 grid-cols-5 gap-1.5",
                    for index in 0..CHAPTERS.len() {
                        ChapterStep {
                            key: "{index}",
                            index,
                            chapter: current,
                            round: walk_round,
                            is_still,
                            is_running,
                            on_jump: jump_to,
                            on_done: advance,
                        }
                    }
                }
            }
            LiveRegion { message: announcement }
        }
    }
}

/// Vector search, chapter by chapter, from documents to ranked sources.
#[component]
pub fn Illustration08() -> Element {
    rsx! {
        VectorSearch {}
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
