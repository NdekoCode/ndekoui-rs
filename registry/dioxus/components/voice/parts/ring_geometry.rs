use std::f64::consts::PI;

/// `Sm` is 20px and sits beside a label, `Md` is 40px and fits a button,
/// `Lg` is 96px and stands alone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SoundRingSize {
    Sm,
    #[default]
    Md,
    Lg,
}

/// The square, the bars and their reach of one size of ring.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RingSpec {
    pub px: f64,
    pub bars: usize,
    pub inner: f64,
    pub length: f64,
    pub width: f64,
}

/// A bar at full scale ends at the edge of the square: inner plus length
/// is half of it.
pub fn ring_spec_of(size: SoundRingSize) -> RingSpec {
    match size {
        SoundRingSize::Sm => RingSpec {
            px: 20.0,
            bars: 24,
            inner: 6.0,
            length: 4.0,
            width: 1.0,
        },
        SoundRingSize::Md => RingSpec {
            px: 40.0,
            bars: 24,
            inner: 12.0,
            length: 8.0,
            width: 2.0,
        },
        SoundRingSize::Lg => RingSpec {
            px: 96.0,
            bars: 32,
            inner: 28.8,
            length: 19.2,
            width: 4.0,
        },
    }
}

/// One turn of the peak round the ring at its base speed: the level makes
/// it shorter or longer.
pub const LAP_MS: f64 = 1800.0;

const REST_SCALE: f64 = 0.22;

const REST_OPACITY: f64 = 0.32;

/// A peak is a smooth hump that falls to nothing this many bars away on
/// each side.
const REACH_BARS: f64 = 5.0;

const PEAK_LIFT: f64 = 0.88;

const ECHO_LIFT: f64 = 0.36;

/// The echo comes half a lap after the peak, straight across the ring.
const ECHO_SHARE_OF_LAP: f64 = 0.5;

/// Under reduced motion the peak stands this share of the ring clockwise
/// from the top.
const STILL_PEAK_SHARE: f64 = 0.15;

fn wrapped_gap(first: f64, second: f64, bars: f64) -> f64 {
    let difference = (first - second).abs();
    let gap = difference % bars;
    let other = bars - gap;
    gap.min(other)
}

fn hump_of(distance: f64) -> f64 {
    if distance >= REACH_BARS {
        return 0.0;
    }
    let share = distance / REACH_BARS;
    let angle = PI * share;
    let cosine = angle.cos();
    let lifted = 1.0 + cosine;
    lifted / 2.0
}

/// How high a bar stands, from 0 at rest to 1 at full height, at a place
/// of its lap counted in bars. A lap starts at rest, so a bar that has not
/// begun its lap yet is already in the right pose.
fn lift_at(place: f64, bars: f64) -> f64 {
    let echo_offset = bars * ECHO_SHARE_OF_LAP;
    let echo_center = REACH_BARS + echo_offset;
    let peak_gap = wrapped_gap(place, REACH_BARS, bars);
    let echo_gap = wrapped_gap(place, echo_center, bars);
    let peak_hump = hump_of(peak_gap);
    let echo_hump = hump_of(echo_gap);
    let peak = PEAK_LIFT * peak_hump;
    let echo = ECHO_LIFT * echo_hump;
    let total = peak + echo;
    total.min(1.0)
}

fn rounded_to(value: f64, digits: i32) -> f64 {
    let factor = 10_f64.powi(digits);
    let scaled = value * factor;
    let rounded = scaled.round();
    rounded / factor
}

fn lifted_from(rest: f64, lift: f64) -> f64 {
    let span = 1.0 - rest;
    let climb = span * lift;
    rest + climb
}

/// The transform and opacity of a bar at one lift.
#[derive(Clone, Debug, PartialEq)]
pub struct BarPose {
    pub transform: String,
    pub opacity: f64,
}

fn pose_of(spec: RingSpec, lift: f64) -> BarPose {
    let scale = lifted_from(REST_SCALE, lift);
    let opacity = lifted_from(REST_OPACITY, lift);
    let scale_text = rounded_to(scale, 3);
    let shown_opacity = rounded_to(opacity, 3);
    let inner = spec.inner;
    let transform = format!("translateY(-{inner}px) scaleY({scale_text})");
    BarPose {
        transform,
        opacity: shown_opacity,
    }
}

