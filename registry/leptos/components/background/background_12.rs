use std::cell::RefCell;
use std::f64::consts::PI;
use std::rc::Rc;

use leptos::html::{self, Section};
use leptos::prelude::*;
use leptos::tachys::html::node_ref::node_ref;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use leptos::web_sys::{HtmlElement, ResizeObserver};

use super::parts::demo_band::DemoBand;
use super::parts::frame_loop::{AT_REST, NEXT_FRAME, clock_now};
use super::parts::hue::DEFAULT_HUE;
use super::parts::math::{Point, clamp, share_of, smoothstep, towards};
use super::parts::pointer::centre_in;
use super::parts::seeded::random_of;
use super::parts::stage::{Scene, SharedScene};
use super::parts::stage_canvas::{StageCanvas, StageHandle, use_stage_handle};
use super::parts::surface::{Inks, Pen, Surface, wipe_surface};
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, pressed_solid_of, use_press};
use crate::components::ui::button::Button;

const DEFAULT_COUNT: f64 = 9.0;

const MIN_COUNT: f64 = 3.0;

const MAX_COUNT: f64 = 16.0;

/// Points along one thread: enough for a thread bent around a hand to stay
/// a smooth curve.
const SAMPLES: usize = 48;

const LAST_SAMPLE: usize = SAMPLES - 1;

/// A thread starts just outside the box, so its cut end is never seen.
const OVERHANG_PX: f64 = 2.0;

/// The threads leave each edge over this stretch of its height, so none
/// starts in a corner.
const EDGE_FIRST: f64 = 0.06;

const EDGE_SPAN: f64 = 0.88;

/// How far a thread strays from its even place on the edge, as a share of
/// the gap between two. It stays under half the gap, so the threads keep
/// their order and never cross on their way in.
const EDGE_JITTER: f64 = 0.35;

/// Half the height of the bundle where it passes through the target: a
/// share of the box at rest.
const WAIST_SHARE: f64 = 0.075;

const TIGHT_WAIST_PX: f64 = 3.0;

/// Drawn tight, the edge end of a thread comes this share of the way
/// towards the height of the target.
const EDGE_PULL: f64 = 0.16;

/// How long each end of a thread runs level before it bends, as shares of
/// the way across. With the most curl the two still add up to less than
/// the way across, so a thread never bends back.
const LEAD: f64 = 0.42;

const TIGHT_LEAD: f64 = 0.24;

const TRAIL: f64 = 0.5;

const TIGHT_TRAIL: f64 = 0.3;

/// Each thread bends a little more or less than its neighbours, up to this
/// share either way.
const CURL: f64 = 0.12;

/// The pointer starts drawing the threads tight this far from the target,
/// and has them tight this near.
const TIGHTEN_FAR_PX: f64 = 320.0;

const TIGHTEN_NEAR_PX: f64 = 40.0;

const TENSION_EASE_S: f64 = 0.32;

const PRESENCE_EASE_S: f64 = 0.2;

const SETTLED: f64 = 0.002;

const GONE: f64 = 0.01;

const PART_RADIUS_PX: f64 = 96.0;

/// How far the hand pushes a thread aside at most. Under half the radius,
/// so two threads never cross.
const PART_PX: f64 = 22.0;

const THREAD_ALPHA: f64 = 0.24;

const PULSE_MS: f64 = 1300.0;

/// Presses quicker than a light takes to fade do not pile up: past this
/// many, the oldest goes.
const MAX_PULSES: usize = 3;

/// A light is a short stretch of thread: its head leads, its tail fades
/// back towards the target.
const TAIL: f64 = 0.22;

const TAIL_STEPS: usize = 6;

const TAIL_STEP: f64 = TAIL / TAIL_STEPS as f64;

const LIGHT_ALPHA: f64 = 0.9;

const LIGHT_WIDTH_PX: f64 = 1.5;

/// A light grows out of the target over the start of its run and fades
/// over its end.
const LIGHT_IN: f64 = 0.06;

