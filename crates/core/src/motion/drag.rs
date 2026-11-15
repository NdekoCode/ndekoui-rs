//! Drag with momentum, as motion 14.9.1's drag gesture moves an element. A
//! press becomes a drag once the pointer has moved 3 pixels. The element
//! then follows the pointer, past its bounds only by an elastic share of
//! the pull. Once released, it keeps the pointer's speed over the last
//! 100 ms as a glide that slows down, and a spring brings it back inside
//! its bounds with the speed it had there. The flavour crates follow the
//! pointer with these rules and play the release.
//!
//! Ported from `motion-dom` 14.9.1 (`gestures/pan/PanSession.mjs`,
//! `gestures/drag/utils/constraints.mjs`,
//! `gestures/drag/VisualElementDragControls.mjs` and
//! `animation/generators/inertia.mjs`), MIT License, Copyright (c) 2024
//! Motion B.V. THIRD_PARTY_NOTICES.md holds the full notice.

use super::pop::Point;
use super::spring::{Spring, SpringOptions, SpringSample};
use super::transition::MILLISECONDS_PER_SECOND;
use super::travel::PageBox;

/// How far a pressed pointer moves, in pixels, before the press becomes a
/// drag.
pub const DRAG_THRESHOLD: f64 = 3.0;

/// The share of a pull past a bound that an element follows when its drag
/// is given no elasticity.
pub const DEFAULT_ELASTIC: f64 = 0.35;

/// One frame of a release, in milliseconds: motion samples a release once
/// a frame, and most screens draw sixty a second.
pub const RELEASE_FRAME: f64 = 1000.0 / 60.0;

/// Where a drag starts from: the element at rest, and the pointer where it
/// was pressed.
const ORIGIN: Point = Point { x: 0.0, y: 0.0 };

/// The span of the pointer's path its speed is measured over, in
/// milliseconds.
const VELOCITY_WINDOW: f64 = 100.0;

/// How far a released element glides, as a share of its speed in pixels
/// per second.
const RELEASE_POWER: f64 = 0.8;

/// How fast the glide slows down, in milliseconds.
const RELEASE_TIME_CONSTANT: f64 = 750.0;

/// A release is done nearer its end than this, in pixels, and its spring
/// slower than the rest speed, in pixels per second.
const RELEASE_REST_DELTA: f64 = 1.0;
const RELEASE_REST_SPEED: f64 = 10.0;

/// The spring that brings a released element back inside its bounds: soft
/// when the drag is elastic, and so stiff otherwise that it lands at once.
const ELASTIC_BOUNCE_STIFFNESS: f64 = 200.0;
const ELASTIC_BOUNCE_DAMPING: f64 = 40.0;
const RIGID_BOUNCE_STIFFNESS: f64 = 1_000_000.0;
const RIGID_BOUNCE_DAMPING: f64 = 10_000_000.0;

/// How long motion measures a release before it calls it endless, in
/// milliseconds.
const LONGEST_RELEASE: f64 = 20_000.0;

/// The steps motion measures a release's length in, in milliseconds.
const RELEASE_MEASURE_STEP: f64 = 50.0;

/// An axis an element can be dragged along.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragAxis {
    X,
    Y,
}

/// Both axes, in the order motion visits them.
pub const DRAG_AXES: [DragAxis; 2] = [DragAxis::X, DragAxis::Y];

/// The axes an element follows the pointer along, as motion's `drag` prop:
/// `"x"`, `"y"` or `true`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragDirection {
    X,
    Y,
    Both,
}

impl DragDirection {
    /// Whether the element follows the pointer along `axis`.
    pub fn moves(self, axis: DragAxis) -> bool {
        match self {
            Self::X => axis == DragAxis::X,
            Self::Y => axis == DragAxis::Y,
            Self::Both => true,
        }
    }

    /// The `touch-action` motion writes on a draggable element, so a finger
    /// still scrolls the page across the drag.
    pub fn touch_action(self) -> &'static str {
        match self {
            Self::X => "pan-y",
            Self::Y => "pan-x",
            Self::Both => "none",
        }
    }
}

/// A point's coordinate along `axis`.
pub fn along(point: Point, axis: DragAxis) -> f64 {
    match axis {
        DragAxis::X => point.x,
        DragAxis::Y => point.y,
    }
}

/// How far along one axis an element may be dragged from where it rests,
/// in pixels. A side left at `None` is open.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AxisBounds {
    pub min: Option<f64>,
    pub max: Option<f64>,
}

impl AxisBounds {
    /// No bound on either side.
    pub const OPEN: Self = Self {
        min: None,
        max: None,
    };

