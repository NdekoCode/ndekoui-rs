use leptos::ev;
use leptos::html::{Div, Span};
use leptos::prelude::*;
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::Element;
use leptos::web_sys::js_sys::{Array, Function, Object, Reflect};
use ndekoui_leptos::icons::{PauseIcon, PlayIcon};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};

use super::parts::delay::delay_while;
use super::parts::geometry::{degrees_of, rounded};
use super::parts::use_scene_animations::animate;
use super::parts::use_scene_play::use_scene_play;
use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::motion_presets::rise_presence_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_region::LiveRegion;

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

const FILL_KEYFRAMES: &str = r#"[{"transform":"scaleX(0)"},{"transform":"scaleX(1)"}]"#;

const PLAY: &str = "play";

const PAUSE: &str = "pause";

const FINISH: &str = "finish";

const CANCEL: &str = "cancel";

const PAUSED: &str = "paused";

const CHUNK_HOME: &str =
    "bg-foreground/[0.06] absolute h-[1.7cqw] w-[16cqw] -translate-y-1/2 rounded-full";

const LINK: &str = "bg-foreground/15 absolute h-px origin-left transition-transform duration-300 ease-(--ease-out-strong)";

const WALK_LINE: &str = "bg-primary absolute -mt-px h-0.5 origin-left rounded-full transition-transform duration-300 ease-(--ease-in-out-strong)";

const RESULT_ROW: &str = "flex -translate-x-1.5 items-center gap-1.5 text-[10px] leading-4 opacity-0 transition-[opacity,translate] duration-300 ease-(--ease-out-strong) data-[shown=true]:translate-x-0 data-[shown=true]:opacity-100";

const STEP_BUTTON: &str = "group/step text-muted-foreground hover:text-foreground data-[current=true]:text-foreground focus-visible:ring-ring focus-visible:ring-offset-background flex w-full cursor-pointer flex-col gap-1.5 rounded-md py-1 text-start text-[11px] leading-4 font-medium transition-colors duration-150 outline-none focus-visible:ring-2 focus-visible:ring-offset-2";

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