const LIGHT_OUT: f64 = 0.72;

/// Under reduced motion a press lights every thread at once and lets go:
/// the colour changes, nothing travels.
const STILL_PULSE_MS: f64 = 900.0;

const STILL_LIGHT_ALPHA: f64 = 0.5;

const SEED: u32 = 12;

/// The threads, the hand among them, and the lights on their way.
struct Loom {
    count: usize,
    is_still: bool,
    inks: Inks,
    width: f64,
    height: f64,
    /// 1 for a thread that comes in from the left edge, -1 for one from the
    /// right edge.
    side: Vec<f64>,
    /// Where a thread leaves its edge, from 0 at the top to 1 at the foot.
    edge: Vec<f64>,
    /// Where a thread passes through the target, from -1 at the top of the
    /// bundle to 1 at its foot.
    slot: Vec<f64>,
    curl: Vec<f64>,
    /// Every point of every thread, from its edge end to the target.
    x: Vec<f64>,
    y: Vec<f64>,
    target: Option<HtmlElement>,
    knot: Point,
    is_knot_stale: bool,
    pointer: Point,
    has_pointer: bool,
    presence: f64,
    tension: f64,
    /// When each light was sent, oldest first.
    pulses: Vec<f64>,
}

/// How the threads lie for the tension of the moment.
struct Pose {
    waist: f64,
    lead: f64,
    trail: f64,
    pull: f64,
}

fn per_side_of(count: f64) -> usize {
    let whole = count.round();
    let per_side = clamp(whole, MIN_COUNT, MAX_COUNT);
    per_side as usize
}

fn side_of(is_from_left: bool) -> f64 {
    if is_from_left {
        return 1.0;
    }
    -1.0
}

fn edge_of(share: f64, gap: f64, random: &mut impl FnMut() -> f64) -> f64 {
    let roll = random();
    let doubled = roll * 2.0;
    let centred = doubled - 1.0;
    let reach = EDGE_JITTER * gap;
    let stray = centred * reach;
    let strayed = share + stray;
    let placed = clamp(strayed, 0.0, 1.0);
    let along = placed * EDGE_SPAN;
    EDGE_FIRST + along
}

fn curl_of(random: &mut impl FnMut() -> f64) -> f64 {
    let roll = random();
    let doubled = roll * 2.0;
    let centred = doubled - 1.0;
    let swing = centred * CURL;
    1.0 + swing
}

/// Half the threads come in from the left edge and half from the right,
/// each at an even place on its edge, strayed a little.
fn lay_threads(loom: &mut Loom, per_side: usize) {
    let mut random = random_of(SEED);
    let last_rank = per_side - 1;
    let gap = 1.0 / last_rank as f64;
    for thread in 0..loom.count {
        let is_from_left = thread < per_side;
        let rank = thread % per_side;
        let share = rank as f64 * gap;
        let spread = share * 2.0;
        loom.side[thread] = side_of(is_from_left);
        loom.edge[thread] = edge_of(share, gap, &mut random);
        loom.slot[thread] = spread - 1.0;
        loom.curl[thread] = curl_of(&mut random);
    }
}

fn loom_of(count: f64) -> Loom {
    let per_side = per_side_of(count);
    let total = per_side * 2;
    let points = total * SAMPLES;
    let mut loom = Loom {
        count: total,
        is_still: false,
        inks: Inks::default(),
        width: 0.0,
        height: 0.0,
        side: vec![0.0; total],
        edge: vec![0.0; total],
        slot: vec![0.0; total],
        curl: vec![0.0; total],
        x: vec![0.0; points],
        y: vec![0.0; points],
        target: None,
        knot: Point { x: 0.0, y: 0.0 },
        is_knot_stale: true,
        pointer: Point { x: 0.0, y: 0.0 },
        has_pointer: false,
        presence: 0.0,
        tension: 0.0,
        pulses: Vec::new(),
    };
    lay_threads(&mut loom, per_side);
    loom
}

