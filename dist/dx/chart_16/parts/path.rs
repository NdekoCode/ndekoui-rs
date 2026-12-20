#![allow(dead_code, reason = "each chart uses only some of the path helpers")]

use super::format::to_fixed;
use super::scale::{Domain, column_center_of, lerp, ratio_of};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// Paths are drawn in a box this wide and stretched to the plot, so a change of width never redraws them.
pub const VIEW_WIDTH: f64 = 1000.0;

fn command_of(point: &Point, index: usize) -> String {
    let x = to_fixed(point.x, 1);
    let y = to_fixed(point.y, 1);
    if index == 0 {
        return format!("M{x} {y}");
    }
    format!("L{x} {y}")
}

pub fn line_path_of(points: &[Point]) -> String {
    let commands: Vec<String> = points
        .iter()
        .enumerate()
        .map(|(index, point)| command_of(point, index))
        .collect();
    commands.join(" ")
}

/// The line closed down (or up) to a level, for the wash under a line.
pub fn area_path_of(points: &[Point], level_y: f64) -> String {
    let (Some(first), Some(last)) = (points.first(), points.last()) else {
        return String::new();
    };
    let line = line_path_of(points);
    let first_x = to_fixed(first.x, 1);
    let last_x = to_fixed(last.x, 1);
    let level = to_fixed(level_y, 1);
    format!("{line} L{last_x} {level} L{first_x} {level} Z")
}

/// The surface between two lines that share their x positions, for a range around a line.
pub fn band_path_of(upper: &[Point], lower: &[Point]) -> String {
    if upper.is_empty() {
        return String::new();
    }
    let backwards = lower.iter().rev().copied();
    let outline: Vec<Point> = upper.iter().copied().chain(backwards).collect();
    let line = line_path_of(&outline);
    format!("{line} Z")
}

/// The pixel height of a value in a plot: the top of the domain is 0, its bottom is the plot height.
pub fn y_of(value: f64, domain: Domain, height: f64) -> f64 {
    let ratio = ratio_of(value, domain);
    let from_bottom = ratio * height;
    height - from_bottom
}

/// One point per value, each in the middle of its column.
pub fn plot_points_of(values: &[f64], domain: Domain, height: f64) -> Vec<Point> {
    let count = values.len();
    values
        .iter()
        .enumerate()
        .map(|(index, value)| {
            let share = column_center_of(index, count);
            let x = share * VIEW_WIDTH;
            let y = y_of(*value, domain, height);
            Point { x, y }
        })
        .collect()
}

/// How many of the pieces lie before a segment when they are shared out evenly.
fn pieces_before(segment: usize, segment_count: usize, piece_count: usize) -> usize {
    let share = segment as f64 / segment_count as f64;
    let pieces = share * piece_count as f64;
    pieces.floor() as usize
}

/// The same line through exactly `count` points: each segment is cut into equal parts, so two lines
/// of different lengths share one structure and one can glide into the other.
pub fn densify_of(points: &[Point], count: usize) -> Vec<Point> {
    let has_segments = points.len() >= 2;
    let has_room = count > points.len();
    let can_densify = has_segments && has_room;
    if !can_densify {
        return points.to_vec();
    }
    let segment_count = points.len() - 1;
    let piece_count = count - 1;
    let mut dense = vec![points[0]];
    for segment in 0..segment_count {
        let from = points[segment];
        let to = points[segment + 1];
        let start = pieces_before(segment, segment_count, piece_count);
        let end = pieces_before(segment + 1, segment_count, piece_count);
        let parts = end - start;
        for part in 1..=parts {
            let amount = part as f64 / parts as f64;
            let x = lerp(from.x, to.x, amount);
            let y = lerp(from.y, to.y, amount);
            dense.push(Point { x, y });
        }
    }
    dense
}
