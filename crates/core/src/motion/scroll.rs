use super::follow::SpringFollow;
use super::size::MeasuredSize;
use super::spring::SpringOptions;
use super::value::ValueVelocity;
use crate::js::js_number;

pub type ScrollOffset = [&'static str; 2];

const NO_TRANSFORM: &str = "none";
const VELOCITY_SPRING: SpringOptions = SpringOptions {
    stiffness: Some(400.0),
    damping: Some(50.0),
    ..SpringOptions::NONE
};
const BOOST_PER_1000_PX: f64 = 4.0;
const LONGEST_PAUSE: f64 = 250.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollAxis {
    pub current: f64,
    pub container_length: f64,
    pub target_length: f64,
    pub target_inset: f64,
}

impl ScrollAxis {
    pub fn progress(&self, offset: ScrollOffset, viewport: MeasuredSize) -> f64 {
        let [start, end] = offset;
        let start_scroll = self.scroll_at(start, viewport);
        let end_scroll = self.scroll_at(end, viewport);
        let share = progress_between(start_scroll, end_scroll, self.current);
        let has_no_length = start_scroll == end_scroll;
        let is_before = self.current < start_scroll;
        if has_no_length && is_before {
            return 0.0;
        }
        clamp_share(share)
    }

    fn scroll_at(&self, offset: &str, viewport: MeasuredSize) -> f64 {
        let (target_edge, container_edge) = edges_of(offset);
        let target_point = edge_point(target_edge, self.target_length, viewport);
        let container_point = edge_point(container_edge, self.container_length, viewport);
        self.target_inset + target_point - container_point
    }
}

pub fn scrolled_share(current: f64, scroll_length: f64) -> f64 {
    let share = progress_between(0.0, scroll_length, current);
    clamp_share(share)
}

fn edges_of(offset: &str) -> (&str, &str) {
    let trimmed = offset.trim();
    if let Some(edges) = trimmed.split_once(' ') {
        return edges;
    }
    let is_named = named_share(trimmed).is_some();
    if is_named {
        return (trimmed, trimmed);
    }
    (trimmed, "start")
}

fn named_share(edge: &str) -> Option<f64> {
    match edge {
        "start" => Some(0.0),
        "center" => Some(0.5),
        "end" => Some(1.0),
        _ => None,
    }
}

fn edge_point(edge: &str, length: f64, viewport: MeasuredSize) -> f64 {
    if let Some(share) = named_share(edge) {
        return length * share;
    }
    if let Some(pixels) = edge.strip_suffix("px") {
        return number_of(pixels);
    }
    if let Some(percent) = edge.strip_suffix('%') {
        return length * number_of(percent) / 100.0;
    }
    if let Some(percent) = edge.strip_suffix("vw") {
        return viewport.width * number_of(percent) / 100.0;
    }
    if let Some(percent) = edge.strip_suffix("vh") {
        return viewport.height * number_of(percent) / 100.0;
    }
    length * number_of(edge)
}

fn number_of(text: &str) -> f64 {
    let parsed = text.trim().parse::<f64>();
    parsed.unwrap_or(0.0)
}

fn progress_between(from: f64, to: f64, value: f64) -> f64 {
    let range = to - from;
    if range == 0.0 {
        return 1.0;
    }
    (value - from) / range
}

fn clamp_share(share: f64) -> f64 {
    share.clamp(0.0, 1.0)
}

pub fn map_range(value: f64, input: [f64; 2], output: [f64; 2]) -> f64 {
    let [input_start, input_end] = input;
    let [output_start, output_end] = output;
    let share = progress_between(input_start, input_end, value);
    let held = clamp_share(share);
    let span = output_end - output_start;
    output_start + span * held
}

pub fn wrap(min: f64, max: f64, value: f64) -> f64 {
    let range = max - min;
    let from_start = value - min;
    let turned = from_start % range;
    let positive = turned + range;
    positive % range + min
}

pub fn scale_transform(function: &str, factor: f64) -> String {
    let is_at_rest = factor == 1.0;
    if is_at_rest {
        return NO_TRANSFORM.to_string();
    }
    let number = js_number(factor);
    format!("{function}({number})")
}

pub fn offset_transform(function: &str, pixels: f64) -> String {
    let is_at_rest = pixels == 0.0;
    if is_at_rest {
        return NO_TRANSFORM.to_string();
    }
    let number = js_number(pixels);
    format!("{function}({number}px)")
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ScrollBoost {
    run: Option<BoostRun>,
}

#[derive(Clone, Copy, Debug)]
struct BoostRun {
    scroll: ValueVelocity,
    velocity: f64,
    smooth_velocity: SpringFollow,
    last_frame_at: f64,
}

impl BoostRun {
    fn new(scroll_top: f64, now: f64) -> Self {
        Self {
            scroll: ValueVelocity::new(scroll_top, now),
            velocity: 0.0,
            smooth_velocity: SpringFollow::new(0.0, VELOCITY_SPRING),
            last_frame_at: now,
        }
    }
}

impl ScrollBoost {
    pub fn advance(&mut self, scroll_top: f64, now: f64) -> f64 {
        let last_run = self
            .run
            .filter(|run| now - run.last_frame_at <= LONGEST_PAUSE);
        let mut run = last_run.unwrap_or_else(|| BoostRun::new(scroll_top, now));
        run.last_frame_at = now;
        let has_scrolled = scroll_top != run.scroll.current();
        if has_scrolled {
            run.scroll.set(scroll_top, now);
        }
        let velocity = run.scroll.velocity(now);
        let has_new_velocity = velocity != run.velocity;
        if has_new_velocity {
            run.velocity = velocity;
            run.smooth_velocity.aim(velocity, now);
        }
        let smooth = run.smooth_velocity.tick(now);
        self.run = Some(run);
        let thousands = smooth / 1000.0;
        thousands * BOOST_PER_1000_PX
    }
}