fn lap_lifts_of(bars: usize) -> Vec<f64> {
    let count = bars as f64;
    let mut lifts = Vec::new();
    for knot in 0..=bars {
        let place = knot as f64;
        lifts.push(lift_at(place, count));
    }
    lifts
}

fn is_lifted_at(lifts: &[f64], knot: Option<usize>) -> bool {
    let Some(knot) = knot else {
        return false;
    };
    let lift = lifts.get(knot).copied();
    lift.unwrap_or_default() > 0.0
}

fn is_needed_knot(lifts: &[f64], knot: usize) -> bool {
    let last = lifts.len() - 1;
    let is_edge = knot == 0 || knot == last;
    let is_lifted = is_lifted_at(lifts, Some(knot));
    let follows_lift = is_lifted_at(lifts, knot.checked_sub(1));
    let precedes_lift = is_lifted_at(lifts, Some(knot + 1));
    let is_near_lift = is_lifted || follows_lift || precedes_lift;
    is_edge || is_near_lift
}

/// One keyframe of a bar's lap.
#[derive(Clone, Debug, PartialEq)]
pub struct LapKeyframe {
    pub offset: f64,
    pub pose: BarPose,
}

/// The lap of one bar, shared by every bar of the ring: a knot per bar
/// along the lap, where the stretches of rest between the two humps need
/// no knot of their own.
pub fn lap_keyframes_of(spec: RingSpec) -> Vec<LapKeyframe> {
    let lifts = lap_lifts_of(spec.bars);
    let bars = spec.bars as f64;
    let mut keyframes = Vec::new();
    for (knot, lift) in lifts.iter().enumerate() {
        if !is_needed_knot(&lifts, knot) {
            continue;
        }
        let pose = pose_of(spec, *lift);
        let offset = knot as f64 / bars;
        keyframes.push(LapKeyframe { offset, pose });
    }
    keyframes
}

/// The keyframes as the JSON `element.animate` reads.
pub fn keyframes_json_of(keyframes: &[LapKeyframe]) -> String {
    let mut written = Vec::new();
    for keyframe in keyframes {
        let offset = keyframe.offset;
        let transform = &keyframe.pose.transform;
        let opacity = keyframe.pose.opacity;
        let entry =
            format!(r#"{{"offset":{offset},"transform":{transform:?},"opacity":{opacity}}}"#);
        written.push(entry);
    }
    let joined = written.join(",");
    format!("[{joined}]")
}

/// Each bar starts its lap a bar later than the one before it, so the
/// peak turns clockwise.
pub fn lap_delay_of(index: usize, bars: usize) -> f64 {
    let share = index as f64 / bars as f64;
    share * LAP_MS
}

fn bar_style_of(index: usize, spec: RingSpec, lift: f64) -> String {
    let share = index as f64 / spec.bars as f64;
    let degrees = share * 360.0;
    let half_width = spec.width / 2.0;
    let margin = -half_width;
    let pose = pose_of(spec, lift);
    let width = spec.width;
    let height = spec.length;
    let transform = pose.transform;
    let opacity = pose.opacity;
    format!(
        "width:{width}px;height:{height}px;margin-left:{margin}px;rotate:{degrees}deg;transform:{transform};opacity:{opacity}"
    )
}

/// The style of a bar at rest.
pub fn rest_style_of(index: usize, spec: RingSpec) -> String {
    bar_style_of(index, spec, 0.0)
}

fn still_lift_of(index: usize, bars: usize) -> f64 {
    let count = bars as f64;
    let peak_bar = STILL_PEAK_SHARE * count;
    let from_peak = index as f64 - peak_bar;
    let place = REACH_BARS - from_peak;
    lift_at(place, count)
}

/// The pose of a bar under reduced motion: the ring stands on one frame
/// of its lap and stays there.
pub fn still_style_of(index: usize, spec: RingSpec) -> String {
    let lift = still_lift_of(index, spec.bars);
    bar_style_of(index, spec, lift)
}

/// The style of the ring's square.
pub fn ring_style_of(spec: RingSpec) -> String {
    let px = spec.px;
    format!("width:{px}px;height:{px}px")
}