fn walk_options() -> String {
    format!(r#"{{"duration":{WALK_MS}}}"#)
}

fn fill_options_of(duration_ms: f64) -> String {
    format!(r#"{{"duration":{duration_ms},"easing":"linear","fill":"forwards"}}"#)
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

fn place_of_chunk(home: Place, plane: Place, is_embedded: bool) -> Place {
    if is_embedded {
        return plane;
    }
    home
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

/// Calls a method that takes nothing. An engine without it does nothing.
fn call_method(target: &JsValue, name: &str) {
    let key = JsValue::from_str(name);
    let found = Reflect::get(target, &key);
    let Ok(method) = found else {
        return;
    };
    let Ok(method) = method.dyn_into::<Function>() else {
        return;
    };
    let _ = method.call0(target);
}

/// Every animation on the stage and under it, CSS transitions included.
fn animations_in(stage: &Element) -> Vec<JsValue> {
    let options = Object::new();
    let subtree = JsValue::from_str("subtree");
    let _ = Reflect::set(&options, &subtree, &JsValue::TRUE);
    let key = JsValue::from_str("getAnimations");
    let Ok(method) = Reflect::get(stage, &key) else {
        return Vec::new();
    };
    let Ok(method) = method.dyn_into::<Function>() else {
        return Vec::new();
    };
    let Ok(found) = method.call1(stage, &options) else {
        return Vec::new();
    };
    let Ok(found) = found.dyn_into::<Array>() else {
        return Vec::new();
    };
    found.to_vec()
}

fn is_held(animation: &JsValue) -> bool {
    let key = JsValue::from_str("playState");
    let found = Reflect::get(animation, &key);
    let state = found.ok().and_then(|state| state.as_string());
    state.as_deref() == Some(PAUSED)
}

/// The chapter clock is not all that moves: a walk or a flight can still
/// be under way. Paused or off screen, all of it holds where it is, and it
/// goes on from there. Under reduced motion nothing is held: the theme
/// already keeps transitions to fades.
fn hold_stage(stage: &Element, should_hold: bool) {
    for animation in animations_in(stage) {
        if should_hold {
            call_method(&animation, PAUSE);
            continue;
        }
        let was_held = is_held(&animation);
        if was_held {
            call_method(&animation, PLAY);
        }
    }
}

/// A jump lands on its chapter: whatever was held half way from the
/// chapter before ends where it was going.
fn finish_held(stage: &Element) {
    for animation in animations_in(stage) {
        let was_held = is_held(&animation);
        if was_held {
            call_method(&animation, FINISH);
        }
    }
}

fn cancel_walk(walk: StoredValue<Option<JsValue>, LocalStorage>) {
    let taken = walk.try_update_value(Option::take);
    let Some(Some(animation)) = taken else {
        return;
    };
    call_method(&animation, CANCEL);
}

struct Fill {
    animation: JsValue,
    _on_finish: Closure<dyn Fn()>,
}

impl Drop for Fill {
    fn drop(&mut self) {
        call_method(&self.animation, CANCEL);
    }
}

/// Starts the fill paused, as the browser's own animation of the bar. It
/// is `None` when the engine has no animations.
fn start_fill(bar: &Element, duration_ms: f64, on_done: Callback<()>) -> Option<Fill> {
    let options = fill_options_of(duration_ms);
    let animation = animate(bar, FILL_KEYFRAMES, &options, false)?;
    call_method(&animation, PAUSE);
    let on_finish = Closure::<dyn Fn()>::new(move || on_done.run(()));
    let finish_key = JsValue::from_str("onfinish");
    Reflect::set(&animation, &finish_key, on_finish.as_ref()).ok()?;
    Some(Fill {
        animation,
        _on_finish: on_finish,
    })
}

fn follow_running(fill: &Option<Fill>, is_running: bool) {
    let Some(fill) = fill else {
        return;
    };
    if is_running {
        call_method(&fill.animation, PLAY);
        return;
    }
    call_method(&fill.animation, PAUSE);
}

/// The bar of the chapter that plays is also its clock: it fills once
/// over the length of the chapter and its end starts the next one.
/// Paused, it holds its place and nothing else keeps time.
#[component]
fn ChapterFill(duration_ms: f64, is_running: Signal<bool>, on_done: Callback<()>) -> impl IntoView {
    let bar_ref = NodeRef::<Span>::new();
    let fill = StoredValue::new_local(None::<Fill>);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let running = is_running.get();
        let has_fill = fill.with_value(Option::is_some);
        if !has_fill {
            let Some(bar) = bar_ref.get() else {
                return;
            };
            let started = start_fill(&bar, duration_ms, on_done);
            fill.set_value(started);
        }
        fill.with_value(|kept| follow_running(kept, running));
    });
    view! {
        <span
            node_ref=bar_ref
            style=EMPTY_BAR
            class="bg-primary absolute inset-0 origin-left rounded-full"
        ></span>
    }
}

/// One chapter of the bar: its name, and its track, full once played,
/// filling while it plays.
#[component]
fn ChapterStep(
    index: usize,
    chapter: RwSignal<usize>,
    round: RwSignal<u32>,
    is_still: Signal<bool>,
    is_running: Signal<bool>,
    on_jump: Callback<usize>,
    on_done: Callback<()>,
) -> impl IntoView {
    let item = chapter_of(index);
    let is_current = Memo::new(move |_| chapter.get() == index);
    let is_full = move || {
        let current = is_current.get();
        let is_past = index < chapter.get();
        let still = is_still.get();
        let is_held_full = current && still;
        is_past || is_held_full
    };
    let fill_rounds = move || {
        let current = is_current.get();
        let still = is_still.get();
        let is_timing = current && !still;
        rounds_of(is_timing, round.get())
    };
    let current_text = move || is_current.get().to_string();
    let aria_current = move || current_step_of(is_current.get());
    let label = step_label_of(&item, index);
    let duration_ms = item.duration_ms;
    let full_bar = move || {
        let full = is_full();
        full.then(|| view! { <span class="bg-primary absolute inset-0 rounded-full"></span> })
    };
    let jump = move |_: ev::MouseEvent| on_jump.run(index);
    view! {
        <li class="min-w-0">
            <button
                type="button"
                aria-current=aria_current
                aria-label=label
                data-current=current_text
                on:click=jump
                class=STEP_BUTTON
            >
                <span class="truncate">{item.label}</span>
                <span class="bg-foreground/10 group-hover/step:bg-foreground/15 relative block h-0.5 overflow-hidden rounded-full transition-colors duration-150">
                    {full_bar}
                    <For
                        each=fill_rounds
                        key=|kept| *kept
                        children=move |_| {
                            view! {
                                <ChapterFill
                                    duration_ms=duration_ms
                                    is_running=is_running
                                    on_done=on_done
                                />
                            }
                        }
                    />
                </span>
            </button>
        </li>
    }
}

/// A chunk of a document: its line, which splits from the others and
/// flies to its point, the point it becomes, and the ring that marks it
/// as a match.
#[component]
fn ChunkMark(chunk: Chunk, order: usize, chapter: Signal<usize>) -> impl IntoView {
    let flight_delay_ms = order as u64 * FLIGHT_STAGGER_MS;
    let home = chunk.home;
    let plane = chunk.plane;
    let row = chunk.row;
    let is_match = is_nearest(&chunk.id);
    let color = series_color_of(TOPIC_SERIES[chunk.topic]);
    let dot_style = format!("background-color:{color}");
    let flight_style = move || {
        let is_embedded = chapter.get() >= EMBED_CHAPTER;
        let place = place_of_chunk(home, plane, is_embedded);
        let translate = translate_of(place);
        let delay = delay_while(is_embedded, flight_delay_ms);
        format!("translate:{translate};{delay}")
    };
    let split_style = move || {
        let is_split = chapter.get() == CHUNK_CHAPTER;
        let translate = split_of(is_split, row);
        let delay = delay_while(is_split, SPLIT_AFTER_MS);
        format!("translate:{translate};{delay}")
    };
    let embedded_text = move || {
        let is_embedded = chapter.get() >= EMBED_CHAPTER;
        is_embedded.to_string()
    };
    let marked_text = move || {
        let is_queried = chapter.get() >= QUERY_CHAPTER;
        let is_marked = is_queried && is_match;
        is_marked.to_string()
    };
    let ring_style = move || {
        let is_asked = chapter.get() == QUERY_CHAPTER;
        delay_while(is_asked, WALK_MS)
    };
    view! {
        <span
            style=flight_style
            class="absolute top-0 left-0 transition-[translate] duration-700 ease-(--ease-in-out-strong)"
        >
            <span
                style=split_style
                class="absolute top-0 left-0 transition-[translate] duration-500 ease-(--ease-out-strong)"
            >
                <span
                    data-embedded=embedded_text
                    class="bg-foreground/20 absolute top-0 left-0 h-[1.7cqw] w-[16cqw] origin-left -translate-y-1/2 rounded-full transition-[opacity,scale] duration-500 ease-(--ease-out-strong) data-[embedded=true]:scale-x-[0.12] data-[embedded=true]:opacity-0"
                ></span>
            </span>
            <span
                data-embedded=embedded_text
                style=dot_style
                class="absolute top-0 left-0 size-[2cqw] -translate-x-1/2 -translate-y-1/2 scale-50 rounded-full opacity-0 transition-[opacity,scale] duration-500 ease-(--ease-out-strong) data-[embedded=true]:scale-100 data-[embedded=true]:opacity-100"
            ></span>
            <span
                data-marked=marked_text
                style=ring_style
                class="ring-primary absolute top-0 left-0 size-[4.2cqw] -translate-x-1/2 -translate-y-1/2 scale-75 rounded-full opacity-0 ring-[1.5px] transition-[opacity,scale] duration-300 ease-(--ease-out-strong) data-[marked=true]:scale-100 data-[marked=true]:opacity-100"
            ></span>
        </span>
    }
}

/// The caption of the chapter that plays, rising in once the one before
/// has left.
#[component]
fn Caption(chapter: usize, presence: PresenceRow, motion: Signal<PresenceMotion>) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let caption = chapter_of(chapter).caption;
    view! {
        <p
            class="text-muted-foreground text-[13px] leading-5 text-balance"
            style=move || presence.style()
            node_ref=presence.node()
        >
            {caption}
        </p>
    }
}

/// Retrieval augmented search in five chapters: documents cut into
/// chunks, chunks embedded as points that gather by topic, points linked
/// to their neighbours, a question walking the links towards its nearest
/// points, and the nearest chunks ranked as sources. Each chapter's bar is
/// its clock; a press jumps to a chapter, and the scene holds while paused
/// or off screen.
#[component]
fn VectorSearch() -> impl IntoView {
    let play = use_scene_play::<Div>();
    let stage_ref = NodeRef::<Div>::new();
    let walker_ref = NodeRef::<Span>::new();
    let chapter = RwSignal::new(RANK_CHAPTER);
    let round = RwSignal::new(0_u32);
    let is_paused = RwSignal::new(false);
    let has_taken_over = RwSignal::new(false);
    let walk = StoredValue::new_local(None::<JsValue>);
    let is_still = play.is_still;
    let is_running = Signal::derive(move || {
        let playing = play.is_playing.get();
        let paused = is_paused.get();
        playing && !paused
    });
    let is_stage_held = Signal::derive(move || {
        let running = is_running.get();
        let still = is_still.get();
        !running && !still
    });
    let shown_chapter: Signal<usize> = chapter.into();
    let is_embedded = Signal::derive(move || chapter.get() >= EMBED_CHAPTER);
    let is_indexed = Signal::derive(move || chapter.get() >= INDEX_CHAPTER);
    let is_queried = Signal::derive(move || chapter.get() >= QUERY_CHAPTER);
    let is_asked = Signal::derive(move || chapter.get() == QUERY_CHAPTER);
    let is_ranked = Signal::derive(move || chapter.get() >= RANK_CHAPTER);
    let presence_motion = Signal::derive(move || rise_presence_of(is_still.get()));
    let walk_keyframes = walk_keyframes_of();
    let walk_timing = walk_options();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let asked = is_asked.get();
        let still = is_still.get();
        round.track();
        let Some(walker) = walker_ref.get() else {
            return;
        };
        let is_walking = asked && !still;
        if !is_walking {
            return;
        }
        let started = animate(&walker, &walk_keyframes, &walk_timing, false);
        walk.set_value(started);
        on_cleanup(move || cancel_walk(walk));
    });
    Effect::new(move |_| {
        let should_hold = is_stage_held.get();
        let Some(stage) = stage_ref.get() else {
            return;
        };
        hold_stage(&stage, should_hold);
    });
    let advance = Callback::new(move |()| {
        chapter.update(|current| *current = next_chapter_of(*current));
    });
    let jump_to = Callback::new(move |index: usize| {
        let stage = stage_ref.get_untracked();
        if let Some(stage) = stage {
            finish_held(&stage);
        }
        chapter.set(index);
        round.update(|count| *count += 1);
        has_taken_over.set(true);
    });
    let toggle_pause = move || {
        is_paused.update(|paused| *paused = !*paused);
        has_taken_over.set(true);
    };
    let captions = use_presence_list(
        Signal::derive(move || vec![chapter.get()]),
        |index: &usize| *index,
        PresenceMode::Wait,
    );
    let announcement = Signal::derive(move || {
        let caption = chapter_of(chapter.get()).caption;
        let is_demonstrating = !has_taken_over.get();
        spoken_unless(is_demonstrating, caption).to_string()
    });
    let halo_size = length_of(HALO_RADIUS * 2.0);
    let halo_top = length_of(-HALO_RADIUS);
    let topic_views = TOPIC_CENTRES
        .iter()
        .enumerate()
        .map(|(topic, centre)| {
            let translate = translate_of(*centre);
            let color = series_color_of(TOPIC_SERIES[topic]);
            let halo_style = format!("background-color:{color};width:{halo_size};height:{halo_size}");
            let label_style = format!("top:{halo_top}");
            let place_style = format!("translate:{translate}");
            let shown = move || is_embedded.get().to_string();
            view! {
                <span
                    data-shown=shown
                    style=place_style
                    class="absolute top-0 left-0 opacity-0 transition-opacity duration-500 ease-(--ease-out-strong) data-[shown=true]:opacity-100 data-[shown=true]:delay-300"
                >
                    <span
                        style=halo_style
                        class="absolute top-0 left-0 -translate-x-1/2 -translate-y-1/2 rounded-full opacity-10"
                    ></span>
                    <span
                        style=label_style
                        class="text-muted-foreground absolute left-0 -translate-x-1/2 -translate-y-full pb-0.5 text-[10px] leading-3 whitespace-nowrap"
                    >
                        {TOPICS[topic]}
                    </span>
                </span>
            }
        })
        .collect_view();
    let document_views = DOCUMENTS
        .iter()
        .enumerate()
        .map(|(index, name)| {
            view! {
                <div
                    style=document_style_of(index)
                    class="bg-card hairline-ring ring-border absolute rounded-md px-[2.5cqw] pt-[1cqw] shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
                >
                    <p class="text-muted-foreground truncate text-[10px] leading-3">{*name}</p>
                </div>
            }
        })
        .collect_view();
    let chunks = chunks_of();
    let home_views = chunks
        .iter()
        .map(|chunk| view! { <span style=corner_of(chunk.home) class=CHUNK_HOME></span> })
        .collect_view();
    let link_views = LINK_SEATS
        .iter()
        .enumerate()
        .map(|(index, seats)| {
            let [from_topic, from_seat, to_topic, to_seat] = *seats;
            let from = seat_place_of(from_topic, from_seat);
            let to = seat_place_of(to_topic, to_seat);
            let draw_delay_ms = index as u64 * LINK_STAGGER_MS;
            let style = move || {
                let indexed = is_indexed.get();
                let segment = segment_style_of(from, to, indexed);
                let delay = delay_while(indexed, draw_delay_ms);
                format!("{segment};{delay}")
            };
            view! { <span style=style class=LINK></span> }
        })
        .collect_view();
    let walk_views = walk_of()
        .into_iter()
        .map(|hop| {
            let style = move || {
                let queried = is_queried.get();
                let asked = is_asked.get();
                let segment = segment_style_of(hop.from, hop.to, queried);
                let delay = delay_while(asked, hop.leaves_ms);
                format!("{segment};{delay}")
            };
            view! { <span style=style class=WALK_LINE></span> }
        })
        .collect_view();
    let chunk_marks = chunks
        .into_iter()
        .enumerate()
        .map(|(order, chunk)| view! { <ChunkMark chunk=chunk order=order chapter=shown_chapter /> })
        .collect_view();
    let result_views = RESULTS
        .iter()
        .enumerate()
        .map(|(index, result)| {
            let delay_ms = result_delay_of(index);
            let shown = move || is_ranked.get().to_string();
            let style = move || delay_while(is_ranked.get(), delay_ms);
            let position = index + 1;
            let document = DOCUMENTS[result.document_index];
            let chunk_number = result.chunk_number;
            let score = format_score(result.score);
            view! {
                <li data-shown=shown style=style class=RESULT_ROW>
                    <span class="text-muted-foreground tabular-nums">{position}</span>
                    <span class="min-w-0 flex-1 truncate font-medium">{document}</span>
                    <span class="text-muted-foreground hidden @md:inline">
                        "chunk " {chunk_number}
                    </span>
                    <span class="tabular-nums">{score}</span>
                </li>
            }
        })
        .collect_view();
    let step_views = (0..CHAPTERS.len())
        .map(|index| {
            view! {
                <ChapterStep
                    index=index
                    chapter=chapter
                    round=round
                    is_still=is_still
                    is_running=is_running
                    on_jump=jump_to
                    on_done=advance
                />
            }
        })
        .collect_view();
    let play_label = Signal::derive(move || play_label_of(is_paused.get()).to_string());
    let pause_button = move || {
        let still = is_still.get();
        (!still).then(|| {
            view! {
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label=move || play_label.get()
                    on_click=move |_: ev::MouseEvent| toggle_pause()
                    class="shrink-0"
                >
                    <Swap swap_key=play_label>
                        {move || is_paused.get().then(|| view! { <PlayIcon /> })}
                        {move || (!is_paused.get()).then(|| view! { <PauseIcon /> })}
                    </Swap>
                </Button>
            }
        })
    };
    let queried_text = move || is_queried.get().to_string();
    let ranked_text = move || is_ranked.get().to_string();
    let question = translate_of(QUESTION);
    let question_place = format!("translate:{question}");
    let hops = walk_of();
    let walk_end = hops[2].to;
    let walker = translate_of(walk_end);
    let walker_place = format!("translate:{walker}");
    view! {
        <div node_ref=play.node_ref class="flex w-full max-w-[34rem] flex-col gap-3">
            <div
                node_ref=stage_ref
                aria-hidden="true"
                class="@container relative aspect-[16/10] w-full"
            >
                <div class="bg-foreground/[0.03] absolute top-[3.5cqw] left-[30cqw] h-[55.5cqw] w-[67cqw] rounded-lg"></div>
                <span class="text-muted-foreground absolute top-[5cqw] right-[4.5cqw] text-[10px] leading-3">
                    "Vector space"
                </span>
                {topic_views}
                {document_views}
                {home_views}
                {link_views}
                {walk_views}
                {chunk_marks}
                <span
                    data-shown=queried_text
                    style=question_place
                    class="absolute top-0 left-0 opacity-0 transition-opacity duration-300 ease-(--ease-out-strong) data-[shown=true]:opacity-100"
                >
                    <span class="bg-primary ring-primary/25 absolute top-0 left-0 size-[2.4cqw] -translate-x-1/2 -translate-y-1/2 rounded-full ring-[3px]"></span>
                    <span class="text-primary-ink absolute top-0 left-[2.6cqw] -translate-y-1/2 text-[10px] leading-3 font-medium whitespace-nowrap">
                        "Question"
                    </span>
                </span>
                <span
                    node_ref=walker_ref
                    data-shown=queried_text
                    style=walker_place
                    class="absolute top-0 left-0 opacity-0 data-[shown=true]:opacity-100"
                >
                    <span class="ring-primary absolute top-0 left-0 size-[3.2cqw] -translate-x-1/2 -translate-y-1/2 rounded-full ring-2"></span>
                </span>
                <div
                    data-shown=ranked_text
                    class="surface-raised absolute bottom-[3.5cqw] left-[3cqw] w-[44cqw] max-w-52 min-w-32 translate-y-2 rounded-lg p-2 opacity-0 transition-[opacity,translate] duration-200 ease-(--ease-out-strong) data-[shown=true]:translate-y-0 data-[shown=true]:opacity-100 data-[shown=true]:duration-300"
                >
                    <p class="text-muted-foreground flex items-baseline justify-between gap-2 text-[10px] leading-3">
                        "Top matches" <span>"Illustrative"</span>
                    </p>
                    <ol class="mt-1.5 flex flex-col gap-1">{result_views}</ol>
                </div>
            </div>
            <div class="flex min-h-10 items-start">
                <For each=move || captions.rows() key=|row| row.key let:row>
                    <Caption chapter=row.item presence=row.presence motion=presence_motion />
                </For>
            </div>
            <div class="flex items-center gap-2">
                {pause_button}
                <ol class="grid min-w-0 flex-1 grid-cols-5 gap-1.5">{step_views}</ol>
            </div>
            <LiveRegion message=announcement />
        </div>
    }
}

/// Vector search, chapter by chapter, from documents to ranked sources.
#[component]
pub fn Illustration08() -> impl IntoView {
    view! { <VectorSearch /> }
}
