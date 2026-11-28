//! Endless keyframe loops, as motion 14.9.1 plays `animate` keyframes with
//! `repeat: Infinity`: each round starts again from the first keyframe, and
//! only the first round waits for the `delay`, holding the first keyframe.
//!
//! Motion hands opacity to the Web Animations API with the `ease` over the
//! whole round, and steps a transform on animation frames with the `ease`
//! between each keyframe and the next. A plan keeps both shapes, so the
//! flavours play each with the Web Animations API and draw the same curves,
//! with no frame loop on the main thread.
//!
//! ```
//! use ndekoui_core::motion::{EASE_IN_OUT, KeyframeLoop, LoopTiming, LoopValue};
//!
//! let timing = LoopTiming {
//!     duration: 1.2,
//!     ease: EASE_IN_OUT,
//!     delay: 0.16,
//! };
//! let values = [LoopValue::Opacity(vec![0.3, 1.0, 0.3])];
//! let plan = KeyframeLoop::new(&values, timing);
//! assert_eq!(plan.tracks[0].delay_ms, 160.0);
//! ```
//!
//! Ported from `motion-dom` 14.9.1, MIT License, Copyright (c) 2024 Motion
//! B.V. THIRD_PARTY_NOTICES.md holds the full notice.

use super::transition::{CubicBezier, MILLISECONDS_PER_SECOND};
use crate::js::js_number;

/// motion's `easeInOut`, which the browser knows as `ease-in-out`.
pub const EASE_IN_OUT: CubicBezier = CubicBezier::new(0.42, 0.0, 0.58, 1.0);

/// The timing of a round that moves evenly, so each keyframe carries its
/// own easing.
const LINEAR: &str = "linear";
const OPACITY: &str = "opacity";
const TRANSFORM: &str = "transform";
/// The transform motion writes when every part of it rests.
const NO_TRANSFORM: &str = "none";
/// The scale at which motion leaves a scale out of the transform.
const RESTING_SCALE: f64 = 1.0;

/// A value a loop moves, with its keyframes.
#[derive(Clone, Debug, PartialEq)]
pub enum LoopValue {
    /// motion's `opacity`.
    Opacity(Vec<f64>),
    /// motion's `scale`.
    Scale(Vec<f64>),
    /// motion's `scaleY`.
    ScaleY(Vec<f64>),
}

/// A round's length, its easing, and the wait before the first round, as
/// motion's `transition` gives them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LoopTiming {
    /// The round, in seconds.
    pub duration: f64,
    /// The easing of each value, as motion's `ease`.
    pub ease: CubicBezier,
    /// The wait before the first round, in seconds.
    pub delay: f64,
}

/// One animation of a loop: a CSS property and its value at each keyframe,
/// spread evenly over the round.
#[derive(Clone, Debug, PartialEq)]
pub struct LoopTrack {
    /// `opacity` or `transform`.
    pub property: &'static str,
    /// The property's value at each keyframe, as CSS writes it.
    pub values: Vec<String>,
    /// The easing from each keyframe to the next, when the round itself
    /// runs linear.
    pub keyframe_easing: Option<String>,
    /// The easing over the whole round.
    pub easing: String,
    /// The round, in milliseconds.
    pub duration_ms: f64,
    /// The wait before the first round, in milliseconds.
    pub delay_ms: f64,
}

/// What an element plays forever: one animation for its opacity, one for
/// its transform, or nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyframeLoop {
    pub tracks: Vec<LoopTrack>,
}

impl KeyframeLoop {
    /// A loop that plays nothing, as a static element.
    pub fn still() -> Self {
        Self::default()
    }

    /// The loop of `values` with `timing`. Opacity eases over the whole
    /// round. The scales make one transform, in motion's order, that eases
    /// between each keyframe and the next; they take the same number of
    /// keyframes.
    pub fn new(values: &[LoopValue], timing: LoopTiming) -> Self {
        let mut tracks = Vec::new();
        let opacity = opacity_track(values, &timing);
        if let Some(opacity) = opacity {
            tracks.push(opacity);
        }
        let transform = transform_track(values, &timing);
        if let Some(transform) = transform {
            tracks.push(transform);
        }
        Self { tracks }
    }

    /// The tracks as a JavaScript array of `[keyframes, options]` pairs,
    /// each ready for `element.animate`.
    pub fn script(&self) -> String {
        let pairs: Vec<String> = self.tracks.iter().map(track_script).collect();
        let joined = pairs.join(",");
        format!("[{joined}]")
    }
}

