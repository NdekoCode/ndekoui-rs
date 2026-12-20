use std::cell::RefCell;
use std::collections::HashMap;
use std::f64::consts::TAU;
use std::rc::{Rc, Weak};

use leptos::html::{Canvas, Div};
use leptos::prelude::*;
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::js_sys;
use leptos::web_sys::js_sys::{Array, Function, Reflect};
use leptos::web_sys::{Element, HtmlCanvasElement, PointerEvent, ResizeObserver};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};

use super::parts::canvas::{Pen, ThemeWatch, pen_of, token_of, watch_theme};
use super::parts::geometry::{degrees_of, nearest_angle_of, radians_of};
use super::parts::use_scene_play::use_scene_play;
use crate::components::core::dotted_map_points::{
    DOTTED_MAP_BOUNDS, DOTTED_MAP_HEIGHT, DOTTED_MAP_PATH, DOTTED_MAP_WIDTH,
};
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::motion_presets::rise_presence_of;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::toggle::ToggleSize;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

struct HelloLanguage {
    /// The language tag, also set on the greeting: `ru`.
    tag: &'static str,
    name: &'static str,
    endonym: &'static str,
    script: &'static str,
    greeting: &'static str,
    is_right_to_left: bool,
    /// Where its greeting stands on the globe, and where the globe turns
    /// to when it is picked: latitude, longitude.
    centre: [f64; 2],
}

/// Another place of the globe, with the greeting written there.
struct HelloPlace {
    greeting: &'static str,
    /// Latitude, longitude.
    location: [f64; 2],
}

/// A run of points on one line of the map, in the units of its grid.
struct MapRun {
    column: f64,
    line: f64,
    length: u32,
}

/// A place on a sphere of radius one: towards the east, towards the north
/// pole, towards longitude zero.
#[derive(Clone, Copy)]
struct Vector {
    east: f64,
    north: f64,
    front: f64,
}

/// Every point of land as a place on the sphere, kept in single precision
/// as React keeps it.
struct Land {
    east: Vec<f32>,
    north: Vec<f32>,
    front: Vec<f32>,
}

/// A greeting where it is written. `language` is its row in the list, or
/// none for another place.
struct Word {
    text: &'static str,
    place: Vector,
    language: Option<usize>,
}

/// How far the ink of a word reaches from its centre and from its
/// baseline, at the reference size.
#[derive(Clone, Copy)]
struct Ink {
    left: f64,
    right: f64,
    ascent: f64,
    descent: f64,
}

#[derive(Clone, Copy, Default)]
struct Bounds {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
}

/// Where a word stands in the frame being drawn.
#[derive(Clone, Copy)]
struct WordFrame {
    x: f64,
    y: f64,
    /// How much it faces the viewer: 0 near the rim and behind, 1 towards
    /// the middle.
    facing: f64,
    /// How much it is the picked greeting, from 0 to 1.
    emphasis: f64,
    size: f64,
    bounds: Bounds,
    is_placed: bool,
}

#[derive(Clone, Copy)]
struct Turn {
    from_longitude: f64,
    from_latitude: f64,
    to_longitude: f64,
    to_latitude: f64,
    started_at: f64,
}

/// How the globe is turned, as the sines and cosines a frame needs for
/// every point.
struct Facing {
    sin_longitude: f64,
    cos_longitude: f64,
    sin_latitude: f64,
    cos_latitude: f64,
}

/// Where a point of the sphere lands on the picture: across and up from
/// its centre, and how far it faces the viewer.
#[derive(Default)]
struct Seen {
    across: f64,
    up: f64,
    depth: f64,
}

/// The picked greeting claims its room first, then the words already
/// shown, so a word stays put while it can.
#[derive(Clone, Copy, PartialEq)]
enum Pass {
    Picked,
    Shown,
    New,
}

const PASSES: [Pass; 3] = [Pass::Picked, Pass::Shown, Pass::New];

struct GlobeState {
    /// The globe itself, for the frames it asks for.
    me: Weak<RefCell<GlobeState>>,
    canvas: HtmlCanvasElement,
    pen: Option<Pen>,
    width: f64,
    height: f64,
    centre_x: f64,
    centre_y: f64,
    radius: f64,
    land: Land,
    words: Vec<Word>,
    frames: Vec<WordFrame>,
    /// How far each word has faded in, from 0 to 1.
    shown: Vec<f32>,
    are_words_settled: bool,
    inks: HashMap<&'static str, Ink>,
    family: String,
    dot_color: String,
    word_color: String,
    lit_color: String,
    longitude: f64,
    latitude: f64,
    turn: Option<Turn>,
    lit: usize,
    fading: Option<usize>,
    /// How much of the light has passed from the language that fades to
    /// the one that is lit, from 0 to 1.
    glow: f64,
    spin_longitude: f64,
    spin_latitude: f64,
    grabbed_by: Option<i32>,
    last_x: f64,
    last_y: f64,
    last_move_at: f64,
    is_live: bool,
    frame: Option<AnimationFrameRequestHandle>,
    last_tick: f64,
    last_draw_at: f64,
}

type SharedGlobe = Rc<RefCell<GlobeState>>;

const LONGITUDE_SPAN: f64 = DOTTED_MAP_BOUNDS.lng_max - DOTTED_MAP_BOUNDS.lng_min;

const LATITUDE_SPAN: f64 = DOTTED_MAP_BOUNDS.lat_max - DOTTED_MAP_BOUNDS.lat_min;

/// The globe stops this short of the canvas edge, so the dots on its rim
/// are drawn whole.
const RIM_PX: f64 = 2.0;

const BODY_ALPHA: f64 = 0.04;

/// Dots are sorted into a few steps by how much they face the viewer, and
/// each step is filled at once.
const DOT_STEPS: usize = 5;

const DOT_RIM_PX: f64 = 0.7;

const DOT_FRONT_PX: f64 = 1.2;

const DOT_RIM_ALPHA: f64 = 0.1;

const DOT_FRONT_ALPHA: f64 = 0.34;

/// More greetings than this at once and the globe reads as a page of text.
const MAX_WORDS: usize = 8;

const WORD_PX: f64 = 13.0;

const PICKED_WORD_PX: f64 = 15.0;

const WORD_WEIGHT: u32 = 500;

const WORD_PAD_PX: f64 = 3.0;

const WORD_GAP_PX: f64 = 4.0;

