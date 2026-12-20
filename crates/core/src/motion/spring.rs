//! Springs as motion 14.9.1 resolves them, in motion-dom's
//! `animation/generators/spring.mjs`, so an item moves along the curve its
//! React version takes. A spring given a duration and a bounce gets the
//! stiffness and damping that bring it within a thousandth of its target by
//! then, and is done at that time. A spring given its physics is done once it
//! moves slowly near its target. Times are in milliseconds, as motion counts
//! them inside a spring.
//!
//! Ported from `motion-dom` 14.9.1 and `motion-utils` 14.7.0, MIT License,
//! Copyright (c) 2024 Motion B.V. THIRD_PARTY_NOTICES.md holds the full
//! notice.

/// The physics a spring takes for what its options leave out.
const DEFAULT_STIFFNESS: f64 = 100.0;
const DEFAULT_DAMPING: f64 = 10.0;
const DEFAULT_MASS: f64 = 1.0;
/// What a spring defined by its time takes for the half it leaves out: a
/// duration in milliseconds, and a bounce.
const DEFAULT_DURATION: f64 = 800.0;
const DEFAULT_BOUNCE: f64 = 0.3;
/// When a spring defined by its physics is done: slower than the rest speed,
/// in units per second, and nearer its target than the rest delta. A spring
/// that moves less than the granular scale takes the finer pair.
const GRANULAR_SCALE: f64 = 5.0;
const REST_SPEED_GRANULAR: f64 = 0.01;
const REST_SPEED_DEFAULT: f64 = 2.0;
const REST_DELTA_GRANULAR: f64 = 0.005;
const REST_DELTA_DEFAULT: f64 = 0.5;
/// The durations a spring may take, in seconds.
const MIN_DURATION: f64 = 0.01;
const MAX_DURATION: f64 = 10.0;
/// The lowest damping ratio a bounce gives, so the spring still settles.
const MIN_DAMPING: f64 = 0.05;
/// How much of the distance a spring defined by its time has left when its
/// time is up.
const SAFE_MIN: f64 = 0.001;
/// Newton's method takes one step fewer than this from its first guess.
const ROOT_ITERATIONS: usize = 12;
/// A stiff overdamped spring snaps to rest once its damped frequency has
/// turned this many radians, provided that frequency reaches 1 rad/ms.
const SNAP_RADIANS: f64 = 300.0;
const SNAP_MIN_FREQUENCY: f64 = 1.0;
/// How motion measures the time a spring moves: in steps of this many
/// milliseconds, until it is done or the time reaches the most it counts.
const SETTLE_STEP: f64 = 50.0;
pub(super) const MAX_SETTLE_TIME: f64 = 20_000.0;
const MILLISECONDS_PER_SECOND: f64 = 1000.0;

/// A spring as motion's transition options give one: a duration and a
/// bounce, or its physics. Physics win when both are given, as in motion. A
/// field left at `None` takes motion's default.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpringOptions {
    /// How long the spring moves, in seconds.
    pub duration: Option<f64>,
    /// From -1 to 1: 0 arrives without overshoot, a bounce above 0
    /// overshoots, and one below 0 eases in more slowly.
    pub bounce: Option<f64>,
    pub stiffness: Option<f64>,
    pub damping: Option<f64>,
    pub mass: Option<f64>,
    /// The speed, in units per second, below which a spring defined by its
    /// physics may stop.
    pub rest_speed: Option<f64>,
    /// How near its target a spring defined by its physics may stop.
    pub rest_delta: Option<f64>,
}

impl SpringOptions {
    /// No option: motion's default spring.
    pub const NONE: Self = Self {
        duration: None,
        bounce: None,
        stiffness: None,
        damping: None,
        mass: None,
        rest_speed: None,
        rest_delta: None,
    };

    /// A spring that moves for `duration` seconds with `bounce`, as
    /// `{ type: 'spring', duration, bounce }`.
    pub const fn timed(duration: f64, bounce: f64) -> Self {
        Self {
            duration: Some(duration),
            bounce: Some(bounce),
            ..Self::NONE
        }
    }