/// The hand lets go under reduced motion: the threads stand at rest.
fn fit_loom(loom: &mut Loom, surface: &Surface, is_still: bool) {
    loom.width = surface.width;
    loom.height = surface.height;
    loom.is_still = is_still;
    loom.is_knot_stale = true;
    loom.has_pointer = false;
    if !is_still {
        return;
    }
    loom.presence = 0.0;
    loom.tension = 0.0;
}

/// The threads gather through the middle of the target, or the middle of
/// the box without one.
fn place_knot(loom: &mut Loom, surface: &Surface) {
    let half_width = surface.width / 2.0;
    let half_height = surface.height / 2.0;
    loom.is_knot_stale = false;
    loom.knot = Point {
        x: half_width,
        y: half_height,
    };
    let Some(target) = &loom.target else {
        return;
    };
    let centre = centre_in(&surface.canvas, target);
    if let Some(centre) = centre {
        loom.knot = centre;
    }
}

fn keep_knot_placed(loom: &mut Loom, surface: &Surface) {
    if loom.is_knot_stale {
        place_knot(loom, surface);
    }
}

fn tension_goal_of(loom: &Loom) -> f64 {
    if !loom.has_pointer {
        return 0.0;
    }
    let offset_x = loom.pointer.x - loom.knot.x;
    let offset_y = loom.pointer.y - loom.knot.y;
    let distance = offset_x.hypot(offset_y);
    smoothstep(TIGHTEN_FAR_PX, TIGHTEN_NEAR_PX, distance)
}

fn eased_of(current: f64, goal: f64, share: f64) -> f64 {
    let next = towards(current, goal, share);
    let gap = goal - next;
    let is_close = gap.abs() < SETTLED;
    if is_close {
        return goal;
    }
    next
}

/// The hand fades in and out, and the tension follows how near it is to
/// the target. It answers whether either is still on its way.
fn ease_hand(loom: &mut Loom, seconds: f64) -> bool {
    let is_there = u8::from(loom.has_pointer);
    let presence_goal = f64::from(is_there);
    let tension_goal = tension_goal_of(loom);
    let presence_share = share_of(seconds, PRESENCE_EASE_S);
    let tension_share = share_of(seconds, TENSION_EASE_S);
    loom.presence = eased_of(loom.presence, presence_goal, presence_share);
    loom.tension = eased_of(loom.tension, tension_goal, tension_share);
    let is_presence_settled = loom.presence == presence_goal;
    let is_tension_settled = loom.tension == tension_goal;
    let has_settled = is_presence_settled && is_tension_settled;
    !has_settled
}

fn ease_out_of(progress: f64) -> f64 {
    let left = 1.0 - progress;
    let squared = left * left;
    let cubed = squared * left;
    1.0 - cubed
}

fn pose_of(loom: &Loom) -> Pose {
    let tension = loom.tension;
    let rest_waist = loom.height * WAIST_SHARE;
    Pose {
        waist: towards(rest_waist, TIGHT_WAIST_PX, tension),
        lead: towards(LEAD, TIGHT_LEAD, tension),
        trail: towards(TRAIL, TIGHT_TRAIL, tension),
        pull: tension * EDGE_PULL,
    }
}

fn edge_x_of(loom: &Loom, side: f64) -> f64 {
    if side > 0.0 {
        return -OVERHANG_PX;
    }
    loom.width + OVERHANG_PX
}

/// A point along a cubic curve, one axis at a time.
fn cubic_of(start: f64, first: f64, second: f64, end: f64, along: f64) -> f64 {
    let back = 1.0 - along;
    let back_squared = back * back;
    let along_squared = along * along;
    let start_weight = back_squared * back;
    let first_weight = 3.0 * back_squared * along;
    let second_weight = 3.0 * back * along_squared;
    let end_weight = along_squared * along;
    let from_start = start_weight * start;
    let from_first = first_weight * first;
    let from_second = second_weight * second;
    let from_end = end_weight * end;
    from_start + from_first + from_second + from_end
}