/// A word fades in as it turns from the rim towards the viewer, between
/// these depths.
const WORD_FADE_FROM: f64 = 0.3;

const WORD_FADE_TO: f64 = 0.6;

const WORD_FADE_MS: f64 = 220.0;

const MIN_ALPHA: f64 = 0.01;

const NO_INK: Ink = Ink {
    left: 0.0,
    right: 0.0,
    ascent: 0.0,
    descent: 0.0,
};

const TURN_MS: f64 = 950.0;

/// A turn shorter than this, in degrees, is not worth a frame.
const ALREADY_THERE: f64 = 0.01;

const MAX_LATITUDE: f64 = 70.0;

const MOMENTUM_DECAY_MS: f64 = 420.0;

const HELD_STILL_MS: f64 = 80.0;

/// Degrees per millisecond under which a spin counts as over.
const MIN_SPIN: f64 = 0.002;

const MAX_SPIN: f64 = 0.6;

/// A frame that comes late, after a hidden tab, turns the globe no further
/// than this long would.
const MAX_STEP_MS: f64 = 50.0;

fn now_of() -> f64 {
    let performance = window().performance();
    performance.map(|clock| clock.now()).unwrap_or_default()
}

fn one_if(is_true: bool) -> f64 {
    if is_true {
        return 1.0;
    }
    0.0
}

fn share_of_step(step: usize) -> f64 {
    let middle = step as f64 + 0.5;
    middle / DOT_STEPS as f64
}

fn dot_radius_of(step: usize) -> f64 {
    let share = share_of_step(step);
    DOT_RIM_PX + (DOT_FRONT_PX - DOT_RIM_PX) * share
}

fn dot_alpha_of(step: usize) -> f64 {
    let share = share_of_step(step);
    DOT_RIM_ALPHA + (DOT_FRONT_ALPHA - DOT_RIM_ALPHA) * share
}

/// One `M<column> <line>h<length>` subpath of the map.
fn map_run_of(subpath: &str) -> Option<MapRun> {
    let (column, rest) = subpath.split_once(' ')?;
    let (line, length) = rest.split_once('h')?;
    Some(MapRun {
        column: column.parse().ok()?,
        line: line.parse().ok()?,
        length: length.parse().ok()?,
    })
}

fn map_runs_of() -> Vec<MapRun> {
    let subpaths = DOTTED_MAP_PATH.split('M');
    subpaths.filter_map(map_run_of).collect()
}

fn longitude_of(column: f64) -> f64 {
    let share = column / DOTTED_MAP_WIDTH;
    DOTTED_MAP_BOUNDS.lng_min + share * LONGITUDE_SPAN
}

fn latitude_of(line: f64) -> f64 {
    let share = line / DOTTED_MAP_HEIGHT;
    DOTTED_MAP_BOUNDS.lat_max - share * LATITUDE_SPAN
}

fn vector_of(latitude_deg: f64, longitude_deg: f64) -> Vector {
    let latitude = radians_of(latitude_deg);
    let longitude = radians_of(longitude_deg);
    let ring = latitude.cos();
    Vector {
        east: ring * longitude.sin(),
        north: latitude.sin(),
        front: ring * longitude.cos(),
    }
}

/// The points of the map as places of the sphere, line by line from north
/// to south.
fn land_of() -> Land {
    let mut land = Land {
        east: Vec::new(),
        north: Vec::new(),
        front: Vec::new(),
    };
    for run in map_runs_of() {
        let latitude = latitude_of(run.line);
        for step in 0..=run.length {
            let column = run.column + f64::from(step);
            let longitude = longitude_of(column);
            let vector = vector_of(latitude, longitude);
            land.east.push(vector.east as f32);
            land.north.push(vector.north as f32);
            land.front.push(vector.front as f32);
        }
    }
    land
}

/// The greetings of the list first, each at its centre, then the other
/// places.
fn words_of() -> Vec<Word> {
    let mut words = Vec::new();
    for (index, language) in LANGUAGES.iter().enumerate() {
        let [latitude, longitude] = language.centre;
        words.push(Word {
            text: language.greeting,
            place: vector_of(latitude, longitude),
            language: Some(index),
        });
    }
    for place in &PLACES {
        let [latitude, longitude] = place.location;
        words.push(Word {
            text: place.greeting,
            place: vector_of(latitude, longitude),
            language: None,
        });
    }
    words
}

fn blank_frame_of() -> WordFrame {
    WordFrame {
        x: 0.0,
        y: 0.0,
        facing: 0.0,
        emphasis: 0.0,
        size: WORD_PX,
        bounds: Bounds::default(),
        is_placed: false,
    }
}

fn font_of(size_px: f64, family: &str) -> String {
    format!("{WORD_WEIGHT} {size_px}px {family}")
}

fn number_of(value: &JsValue, key: &str) -> f64 {
    let name = JsValue::from_str(key);
    let found = Reflect::get(value, &name).ok();
    let number = found.and_then(|found| found.as_f64());
    number.unwrap_or_default()
}

/// A word is measured once, at the reference size, from its real ink:
/// scripts reach above and below the line differently.
fn ink_of(state: &mut GlobeState, text: &'static str) -> Ink {
    let known = state.inks.get(text).copied();
    if let Some(known) = known {
        return known;
    }
    let Some(pen) = state.pen.clone() else {
        return NO_INK;
    };
    let font = font_of(WORD_PX, &state.family);
    pen.set_text("font", &font);
    pen.set_text("textAlign", "center");
    pen.set_text("textBaseline", "alphabetic");
    let source = JsValue::from_str(text);
    let arguments = Array::of1(&source);
    let measured = pen.call_with("measureText", &arguments);
    let metrics = measured.unwrap_or_default();
    let ink = Ink {
        left: number_of(&metrics, "actualBoundingBoxLeft"),
        right: number_of(&metrics, "actualBoundingBoxRight"),
        ascent: number_of(&metrics, "actualBoundingBoxAscent"),
        descent: number_of(&metrics, "actualBoundingBoxDescent"),
    };
    state.inks.insert(text, ink);
    ink
}

fn family_of(element: &Element) -> String {
    let computed = window().get_computed_style(element);
    let Some(styles) = computed.ok().flatten() else {
        return String::new();
    };
    styles.get_property_value("font-family").unwrap_or_default()
}

