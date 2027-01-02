#![allow(dead_code, reason = "a screen uses only some of the parts")]

use gpui::{
    Bounds, Canvas, LineCap, LineJoin, PathBuilder, PathStyle, Pixels, Point, Role, StrokeOptions,
    canvas, point,
};
use ndekoui_gpui::icons::{ArrowDownRightIcon, ArrowUpRightIcon, MinusIcon};
use ndekoui_gpui::prelude::*;

const DEFAULT_HEIGHT: f32 = 28.0;

const INSET: f32 = 3.0;

const LINE_WIDTH: f32 = 1.5;

const THOUSAND: f64 = 1_000.0;

const MILLION: f64 = 1_000_000.0;

const BILLION: f64 = 1_000_000_000.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SparklineTone {
    #[default]
    Auto,
    Up,
    Down,
    Neutral,
    Brand,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trend {
    Up,
    Down,
    Flat,
}

fn grouped_of(whole: &str) -> String {
    let count = whole.len();
    let mut grouped = String::new();
    for (index, digit) in whole.chars().enumerate() {
        let left = count - index;
        let is_group_start = left.is_multiple_of(3);
        let is_inside = index > 0;
        if is_inside && is_group_start {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    grouped
}

fn unsigned_figure_of(value: f64, decimals: usize) -> String {
    let size = value.abs();
    let text = format!("{size:.decimals$}");
    let Some((whole, rest)) = text.split_once('.') else {
        return grouped_of(&text);
    };
    let grouped = grouped_of(whole);
    format!("{grouped}.{rest}")
}

fn is_zero_text(text: &str) -> bool {
    !text.chars().any(|character| matches!(character, '1'..='9'))
}

fn minus_of(value: f64, text: &str) -> &'static str {
    let is_negative = value < 0.0;
    let is_zero = is_zero_text(text);
    if is_negative && !is_zero {
        return "-";
    }
    ""
}

fn sign_of(value: f64, text: &str) -> &'static str {
    if is_zero_text(text) {
        return "";
    }
    if value < 0.0 {
        return "-";
    }
    "+"
}

pub fn figure_of(value: f64, decimals: usize) -> String {
    let text = unsigned_figure_of(value, decimals);
    let sign = minus_of(value, &text);
    format!("{sign}{text}")
}

pub fn money_of(value: f64) -> String {
    let text = unsigned_figure_of(value, 2);
    let sign = minus_of(value, &text);
    format!("{sign}${text}")
}

pub fn signed_money_of(value: f64) -> String {
    let text = unsigned_figure_of(value, 2);
    let sign = sign_of(value, &text);
    format!("{sign}${text}")
}

pub fn signed_percent_of(value: f64) -> String {
    let text = unsigned_figure_of(value, 2);
    let sign = sign_of(value, &text);
    format!("{sign}{text}%")
}

pub fn compact_of(value: f64) -> String {
    let size = value.abs();
    if size >= BILLION {
        return format!("{:.1}B", value / BILLION);
    }
    if size >= MILLION {
        return format!("{:.1}M", value / MILLION);
    }
    if size >= THOUSAND {
        return format!("{:.1}K", value / THOUSAND);
    }
    format!("{value:.0}")
}

pub fn percent_change_of(from: f64, to: f64) -> f64 {
    if from == 0.0 {
        return 0.0;
    }
    let change = to - from;
    change / from * 100.0
}

pub fn trend_of(value: f64) -> Trend {
    if value >= 0.005 {
        return Trend::Up;
    }
    if value <= -0.005 {
        return Trend::Down;
    }
    Trend::Flat
}

pub fn trend_ink_of(trend: Trend) -> Hsla {
    let theme = theme();
    match trend {
        Trend::Up => theme.success_foreground,
        Trend::Down => theme.destructive_ink,
        Trend::Flat => theme.muted_foreground,
    }
}

fn trend_chip_of(trend: Trend) -> Hsla {
    let theme = theme();
    match trend {
        Trend::Up => theme.success.opacity(0.1),
        Trend::Down => theme.destructive.opacity(0.1),
        Trend::Flat => theme.foreground.opacity(0.05),
    }
}

fn trend_look_of(trend: Trend, is_chip: bool) -> Look {
    let look = Look::new()
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap_0p5()
        .whitespace_nowrap()
        .tabular()
        .text_color(trend_ink_of(trend))
        .transition(Moves::COLORS, 150, Curve::Default)
        .svg_look(|look| look.size_3());
    if !is_chip {
        return look;
    }
    look.rounded(theme().radius_sm)
        .px_1p5()
        .py_0p5()
        .text_size(rems(0.75))
        .line_height(relative(4.0 / 3.0))
        .font_weight(FontWeight::MEDIUM)
        .bg(trend_chip_of(trend))
}

fn trend_icon_of(trend: Trend) -> impl IntoElement {
    let icon = match trend {
        Trend::Up => ArrowUpRightIcon,
        Trend::Down => ArrowDownRightIcon,
        Trend::Flat => MinusIcon,
    };
    icon.draw()
}

fn direction_of(values: &[f64]) -> Trend {
    let first = values.first().copied().unwrap_or(0.0);
    let last = values.last().copied().unwrap_or(0.0);
    if last > first {
        return Trend::Up;
    }
    if last < first {
        return Trend::Down;
    }
    Trend::Flat
}

fn auto_tone_of(values: &[f64]) -> SparklineTone {
    match direction_of(values) {
        Trend::Up => SparklineTone::Up,
        Trend::Down => SparklineTone::Down,
        Trend::Flat => SparklineTone::Neutral,
    }
}

fn shown_tone_of(tone: SparklineTone, values: &[f64]) -> SparklineTone {
    if tone == SparklineTone::Auto {
        return auto_tone_of(values);
    }
    tone
}

fn stroke_of(tone: SparklineTone) -> Hsla {
    let theme = theme();
    match tone {
        SparklineTone::Up => theme.success,
        SparklineTone::Down => theme.destructive,
        SparklineTone::Brand => theme.primary,
        SparklineTone::Auto | SparklineTone::Neutral => theme.foreground.opacity(0.4),
    }
}

fn fill_of(tone: SparklineTone) -> Hsla {
    let theme = theme();
    match tone {
        SparklineTone::Up => theme.success.opacity(0.1),
        SparklineTone::Down => theme.destructive.opacity(0.1),
        SparklineTone::Brand => theme.primary.opacity(0.1),
        SparklineTone::Auto | SparklineTone::Neutral => theme.foreground.opacity(0.05),
    }
}

/// How far down each value sits, from 0 at the highest to 1 at the lowest.
fn depths_of(values: &[f64]) -> Vec<f32> {
    let lowest = values.iter().copied().fold(f64::INFINITY, f64::min);
    let highest = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let span = highest - lowest;
    let is_level = span <= 0.0;
    if is_level {
        return vec![0.5; values.len()];
    }
    let depths = values.iter().map(|value| (highest - value) / span);
    depths.map(|depth| depth as f32).collect()
}

fn points_of(depths: &[f32], bounds: Bounds<Pixels>) -> Vec<Point<Pixels>> {
    let last_index = depths.len().saturating_sub(1).max(1);
    let step = bounds.size.width / last_index as f32;
    let drawn_height = bounds.size.height - px(INSET * 2.0);
    let top = bounds.top() + px(INSET);
    let places = depths.iter().enumerate();
    places
        .map(|(index, depth)| {
            let x = bounds.left() + step * index as f32;
            let y = top + drawn_height * *depth;
            point(x, y)
        })
        .collect()
}

fn round_line() -> PathStyle {
    PathStyle::Stroke(StrokeOptions {
        line_width: LINE_WIDTH,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..StrokeOptions::default()
    })
}

/// Follows the values, in the colour of the text.
fn trace_of(depths: Vec<f32>, is_area: bool) -> Canvas<()> {
    let trace = canvas(
        |_, _, _| (),
        move |bounds, (), window, _cx| {
            let points = points_of(&depths, bounds);
            let Some((first, others)) = points.split_first() else {
                return;
            };
            let mut path = PathBuilder::fill();
            if !is_area {
                path = path.with_style(round_line());
            }
            path.move_to(*first);
            for place in others {
                path.line_to(*place);
            }
            if is_area {
                path.line_to(bounds.bottom_right());
                path.line_to(bounds.bottom_left());
                path.close();
            }
            let color = window.text_style().color;
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    );
    trace.size_full()
}

fn layer(id: &'static str, color: Hsla) -> impl ParentElement + IntoElement {
    let look = Look::new()
        .absolute()
        .inset_0()
        .text_color(color)
        .transition(Moves::COLORS, 200, Curve::Default);
    div().id(id).look(look)
}

pub struct Sparkline {
    key: Key,
    values: Vec<f64>,
    label: SharedString,
    tone: SparklineTone,
    is_area: bool,
    height: f32,
    look: Look,
}

component!(Sparkline);
ndekoui_gpui::default_new!(Sparkline);

impl Sparkline {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            values: Vec::new(),
            label: SharedString::default(),
            tone: SparklineTone::default(),
            is_area: false,
            height: DEFAULT_HEIGHT,
            look: Look::new(),
        }
    }

    pub fn values(mut self, values: Vec<f64>) -> Self {
        self.values = values;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn tone(mut self, tone: SparklineTone) -> Self {
        self.tone = tone;
        self
    }

    pub fn is_area(mut self, is_area: bool) -> Self {
        self.is_area = is_area;
        self
    }

    pub fn height(mut self, height: f64) -> Self {
        self.height = height as f32;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for Sparkline {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let tone = shown_tone_of(self.tone, &self.values);
        let depths = depths_of(&self.values);
        let area = self.is_area.then(|| {
            let shape = trace_of(depths.clone(), true);
            layer("area", fill_of(tone)).child(shape)
        });
        let line = layer("line", stroke_of(tone)).child(trace_of(depths, false));
        let resting = Look::new().relative().w_full().h(px(self.height));
        div()
            .id("sparkline")
            .look(cn([resting, self.look]))
            .role(Role::Image)
            .aria_label(self.label)
            .children(area)
            .child(line)
    }
}

pub struct TrendText {
    key: Key,
    value: f64,
    text: Option<SharedString>,
    is_chip: bool,
    look: Look,
}

component!(TrendText);
ndekoui_gpui::default_new!(TrendText);

impl TrendText {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: 0.0,
            text: None,
            is_chip: false,
            look: Look::new(),
        }
    }

    pub fn value(mut self, value: f64) -> Self {
        self.value = value;
        self
    }

    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = Some(text.into());
        self
    }

    pub fn is_chip(mut self, is_chip: bool) -> Self {
        self.is_chip = is_chip;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for TrendText {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let trend = trend_of(self.value);
        let own = trend_look_of(trend, self.is_chip);
        let signed = || SharedString::from(signed_percent_of(self.value));
        let shown = self.text.unwrap_or_else(signed);
        div()
            .id("trend-text")
            .look(cn([own, self.look]))
            .child(trend_icon_of(trend))
            .child(shown)
    }
}
