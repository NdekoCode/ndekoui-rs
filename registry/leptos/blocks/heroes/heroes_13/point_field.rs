//! Points that gather into one shape per part of the page and flow into the
//! next one as the page scrolls.

use std::cmp::Ordering;
use std::f64::consts::PI;

use leptos::prelude::{document, window};
use leptos::web_sys::Element;

use super::canvas_stage::{AT_REST, Inks, NEXT_FRAME, Scene, Surface, wipe_surface};
use super::point_shapes::{Cloud, ShapeId, random_of, ring_cloud, sphere_cloud, wave_cloud};

/// Where a shape stands on the page: it holds from `at` to `until` of the
/// box of the element `anchor_id`, its centre a share of the window.
pub struct StopSpec {
    pub anchor_id: &'static str,
    pub at: f64,
    pub until: Option<f64>,
    pub shape: ShapeId,
    pub centre_x: f64,
    pub centre_y: f64,
    /// How much the shape scrolls with its anchor: 0 stays put, 1 scrolls
    /// with it.
    pub follow: f64,
    pub size: f64,
    /// The element a ring goes round, and whose centre it takes.
    pub wraps_id: Option<&'static str>,
}

struct Stop {
    element: Option<Element>,
    at: f64,
    until: f64,
    follow: f64,
    base_x: f64,
    base_y: f64,
    anchor_y: f64,
    hold_y: f64,
    cloud: Cloud,
    slots: Vec<usize>,
}

#[derive(Clone, Copy)]
struct Segment {
    index: usize,
    mix: f64,
}

const SEED: u32 = 8;

const AREA_PER_POINT: f64 = 300.0;

const MIN_POINTS: f64 = 700.0;

const MAX_POINTS: f64 = 2600.0;

const LIGHT_LEVELS: usize = 4;

const LEVEL_ALPHA: [f64; LIGHT_LEVELS] = [0.1, 0.2, 0.34, 0.55];

const BUCKET_COUNT: usize = LIGHT_LEVELS * 2;

const HUE_SHARE: f64 = 0.1;

const STAGGER_SPAN: f64 = 0.55;

const HOLD_SHARE: f64 = 0.12;

const MID_EASE_S: f64 = 0.16;

const BURST_SHARE: f64 = 0.14;

const EDGE_PX: f64 = 6.0;

const RING_GAP_SHARE: f64 = 0.04;

/// The ring passes behind the corners of the card it goes round, so it
/// hugs the sides instead of clearing the corners.
const RING_REACH_X: f64 = 1.22;

const RING_REACH_Y: f64 = 1.2;

const RING_MAX_SHARE_X: f64 = 0.58;

const RING_MAX_SHARE_Y: f64 = 0.46;

const AT_START: Segment = Segment { index: 0, mix: 0.0 };

fn clamp(value: f64, low: f64, high: f64) -> f64 {
    let raised = value.max(low);
    raised.min(high)
}