/// A thread runs level from its edge, bends, and runs level again into
/// its place in the bundle at the target.
fn shape_thread(loom: &mut Loom, thread: usize, pose: &Pose) {
    let knot = loom.knot;
    let side = loom.side[thread];
    let start_x = edge_x_of(loom, side);
    let rest_y = loom.edge[thread] * loom.height;
    let start_y = towards(rest_y, knot.y, pose.pull);
    let lift = loom.slot[thread] * pose.waist;
    let end_y = knot.y + lift;
    let across = knot.x - start_x;
    let span = across.abs();
    let curled = pose.lead * loom.curl[thread];
    let lead_length = span * curled;
    let trail_length = span * pose.trail;
    let lead_step = side * lead_length;
    let trail_step = side * trail_length;
    let first_x = start_x + lead_step;
    let second_x = knot.x - trail_step;
    let base = thread * SAMPLES;
    let last = LAST_SAMPLE as f64;
    for sample in 0..SAMPLES {
        let along = sample as f64 / last;
        let index = base + sample;
        loom.x[index] = cubic_of(start_x, first_x, second_x, knot.x, along);
        loom.y[index] = cubic_of(start_y, start_y, end_y, end_y, along);
    }
}

fn shape_threads(loom: &mut Loom) {
    let pose = pose_of(loom);
    for thread in 0..loom.count {
        shape_thread(loom, thread, &pose);
    }
}

fn push_away(loom: &mut Loom, index: usize, strength: f64) {
    let offset_x = loom.x[index] - loom.pointer.x;
    let offset_y = loom.y[index] - loom.pointer.y;
    let is_far_across = offset_x.abs() > PART_RADIUS_PX;
    let is_far_down = offset_y.abs() > PART_RADIUS_PX;
    if is_far_across || is_far_down {
        return;
    }
    let distance = offset_x.hypot(offset_y);
    let is_outside = distance >= PART_RADIUS_PX;
    let is_on_it = distance == 0.0;
    if is_outside || is_on_it {
        return;
    }
    let farness = distance / PART_RADIUS_PX;
    let nearness = 1.0 - farness;
    let falloff = nearness * nearness;
    let push = falloff * strength;
    let share = push / distance;
    let push_x = offset_x * share;
    let push_y = offset_y * share;
    loom.x[index] += push_x;
    loom.y[index] += push_y;
}

/// The threads part around the hand, less as they are drawn tight.
fn part_around(loom: &mut Loom) {
    let is_away = loom.presence < GONE;
    if is_away {
        return;
    }
    let looseness = 1.0 - loom.tension;
    let reach = PART_PX * loom.presence;
    let strength = reach * looseness;
    for index in 0..loom.x.len() {
        push_away(loom, index, strength);
    }
}

/// A point between two samples of a thread: `place` counts samples from
/// its edge end.
fn point_at(loom: &Loom, base: usize, place: f64) -> Point {
    let lower = place.floor();
    let next = lower + 1.0;
    let last = LAST_SAMPLE as f64;
    let upper = next.min(last);
    let share = place - lower;
    let lower_sample = lower as usize;
    let upper_sample = upper as usize;
    let lower_index = base + lower_sample;
    let upper_index = base + upper_sample;
    let x = towards(loom.x[lower_index], loom.x[upper_index], share);
    let y = towards(loom.y[lower_index], loom.y[upper_index], share);
    Point { x, y }
}

