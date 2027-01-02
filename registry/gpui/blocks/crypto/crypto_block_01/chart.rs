#![allow(dead_code, reason = "each screen uses only some of the parts")]

use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

const VIEW_WIDTH: f64 = 100.0;

const VIEW_HEIGHT: f64 = 40.0;

const INSET: f64 = 3.0;

fn bounds_of(values: &[f64]) -> (f64, f64) {
    let mut low = f64::INFINITY;
    let mut high = f64::NEG_INFINITY;
    for value in values {
        low = low.min(*value);
        high = high.max(*value);
    }
    (low, high)
}

pub fn line_path_of(values: &[f64]) -> String {
    let (low, high) = bounds_of(values);
    let span = (high - low).max(f64::EPSILON);
    let drawn_height = VIEW_HEIGHT - 2.0 * INSET;
    let last = values.len().saturating_sub(1).max(1) as f64;
    let mut path = String::new();
    for (index, value) in values.iter().enumerate() {
        let x = index as f64 / last * VIEW_WIDTH;
        let share = (value - low) / span;
        let y = VIEW_HEIGHT - INSET - share * drawn_height;
        let command = command_of(index);
        path.push_str(&format!("{command}{x:.2} {y:.2}"));
    }
    path
}

fn command_of(index: usize) -> &'static str {
    if index == 0 {
        return "M";
    }
    "L"
}

pub fn area_path_of(values: &[f64]) -> String {
    let line = line_path_of(values);
    format!("{line}L{VIEW_WIDTH} {VIEW_HEIGHT}L0 {VIEW_HEIGHT}Z")
}

fn chart_look() -> Look {
    Look::new().block().w_full().overflow_visible()
}

fn line_look() -> Look {
    Look::new()
        .stroke(theme().primary)
        .fill_none()
        .stroke_width(px(1.75))
}

fn area_look() -> Look {
    Look::new().fill(theme().primary.opacity(0.1)).stroke_none()
}

pub struct TrendChart {
    key: Key,
    values: Vec<f64>,
    label: String,
    look: Option<Look>,
}

component!(TrendChart);

#[allow(dead_code)]
impl TrendChart {
    #[track_caller]
    pub fn new(values: Vec<f64>) -> Self {
        Self {
            key: Key::here(),
            values,
            label: String::new(),
            look: None,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for TrendChart {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            values,
            label,
            look,
            ..
        } = self;

        let caller_looks = look.unwrap_or_default();
        let looks = cn([chart_look(), caller_looks]);
        let line = line_path_of(&values);
        let area = area_path_of(&values);
        paint::vector(VIEW_WIDTH as f32, VIEW_HEIGHT as f32)
            .look(looks)
            .aria_label(label)
            .stretched()
            .shape(paint::path(&area).look(area_look()))
            .shape(
                paint::path(&line)
                    .look(line_look())
                    .attribute("vector-effect", "non-scaling-stroke"),
            )
    }
}