    /// A spring given its physics, as
    /// `{ type: 'spring', stiffness, damping, mass }`.
    pub const fn physical(stiffness: f64, damping: f64, mass: f64) -> Self {
        Self {
            stiffness: Some(stiffness),
            damping: Some(damping),
            mass: Some(mass),
            ..Self::NONE
        }
    }
}

/// Where a spring is at one time, as motion's spring generator gives it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpringSample {
    /// The spring's value, which is its target once it is done.
    pub value: f64,
    pub is_done: bool,
}

/// A spring that moves a value from one number to another, as motion's
/// spring generator: its position and velocity at any time, and when it is
/// done.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spring {
    target: f64,
    rest_speed: f64,
    rest_delta: f64,
    /// For a spring defined by its time: the time it is done, in
    /// milliseconds.
    done_at: Option<f64>,
    curve: Curve,
}

/// The physics a spring moves with, resolved from its options.
struct Physics {
    stiffness: f64,
    damping: f64,
    mass: f64,
    done_at: Option<f64>,
}

/// What `find_spring` resolves from a duration and a bounce.
struct FoundSpring {
    stiffness: f64,
    damping: f64,
    /// The duration it settled on, clamped, in milliseconds.
    duration: f64,
}

/// What a spring needs to move: the distance it starts from and its
/// starting velocity, in units per millisecond, with motion's sign, which is
/// the opposite of the velocity given.
struct Start {
    delta: f64,
    velocity: f64,
}

/// The shape of a spring's movement, from its damping ratio, with the
/// coefficients that its start gives it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Curve {
    /// Below a damping ratio of 1: it overshoots and swings around its
    /// target.
    Underdamped {
        decay: f64,
        angular_frequency: f64,
        delta: f64,
        position_sine: f64,
        velocity_sine: f64,
        velocity_cosine: f64,
    },
    /// At a damping ratio of 1: it arrives as fast as it can without
    /// overshooting.
    Critical {
        undamped: f64,
        delta: f64,
        velocity: f64,
        coefficient: f64,
    },
    /// Above 1: the sum of a slow and a fast decay.
    Overdamped {
        decay: f64,
        slow: f64,
        fast: f64,
        limit: f64,
        slow_share: f64,
        fast_share: f64,
    },
}

impl Spring {
    /// A spring from `from` to `to` that starts at `velocity`, in units per
    /// second. A spring defined by its time ignores that velocity, as
    /// motion's does.
    pub fn new(options: &SpringOptions, from: f64, to: f64, velocity: f64) -> Self {
        let physics = physics(options);
        let is_time_defined = physics.done_at.is_some();
        let delta = to - from;
        let start = Start {
            delta,
            velocity: inherited_velocity(velocity, is_time_defined),
        };
        let spread = (physics.stiffness * physics.mass).sqrt();
        let damping_ratio = physics.damping / (2.0 * spread);
        let undamped_per_second = (physics.stiffness / physics.mass).sqrt();
        let undamped = undamped_per_second / MILLISECONDS_PER_SECOND;
        let curve = curve(damping_ratio, undamped, &start, is_time_defined);
        let is_granular = delta.abs() < GRANULAR_SCALE;
        let rest_speed = rest_threshold(
            options.rest_speed,
            is_granular,
            REST_SPEED_GRANULAR,
            REST_SPEED_DEFAULT,
        );
        let rest_delta = rest_threshold(
            options.rest_delta,
            is_granular,
            REST_DELTA_GRANULAR,
            REST_DELTA_DEFAULT,
        );
        Self {
            target: to,
            rest_speed,
            rest_delta,
            done_at: physics.done_at,
            curve,
        }
    }

    /// The spring's position `time` milliseconds in, even once it is done.
    pub fn position(&self, time: f64) -> f64 {
        self.curve.position(self.target, time)
    }