/// Traces a thread between two shares of its length, from 0 at its edge
/// end to 1 at the target.
fn trace_between(pen: &Pen, loom: &Loom, thread: usize, from: f64, to: f64) {
    let last = LAST_SAMPLE as f64;
    let start = from * last;
    let end = to * last;
    if end <= start {
        return;
    }
    let base = thread * SAMPLES;
    let first = point_at(loom, base, start);
    let final_point = point_at(loom, base, end);
    let first_whole = start.floor() as usize;
    let first_inside = first_whole + 1;
    // The samples strictly before `end`.
    let past_inside = end.ceil() as usize;
    pen.move_to(first.x, first.y);
    for sample in first_inside..past_inside {
        let index = base + sample;
        pen.line_to(loom.x[index], loom.y[index]);
    }
    pen.line_to(final_point.x, final_point.y);
}

fn draw_threads(pen: &Pen, loom: &Loom, surface: &Surface) {
    let hairline = 1.0 / surface.pixel_ratio;
    pen.set_alpha(THREAD_ALPHA);
    pen.set_stroke(&loom.inks.line);
    pen.set_line_width(hairline);
    pen.begin_path();
    for thread in 0..loom.count {
        trace_between(pen, loom, thread, 0.0, 1.0);
    }
    pen.stroke();
}

fn envelope_of(progress: f64) -> f64 {
    let rising = smoothstep(0.0, LIGHT_IN, progress);
    let fading = smoothstep(LIGHT_OUT, 1.0, progress);
    let remaining = 1.0 - fading;
    rising * remaining
}

fn draw_tail_step(pen: &Pen, loom: &Loom, head: f64, step: usize, strength: f64) {
    let steps = step as f64;
    let offset = steps * TAIL_STEP;
    let from = head + offset;
    let to = from + TAIL_STEP;
    let end = to.min(1.0);
    let fading = steps / TAIL_STEPS as f64;
    let remaining = 1.0 - fading;
    let alpha = strength * remaining;
    pen.set_alpha(alpha);
    pen.begin_path();
    for thread in 0..loom.count {
        trace_between(pen, loom, thread, from, end);
    }
    pen.stroke();
}

/// A light leaves the target and runs out to the edges along every
/// thread, its tail fading behind it.
fn draw_travelling_light(pen: &Pen, loom: &Loom, sent_at: f64, now: f64) {
    let age = now - sent_at;
    let raw = age / PULSE_MS;
    let progress = clamp(raw, 0.0, 1.0);
    let travelled = ease_out_of(progress);
    let head = 1.0 - travelled;
    let envelope = envelope_of(progress);
    let strength = envelope * LIGHT_ALPHA;
    for step in 0..TAIL_STEPS {
        draw_tail_step(pen, loom, head, step, strength);
    }
}

fn draw_still_light(pen: &Pen, loom: &Loom, sent_at: f64, now: f64) {
    let age = now - sent_at;
    let raw = age / STILL_PULSE_MS;
    let progress = clamp(raw, 0.0, 1.0);
    let turn = progress * PI;
    let swell = turn.sin();
    let alpha = swell * STILL_LIGHT_ALPHA;
    pen.set_alpha(alpha);
    pen.begin_path();
    for thread in 0..loom.count {
        trace_between(pen, loom, thread, 0.0, 1.0);
    }
    pen.stroke();
}

type LightDrawer = fn(&Pen, &Loom, f64, f64);

fn draw_light_of(is_still: bool) -> LightDrawer {
    if is_still {
        return draw_still_light;
    }
    draw_travelling_light
}

fn draw_lights(pen: &Pen, loom: &Loom, now: f64) {
    let draw_light = draw_light_of(loom.is_still);
    pen.set_stroke(&loom.inks.hue);
    pen.set_line_width(LIGHT_WIDTH_PX);
    for sent_at in &loom.pulses {
        draw_light(pen, loom, *sent_at, now);
    }
}

fn draw_loom(loom: &mut Loom, surface: &Surface, now: f64) {
    let pen = &surface.pen;
    keep_knot_placed(loom, surface);
    shape_threads(loom);
    part_around(loom);
    wipe_surface(surface);
    pen.set_line_cap("butt");
    pen.set_line_join("round");
    draw_threads(pen, loom, surface);
    draw_lights(pen, loom, now);
}

