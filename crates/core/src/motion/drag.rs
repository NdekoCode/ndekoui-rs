use super::pop::Point;
use super::spring::{Spring, SpringOptions, SpringSample};
use super::transition::MILLISECONDS_PER_SECOND;
use super::travel::PageBox;

pub const DRAG_THRESHOLD: f64 = 3.0;

pub const DEFAULT_ELASTIC: f64 = 0.35;

pub const RELEASE_FRAME: f64 = 1000.0 / 60.0;

const ORIGIN: Point = Point { x: 0.0, y: 0.0 };

const VELOCITY_WINDOW: f64 = 100.0;

const RELEASE_POWER: f64 = 0.8;

const RELEASE_TIME_CONSTANT: f64 = 750.0;

const RELEASE_REST_DELTA: f64 = 1.0;
const RELEASE_REST_SPEED: f64 = 10.0;

const ELASTIC_BOUNCE_STIFFNESS: f64 = 200.0;
const ELASTIC_BOUNCE_DAMPING: f64 = 40.0;
const RIGID_BOUNCE_STIFFNESS: f64 = 1_000_000.0;
const RIGID_BOUNCE_DAMPING: f64 = 10_000_000.0;

const LONGEST_RELEASE: f64 = 20_000.0;

const RELEASE_MEASURE_STEP: f64 = 50.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragAxis {
    X,
    Y,
}

pub const DRAG_AXES: [DragAxis; 2] = [DragAxis::X, DragAxis::Y];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragDirection {
    X,
    Y,
    Both,
}

impl DragDirection {
    pub fn moves(self, axis: DragAxis) -> bool {
        match self {
            Self::X => axis == DragAxis::X,
            Self::Y => axis == DragAxis::Y,
            Self::Both => true,
        }
    }

    pub fn touch_action(self) -> &'static str {
        match self {
            Self::X => "pan-y",
            Self::Y => "pan-x",
            Self::Both => "none",
        }
    }
}