    /// The spring's velocity `time` milliseconds in, in units per second.
    pub fn velocity(&self, time: f64) -> f64 {
        let per_millisecond = self.curve.velocity(time);
        per_millisecond * MILLISECONDS_PER_SECOND
    }

    /// Where the spring is `time` milliseconds in, as motion's `next`: its
    /// target once it is done.
    pub fn sample(&self, time: f64) -> SpringSample {
        let current = self.position(time);
        let is_done = self.is_done(time, current);
        let value = settled_value(current, self.target, is_done);
        SpringSample { value, is_done }
    }

    /// How long the spring moves, in milliseconds, as motion measures it:
    /// the first multiple of 50 ms at which it is done. `None` when that
    /// reaches 20 s.
    pub fn settle_time(&self) -> Option<f64> {
        let mut time = 0.0;
        let mut sample = self.sample(time);
        while !sample.is_done && time < MAX_SETTLE_TIME {
            time += SETTLE_STEP;
            sample = self.sample(time);
        }
        let is_too_long = time >= MAX_SETTLE_TIME;
        if is_too_long {
            return None;
        }
        Some(time)
    }

    fn is_done(&self, time: f64, current: f64) -> bool {
        if let Some(done_at) = self.done_at {
            return time >= done_at;
        }
        let speed = self.velocity(time);
        let distance = self.target - current;
        let is_slow = speed.abs() <= self.rest_speed;
        let is_near = distance.abs() <= self.rest_delta;
        is_slow && is_near
    }
}

impl Curve {
    /// The spring's position `time` milliseconds in, computed in motion's
    /// order so the numbers match to the last digit.
    fn position(&self, target: f64, time: f64) -> f64 {
        match *self {
            Self::Underdamped {
                decay,
                angular_frequency,
                delta,
                position_sine,
                ..
            } => {
                let envelope = (-decay * time).exp();
                let angle = angular_frequency * time;
                let swing = position_sine * angle.sin() + delta * angle.cos();
                target - envelope * swing
            }
            Self::Critical {
                undamped,
                delta,
                velocity,
                ..
            } => {
                let envelope = (-undamped * time).exp();
                let drift = velocity + undamped * delta;
                target - envelope * (delta + drift * time)
            }
            Self::Overdamped {
                decay,
                slow,
                fast,
                limit,
                slow_share,
                fast_share,
            } => {
                let slow_part = slow_share * decay_at(decay, limit, slow, time);
                let fast_part = fast_share * decay_at(decay, limit, fast, time);
                target - slow_part - fast_part
            }
        }
    }

    /// The spring's velocity `time` milliseconds in, in units per
    /// millisecond.
    fn velocity(&self, time: f64) -> f64 {
        match *self {
            Self::Underdamped {
                decay,
                angular_frequency,
                velocity_sine,
                velocity_cosine,
                ..
            } => {
                let envelope = (-decay * time).exp();
                let angle = angular_frequency * time;
                let swing = velocity_sine * angle.sin() + velocity_cosine * angle.cos();
                envelope * swing
            }
            Self::Critical {
                undamped,
                velocity,
                coefficient,
                ..
            } => {
                let envelope = (-undamped * time).exp();
                envelope * (undamped * coefficient * time - velocity)
            }
            Self::Overdamped {
                decay,
                slow,
                fast,
                limit,
                slow_share,
                fast_share,
            } => {
                let slow_part = slow * slow_share * decay_at(decay, limit, slow, time);
                let fast_part = fast * fast_share * decay_at(decay, limit, fast, time);
                slow_part + fast_part
            }
        }
    }
}

impl SpringOptions {
    /// The stiffness, damping and mass these options come to, for a script
    /// that plays the spring itself.
    pub fn physics(&self) -> [f64; 3] {
        let resolved = physics(self);
        [resolved.stiffness, resolved.damping, resolved.mass]
    }
}