fn opacity_track(values: &[LoopValue], timing: &LoopTiming) -> Option<LoopTrack> {
    let keyframes = values.iter().find_map(opacity_of)?;
    let written = keyframes.iter().copied().map(js_number).collect();
    let easing = timing.ease.css();
    let track = LoopTrack {
        property: OPACITY,
        values: written,
        keyframe_easing: None,
        easing,
        duration_ms: milliseconds_of(timing.duration),
        delay_ms: milliseconds_of(timing.delay),
    };
    Some(track)
}

fn transform_track(values: &[LoopValue], timing: &LoopTiming) -> Option<LoopTrack> {
    let scale = values.iter().find_map(scale_of);
    let scale_y = values.iter().find_map(scale_y_of);
    let has_scale = scale.is_some();
    let has_scale_y = scale_y.is_some();
    let is_still = !has_scale && !has_scale_y;
    if is_still {
        return None;
    }
    let scale_count = scale.map_or(0, <[f64]>::len);
    let scale_y_count = scale_y.map_or(0, <[f64]>::len);
    let count = scale_count.max(scale_y_count);
    let mut written = Vec::with_capacity(count);
    for index in 0..count {
        let scale_part = scale.and_then(|keyframes| keyframes.get(index));
        let scale_y_part = scale_y.and_then(|keyframes| keyframes.get(index));
        let transform = transform_of(scale_part.copied(), scale_y_part.copied());
        written.push(transform);
    }
    let easing = timing.ease.css();
    let track = LoopTrack {
        property: TRANSFORM,
        values: written,
        keyframe_easing: Some(easing),
        easing: LINEAR.to_string(),
        duration_ms: milliseconds_of(timing.duration),
        delay_ms: milliseconds_of(timing.delay),
    };
    Some(track)
}

/// The transform motion builds from a scale and a scale on y: `scale`
/// first, a part at rest left out, `none` when both rest.
fn transform_of(scale: Option<f64>, scale_y: Option<f64>) -> String {
    let mut parts = Vec::new();
    if let Some(scale) = moved_scale(scale) {
        let number = js_number(scale);
        parts.push(format!("scale({number})"));
    }
    if let Some(scale_y) = moved_scale(scale_y) {
        let number = js_number(scale_y);
        parts.push(format!("scaleY({number})"));
    }
    let rests = parts.is_empty();
    if rests {
        return NO_TRANSFORM.to_string();
    }
    parts.join(" ")
}

fn moved_scale(scale: Option<f64>) -> Option<f64> {
    scale.filter(|scale| *scale != RESTING_SCALE)
}

fn opacity_of(value: &LoopValue) -> Option<&[f64]> {
    match value {
        LoopValue::Opacity(keyframes) => Some(keyframes),
        _ => None,
    }
}

fn scale_of(value: &LoopValue) -> Option<&[f64]> {
    match value {
        LoopValue::Scale(keyframes) => Some(keyframes),
        _ => None,
    }
}

fn scale_y_of(value: &LoopValue) -> Option<&[f64]> {
    match value {
        LoopValue::ScaleY(keyframes) => Some(keyframes),
        _ => None,
    }
}

fn milliseconds_of(seconds: f64) -> f64 {
    seconds * MILLISECONDS_PER_SECOND
}

/// One `[keyframes, options]` pair: the round repeats forever and holds its
/// first keyframe through the delay, as motion's `fill: "both"`.
fn track_script(track: &LoopTrack) -> String {
    let keyframes: Vec<String> = track
        .values
        .iter()
        .map(|value| keyframe_script(track, value))
        .collect();
    let keyframes = keyframes.join(",");
    let duration = js_number(track.duration_ms);
    let delay = js_number(track.delay_ms);
    let easing = &track.easing;
    let options = format!(
        "{{\"duration\":{duration},\"delay\":{delay},\"easing\":\"{easing}\",\"fill\":\"both\",\"iterations\":Infinity}}"
    );
    format!("[[{keyframes}],{options}]")
}

fn keyframe_script(track: &LoopTrack, value: &str) -> String {
    let property = track.property;
    let Some(easing) = &track.keyframe_easing else {
        return format!("{{\"{property}\":\"{value}\"}}");
    };
    format!("{{\"{property}\":\"{value}\",\"easing\":\"{easing}\"}}")
}
