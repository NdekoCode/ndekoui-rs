//! What a scroll position gives an element that follows it: its progress
//! between two offsets, as motion's `useScroll` reads it, a number mapped
//! from one range to another, as `useTransform`, and how much faster a row
//! runs while the page scrolls, as `useVelocity` and `useSpring` give it to
//! ndekoui's marquees.
//!
//! Ported from `framer-motion` 14.9.1 (`render/dom/scroll`) and
//! `motion-dom` 14.9.1 (`utils/interpolate.mjs`), MIT License, Copyright
//! (c) 2024 Motion B.V. THIRD_PARTY_NOTICES.md holds the full notice.

use super::follow::SpringFollow;
use super::size::MeasuredSize;
use super::spring::SpringOptions;
use super::value::ValueVelocity;
use crate::js::js_number;

/// Where a progress starts and where it ends, as motion's `offset`: each
/// text names a point of the target, then the point of the container it
/// meets there, such as `["start end", "end start"]`. A point is `start`,
/// `center`, `end`, a share (`0.85`, `85%`) or a length (`100px`, `10vw`,
/// `10vh`).
pub type ScrollOffset = [&'static str; 2];

/// One transform function at rest, as motion writes it.
const NO_TRANSFORM: &str = "none";
/// The spring that smooths the speed of the scroll.
const VELOCITY_SPRING: SpringOptions = SpringOptions {
    stiffness: Some(400.0),
    damping: Some(50.0),
    ..SpringOptions::NONE
};
/// At 1000px of scroll per second, a row runs this many times faster than
/// at rest.
const BOOST_PER_1000_PX: f64 = 4.0;
/// Frames further apart than this, in milliseconds, are two runs.
const LONGEST_PAUSE: f64 = 250.0;

/// One axis of a scroll container, in pixels, with the target it holds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollAxis {
    /// How far the container has scrolled.
    pub current: f64,
    /// The length of the container that shows.
    pub container_length: f64,
    /// The length of the target.
    pub target_length: f64,
    /// Where the target starts in the container's content.
    pub target_inset: f64,
}

impl ScrollAxis {
    /// From 0 to 1, how far the scroll has gone between the two offsets.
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

    /// The scroll position at which the offset's two points meet.
    fn scroll_at(&self, offset: &str, viewport: MeasuredSize) -> f64 {
        let (target_edge, container_edge) = edges_of(offset);
        let target_point = edge_point(target_edge, self.target_length, viewport);
        let container_point = edge_point(container_edge, self.container_length, viewport);
        self.target_inset + target_point - container_point
    }
}

/// From 0 to 1, how far a container has scrolled over `scroll_length`, the
/// most it can scroll. One with nothing to scroll is at its end.
pub fn scrolled_share(current: f64, scroll_length: f64) -> f64 {
    let share = progress_between(0.0, scroll_length, current);
    clamp_share(share)
}

/// The two points an offset names. A name alone stands for both, a number
/// or a length alone for the target's, against the container's start.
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

/// How far a point sits from the start of a `length`, in pixels.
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

/// A number written in an offset; one that does not read counts for 0.
fn number_of(text: &str) -> f64 {
    let parsed = text.trim().parse::<f64>();
    parsed.unwrap_or(0.0)
}

/// How far `value` is from `from` to `to`: at the end when they are one.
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

/// `value` taken from the `input` range to the `output` one, and held at
/// their ends, as `useTransform(value, input, output)`.
pub fn map_range(value: f64, input: [f64; 2], output: [f64; 2]) -> f64 {
    let [input_start, input_end] = input;
    let [output_start, output_end] = output;
    let share = progress_between(input_start, input_end, value);
    let held = clamp_share(share);
    let span = output_end - output_start;
    output_start + span * held
}

/// `value` brought back between `min` and `max`, as motion's `wrap`.
pub fn wrap(min: f64, max: f64, value: f64) -> f64 {
    let range = max - min;
    let from_start = value - min;
    let turned = from_start % range;
    let positive = turned + range;
    positive % range + min
}

/// The transform of one scale, such as `scaleX(0.5)`, or `none` at 1.
pub fn scale_transform(function: &str, factor: f64) -> String {
    let is_at_rest = factor == 1.0;
    if is_at_rest {
        return NO_TRANSFORM.to_string();
    }
    let number = js_number(factor);
    format!("{function}({number})")
}

/// The transform of one offset, such as `translateY(12px)`, or `none` at 0.
pub fn offset_transform(function: &str, pixels: f64) -> String {
    let is_at_rest = pixels == 0.0;
    if is_at_rest {
        return NO_TRANSFORM.to_string();
    }
    let number = js_number(pixels);
    format!("{function}({number}px)")
}

/// How much faster a row runs while its container scrolls: 0 at rest, and
/// below 0 on the way up. The scroll's speed goes through a spring, so the
/// row speeds up and slows down with it. Times are in milliseconds.
#[derive(Clone, Copy, Debug, Default)]
pub struct ScrollBoost {
    run: Option<BoostRun>,
}

/// The scroll as a boost follows it, from its first frame on.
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
    /// The boost at the frame of `now`, with the container scrolled to
    /// `scroll_top`. Call it at each frame. After a pause it starts again
    /// from rest: what was scrolled meanwhile is not speed.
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