fn ink(state: &mut GlobeState) {
    state.family = family_of(&state.canvas);
    state.dot_color = token_of(&state.canvas, "--foreground");
    state.word_color = token_of(&state.canvas, "--muted-foreground");
    state.lit_color = token_of(&state.canvas, "--primary-ink");
    state.inks.clear();
}

/// The dots and the words share this one centre and radius, so the globe
/// sits in its disk whatever the box.
fn measure(state: &mut GlobeState) {
    let width = f64::from(state.canvas.client_width());
    let height = f64::from(state.canvas.client_height());
    let short_side = width.min(height);
    let radius = short_side / 2.0 - RIM_PX;
    state.width = width;
    state.height = height;
    state.centre_x = width / 2.0;
    state.centre_y = height / 2.0;
    state.radius = radius.max(0.0);
    state.pen = pen_of(&state.canvas, width, height);
}

fn facing_of(state: &GlobeState) -> Facing {
    let longitude = radians_of(state.longitude);
    let latitude = radians_of(state.latitude);
    Facing {
        sin_longitude: longitude.sin(),
        cos_longitude: longitude.cos(),
        sin_latitude: latitude.sin(),
        cos_latitude: latitude.cos(),
    }
}

/// Turns a point of the sphere to where the viewer sees it. The result is
/// written into `seen`, so a frame makes no garbage.
fn see(facing: &Facing, east: f64, north: f64, front: f64, seen: &mut Seen) {
    let turned_front = east * facing.sin_longitude + front * facing.cos_longitude;
    seen.across = east * facing.cos_longitude - front * facing.sin_longitude;
    seen.up = north * facing.cos_latitude - turned_front * facing.sin_latitude;
    seen.depth = north * facing.sin_latitude + turned_front * facing.cos_latitude;
}

fn light_of(state: &GlobeState, language: Option<usize>) -> f64 {
    let Some(language) = language else {
        return 0.0;
    };
    if language == state.lit {
        return state.glow;
    }
    let is_fading = state.fading == Some(language);
    if is_fading {
        return 1.0 - state.glow;
    }
    0.0
}

fn ramp_of(from: f64, to: f64, value: f64) -> f64 {
    let progress = (value - from) / (to - from);
    let at_least = progress.max(0.0);
    let bounded = at_least.min(1.0);
    let squared = bounded * bounded;
    let easing = 3.0 - 2.0 * bounded;
    squared * easing
}

fn frame_word(state: &mut GlobeState, index: usize, facing: &Facing, seen: &mut Seen) {
    let word = &state.words[index];
    let text = word.text;
    let language = word.language;
    let place = word.place;
    see(facing, place.east, place.north, place.front, seen);
    let emphasis = light_of(state, language);
    let size_gap = PICKED_WORD_PX - WORD_PX;
    let size = WORD_PX + size_gap * emphasis;
    let scale = size / WORD_PX;
    let word_ink = ink_of(state, text);
    let half_height = ((word_ink.ascent + word_ink.descent) * scale) / 2.0;
    let reach_left = word_ink.left * scale + WORD_PAD_PX;
    let reach_right = word_ink.right * scale + WORD_PAD_PX;
    let reach_up = half_height + WORD_PAD_PX;
    let x = state.centre_x + seen.across * state.radius;
    let y = state.centre_y - seen.up * state.radius;
    let facing_share = ramp_of(WORD_FADE_FROM, WORD_FADE_TO, seen.depth);
    let frame = &mut state.frames[index];
    frame.x = x;
    frame.y = y;
    frame.facing = facing_share;
    frame.emphasis = emphasis;
    frame.size = size;
    frame.is_placed = false;
    frame.bounds.left = x - reach_left;
    frame.bounds.right = x + reach_right;
    frame.bounds.top = y - reach_up;
    frame.bounds.bottom = y + reach_up;
}

fn is_within_disk(state: &GlobeState, x: f64, y: f64) -> bool {
    let across = x - state.centre_x;
    let down = y - state.centre_y;
    let reach = state.radius - 1.0;
    let distance_squared = across * across + down * down;
    distance_squared <= reach * reach
}

fn is_inside_disk(state: &GlobeState, bounds: &Bounds) -> bool {
    let is_top_left_in = is_within_disk(state, bounds.left, bounds.top);
    let is_top_right_in = is_within_disk(state, bounds.right, bounds.top);
    let is_bottom_left_in = is_within_disk(state, bounds.left, bounds.bottom);
    let is_bottom_right_in = is_within_disk(state, bounds.right, bounds.bottom);
    let is_top_in = is_top_left_in && is_top_right_in;
    let is_bottom_in = is_bottom_left_in && is_bottom_right_in;
    is_top_in && is_bottom_in
}

fn boxes_overlap(first: &Bounds, second: &Bounds) -> bool {
    let is_left_of = first.right + WORD_GAP_PX <= second.left;
    let is_right_of = second.right + WORD_GAP_PX <= first.left;
    let is_above = first.bottom + WORD_GAP_PX <= second.top;
    let is_below = second.bottom + WORD_GAP_PX <= first.top;
    let is_apart_across = is_left_of || is_right_of;
    let is_apart_down = is_above || is_below;
    !is_apart_across && !is_apart_down
}

fn pass_of(state: &GlobeState, index: usize) -> Pass {
    let word = &state.words[index];
    let is_picked = word.language == Some(state.lit);
    if is_picked {
        return Pass::Picked;
    }
    let is_shown = state.shown[index] > 0.5;
    if is_shown {
        return Pass::Shown;
    }
    Pass::New
}

/// A placed word is in the way of every other one. A word still fading
/// out is in the way of a newcomer only, so two never cross.
fn is_in_the_way(state: &GlobeState, other_index: usize, is_newcomer: bool) -> bool {
    let other = &state.frames[other_index];
    let shown = f64::from(state.shown[other_index]);
    let is_visible = shown > MIN_ALPHA;
    let is_leaving = is_newcomer && is_visible;
    other.is_placed || is_leaving
}

fn collides(state: &GlobeState, index: usize, is_newcomer: bool) -> bool {
    let bounds = state.frames[index].bounds;
    for (other_index, other) in state.frames.iter().enumerate() {
        if other_index == index {
            continue;
        }
        if !is_in_the_way(state, other_index, is_newcomer) {
            continue;
        }
        if boxes_overlap(&other.bounds, &bounds) {
            return true;
        }
    }
    false
}