    /// The place the element rests at, which a drag that snaps back
    /// returns to.
    pub const ORIGIN: Self = Self {
        min: Some(0.0),
        max: Some(0.0),
    };

    fn is_outside(self, value: f64) -> bool {
        let is_below = self.min.is_some_and(|min| value < min);
        let is_above = self.max.is_some_and(|max| value > max);
        is_below || is_above
    }

    /// The bound nearest `value`, the upper one on a tie, as motion's
    /// `nearestBoundary`.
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

/// The sides of a box, as motion's `dragConstraints` and `dragElastic`
/// objects name them. A side left at `None` is open, or has no elasticity.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoxSides {
    pub top: Option<f64>,
    pub left: Option<f64>,
    pub bottom: Option<f64>,
    pub right: Option<f64>,
}

/// How far an element may be dragged along each axis.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DragBounds {
    pub x: AxisBounds,
    pub y: AxisBounds,
}

impl DragBounds {
    /// No bound at all.
    pub const OPEN: Self = Self {
        x: AxisBounds::OPEN,
        y: AxisBounds::OPEN,
    };

    /// The bounds of `dragConstraints={{ top, left, bottom, right }}`: how
    /// far the element may move from where it rests, up, left, down and
    /// right.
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

    /// The bounds that keep an element inside a container, as motion
    /// measures `dragConstraints` given an element: both boxes as the page
    /// draws them with the element at rest. An element larger than its
    /// container moves until its edges meet the container's.
    pub fn inside(element: &PageBox, container: &PageBox) -> Self {
        let x = axis_inside(element.left, element.width, container.left, container.width);
        let y = axis_inside(element.top, element.height, container.top, container.height);
        Self { x, y }
    }

    /// The bounds along `axis`.
    pub fn along(&self, axis: DragAxis) -> AxisBounds {
        match axis {
            DragAxis::X => self.x,
            DragAxis::Y => self.y,
        }
    }
}

/// One axis of `DragBounds::inside`, as motion's
/// `calcViewportAxisConstraints`.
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

/// How much of a pull past a bound an element follows, as motion's
/// `dragElastic`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DragElastic {
    /// `false`: the element stops at its bounds.
    Off,
    /// A number from 0 to 1, the same share on every side.
    Uniform(f64),
    /// A share per side. A side left out has none.
    Sides(BoxSides),
}

impl Default for DragElastic {
    fn default() -> Self {
        Self::Uniform(DEFAULT_ELASTIC)
    }
}

/// The elasticity of one axis: the share of a pull past its lower bound
/// that the element follows, and past its upper one.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AxisElastic {
    pub min: f64,
    pub max: f64,
}

impl DragElastic {
    /// The elasticity along `axis`, as motion's `resolveDragElastic`.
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

    /// Whether the drag counts as elastic where motion reads `dragElastic`
    /// as a flag: sides count even at 0, and a share of 0 does not.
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

/// Where an element pulled to `point` along one axis is drawn: at `point`
/// within its bounds, and past a bound by the elastic share of the pull,
/// as motion's `applyConstraints`.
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

/// The number `progress` of the way from `from` to `to`, as motion's
/// `mixNumber`.
fn mix(from: f64, to: f64, progress: f64) -> f64 {
    let span = to - from;
    let part = span * progress;
    from + part
}

/// Where a pointer was at one time: page pixels and milliseconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PanSample {
    pub point: Point,
    pub time: f64,
}

/// What a drag reports of the pointer, as motion's `PanInfo`: where it is
/// on the page, how far it moved since the last frame and since it was
/// pressed, and how fast it moves, in pixels per second.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PanInfo {
    pub point: Point,
    pub delta: Point,
    pub offset: Point,
    pub velocity: Point,
}

/// The path of a pressed pointer, as motion's `PanSession` records it:
/// where it was pressed, then where it was at each frame once the press
/// became a drag.
#[derive(Clone, Debug, PartialEq)]
pub struct PanHistory {
    /// Never empty: the press comes first.
    samples: Vec<PanSample>,
}

impl PanHistory {
    /// The path of a pointer pressed at `press`.
    pub fn new(press: PanSample) -> Self {
        let samples = vec![press];
        Self { samples }
    }

    /// Adds where the pointer was at a frame.
    pub fn push(&mut self, sample: PanSample) {
        self.samples.push(sample);
    }

    /// Moves where the pointer was pressed by `shift`, as motion does when a
    /// box scrolls the element under a pointer that stays still.
    pub fn move_press(&mut self, shift: Point) {
        let press = &mut self.samples[0];
        press.point.x += shift.x;
        press.point.y += shift.y;
    }

    /// What the drag reports with the pointer at `point`, measured on the
    /// path so far, as motion's `getPanInfo`.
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