fn pulse_ms_of(is_still: bool) -> f64 {
    if is_still {
        return STILL_PULSE_MS;
    }
    PULSE_MS
}

fn live_of(pulses: &[f64], now: f64, lasts: f64) -> Vec<f64> {
    let mut live = Vec::new();
    for sent_at in pulses {
        let age = now - sent_at;
        let is_live = age < lasts;
        if is_live {
            live.push(*sent_at);
        }
    }
    live
}

fn send_light(loom: &mut Loom, now: f64) {
    let is_full = loom.pulses.len() >= MAX_PULSES;
    if is_full {
        loom.pulses.remove(0);
    }
    loom.pulses.push(now);
}

/// The loop runs while the hand moves or a light travels, and rests
/// otherwise.
fn step_loom(loom: &mut Loom, surface: &Surface, seconds: f64, now: f64) -> f64 {
    keep_knot_placed(loom, surface);
    let is_hand_moving = ease_hand(loom, seconds);
    let lasts = pulse_ms_of(loom.is_still);
    loom.pulses = live_of(&loom.pulses, now, lasts);
    draw_loom(loom, surface, now);
    let has_light = !loom.pulses.is_empty();
    let is_moving = is_hand_moving || has_light;
    if is_moving {
        return NEXT_FRAME;
    }
    AT_REST
}

impl Loom {
    /// The threads gather through `target`, or the middle of the box
    /// without one. It is measured again before the next drawing.
    fn aim_at(&mut self, target: Option<HtmlElement>) {
        self.target = target;
        self.is_knot_stale = true;
    }

    /// Sends a light out along every thread.
    fn pulse(&mut self) {
        let now = clock_now();
        send_light(self, now);
    }
}

impl Scene for Loom {
    fn ink(&mut self, inks: &Inks) {
        self.inks = inks.clone();
    }

    fn fit(&mut self, surface: &Surface, is_still: bool) {
        fit_loom(self, surface, is_still);
    }

    fn draw(&mut self, surface: &Surface) {
        let now = clock_now();
        draw_loom(self, surface, now);
    }

    fn step(&mut self, surface: &Surface, seconds: f64, now: f64) -> f64 {
        step_loom(self, surface, seconds, now)
    }

    fn pointer_moved(&mut self, x: f64, y: f64) {
        self.pointer.x = x;
        self.pointer.y = y;
        self.has_pointer = true;
    }

    fn pointer_left(&mut self) {
        self.has_pointer = false;
    }
}

type SharedLoom = Rc<RefCell<Loom>>;

/// What reaches the threads from outside, as React's imperative handle.
#[derive(Clone, Copy)]
struct ThreadsHandle {
    loom: StoredValue<Option<SharedLoom>, LocalStorage>,
    stage: StageHandle,
}

impl ThreadsHandle {
    /// Sends a light out along every thread. Nothing is sent before the
    /// threads are on the page.
    fn pulse(&self) {
        let _ = self.loom.try_with_value(pulse_loom);
        self.stage.refresh();
    }
}

fn pulse_loom(loom: &Option<SharedLoom>) {
    if let Some(loom) = loom {
        loom.borrow_mut().pulse();
    }
}

/// A handle for the threads, kept for the life of the component.
fn use_threads_handle() -> ThreadsHandle {
    let loom = StoredValue::new_local(None);
    let stage = use_stage_handle();
    ThreadsHandle { loom, stage }
}

/// Aims the threads at the target again each time its box changes.
/// Dropping it stops watching.
struct AimWatch {
    observer: ResizeObserver,
    _on_resize: Closure<dyn Fn()>,
}

impl AimWatch {
    fn start(element: &HtmlElement, aim: impl Fn() + 'static) -> Option<Self> {
        let on_resize = Closure::<dyn Fn()>::new(aim);
        let callback = on_resize.as_ref().unchecked_ref();
        let observer = ResizeObserver::new(callback).ok()?;
        observer.observe(element);
        let watch = Self {
            observer,
            _on_resize: on_resize,
        };
        Some(watch)
    }
}