fn fits(state: &GlobeState, index: usize, placed_count: usize) -> bool {
    let frame = &state.frames[index];
    let has_room = placed_count < MAX_WORDS;
    let is_facing = frame.facing > 0.0;
    if !has_room || !is_facing {
        return false;
    }
    if !is_inside_disk(state, &frame.bounds) {
        return false;
    }
    let is_newcomer = pass_of(state, index) == Pass::New;
    !collides(state, index, is_newcomer)
}

/// Words claim their room in turn: a word that would cover one already
/// placed, or leave the disk, is left out.
fn place_words(state: &mut GlobeState) {
    let mut placed_count = 0;
    for pass in PASSES {
        for index in 0..state.frames.len() {
            let is_its_pass = pass_of(state, index) == pass;
            if !is_its_pass {
                continue;
            }
            if fits(state, index, placed_count) {
                state.frames[index].is_placed = true;
                placed_count += 1;
            }
        }
    }
}

fn moved_towards(current: f64, target: f64, step: f64) -> f64 {
    if current < target {
        let raised = current + step;
        return raised.min(target);
    }
    let lowered = current - step;
    lowered.max(target)
}

/// Words fade in and out over a few frames while the globe plays. Without
/// motion they are where they belong at once.
fn fade_words(state: &mut GlobeState, elapsed: f64) -> bool {
    let step = elapsed / WORD_FADE_MS;
    let mut is_settled = true;
    for index in 0..state.frames.len() {
        let target = one_if(state.frames[index].is_placed);
        let mut next = target;
        if state.is_live {
            let current = f64::from(state.shown[index]);
            next = moved_towards(current, target, step);
        }
        state.shown[index] = next as f32;
        if next != target {
            is_settled = false;
        }
    }
    is_settled
}

fn word_alpha_of(state: &GlobeState, index: usize) -> f64 {
    let shown = f64::from(state.shown[index]);
    shown * state.frames[index].facing
}

fn step_of_depth(depth: f64) -> usize {
    let scaled = depth * DOT_STEPS as f64;
    let step = scaled.floor() as usize;
    step.min(DOT_STEPS - 1)
}

/// A `Path2D`, made through the page as the crates bind no canvas drawing.
fn path_made() -> Option<JsValue> {
    let global = js_sys::global();
    let key = JsValue::from_str("Path2D");
    let found = Reflect::get(&global, &key).ok()?;
    let constructor = found.dyn_into::<Function>().ok()?;
    let arguments = Array::new();
    Reflect::construct(&constructor, &arguments).ok()
}

fn method_of(target: &JsValue, name: &str) -> Option<Function> {
    let key = JsValue::from_str(name);
    let found = Reflect::get(target, &key).ok()?;
    found.dyn_into::<Function>().ok()
}

fn apply_numbers(function: &Function, target: &JsValue, values: &[f64]) {
    let arguments = Array::new();
    for value in values {
        let number = JsValue::from_f64(*value);
        arguments.push(&number);
    }
    let _ = function.apply(target, &arguments);
}

fn draw_dots(state: &GlobeState, pen: &Pen, facing: &Facing, seen: &mut Seen) {
    let made: Option<Vec<JsValue>> = (0..DOT_STEPS).map(|_| path_made()).collect();
    let Some(layers) = made else {
        return;
    };
    // Every layer shares the methods of `Path2D`: they are looked up once.
    let Some(move_to) = method_of(&layers[0], "moveTo") else {
        return;
    };
    let Some(arc) = method_of(&layers[0], "arc") else {
        return;
    };
    let land = &state.land;
    for index in 0..land.east.len() {
        let east = f64::from(land.east[index]);
        let north = f64::from(land.north[index]);
        let front = f64::from(land.front[index]);
        see(facing, east, north, front, seen);
        if seen.depth <= 0.0 {
            continue;
        }
        let step = step_of_depth(seen.depth);
        let dot_radius = dot_radius_of(step);
        let x = state.centre_x + seen.across * state.radius;
        let y = state.centre_y - seen.up * state.radius;
        let layer = &layers[step];
        apply_numbers(&move_to, layer, &[x + dot_radius, y]);
        apply_numbers(&arc, layer, &[x, y, dot_radius, 0.0, TAU]);
    }
    pen.set_text("fillStyle", &state.dot_color);
    for (step, layer) in layers.iter().enumerate() {
        pen.set_number("globalAlpha", dot_alpha_of(step));
        let arguments = Array::of1(layer);
        let _ = pen.call_with("fill", &arguments);
    }
}

/// Each word sits on a clear patch: the dots under it fade out as the word
/// fades in.
fn clear_under_words(state: &GlobeState, pen: &Pen) {
    pen.set_text("globalCompositeOperation", "destination-out");
    pen.set_text("fillStyle", &state.dot_color);
    for (index, frame) in state.frames.iter().enumerate() {
        let alpha = word_alpha_of(state, index);
        if alpha < MIN_ALPHA {
            continue;
        }
        let bounds = frame.bounds;
        let width = bounds.right - bounds.left;
        let height = bounds.bottom - bounds.top;
        pen.set_number("globalAlpha", alpha);
        pen.call("fillRect", &[bounds.left, bounds.top, width, height]);
    }
    pen.set_text("globalCompositeOperation", "source-over");
}

/// The body goes under what is drawn, so the patches cleared for the words
/// keep its tint.
fn draw_body(state: &GlobeState, pen: &Pen) {
    pen.set_text("globalCompositeOperation", "destination-over");
    pen.set_number("globalAlpha", BODY_ALPHA);
    pen.set_text("fillStyle", &state.dot_color);
    pen.call("beginPath", &[]);
    pen.call(
        "arc",
        &[state.centre_x, state.centre_y, state.radius, 0.0, TAU],
    );
    pen.call("fill", &[]);
    pen.set_text("globalCompositeOperation", "source-over");
}

fn write_word(pen: &Pen, text: &str, x: f64, y: f64, color: &str, alpha: f64) {
    if alpha < MIN_ALPHA {
        return;
    }
    pen.set_number("globalAlpha", alpha);
    pen.set_text("fillStyle", color);
    let source = JsValue::from_str(text);
    let across = JsValue::from_f64(x);
    let down = JsValue::from_f64(y);
    let arguments = Array::of3(&source, &across, &down);
    let _ = pen.call_with("fillText", &arguments);
}