pub fn along(point: Point, axis: DragAxis) -> f64 {
    match axis {
        DragAxis::X => point.x,
        DragAxis::Y => point.y,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AxisBounds {
    pub min: Option<f64>,
    pub max: Option<f64>,
}

impl AxisBounds {
    pub const OPEN: Self = Self {
        min: None,
        max: None,
    };

    pub const ORIGIN: Self = Self {
        min: Some(0.0),
        max: Some(0.0),
    };

    fn is_outside(self, value: f64) -> bool {
        let is_below = self.min.is_some_and(|min| value < min);
        let is_above = self.max.is_some_and(|max| value > max);
        is_below || is_above
    }

    fn nearest(self, value: f64) -> Option<f64> {
        let (Some(min), Some(max)) = (self.min, self.max) else {
            return self.min.or(self.max);
        };
        let to_min = (min - value).abs();
        let to_max = (max - value).abs();
        if to_min < to_max {
            return Some(min);
        }
        Some(max)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoxSides {
    pub top: Option<f64>,
    pub left: Option<f64>,
    pub bottom: Option<f64>,
    pub right: Option<f64>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DragBounds {
    pub x: AxisBounds,
    pub y: AxisBounds,
}

impl DragBounds {
    pub const OPEN: Self = Self {
        x: AxisBounds::OPEN,
        y: AxisBounds::OPEN,
    };

    pub const fn from_sides(sides: BoxSides) -> Self {
        let x = AxisBounds {
            min: sides.left,
            max: sides.right,
        };
        let y = AxisBounds {
            min: sides.top,
            max: sides.bottom,
        };
        Self { x, y }
    }

    pub fn inside(element: &PageBox, container: &PageBox) -> Self {
        let x = axis_inside(element.left, element.width, container.left, container.width);
        let y = axis_inside(element.top, element.height, container.top, container.height);
        Self { x, y }
    }

    pub fn along(&self, axis: DragAxis) -> AxisBounds {
        match axis {
            DragAxis::X => self.x,
            DragAxis::Y => self.y,
        }
    }
}

fn axis_inside(start: f64, length: f64, container_start: f64, container_length: f64) -> AxisBounds {
    let end = start + length;
    let container_end = container_start + container_length;
    let mut min = container_start - start;
    let mut max = container_end - end;
    let is_container_smaller = container_length < length;
    if is_container_smaller {
        std::mem::swap(&mut min, &mut max);
    }
    AxisBounds {
        min: Some(min),
        max: Some(max),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DragElastic {
    Off,
    Uniform(f64),
    Sides(BoxSides),
}

impl Default for DragElastic {
    fn default() -> Self {
        Self::Uniform(DEFAULT_ELASTIC)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AxisElastic {
    pub min: f64,
    pub max: f64,
}

impl DragElastic {
    pub fn along(self, axis: DragAxis) -> AxisElastic {
        match self {
            Self::Off => AxisElastic::default(),
            Self::Uniform(share) => AxisElastic {
                min: share,
                max: share,
            },
            Self::Sides(sides) => elastic_of_sides(sides, axis),
        }
    }

    pub fn is_on(self) -> bool {
        match self {
            Self::Off => false,
            Self::Uniform(share) => share != 0.0,
            Self::Sides(_) => true,
        }
    }
}

fn elastic_of_sides(sides: BoxSides, axis: DragAxis) -> AxisElastic {
    let (min, max) = match axis {
        DragAxis::X => (sides.left, sides.right),
        DragAxis::Y => (sides.top, sides.bottom),
    };
    AxisElastic {
        min: min.unwrap_or(0.0),
        max: max.unwrap_or(0.0),
    }
}

pub fn constrain(point: f64, bounds: AxisBounds, elastic: AxisElastic) -> f64 {
    if let Some(min) = bounds.min
        && point < min
    {
        return mix(min, point, elastic.min);
    }
    if let Some(max) = bounds.max
        && point > max
    {
        return mix(max, point, elastic.max);
    }
    point
}

fn mix(from: f64, to: f64, progress: f64) -> f64 {
    let span = to - from;
    let part = span * progress;
    from + part
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PanSample {
    pub point: Point,
    pub time: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PanInfo {
    pub point: Point,
    pub delta: Point,
    pub offset: Point,
    pub velocity: Point,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PanHistory {
    samples: Vec<PanSample>,
}

impl PanHistory {
    pub fn new(press: PanSample) -> Self {
        let samples = vec![press];
        Self { samples }
    }

    pub fn push(&mut self, sample: PanSample) {
        self.samples.push(sample);
    }

    pub fn move_press(&mut self, shift: Point) {
        let press = &mut self.samples[0];
        press.point.x += shift.x;
        press.point.y += shift.y;
    }

    pub fn info(&self, point: Point) -> PanInfo {
        let last = self.last();
        let first = self.first();
        let delta = between(last.point, point);
        let offset = between(first.point, point);
        let velocity = self.velocity();
        PanInfo {
            point,
            delta,
            offset,
            velocity,
        }
    }

    pub fn velocity(&self) -> Point {
        let count = self.samples.len();
        let is_too_short = count < 2;
        if is_too_short {
            return ORIGIN;
        }
        let last = self.last();
        let index = self.index_of_window_start(last.time);
        let reference = self.samples[index];
        let elapsed = last.time - reference.time;
        let seconds = elapsed / MILLISECONDS_PER_SECOND;
        if seconds == 0.0 {
            return ORIGIN;
        }
        let travel = between(reference.point, last.point);
        let x = speed_of(travel.x, seconds);
        let y = speed_of(travel.y, seconds);
        Point { x, y }
    }

    fn first(&self) -> PanSample {
        self.samples[0]
    }

    fn last(&self) -> PanSample {
        let count = self.samples.len();
        self.samples[count - 1]
    }

    fn index_of_window_start(&self, now: f64) -> usize {
        let count = self.samples.len();
        let mut index = count - 1;
        loop {
            let sample = self.samples[index];
            let age = now - sample.time;
            let is_older = age > VELOCITY_WINDOW;
            let is_first = index == 0;
            if is_older || is_first {
                break;
            }
            index -= 1;
        }
        let first = self.first();
        let press_age = now - first.time;
        let is_press = index == 0;
        let has_more = count > 2;
        let longest_window = VELOCITY_WINDOW * 2.0;
        let is_stale = press_age > longest_window;
        let skips_press = is_press && has_more && is_stale;
        if skips_press {
            return 1;
        }
        index
    }
}

fn between(from: Point, to: Point) -> Point {
    let x = to.x - from.x;
    let y = to.y - from.y;
    Point { x, y }
}

fn speed_of(travel: f64, seconds: f64) -> f64 {
    let speed = travel / seconds;
    if speed == f64::INFINITY {
        return 0.0;
    }
    speed
}

pub fn is_drag(offset: Point) -> bool {
    let across = offset.x * offset.x;
    let down = offset.y * offset.y;
    let squared = across + down;
    let distance = squared.sqrt();
    distance >= DRAG_THRESHOLD
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DragRelease {
    pub has_momentum: bool,
    pub snaps_to_origin: bool,
    pub is_elastic: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InertiaOptions {
    pub velocity: f64,
    pub power: f64,
    pub time_constant: f64,
    pub bounce_stiffness: f64,
    pub bounce_damping: f64,
    pub bounds: AxisBounds,
    pub rest_delta: f64,
    pub rest_speed: f64,
}

impl InertiaOptions {
    pub fn released(velocity: f64, bounds: AxisBounds, release: DragRelease) -> Self {
        let mut kept_velocity = 0.0;
        if release.has_momentum {
            kept_velocity = velocity;
        }
        let mut kept_bounds = bounds;
        if release.snaps_to_origin {
            kept_bounds = AxisBounds::ORIGIN;
        }
        let mut bounce_stiffness = RIGID_BOUNCE_STIFFNESS;
        let mut bounce_damping = RIGID_BOUNCE_DAMPING;
        if release.is_elastic {
            bounce_stiffness = ELASTIC_BOUNCE_STIFFNESS;
            bounce_damping = ELASTIC_BOUNCE_DAMPING;
        }
        Self {
            velocity: kept_velocity,
            power: RELEASE_POWER,
            time_constant: RELEASE_TIME_CONSTANT,
            bounce_stiffness,
            bounce_damping,
            bounds: kept_bounds,
            rest_delta: RELEASE_REST_DELTA,
            rest_speed: RELEASE_REST_SPEED,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Inertia {
    origin: f64,
    target: f64,
    amplitude: f64,
    time_constant: f64,
    rest_delta: f64,
    bounds: AxisBounds,
    bounce: SpringOptions,
    state: SpringSample,
    catch: Option<BoundCatch>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct BoundCatch {
    time: f64,
    spring: Spring,
}

impl Inertia {
    pub fn new(origin: f64, options: &InertiaOptions) -> Self {
        let amplitude = options.power * options.velocity;
        let target = origin + amplitude;
        let bounce = SpringOptions {
            stiffness: Some(options.bounce_stiffness),
            damping: Some(options.bounce_damping),
            rest_delta: Some(options.rest_delta),
            rest_speed: Some(options.rest_speed),
            ..SpringOptions::NONE
        };
        let state = SpringSample {
            value: origin,
            is_done: false,
        };
        let mut inertia = Self {
            origin,
            target,
            amplitude,
            time_constant: options.time_constant,
            rest_delta: options.rest_delta,
            bounds: options.bounds,
            bounce,
            state,
            catch: None,
        };
        inertia.catch_bound(0.0);
        inertia
    }

    pub fn next(&mut self, time: f64) -> SpringSample {
        let mut has_glided = false;
        if self.catch.is_none() {
            has_glided = true;
            self.glide(time);
            self.catch_bound(time);
        }
        if let Some(catch) = self.catch
            && time >= catch.time
        {
            let since = time - catch.time;
            return catch.spring.sample(since);
        }
        if !has_glided {
            self.glide(time);
        }
        self.state
    }

    fn delta_at(&self, time: f64) -> f64 {
        let exponent = -time / self.time_constant;
        let decay = exponent.exp();
        -self.amplitude * decay
    }

    fn glide(&mut self, time: f64) {
        let delta = self.delta_at(time);
        let is_done = delta.abs() <= self.rest_delta;
        let mut value = self.origin;
        if time != 0.0 {
            value = self.target + delta;
        }
        if is_done {
            value = self.target;
        }
        self.state = SpringSample { value, is_done };
    }

    fn catch_bound(&mut self, time: f64) {
        let value = self.state.value;
        let is_outside = self.bounds.is_outside(value);
        if !is_outside {
            return;
        }
        let Some(bound) = self.bounds.nearest(value) else {
            return;
        };
        let delta = self.delta_at(time);
        let slope = -delta / self.time_constant;
        let velocity = slope * MILLISECONDS_PER_SECOND;
        let spring = Spring::new(&self.bounce, value, bound, velocity);
        self.catch = Some(BoundCatch { time, spring });
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    inertia: Inertia,
    duration: f64,
}

impl Release {
    pub fn new(origin: f64, options: &InertiaOptions) -> Self {
        let mut inertia = Inertia::new(origin, options);
        let duration = measure(&mut inertia);
        Self { inertia, duration }
    }

    pub fn duration(&self) -> f64 {
        self.duration
    }

    pub fn sample(&mut self, elapsed: f64) -> SpringSample {
        let rounded = elapsed.round();
        let time = rounded.max(0.0);
        let state = self.inertia.next(time);
        let mut is_done = state.is_done;
        let is_measured = self.duration.is_finite();
        if is_measured {
            is_done = time >= self.duration;
        }
        SpringSample {
            value: state.value,
            is_done,
        }
    }
}

fn measure(inertia: &mut Inertia) -> f64 {
    let mut time = 0.0;
    let mut state = inertia.next(time);
    loop {
        let is_too_long = time >= LONGEST_RELEASE;
        let has_ended = state.is_done || is_too_long;
        if has_ended {
            break;
        }
        time += RELEASE_MEASURE_STEP;
        state = inertia.next(time);
    }
    let is_endless = time >= LONGEST_RELEASE;
    if is_endless {
        return f64::INFINITY;
    }
    time
}

pub fn release_path(origin: f64, options: &InertiaOptions, step: f64) -> Vec<f64> {
    let mut release = Release::new(origin, options);
    let mut path = Vec::new();
    let mut index: u32 = 0;
    loop {
        let elapsed = f64::from(index) * step;
        let sample = release.sample(elapsed);
        path.push(sample.value);
        let is_too_long = elapsed >= LONGEST_RELEASE;
        let has_ended = sample.is_done || is_too_long;
        if has_ended {
            break;
        }
        index += 1;
    }
    path
}
