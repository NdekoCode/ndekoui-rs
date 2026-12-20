#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// Paths are drawn in a box this wide and stretched to the plot, so a change of width never
/// redraws them.
pub const VIEW_WIDTH: f64 = 1000.0;

/// Every chart draws this many gridlines above zero, so the lines stay put and only their
/// figures change.
pub const GRID_STEPS: usize = 4;

const NICE_FACTORS: [f64; 10] = [1.0, 1.5, 2.0, 2.5, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0];

#[derive(Clone, Debug, PartialEq)]
pub struct Scale {
    pub max: f64,
    pub ticks: Vec<f64>,
}

fn nice_step_of(rough_step: f64) -> f64 {
    let logarithm = rough_step.log10();
    let exponent = logarithm.floor();
    let magnitude = 10_f64.powf(exponent);
    let mut factors = NICE_FACTORS.iter();
    let factor = factors.find(|candidate| {
        let candidate_step = *candidate * magnitude;
        candidate_step >= rough_step
    });
    let safe_factor = factor.copied().unwrap_or(10.0);
    safe_factor * magnitude
}

/// Four equal steps from zero that hold the largest value, so the plot keeps five lines
/// whatever the data.
pub fn nice_scale_of(largest: f64) -> Scale {
    let safe_largest = largest.max(1.0);
    let steps = GRID_STEPS as f64;
    let rough_step = safe_largest / steps;
    let step = nice_step_of(rough_step);
    let mut ticks = Vec::new();
    for index in 0..=GRID_STEPS {
        let tick = index as f64 * step;
        ticks.push(tick);
    }
    Scale {
        max: step * steps,
        ticks,
    }
}

pub fn share_of(value: f64, max: f64) -> f64 {
    if max == 0.0 {
        return 0.0;
    }
    value / max
}

pub fn clamp(value: f64, min: f64, max: f64) -> f64 {
    let at_least_min = value.max(min);
    at_least_min.min(max)
}

fn command_of(point: Point, index: usize) -> String {
    let x = point.x;
    let y = point.y;
    if index == 0 {
        return format!("M{x:.1} {y:.1}");
    }
    format!("L{x:.1} {y:.1}")
}

pub fn line_path_of(points: &[Point]) -> String {
    let mut commands = Vec::new();
    for (index, point) in points.iter().enumerate() {
        commands.push(command_of(*point, index));
    }
    commands.join(" ")
}

pub fn area_path_of(points: &[Point], level_y: f64) -> String {
    let (Some(first), Some(last)) = (points.first(), points.last()) else {
        return String::new();
    };
    let line = line_path_of(points);
    let first_x = first.x;
    let last_x = last.x;
    format!("{line} L{last_x:.1} {level_y:.1} L{first_x:.1} {level_y:.1} Z")
}

pub fn points_of(values: &[f64], max: f64, height: f64) -> Vec<Point> {
    let last_index = values.len().saturating_sub(1).max(1);
    let span = last_index as f64;
    let mut points = Vec::new();
    for (index, value) in values.iter().enumerate() {
        let ratio = index as f64 / span;
        let x = ratio * VIEW_WIDTH;
        let share = share_of(*value, max);
        let y = height - share * height;
        points.push(Point { x, y });
    }
    points
}