/// The picked greeting passes from the quiet ink to the brand ink on the
/// same letters, so its colour changes without a jump.
fn draw_words(state: &mut GlobeState, pen: &Pen) {
    pen.set_text("textAlign", "center");
    pen.set_text("textBaseline", "alphabetic");
    for index in 0..state.frames.len() {
        let alpha = word_alpha_of(state, index);
        if alpha < MIN_ALPHA {
            continue;
        }
        let text = state.words[index].text;
        let word_ink = ink_of(state, text);
        let frame = state.frames[index];
        let scale = frame.size / WORD_PX;
        let lift = ((word_ink.ascent - word_ink.descent) * scale) / 2.0;
        let baseline = frame.y + lift;
        let quiet_alpha = alpha * (1.0 - frame.emphasis);
        let lit_alpha = alpha * frame.emphasis;
        let font = font_of(frame.size, &state.family);
        pen.set_text("font", &font);
        write_word(pen, text, frame.x, baseline, &state.word_color, quiet_alpha);
        write_word(pen, text, frame.x, baseline, &state.lit_color, lit_alpha);
    }
}

fn paint(state: &mut GlobeState, pen: &Pen, facing: &Facing, seen: &mut Seen) {
    pen.call("clearRect", &[0.0, 0.0, state.width, state.height]);
    draw_dots(state, pen, facing, seen);
    clear_under_words(state, pen);
    draw_body(state, pen);
    draw_words(state, pen);
    pen.set_number("globalAlpha", 1.0);
}

fn render(state: &mut GlobeState) {
    let Some(pen) = state.pen.clone() else {
        return;
    };
    let has_room = state.radius > 0.0;
    if !has_room {
        return;
    }
    let now = now_of();
    let since_last = now - state.last_draw_at;
    let elapsed = since_last.min(MAX_STEP_MS);
    let facing = facing_of(state);
    let mut seen = Seen::default();
    state.last_draw_at = now;
    for index in 0..state.frames.len() {
        frame_word(state, index, &facing, &mut seen);
    }
    place_words(state);
    state.are_words_settled = fade_words(state, elapsed);
    paint(state, &pen, &facing, &mut seen);
}

fn eased_of(progress: f64) -> f64 {
    if progress < 0.5 {
        return 4.0 * progress.powi(3);
    }
    let left = 2.0 - 2.0 * progress;
    1.0 - left.powi(3) / 2.0
}

fn bounded_latitude_of(latitude: f64) -> f64 {
    let at_least = latitude.max(-MAX_LATITUDE);
    at_least.min(MAX_LATITUDE)
}

fn bounded_spin_of(spin: f64) -> f64 {
    let at_least = spin.max(-MAX_SPIN);
    at_least.min(MAX_SPIN)
}

fn is_spinning(state: &GlobeState) -> bool {
    let speed = state.spin_longitude.hypot(state.spin_latitude);
    speed > MIN_SPIN
}

fn stop_spin(state: &mut GlobeState) {
    state.spin_longitude = 0.0;
    state.spin_latitude = 0.0;
}

/// The light is on its new language for good, wherever the globe is.
fn end_light(state: &mut GlobeState) {
    state.glow = 1.0;
    state.fading = None;
}

fn arrive(state: &mut GlobeState, turn: Turn) {
    state.longitude = turn.to_longitude;
    state.latitude = turn.to_latitude;
    state.turn = None;
    end_light(state);
}

fn step_turn(state: &mut GlobeState, turn: Turn, now: f64) {
    let progress = (now - turn.started_at) / TURN_MS;
    if progress >= 1.0 {
        arrive(state, turn);
        return;
    }
    let eased = eased_of(progress);
    let longitude_gap = turn.to_longitude - turn.from_longitude;
    let latitude_gap = turn.to_latitude - turn.from_latitude;
    state.longitude = turn.from_longitude + longitude_gap * eased;
    state.latitude = turn.from_latitude + latitude_gap * eased;
    state.glow = eased;
}

fn step_spin(state: &mut GlobeState, elapsed: f64) {
    let decay = (-elapsed / MOMENTUM_DECAY_MS).exp();
    let latitude = state.latitude + state.spin_latitude * elapsed;
    state.longitude += state.spin_longitude * elapsed;
    state.latitude = bounded_latitude_of(latitude);
    state.spin_longitude *= decay;
    state.spin_latitude *= decay;
}

fn step(state: &mut GlobeState, now: f64, elapsed: f64) {
    if let Some(turn) = state.turn {
        step_turn(state, turn, now);
        return;
    }
    step_spin(state, elapsed);
}

fn is_at_rest(state: &GlobeState) -> bool {
    let is_turning = state.turn.is_some();
    let is_held = state.grabbed_by.is_some();
    let is_coasting = !is_held && is_spinning(state);
    let is_moving = is_turning || is_coasting;
    !is_moving && state.are_words_settled
}

fn frame_requested(state: &GlobeState) -> Option<AnimationFrameRequestHandle> {
    let me = state.me.clone();
    let requested = request_animation_frame_with_handle(move || tick_of(&me));
    requested.ok()
}

fn tick_of(me: &Weak<RefCell<GlobeState>>) {
    let Some(shared) = me.upgrade() else {
        return;
    };
    let now = now_of();
    tick(&mut shared.borrow_mut(), now);
}

/// Frames are asked for only while the globe turns or coasts, or a word
/// fades. At rest it is a still picture.
fn tick(state: &mut GlobeState, now: f64) {
    let since_last = now - state.last_tick;
    let elapsed = since_last.min(MAX_STEP_MS);
    let is_held = state.grabbed_by.is_some();
    state.last_tick = now;
    if !is_held {
        step(state, now, elapsed);
    }
    render(state);
    if !is_at_rest(state) {
        state.frame = frame_requested(state);
        return;
    }
    state.frame = None;
    if !is_held {
        stop_spin(state);
    }
}

fn wake(state: &mut GlobeState) {
    let is_awake = state.frame.is_some();
    if !state.is_live || is_awake {
        return;
    }
    state.last_tick = now_of();
    state.frame = frame_requested(state);
}

fn sleep(state: &mut GlobeState) {
    let pending = state.frame.take();
    if let Some(pending) = pending {
        pending.cancel();
    }
}

/// Draws the picture again, and asks for frames while something on it
/// still has to move.
fn render_and_follow(state: &mut GlobeState) {
    render(state);
    if !is_at_rest(state) {
        wake(state);
    }
}