/// The physics of a spring, as motion's `getSpringOptions` resolves them.
/// Physics that cannot move a spring count as not given.
fn physics(options: &SpringOptions) -> Physics {
    let stiffness = valid_physics(options.stiffness, false);
    let damping = valid_physics(options.damping, true);
    let mass = valid_physics(options.mass, false);
    let has_physics = stiffness.is_some() || damping.is_some() || mass.is_some();
    let has_timing = options.duration.is_some() || options.bounce.is_some();
    let mut physics = Physics {
        stiffness: stiffness.unwrap_or(DEFAULT_STIFFNESS),
        damping: damping.unwrap_or(DEFAULT_DAMPING),
        mass: mass.unwrap_or(DEFAULT_MASS),
        done_at: None,
    };
    let is_time_defined = has_timing && !has_physics;
    if !is_time_defined {
        return physics;
    }
    // motion turns a transition's seconds into milliseconds before the
    // spring turns them back, so the duration takes the same round trip.
    let duration = options.duration.map(seconds_to_milliseconds);
    let found = find_spring(duration, options.bounce);
    physics.stiffness = found.stiffness;
    physics.damping = found.damping;
    physics.done_at = Some(found.duration);
    let is_stiffness_valid = is_valid_physics(found.stiffness, false);
    let is_damping_valid = is_valid_physics(found.damping, true);
    let are_valid = is_stiffness_valid && is_damping_valid;
    if !are_valid {
        physics.stiffness = DEFAULT_STIFFNESS;
        physics.damping = DEFAULT_DAMPING;
    }
    physics
}

/// The stiffness and damping that bring a spring with `bounce` within a
/// thousandth of its target in `duration` milliseconds, as motion's
/// `findSpring`: Newton's method on the spring's envelope, from the
/// critically damped root for an overdamped spring.
fn find_spring(duration: Option<f64>, bounce: Option<f64>) -> FoundSpring {
    let duration = duration.unwrap_or(DEFAULT_DURATION);
    let bounce = bounce.unwrap_or(DEFAULT_BOUNCE);
    let damping_ratio = bounce_to_damping_ratio(bounce);
    let seconds = duration / MILLISECONDS_PER_SECOND;
    let seconds = clamp(MIN_DURATION, MAX_DURATION, seconds);
    let initial_guess = 5.0 / seconds;
    let is_underdamped = damping_ratio < 1.0;
    let critical_frequency = if is_underdamped {
        approximate_root(
            |frequency| underdamped_envelope(frequency, damping_ratio, seconds),
            |frequency| underdamped_derivative(frequency, damping_ratio, seconds),
            initial_guess,
        )
    } else {
        approximate_root(
            |frequency| critical_envelope(frequency, seconds),
            |frequency| critical_derivative(frequency, seconds),
            initial_guess,
        )
    };
    let critical_time = critical_frequency * seconds;
    let scale = overdamped_frequency_scale(damping_ratio, critical_time);
    let undamped_frequency = critical_frequency * scale;
    let stiffness = undamped_frequency * undamped_frequency;
    let damping = damping_ratio * 2.0 * stiffness.sqrt();
    FoundSpring {
        stiffness,
        damping,
        duration: seconds_to_milliseconds(seconds),
    }
}

/// The damping ratio of a bounce, as SwiftUI maps it: 0 is critically
/// damped, 1 undamped and -1 infinitely overdamped, each end held back so
/// the spring still moves and settles.
fn bounce_to_damping_ratio(bounce: f64) -> f64 {
    let is_negative = bounce < 0.0;
    if is_negative {
        let room = js_max(1.0 + bounce, MIN_DAMPING);
        return 1.0 / room;
    }
    js_max(1.0 - bounce, MIN_DAMPING)
}

/// How far an underdamped spring's envelope sits above a thousandth when
/// its time is up, for an undamped frequency.
fn underdamped_envelope(frequency: f64, damping_ratio: f64, duration: f64) -> f64 {
    let exponential_decay = frequency * damping_ratio;
    let delta = exponential_decay * duration;
    let damped = damped_frequency(frequency, damping_ratio);
    let fading = (-delta).exp();
    SAFE_MIN - (exponential_decay / damped) * fading
}