impl Drop for AimWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

fn aim_of(
    loom: SharedLoom,
    target: Option<HtmlElement>,
    stage: StageHandle,
) -> impl Fn() + 'static {
    move || {
        let aimed = target.clone();
        loom.borrow_mut().aim_at(aimed);
        stage.refresh();
    }
}

/// Long enough for a light to reach the edges and fade before the
/// demonstration presses again.
const BETWEEN_PULSES_MS: f64 = 2600.0;

/// The control the demonstration presses.
const LIGHT: &str = "light";

/// Threads that gather through one button, which sends a light along
/// them. The band presses it while nobody else does.
#[component]
pub fn Background12() -> impl IntoView {
    let threads = use_threads_handle();
    let button = NodeRef::<html::Button>::new();
    let (pressed, press) = use_press::<&'static str>();
    let lead = PRESS_LEAD_MS as f64;
    let steps = vec![
        AutoplayStep::new(BETWEEN_PULSES_MS, move || press.run(LIGHT)),
        AutoplayStep::new(lead, move || threads.pulse()),
    ];
    let options = AutoplayOptions::new().loop_after(0.0);
    let autoplay = use_autoplay::<Section>(steps, options);
    let button_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(LIGHT);
        pressed_solid_of(is_pressed).to_string()
    });
    view! {
        <DemoBand
            node_ref=autoplay.node_ref
            title="Threads that gather through one button"
            background=move || view! { <Threads target=button handle=threads /> }
        >
            {light_button(button, threads, button_class)}
        </DemoBand>
    }
}

/// The button the threads gather through. Its element goes to `button`.
fn light_button(
    button: NodeRef<html::Button>,
    threads: ThreadsHandle,
    class: Signal<String>,
) -> impl IntoView {
    let view = view! {
        <Button on_click=move |_| threads.pulse() class=class>
            "Light the threads"
        </Button>
    };
    view.add_any_attr(node_ref(button))
}

/// Hairline threads that come in from the left and right edges and gather
/// through one element. They are in place from the start, tighten as the
/// pointer nears the target and part around the pointer, and a pulse,
/// through `handle`, sends a light out along every one. One canvas, drawn
/// only while something moves. It fills its parent, which must be
/// positioned. Under reduced motion the threads stand still, and a pulse
/// lights them all at once and fades.
#[component]
fn Threads(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Any colour token, such as `var(--primary)` or `var(--series-2)`. A
    /// light takes it.
    #[prop(into, default = Signal::stored(DEFAULT_HUE.to_string()))]
    hue: Signal<String>,
    /// How many threads come in from each edge.
    #[prop(default = DEFAULT_COUNT)]
    count: f64,
    /// The element the threads gather through.
    target: NodeRef<html::Button>,
    /// The threads tighten as the pointer nears the target, and part
    /// around the pointer.
    #[prop(default = true)]
    interactive: bool,
    handle: ThreadsHandle,
) -> impl IntoView {
    let loom = Rc::new(RefCell::new(loom_of(count)));
    let scene: SharedScene = loom.clone();
    handle.loom.set_value(Some(loom.clone()));
    let stage = handle.stage;
    let watch = StoredValue::new_local(None::<AimWatch>);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let shown = target.get();
        let element = shown.map(HtmlElement::from);
        let aim = aim_of(loom.clone(), element.clone(), stage);
        aim();
        let Some(element) = element else {
            watch.set_value(None);
            return;
        };
        let started = AimWatch::start(&element, aim);
        // Setting the new watch drops the last one, which stops it.
        watch.set_value(started);
    });
    on_cleanup(move || {
        let stopped = watch.try_update_value(Option::take);
        drop(stopped);
    });
    view! {
        <StageCanvas
            scene=scene
            hue=hue
            is_interactive=interactive
            class=class
            handle=stage
        />
    }
}