/// Without motion, a turn that was on its way lands at once and a spin
/// stops where it is.
fn settle(state: &mut GlobeState) {
    sleep(state);
    if let Some(turn) = state.turn {
        arrive(state, turn);
    }
    stop_spin(state);
    render(state);
}

fn turn_to(state: &mut GlobeState, index: usize) {
    let Some(language) = LANGUAGES.get(index) else {
        return;
    };
    let [latitude, longitude] = language.centre;
    let to_longitude = nearest_angle_of(longitude, state.longitude);
    let to_latitude = bounded_latitude_of(latitude);
    let longitude_gap = (to_longitude - state.longitude).abs();
    let latitude_gap = (to_latitude - state.latitude).abs();
    let is_there = longitude_gap + latitude_gap < ALREADY_THERE;
    let is_same_language = index == state.lit;
    if is_same_language && is_there {
        return;
    }
    if !is_same_language {
        state.fading = Some(state.lit);
        state.lit = index;
        state.glow = 0.0;
    }
    stop_spin(state);
    state.turn = Some(Turn {
        from_longitude: state.longitude,
        from_latitude: state.latitude,
        to_longitude,
        to_latitude,
        started_at: now_of(),
    });
    if !state.is_live {
        settle(state);
        return;
    }
    wake(state);
}

fn grab(state: &mut GlobeState, event: &PointerEvent) {
    let is_main_button = event.button() == 0;
    let is_free = state.grabbed_by.is_none();
    if !is_main_button || !is_free {
        return;
    }
    sleep(state);
    stop_spin(state);
    end_light(state);
    state.turn = None;
    let pointer = event.pointer_id();
    state.grabbed_by = Some(pointer);
    state.last_x = f64::from(event.client_x());
    state.last_y = f64::from(event.client_y());
    state.last_move_at = event.time_stamp();
    let _ = state.canvas.set_pointer_capture(pointer);
    render_and_follow(state);
}

fn is_grabbing(state: &GlobeState, event: &PointerEvent) -> bool {
    let pointer = event.pointer_id();
    state.grabbed_by == Some(pointer)
}

fn drag(state: &mut GlobeState, event: &PointerEvent) {
    if !is_grabbing(state, event) {
        return;
    }
    let client_x = f64::from(event.client_x());
    let client_y = f64::from(event.client_y());
    let radius = state.radius.max(1.0);
    let degrees_per_pixel = degrees_of(1.0 / radius);
    let since_last = event.time_stamp() - state.last_move_at;
    let elapsed = since_last.max(1.0);
    let turned = (state.last_x - client_x) * degrees_per_pixel;
    let tilted = (client_y - state.last_y) * degrees_per_pixel;
    let spin_longitude = bounded_spin_of(turned / elapsed);
    let spin_latitude = bounded_spin_of(tilted / elapsed);
    state.longitude += turned;
    state.latitude = bounded_latitude_of(state.latitude + tilted);
    state.spin_longitude = state.spin_longitude * 0.5 + spin_longitude * 0.5;
    state.spin_latitude = state.spin_latitude * 0.5 + spin_latitude * 0.5;
    state.last_x = client_x;
    state.last_y = client_y;
    state.last_move_at = event.time_stamp();
    render_and_follow(state);
}

fn release(state: &mut GlobeState, event: &PointerEvent) {
    if !is_grabbing(state, event) {
        return;
    }
    let still_for = event.time_stamp() - state.last_move_at;
    let was_held_still = still_for > HELD_STILL_MS;
    state.grabbed_by = None;
    if was_held_still || !state.is_live {
        stop_spin(state);
        render_and_follow(state);
        return;
    }
    wake(state);
}

fn set_live(state: &mut GlobeState, is_live: bool) {
    state.is_live = is_live;
    if is_live {
        return;
    }
    settle(state);
}

fn refit(state: &mut GlobeState) {
    measure(state);
    render_and_follow(state);
}

fn reink(state: &mut GlobeState) {
    ink(state);
    render_and_follow(state);
}

fn globe_state_of(
    canvas: HtmlCanvasElement,
    start_index: usize,
    me: Weak<RefCell<GlobeState>>,
) -> GlobeState {
    let picked = LANGUAGES.get(start_index);
    let centre = picked.map(|language| language.centre);
    let [latitude, longitude] = centre.unwrap_or([0.0, 0.0]);
    let words = words_of();
    let frames = words.iter().map(|_| blank_frame_of()).collect();
    let shown = vec![0.0; words.len()];
    GlobeState {
        me,
        canvas,
        pen: None,
        width: 0.0,
        height: 0.0,
        centre_x: 0.0,
        centre_y: 0.0,
        radius: 0.0,
        land: land_of(),
        words,
        frames,
        shown,
        are_words_settled: true,
        inks: HashMap::new(),
        family: String::new(),
        dot_color: String::new(),
        word_color: String::new(),
        lit_color: String::new(),
        longitude,
        latitude: bounded_latitude_of(latitude),
        turn: None,
        lit: start_index,
        fading: None,
        glow: 1.0,
        spin_longitude: 0.0,
        spin_latitude: 0.0,
        grabbed_by: None,
        last_x: 0.0,
        last_y: 0.0,
        last_move_at: 0.0,
        is_live: false,
        frame: None,
        last_tick: 0.0,
        last_draw_at: 0.0,
    }
}

/// One canvas for the whole globe, with what watches its box and the
/// theme. It is drawn again only when something changes what it shows: a
/// turn, a drag, a spin, a word that fades, a new size or a new theme.
/// Dropping it stops its frames and its watchers.
struct GlobeRun {
    shared: SharedGlobe,
    resizer: ResizeObserver,
    _on_resize: Closure<dyn Fn()>,
    _theme: Option<ThemeWatch>,
}

impl GlobeRun {
    fn start(canvas: HtmlCanvasElement, start_index: usize) -> Option<Self> {
        let shared = Rc::new_cyclic(|me| {
            let state = globe_state_of(canvas, start_index, me.clone());
            RefCell::new(state)
        });
        ink(&mut shared.borrow_mut());
        refit(&mut shared.borrow_mut());
        let resized = Rc::clone(&shared);
        let on_resize = Closure::<dyn Fn()>::new(move || refit(&mut resized.borrow_mut()));
        let callback = on_resize.as_ref().unchecked_ref();
        let resizer = ResizeObserver::new(callback).ok()?;
        let watched = shared.borrow().canvas.clone();
        resizer.observe(&watched);
        let themed = Rc::clone(&shared);
        let theme = watch_theme(move || reink(&mut themed.borrow_mut()));
        Some(Self {
            shared,
            resizer,
            _on_resize: on_resize,
            _theme: theme,
        })
    }
}