fn underdamped_derivative(frequency: f64, damping_ratio: f64, duration: f64) -> f64 {
    let exponential_decay = frequency * damping_ratio;
    let delta = exponential_decay * duration;
    let numerator = damping_ratio * damping_ratio * frequency * frequency * duration;
    let fading = (-delta).exp();
    let damped = damped_frequency(frequency * frequency, damping_ratio);
    let envelope = underdamped_envelope(frequency, damping_ratio, duration);
    let factor = derivative_sign(envelope);
    (factor * -numerator * fading) / damped
}

/// -1 when the envelope is below a thousandth, else 1.
fn derivative_sign(envelope: f64) -> f64 {
    let is_below = -envelope + SAFE_MIN > 0.0;
    if is_below {
        return -1.0;
    }
    1.0
}

/// How far a critically damped spring has left beyond a thousandth when its
/// time is up, for an undamped frequency.
fn critical_envelope(frequency: f64, duration: f64) -> f64 {
    let fading = (-frequency * duration).exp();
    let growth = frequency * duration + 1.0;
    -SAFE_MIN + fading * growth
}

fn critical_derivative(frequency: f64, duration: f64) -> f64 {
    let fading = (-frequency * duration).exp();
    let slope = -frequency * (duration * duration);
    fading * slope
}

/// Newton's method from `initial_guess`, for as many steps as motion takes.
fn approximate_root(
    envelope: impl Fn(f64) -> f64,
    derivative: impl Fn(f64) -> f64,
    initial_guess: f64,
) -> f64 {
    let mut result = initial_guess;
    for _ in 1..ROOT_ITERATIONS {
        let step = envelope(result) / derivative(result);
        result -= step;
    }
    result
}

/// What an overdamped spring's undamped frequency is multiplied by so that,
/// at its time, it has as far left to go as the critically damped spring
/// `critical_time` radians in. 1 for a spring that is not overdamped.
fn overdamped_frequency_scale(damping_ratio: f64, critical_time: f64) -> f64 {
    let is_overdamped = damping_ratio > 1.0;
    if !is_overdamped {
        return 1.0;
    }
    let root = (damping_ratio * damping_ratio - 1.0).sqrt();
    let slow = damping_ratio - root;
    let fast = damping_ratio + root;
    let target = 2.0 * root * (-critical_time).exp() * (1.0 + critical_time);
    let remaining = |time: f64| {
        let slow_part = fast * (-slow * time).exp();
        let fast_part = slow * (-fast * time).exp();
        slow_part - fast_part - target
    };
    let slope = |time: f64| {
        let fast_decay = (-fast * time).exp();
        let slow_decay = (-slow * time).exp();
        fast_decay - slow_decay
    };
    let time = approximate_root(remaining, slope, critical_time);
    time / critical_time
}

/// The frequency of an underdamped spring's swing.
fn damped_frequency(undamped: f64, damping_ratio: f64) -> f64 {
    let share = 1.0 - damping_ratio * damping_ratio;
    undamped * share.sqrt()
}

/// The shape of the spring's movement and its coefficients.
fn curve(damping_ratio: f64, undamped: f64, start: &Start, is_time_defined: bool) -> Curve {
    let decay = damping_ratio * undamped;
    let delta = start.delta;
    let velocity = start.velocity;
    let is_underdamped = damping_ratio < 1.0;
    if is_underdamped {
        let angular_frequency = damped_frequency(undamped, damping_ratio);
        let position_sine = (velocity + decay * delta) / angular_frequency;
        let velocity_sine = decay * position_sine + delta * angular_frequency;
        let velocity_cosine = decay * delta - position_sine * angular_frequency;
        return Curve::Underdamped {
            decay,
            angular_frequency,
            delta,
            position_sine,
            velocity_sine,
            velocity_cosine,
        };
    }
    let is_critical = damping_ratio == 1.0;
    if is_critical {
        let coefficient = velocity + undamped * delta;
        return Curve::Critical {
            undamped,
            delta,
            velocity,
            coefficient,
        };
    }
    let damped = undamped * (damping_ratio * damping_ratio - 1.0).sqrt();
    let slow = decay - damped;
    let fast = decay + damped;
    let limit = snap_limit(damped, is_time_defined);
    let push = (velocity + decay * delta) / damped;
    Curve::Overdamped {
        decay,
        slow,
        fast,
        limit,
        slow_share: (delta + push) / 2.0,
        fast_share: (delta - push) / 2.0,
    }
}