    /// How fast the pointer moved over the last 100 ms of its path, in
    /// pixels per second, as motion's `getVelocity`. A press held still
    /// for a while before the drag is left out.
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

    /// The sample the speed is measured from: the newest one older than the
    /// window, or the press. A press older than twice the window gives way
    /// to the sample after it.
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

/// The way from `from` to `to`.
fn between(from: Point, to: Point) -> Point {
    let x = to.x - from.x;
    let y = to.y - from.y;
    Point { x, y }
}

/// A travel over `seconds`, in pixels per second, with motion's guard
/// against an infinite speed.
fn speed_of(travel: f64, seconds: f64) -> f64 {
    let speed = travel / seconds;
    if speed == f64::INFINITY {
        return 0.0;
    }
    speed
}

/// Whether a press whose pointer moved by `offset` has become a drag.
pub fn is_drag(offset: Point) -> bool {
    let across = offset.x * offset.x;
    let down = offset.y * offset.y;
    let squared = across + down;
    let distance = squared.sqrt();
    distance >= DRAG_THRESHOLD
}

/// How a drag lets go of its element, as motion's `dragMomentum`,
/// `dragSnapToOrigin` and `dragElastic` props say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DragRelease {
    /// The element keeps the pointer's speed.
    pub has_momentum: bool,
    /// The element goes back to where it rests.
    pub snaps_to_origin: bool,
    /// The spring at the bounds is soft.
    pub is_elastic: bool,
}

/// How a released element moves along one axis, as the options motion's
/// `inertia` generator takes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InertiaOptions {
    /// The element's speed when released, in pixels per second.
    pub velocity: f64,
    /// How far it glides, as a share of that speed.
    pub power: f64,
    /// How fast the glide slows down, in milliseconds.
    pub time_constant: f64,
    /// The spring that takes over at a bound.
    pub bounce_stiffness: f64,
    pub bounce_damping: f64,
    pub bounds: AxisBounds,
    /// How near its end the glide, or the spring, is done, in pixels.
    pub rest_delta: f64,
    /// How slow the spring is when done, in pixels per second.
    pub rest_speed: f64,
}

impl InertiaOptions {
    /// What motion's drag releases an element along one axis with: the
    /// pointer's `velocity` when the drag keeps its momentum, its `bounds`,
    /// or the place it rests at when it snaps back, and a soft spring at
    /// the bounds when the drag is elastic.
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

/// The glide of a released element along one axis, as motion's `inertia`
/// generator: it slows down towards where its speed takes it, and once a
/// sample finds it past a bound, a spring takes it back with the speed it
/// had then. Sample it at increasing times: the time the spring takes over
/// depends on them. `Release` samples it as motion's animations do.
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

/// The spring that took over from the glide at a bound, and when.
#[derive(Clone, Copy, Debug, PartialEq)]
struct BoundCatch {
    time: f64,
    spring: Spring,
}

impl Inertia {
    /// The glide of an element released at `origin`.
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

    /// Where the element is `time` milliseconds after its release.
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

    /// The distance left to glide `time` milliseconds in, with its sign.
    fn delta_at(&self, time: f64) -> f64 {
        let exponent = -time / self.time_constant;
        let decay = exponent.exp();
        -self.amplitude * decay
    }

    /// The glide's place `time` milliseconds in, as motion's
    /// `applyFriction`.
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

    /// Hands the glide to a spring once it is past a bound, as motion's
    /// `checkCatchBoundary`.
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

/// A release along one axis as motion plays it: the glide is first run in
/// 50 ms steps to measure its length, which also fixes when a spring takes
/// over at a bound, then sampled once a frame at whole milliseconds. It
/// ends once that length has passed.
#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    inertia: Inertia,
    /// Infinite when the glide still moves after 20 s.
    duration: f64,
}

impl Release {
    /// The release of an element let go at `origin`.
    pub fn new(origin: f64, options: &InertiaOptions) -> Self {
        let mut inertia = Inertia::new(origin, options);
        let duration = measure(&mut inertia);
        Self { inertia, duration }
    }

    /// How long the release lasts, in milliseconds: infinite when it still
    /// moves after 20 s.
    pub fn duration(&self) -> f64 {
        self.duration
    }

    /// Where the element is `elapsed` milliseconds after its release, and
    /// whether the release is over. The time is rounded to the millisecond,
    /// as motion rounds the time of a frame.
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

/// Runs the glide in 50 ms steps until it rests, as motion's
/// `calcGeneratorDuration`, and gives how long that took.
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

/// The places a released element passes along one axis, sampled each
/// `step` milliseconds from its release as motion's frames sample it. The
/// last is where it rests. An endless release stops after 20 s.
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