impl Drop for GlobeRun {
    fn drop(&mut self) {
        let state = self.shared.try_borrow_mut();
        if let Ok(mut state) = state {
            sleep(&mut state);
        }
        self.resizer.disconnect();
    }
}

type StoredGlobe = StoredValue<Option<GlobeRun>, LocalStorage>;

fn shared_of(run: &Option<GlobeRun>) -> Option<SharedGlobe> {
    let run = run.as_ref()?;
    Some(Rc::clone(&run.shared))
}

fn shared_in(globe: StoredGlobe) -> Option<SharedGlobe> {
    let found = globe.try_with_value(shared_of);
    found.flatten()
}

fn language_of(index: usize) -> &'static HelloLanguage {
    &LANGUAGES[index]
}

/// The row of the language with `tag`, or the first one.
fn index_of(tag: &str) -> usize {
    let found = LANGUAGES.iter().position(|language| language.tag == tag);
    found.unwrap_or(0)
}

fn direction_of(language: &HelloLanguage) -> &'static str {
    if language.is_right_to_left {
        return "rtl";
    }
    "ltr"
}

fn caption_of(language: &HelloLanguage) -> String {
    format!("{}, {} script", language.name, language.script)
}

/// The greeting of the picked language, rising in once the one before has
/// left.
#[component]
fn Greeting(
    language: usize,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let shown = language_of(language);
    view! {
        <p
            lang=shown.tag
            dir=direction_of(shown)
            class="text-left text-4xl leading-[1.4] font-semibold"
            style=move || presence.style()
            node_ref=presence.node()
        >
            {shown.greeting}
        </p>
    }
}

fn language_item_of(language: &'static HelloLanguage) -> impl IntoView {
    view! {
        <ToggleGroupItem value=language.tag class="min-w-0 justify-start gap-1.5 px-2 text-xs">
            <span lang=language.tag>{language.endonym}</span>
            <span class="text-muted-foreground truncate font-normal">{language.name}</span>
        </ToggleGroupItem>
    }
}

/// A globe of dotted land with a greeting where each language is written,
/// the picked one lit and turned to the front. It turns to a language when
/// it is picked, and turns by hand, coasting when let go.
#[component]
fn HelloGlobe(
    /// The tag of the language that is picked.
    #[prop(into)]
    tag: Signal<String>,
    on_tag_change: Callback<String>,
) -> impl IntoView {
    let play = use_scene_play::<Div>();
    let is_playing = play.is_playing;
    let is_still = play.is_still;
    let canvas_ref = NodeRef::<Canvas>::new();
    let globe: StoredGlobe = StoredValue::new_local(None);
    let index = Memo::new(move |_| index_of(&tag.get()));
    let start_index = index_of(&tag.get_untracked());
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(canvas) = canvas_ref.get() else {
            return;
        };
        let run = GlobeRun::start(canvas, start_index);
        globe.try_set_value(run);
    });
    Effect::new(move |_| {
        let playing = is_playing.get();
        let Some(shared) = shared_in(globe) else {
            return;
        };
        set_live(&mut shared.borrow_mut(), playing);
    });
    Effect::new(move |_| {
        let current = index.get();
        let Some(shared) = shared_in(globe) else {
            return;
        };
        turn_to(&mut shared.borrow_mut(), current);
    });
    on_cleanup(move || {
        globe.try_set_value(None);
    });
    let grab_with = move |event: PointerEvent| {
        let Some(shared) = shared_in(globe) else {
            return;
        };
        grab(&mut shared.borrow_mut(), &event);
    };
    let drag_with = move |event: PointerEvent| {
        let Some(shared) = shared_in(globe) else {
            return;
        };
        drag(&mut shared.borrow_mut(), &event);
    };
    let release_with = move |event: PointerEvent| {
        let Some(shared) = shared_in(globe) else {
            return;
        };
        release(&mut shared.borrow_mut(), &event);
    };
    let greetings = use_presence_list(
        Signal::derive(move || vec![index.get()]),
        |row: &usize| *row,
        PresenceMode::Wait,
    );
    let presence_motion = Signal::derive(move || rise_presence_of(is_still.get()));
    let caption = move || caption_of(language_of(index.get()));
    let pressed = Signal::derive(move || {
        let language = language_of(index.get());
        vec![language.tag.to_string()]
    });
    let pick = Callback::new(move |pressed: Vec<String>| {
        let next = pressed.into_iter().next();
        let Some(next) = next else {
            return;
        };
        on_tag_change.run(next);
    });
    // Drawn inside the group, whose state the items read.
    let items = move || LANGUAGES.iter().map(language_item_of).collect_view();
    view! {
        <div node_ref=play.node_ref class="@container w-full max-w-[36rem]">
            <div class="flex flex-col items-center gap-4 @lg:flex-row @lg:gap-6">
                <div class="relative aspect-square w-full max-w-72 shrink-0 @lg:w-60">
                    <canvas
                        node_ref=canvas_ref
                        aria-hidden="true"
                        on:pointerdown=grab_with
                        on:pointermove=drag_with
                        on:pointerup=release_with
                        on:pointercancel=release_with
                        class="absolute inset-0 size-full cursor-grab touch-pan-y active:cursor-grabbing"
                    ></canvas>
                </div>
                <div class="flex w-full min-w-0 flex-1 flex-col gap-3">
                    <div class="flex min-h-[4.75rem] flex-col justify-end gap-1">
                        <For each=move || greetings.rows() key=|row| row.key let:row>
                            <Greeting language=row.item presence=row.presence motion=presence_motion />
                        </For>
                        <p class="text-muted-foreground text-xs">{caption}</p>
                    </div>
                    <ToggleGroup
                        attr:aria-label="Language"
                        value=pressed
                        on_value_change=pick
                        travel=true
                        size=ToggleSize::Sm
                        class="grid w-full grid-cols-2 gap-0.5"
                    >
                        {items}
                    </ToggleGroup>
                </div>
            </div>
        </div>
    }
}

