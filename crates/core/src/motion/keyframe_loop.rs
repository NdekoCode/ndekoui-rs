use super::transition::{CubicBezier, MILLISECONDS_PER_SECOND};
use crate::js::js_number;

pub const EASE_IN_OUT: CubicBezier = CubicBezier::new(0.42, 0.0, 0.58, 1.0);

const LINEAR: &str = "linear";
const OPACITY: &str = "opacity";
const TRANSFORM: &str = "transform";
const NO_TRANSFORM: &str = "none";
const RESTING_SCALE: f64 = 1.0;

#[derive(Clone, Debug, PartialEq)]
pub enum LoopValue {
    Opacity(Vec<f64>),
    Scale(Vec<f64>),
    ScaleY(Vec<f64>),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LoopTiming {
    pub duration: f64,
    pub ease: CubicBezier,
    pub delay: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LoopTrack {
    pub property: &'static str,
    pub values: Vec<String>,
    pub keyframe_easing: Option<String>,
    pub easing: String,
    pub duration_ms: f64,
    pub delay_ms: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyframeLoop {
    pub tracks: Vec<LoopTrack>,
}

impl KeyframeLoop {
    pub fn still() -> Self {
        Self::default()
    }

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