fn smoothstep(low: f64, high: f64, value: f64) -> f64 {
    let span = high - low;
    let raw = (value - low) / span;
    let share = clamp(raw, 0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

fn share_of(seconds: f64, ease_seconds: f64) -> f64 {
    let ratio = seconds / ease_seconds;
    1.0 - (-ratio).exp()
}

fn count_of(width: f64, height: f64) -> usize {
    let area = width * height;
    let roomy = (area / AREA_PER_POINT).round();
    let count = clamp(roomy, MIN_POINTS, MAX_POINTS);
    count as usize
}

fn scroll_y_now() -> f64 {
    window().scroll_y().unwrap_or_default()
}

/// The particles: where each one lands, and the stops it travels through.
pub struct PointField {
    inks: Inks,
    is_still: bool,
    specs: &'static [StopSpec],
    width: f64,
    height: f64,
    count: usize,
    stops: Vec<Stop>,
    time: f64,
    smooth_mid: f64,
    delay: Vec<f64>,
    burst_x: Vec<f64>,
    burst_y: Vec<f64>,
    size: Vec<f64>,
    hue: Vec<usize>,
    x: Vec<f64>,
    y: Vec<f64>,
    buckets: Vec<Vec<usize>>,
    fills: [usize; BUCKET_COUNT],
}

fn cloud_of(
    spec: &StopSpec,
    field: &PointField,
    element: Option<&Element>,
    random: &mut impl FnMut() -> f64,
) -> Cloud {
    let width = field.width;
    let height = field.height;
    let count = field.count;
    let side = width.min(height);
    match spec.shape {
        ShapeId::Sphere => sphere_cloud(count, spec.size * side),
        ShapeId::Wave => wave_cloud(count, width, height),
        ShapeId::Ring => {
            let found = element.map(Element::get_bounding_client_rect);
            let box_width = found.as_ref().map_or(side, |found| found.width());
            let box_height = found.as_ref().map_or(side, |found| found.height());
            let gap = side * RING_GAP_SHARE;
            let reach_x = (box_width / 2.0) * RING_REACH_X + gap;
            let reach_y = (box_height / 2.0) * RING_REACH_Y + gap;
            let radius_x = reach_x.min(width * RING_MAX_SHARE_X);
            let radius_y = reach_y.min(height * RING_MAX_SHARE_Y);
            ring_cloud(count, radius_x, radius_y, random)
        }
    }
}

fn centre_x_of(spec: &StopSpec, field: &PointField, element: Option<&Element>) -> f64 {
    let window_x = spec.centre_x * field.width;
    if spec.wraps_id.is_none() {
        return window_x;
    }
    let Some(element) = element else {
        return window_x;
    };
    let found = element.get_bounding_client_rect();
    found.left() + found.width() / 2.0
}

fn wrapped_element_of(spec: &StopSpec, anchor: Option<Element>) -> Option<Element> {
    let Some(wraps_id) = spec.wraps_id else {
        return anchor;
    };
    document().get_element_by_id(wraps_id)
}

fn rank_keys_of(stop: &Stop, count: usize) -> Vec<f64> {
    let mut keys = vec![0.0; count];
    for index in 0..count {
        let across = stop.base_x + stop.cloud.x[index];
        let down = stop.base_y + stop.cloud.y[index];
        keys[index] = across + down * 0.35;
    }
    keys
}

/// As JavaScript's `sort` reads `keys[first] - keys[second]`.
fn compare_keys(keys: &[f64], first: usize, second: usize) -> Ordering {
    let order = keys[first].partial_cmp(&keys[second]);
    order.unwrap_or(Ordering::Equal)
}

fn order_of(keys: &[f64]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..keys.len()).collect();
    order.sort_by(|first, second| compare_keys(keys, *first, *second));
    order
}

/// Pairs the points of two shapes from left to right, so a shape flows into
/// the next one without crossing itself.
fn slots_after(previous: &Stop, next: &Stop, count: usize) -> Vec<usize> {
    let from_keys = rank_keys_of(previous, count);
    let from_order = order_of(&from_keys);
    let to_keys = rank_keys_of(next, count);
    let to_order = order_of(&to_keys);
    let mut pairing = vec![0; count];
    for rank in 0..count {
        pairing[from_order[rank]] = to_order[rank];
    }
    let mut slots = vec![0; count];
    for index in 0..count {
        slots[index] = pairing[previous.slots[index]];
    }
    slots
}

fn identity_slots(count: usize) -> Vec<usize> {
    (0..count).collect()
}

fn stop_of(spec: &StopSpec, field: &PointField, random: &mut impl FnMut() -> f64) -> Stop {
    let anchor = document().get_element_by_id(spec.anchor_id);
    let wrapped = wrapped_element_of(spec, anchor.clone());
    let base_x = centre_x_of(spec, field, wrapped.as_ref());
    let cloud = cloud_of(spec, field, wrapped.as_ref(), random);
    Stop {
        element: anchor,
        at: spec.at,
        until: spec.until.unwrap_or(spec.at),
        follow: spec.follow,
        base_x,
        base_y: spec.centre_y * field.height,
        anchor_y: 0.0,
        hold_y: 0.0,
        cloud,
        slots: identity_slots(field.count),
    }
}

fn has_element(stop: &Stop) -> bool {
    stop.element.is_some()
}

fn segment_of(stops: &[Stop], mid: f64) -> Segment {
    let Some(last) = stops.len().checked_sub(1) else {
        return AT_START;
    };
    if last < 1 {
        return AT_START;
    }
    for index in 0..last {
        let start = stops[index].hold_y;
        let end = stops[index + 1].anchor_y;
        if mid < end {
            let span = (end - start).max(1.0);
            let share = clamp((mid - start) / span, 0.0, 1.0);
            let mix = smoothstep(HOLD_SHARE, 1.0 - HOLD_SHARE, share);
            return Segment { index, mix };
        }
    }
    Segment {
        index: last,
        mix: 0.0,
    }
}

fn centre_y_of(stop: &Stop, scroll_y: f64, height: f64) -> f64 {
    let mid = scroll_y + height / 2.0;
    stop.base_y + stop.follow * (stop.anchor_y - mid)
}

fn level_of(light: f64) -> usize {
    if !light.is_finite() {
        return 0;
    }
    let scaled = (light * LIGHT_LEVELS as f64).floor();
    let top = (LIGHT_LEVELS - 1) as f64;
    let level = clamp(scaled, 0.0, top);
    level as usize
}

/// `stops[index + 1] ?? stops[index]`.
fn next_index_of(index: usize, stop_count: usize) -> usize {
    let next = index + 1;
    if next < stop_count {
        return next;
    }
    index
}

fn is_outside(x: f64, y: f64, width: f64, height: f64) -> bool {
    let is_left = x < -EDGE_PX;
    let is_right = x > width + EDGE_PX;
    let is_above = y < -EDGE_PX;
    let is_below = y > height + EDGE_PX;
    let is_outside_x = is_left || is_right;
    let is_outside_y = is_above || is_below;
    is_outside_x || is_outside_y
}

impl PointField {
    fn seed_particles(&mut self, count: usize) {
        let mut random = random_of(SEED);
        self.count = count;
        self.delay = vec![0.0; count];
        self.burst_x = vec![0.0; count];
        self.burst_y = vec![0.0; count];
        self.size = vec![0.0; count];
        self.hue = vec![0; count];
        self.x = vec![0.0; count];
        self.y = vec![0.0; count];
        self.buckets = vec![vec![0; count]; BUCKET_COUNT];
        for index in 0..count {
            let angle = random() * PI * 2.0;
            let reach = random().sqrt();
            let size_step = (random() * 3.0).floor();
            self.delay[index] = random() * (1.0 - STAGGER_SPAN);
            self.burst_x[index] = angle.cos() * reach;
            self.burst_y[index] = angle.sin() * reach;
            self.size[index] = 1.2 + size_step * 0.5;
            let is_hue = random() < HUE_SHARE;
            self.hue[index] = usize::from(is_hue);
        }
    }

    fn lay(&mut self, surface: &Surface, is_still: bool) {
        self.width = surface.width;
        self.height = surface.height;
        self.is_still = is_still;
        let count = count_of(surface.width, surface.height);
        self.seed_particles(count);
        let mut random = random_of(SEED + 1);
        let specs = self.specs;
        let mut built = Vec::new();
        for spec in specs {
            let stop = stop_of(spec, self, &mut random);
            built.push(stop);
        }
        built.retain(has_element);
        for index in 1..built.len() {
            let slots = slots_after(&built[index - 1], &built[index], count);
            built[index].slots = slots;
        }
        self.stops = built;
        self.time = 0.0;
        self.smooth_mid = scroll_y_now() + surface.height / 2.0;
    }

    fn measure_anchors(&mut self, scroll_y: f64) {
        for stop in &mut self.stops {
            let Some(element) = &stop.element else {
                continue;
            };
            let found = element.get_bounding_client_rect();
            let top = found.top() + scroll_y;
            stop.anchor_y = top + found.height() * stop.at;
            stop.hold_y = top + found.height() * stop.until;
        }
    }

    fn place_particles(&mut self, scroll_y: f64, segment: Segment) {
        let from_index = segment.index;
        let to_index = next_index_of(from_index, self.stops.len());
        let mix = segment.mix;
        let is_blending = mix > 0.0 && to_index != from_index;
        let time = self.time;
        self.stops[from_index].cloud.advance(time);
        if is_blending {
            self.stops[to_index].cloud.advance(time);
        }
        let Self {
            stops,
            count,
            width,
            height,
            delay,
            burst_x,
            burst_y,
            hue,
            x,
            y,
            buckets,
            fills,
            ..
        } = self;
        let from = &stops[from_index];
        let to = &stops[to_index];
        let from_x = from.base_x;
        let from_y = centre_y_of(from, scroll_y, *height);
        let to_x = to.base_x;
        let to_y = centre_y_of(to, scroll_y, *height);
        let burst = width.min(*height) * BURST_SHARE;
        fills.fill(0);
        for index in 0..*count {
            let slot_a = from.slots[index];
            let mut point_x = from_x + from.cloud.x[slot_a];
            let mut point_y = from_y + from.cloud.y[slot_a];
            let mut light = from.cloud.light[slot_a];
            if is_blending {
                let slot_b = to.slots[index];
                let wait = delay[index];
                let local = smoothstep(wait, wait + STAGGER_SPAN, mix);
                let arc = (local * PI).sin();
                let bump = arc * arc * burst;
                let target_x = to_x + to.cloud.x[slot_b];
                let target_y = to_y + to.cloud.y[slot_b];
                point_x += (target_x - point_x) * local + burst_x[index] * bump;
                point_y += (target_y - point_y) * local + burst_y[index] * bump;
                light += (to.cloud.light[slot_b] - light) * local;
            }
            x[index] = point_x;
            y[index] = point_y;
            if is_outside(point_x, point_y, *width, *height) {
                continue;
            }
            let bucket = hue[index] * LIGHT_LEVELS + level_of(light);
            let filled = fills[bucket];
            buckets[bucket][filled] = index;
            fills[bucket] = filled + 1;
        }
    }

    fn paint_bucket(&self, surface: &Surface, bucket: usize, ink: &str) {
        let pen = &surface.pen;
        let filled = self.fills[bucket];
        if filled == 0 {
            return;
        }
        let level = bucket % LIGHT_LEVELS;
        let members = &self.buckets[bucket];
        pen.set_alpha(LEVEL_ALPHA[level]);
        pen.set_fill(ink);
        pen.begin_path();
        for &index in &members[..filled] {
            let side = self.size[index];
            let half = side / 2.0;
            pen.rect(self.x[index] - half, self.y[index] - half, side, side);
        }
        pen.fill();
    }

    fn ink_of(&self, bucket: usize) -> &str {
        let is_hue = bucket >= LIGHT_LEVELS;
        if is_hue {
            return &self.inks.hue;
        }
        &self.inks.neutral
    }

    fn paint(&self, surface: &Surface) {
        wipe_surface(surface);
        for bucket in 0..BUCKET_COUNT {
            let ink = self.ink_of(bucket);
            self.paint_bucket(surface, bucket, ink);
        }
    }

    fn segment_now(&self) -> Segment {
        if self.is_still {
            return AT_START;
        }
        segment_of(&self.stops, self.smooth_mid)
    }
}

impl Scene for PointField {
    fn ink(&mut self, inks: &Inks) {
        self.inks = inks.clone();
    }

    fn fit(&mut self, surface: &Surface, is_still: bool) {
        self.lay(surface, is_still);
    }

    fn draw(&mut self, surface: &Surface) {
        if self.stops.is_empty() {
            wipe_surface(surface);
            return;
        }
        let scroll_y = scroll_y_now();
        self.measure_anchors(scroll_y);
        let segment = self.segment_now();
        self.place_particles(scroll_y, segment);
        self.paint(surface);
    }

    fn step(&mut self, surface: &Surface, seconds: f64) -> f64 {
        let has_no_stops = self.stops.is_empty();
        if self.is_still || has_no_stops {
            return AT_REST;
        }
        self.time += seconds;
        let mid = scroll_y_now() + self.height / 2.0;
        let share = share_of(seconds, MID_EASE_S);
        self.smooth_mid += (mid - self.smooth_mid) * share;
        self.draw(surface);
        NEXT_FRAME
    }
}

/// `createPointScene`: a field with nothing laid yet, which the stage fits
/// to its canvas.
pub fn create_point_scene(specs: &'static [StopSpec]) -> PointField {
    PointField {
        inks: Inks::default(),
        is_still: false,
        specs,
        width: 0.0,
        height: 0.0,
        count: 0,
        stops: Vec::new(),
        time: 0.0,
        smooth_mid: 0.0,
        delay: Vec::new(),
        burst_x: Vec::new(),
        burst_y: Vec::new(),
        size: Vec::new(),
        hue: Vec::new(),
        x: Vec::new(),
        y: Vec::new(),
        buckets: Vec::new(),
        fills: [0; BUCKET_COUNT],
    }
}