static LANGUAGES: [HelloLanguage; 10] = [
    HelloLanguage {
        tag: "en",
        name: "English",
        endonym: "English",
        script: "Latin",
        greeting: "Hello",
        is_right_to_left: false,
        centre: [39.0, -98.0],
    },
    HelloLanguage {
        tag: "ru",
        name: "Russian",
        endonym: "Русский",
        script: "Cyrillic",
        greeting: "Привет",
        is_right_to_left: false,
        centre: [58.0, 70.0],
    },
    HelloLanguage {
        tag: "ar",
        name: "Arabic",
        endonym: "العربية",
        script: "Arabic",
        greeting: "مرحبا",
        is_right_to_left: true,
        centre: [26.0, 38.0],
    },
    HelloLanguage {
        tag: "hi",
        name: "Hindi",
        endonym: "हिन्दी",
        script: "Devanagari",
        greeting: "नमस्ते",
        is_right_to_left: false,
        centre: [22.0, 79.0],
    },
    HelloLanguage {
        tag: "zh",
        name: "Chinese",
        endonym: "中文",
        script: "Han",
        greeting: "你好",
        is_right_to_left: false,
        centre: [34.0, 105.0],
    },
    HelloLanguage {
        tag: "ja",
        name: "Japanese",
        endonym: "日本語",
        script: "Kana",
        greeting: "こんにちは",
        is_right_to_left: false,
        centre: [37.0, 138.0],
    },
    HelloLanguage {
        tag: "ko",
        name: "Korean",
        endonym: "한국어",
        script: "Hangul",
        greeting: "안녕하세요",
        is_right_to_left: false,
        centre: [37.0, 127.5],
    },
    HelloLanguage {
        tag: "el",
        name: "Greek",
        endonym: "Ελληνικά",
        script: "Greek",
        greeting: "Γεια σου",
        is_right_to_left: false,
        centre: [38.5, 23.5],
    },
    HelloLanguage {
        tag: "he",
        name: "Hebrew",
        endonym: "עברית",
        script: "Hebrew",
        greeting: "שלום",
        is_right_to_left: true,
        centre: [31.5, 35.0],
    },
    HelloLanguage {
        tag: "th",
        name: "Thai",
        endonym: "ไทย",
        script: "Thai",
        greeting: "สวัสดี",
        is_right_to_left: false,
        centre: [15.0, 101.0],
    },
];

static PLACES: [HelloPlace; 23] = [
    HelloPlace {
        greeting: "Hola",
        location: [23.6, -102.5],
    },
    HelloPlace {
        greeting: "Bonjour",
        location: [50.0, -72.0],
    },
    HelloPlace {
        greeting: "Hola",
        location: [4.5, -74.0],
    },
    HelloPlace {
        greeting: "Hola",
        location: [-34.0, -64.0],
    },
    HelloPlace {
        greeting: "Olá",
        location: [-10.0, -52.0],
    },
    HelloPlace {
        greeting: "Aloha",
        location: [20.8, -156.3],
    },
    HelloPlace {
        greeting: "Hola",
        location: [40.0, -3.7],
    },
    HelloPlace {
        greeting: "Bonjour",
        location: [46.6, 2.4],
    },
    HelloPlace {
        greeting: "Hallo",
        location: [51.2, 10.4],
    },
    HelloPlace {
        greeting: "Hej",
        location: [62.0, 15.0],
    },
    HelloPlace {
        greeting: "Привіт",
        location: [49.0, 31.5],
    },
    HelloPlace {
        greeting: "Merhaba",
        location: [39.0, 35.0],
    },
    HelloPlace {
        greeting: "مرحبا",
        location: [31.8, -7.0],
    },
    HelloPlace {
        greeting: "Sannu",
        location: [12.0, 8.5],
    },
    HelloPlace {
        greeting: "Habari",
        location: [-3.4, 36.0],
    },
    HelloPlace {
        greeting: "Sawubona",
        location: [-28.5, 30.5],
    },
    HelloPlace {
        greeting: "سلام",
        location: [32.5, 54.0],
    },
    HelloPlace {
        greeting: "Привет",
        location: [62.0, 125.0],
    },
    HelloPlace {
        greeting: "Xin chào",
        location: [16.0, 107.8],
    },
    HelloPlace {
        greeting: "Kumusta",
        location: [12.9, 122.0],
    },
    HelloPlace {
        greeting: "Halo",
        location: [-2.5, 118.0],
    },
    HelloPlace {
        greeting: "Hello",
        location: [-25.0, 134.0],
    },
    HelloPlace {
        greeting: "Kia ora",
        location: [-41.0, 174.0],
    },
];

const START_TAG: &str = "en";

const TOUR: [&str; 5] = ["ja", "ar", "hi", "ru", "el"];

const TOUR_HOLD_MS: f64 = 3200.0;

fn announcement_of(tag: &str) -> String {
    let found = LANGUAGES.iter().find(|item| item.tag == tag);
    let Some(language) = found else {
        return String::new();
    };
    format!("{}: {}", language.name, language.greeting)
}

fn tour_step_of(tag: RwSignal<String>, stop: &'static str) -> AutoplayStep {
    AutoplayStep::new(TOUR_HOLD_MS, move || tag.set(stop.to_string()))
}

/// A globe that says hello in the language picked under it, touring a few
/// languages while nobody takes over.
#[component]
pub fn Illustration12() -> impl IntoView {
    let tag = RwSignal::new(START_TAG.to_string());
    let steps: Vec<AutoplayStep> = TOUR
        .into_iter()
        .map(|stop| tour_step_of(tag, stop))
        .collect();
    let options = AutoplayOptions::new()
        .loop_after(TOUR_HOLD_MS)
        .on_reset(move || tag.set(START_TAG.to_string()));
    let autoplay = use_autoplay::<Div>(steps, options);
    let is_autoplaying = autoplay.is_autoplaying;
    let change_tag = Callback::new(move |next: String| tag.set(next));
    let message = Signal::derive(move || {
        let announcement = announcement_of(&tag.get());
        let demonstrating = is_autoplaying.get();
        spoken_unless(demonstrating, &announcement).to_string()
    });
    view! {
        <div node_ref=autoplay.node_ref class="flex w-full justify-center">
            <HelloGlobe tag=tag on_tag_change=change_tag />
            <LiveRegion message=message />
        </div>
    }
}