/// The time after which a stiff overdamped spring decays at its damping
/// rate, so it snaps into place. A spring defined by its time keeps its
/// exact curve, and a slow one never snaps.
fn snap_limit(damped: f64, is_time_defined: bool) -> f64 {
    let is_slow = damped < SNAP_MIN_FREQUENCY;
    let keeps_curve = is_slow || is_time_defined;
    if keeps_curve {
        return f64::INFINITY;
    }
    SNAP_RADIANS / damped
}

/// One of an overdamped spring's two decays, `time` milliseconds in.
fn decay_at(decay: f64, limit: f64, rate: f64, time: f64) -> f64 {
    let is_past_limit = time > limit;
    if is_past_limit {
        let exponent = (decay - rate) * limit - decay * time;
        return exponent.exp();
    }
    (-rate * time).exp()
}

/// The velocity a spring starts with, as motion keeps it: none for a
/// spring defined by its time, else per millisecond with its sign flipped.
fn inherited_velocity(velocity: f64, is_time_defined: bool) -> f64 {
    let is_unset = velocity == 0.0 || velocity.is_nan();
    let is_ignored = is_time_defined || is_unset;
    if is_ignored {
        return 0.0;
    }
    -(velocity / MILLISECONDS_PER_SECOND)
}

/// A rest threshold: the one given, unless it is 0 or not a number, else
/// the default for the spring's scale.
fn rest_threshold(given: Option<f64>, is_granular: bool, granular: f64, default: f64) -> f64 {
    let usable = given.filter(|value| is_truthy(*value));
    if let Some(value) = usable {
        return value;
    }
    if is_granular {
        return granular;
    }
    default
}

/// The spring's value: its target once it is done.
fn settled_value(current: f64, target: f64, is_done: bool) -> f64 {
    if is_done {
        return target;
    }
    current
}

/// The physics value given, when it can move a spring: finite, and above 0,
/// or at least 0 for a damping.
fn valid_physics(value: Option<f64>, can_be_zero: bool) -> Option<f64> {
    value.filter(|value| is_valid_physics(*value, can_be_zero))
}

fn is_valid_physics(value: f64, can_be_zero: bool) -> bool {
    let is_finite_enough = value < f64::INFINITY;
    if can_be_zero {
        let is_not_negative = value >= 0.0;
        return is_not_negative && is_finite_enough;
    }
    let is_positive = value > 0.0;
    is_positive && is_finite_enough
}

/// Whether JavaScript treats a number as true: neither 0 nor NaN.
fn is_truthy(value: f64) -> bool {
    let is_zero = value == 0.0;
    let is_nan = value.is_nan();
    !is_zero && !is_nan
}

/// `Math.max`, which gives NaN when either number is NaN.
fn js_max(first: f64, second: f64) -> f64 {
    let has_nan = first.is_nan() || second.is_nan();
    if has_nan {
        return f64::NAN;
    }
    first.max(second)
}

/// motion's `clamp`, which lets NaN through.
fn clamp(min: f64, max: f64, value: f64) -> f64 {
    if value > max {
        return max;
    }
    if value < min {
        return min;
    }
    value
}

fn seconds_to_milliseconds(seconds: f64) -> f64 {
    seconds * MILLISECONDS_PER_SECOND
}
