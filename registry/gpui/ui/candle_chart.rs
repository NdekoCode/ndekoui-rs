#![allow(dead_code, reason = "a screen uses only some of the parts")]

use std::rc::Rc;

use gpui::{
    BorderStyle, Bounds, FocusHandle, FontWeight, KeyDownEvent, Orientation, PathBuilder,
    PinchEvent, Pixels, Point, Role, ScrollEvent, canvas, fill, point, quad, size,
};
use ndekoui_gpui::component;
use ndekoui_gpui::component::Key;
use ndekoui_gpui::icons::{ChevronsRightIcon, ZoomInIcon, ZoomOutIcon};
use ndekoui_gpui::keyboard::web_key;
use ndekoui_gpui::motion::use_measured_size;
use ndekoui_gpui::pointer_area::{PointerSpot, PointerStep, use_pointer_area};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::state::use_callback;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::sparkline::{TrendText, compact_of, figure_of, percent_change_of};

const FALLBACK_WIDTH: f64 = 560.0;

const DEFAULT_HEIGHT: f64 = 300.0;

const DEFAULT_VISIBLE: usize = 48;

const MIN_VISIBLE: usize = 12;

const TIME_AXIS_HEIGHT: f64 = 22.0;

const VOLUME_SHARE: f64 = 0.2;

const VOLUME_GAP: f64 = 8.0;

const EXTENT_PADDING: f64 = 0.08;

const LINE_REACH: f64 = 1.5;

const BODY_SHARE: f64 = 0.64;

const MAX_BODY: f64 = 16.0;

const PRICE_TICKS: f64 = 5.0;

const PRICE_TAG_HEIGHT: f64 = 16.0;

const TIME_MARK_WIDTH: f64 = 88.0;

const TIME_MARK_EDGE: f64 = 26.0;

const ZOOM_IN: f64 = 0.75;

const ZOOM_OUT: f64 = 1.34;

const WHEEL_ZOOM_IN: f64 = 0.9;

const WHEEL_ZOOM_OUT: f64 = 1.12;

const LINE_STEPS_PER_PAGE: f64 = 10.0;

const NICE_FACTORS: [f64; 4] = [1.0, 2.0, 5.0, 10.0];

const AXIS_WIDTH: f32 = 56.0;

const LINE_GROUP: &str = "line";

fn plot() -> Look {
    let theme = theme();
    Look::new()
        .absolute()
        .top_0()
        .right(px(AXIS_WIDTH))
        .left_0()
        .cursor_crosshair()
        .rounded(theme.radius_md)
        .select_none()
        .focus_visible(|look| look.ring(px(3.0), theme.ring.opacity(0.25)))
        .when_data("panning", |look| look.cursor_grabbing())
}

fn axis_text() -> Look {
    Look::new()
        .absolute()
        .top_0()
        .text_size(px(11.0))
        .line_height(px(16.0))
        .tabular()
}

fn axis_label() -> Look {
    axis_text().text_color(theme().muted_foreground)
}

fn price_tag() -> Look {
    axis_text()
        .right_0()
        .w(px(52.0))
        .rounded(theme().radius_sm)
        .px(px(4.0))
        .text_center()
        .font_weight(FontWeight::MEDIUM)
}

fn time_tag() -> Look {
    let theme = theme();
    axis_text()
        .rounded(theme.radius_sm)
        .bg(theme.foreground)
        .px(px(4.0))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .text_color(theme.background)
        .translate_x(relative(-0.5))
}

fn line_row() -> Look {
    Look::new()
        .absolute()
        .left_0()
        .right_0()
        .mt(px(-12.0))
        .h(px(24.0))
}

fn line_handle() -> Look {
    let theme = theme();
    line_row()
        .group(LINE_GROUP)
        .cursor_ns_resize()
        .rounded(theme.radius_sm)
        .focus_visible(|look| look.ring(px(3.0), theme.ring.opacity(0.25)))
}

fn line_label(tone: LineTone) -> Look {
    let theme = theme();
    Look::new()
        .absolute()
        .top(px(12.0))
        .left(px(4.0))
        .flex()
        .max_w(relative(0.6))
        .translate_y(relative(-0.5))
        .items_center()
        .gap(px(4.0))
        .rounded(theme.radius_sm)
        .bg(theme.card)
        .px(px(6.0))
        .text_size(px(11.0))
        .line_height(px(20.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .text_color(line_ink_of(tone))
        .ring(theme.hairline, line_ring_of(tone))
}

fn line_rule(tone: LineTone, is_held: bool) -> Look {
    let rule = Look::new()
        .absolute()
        .left_0()
        .right_0()
        .top(px(12.0))
        .border_t_1()
        .border_color(line_border_of(tone))
        .transition(Moves::COLORS, 150, Curve::Default);
    if is_held {
        return rule;
    }
    rule.border_dashed()
}

fn guide() -> Look {
    Look::new()
        .absolute()
        .top_0()
        .left_0()
        .border_dashed()
        .border_color(theme().foreground.opacity(0.3))
}

fn average_color_of(place: usize) -> Hsla {
    let theme = theme();
    let colors = [theme.series_1, theme.series_2, theme.series_3];
    colors[place % colors.len()]
}

#[derive(Clone, Debug, PartialEq)]
pub struct Candle {
    pub label: String,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LineTone {
    #[default]
    Neutral,
    Brand,
    Up,
    Down,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PriceLine {
    pub id: String,
    pub label: String,
    pub price: f64,
    pub tone: LineTone,
    pub is_draggable: bool,
}

impl PriceLine {
    pub fn new(
        id: impl Into<String>,
        label: impl Into<String>,
        price: f64,
        tone: LineTone,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            price,
            tone,
            is_draggable: false,
        }
    }

    pub fn draggable(self) -> Self {
        Self {
            is_draggable: true,
            ..self
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct LineMove {
    pub id: String,
    pub price: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ChartWindow {
    hidden_after: usize,
    count: usize,
}

impl ChartWindow {
    fn first(&self, length: usize) -> usize {
        let taken = self.hidden_after + self.count;
        length.saturating_sub(taken)
    }

    fn bounded(&self, length: usize) -> Self {
        let lowest = MIN_VISIBLE.min(length);
        let count = self.count.clamp(lowest, length);
        let most_hidden = length - count;
        Self {
            hidden_after: self.hidden_after.min(most_hidden),
            count,
        }
    }

    fn zoomed(&self, length: usize, factor: f64, anchor: f64) -> Self {
        let first = self.first(length) as f64;
        let count = self.count as f64;
        let held = first + anchor * count;
        let lowest = MIN_VISIBLE.min(length) as f64;
        let wanted = (count * factor).round();
        let next_count = wanted.max(lowest).min(length as f64);
        let most_first = length as f64 - next_count;
        let wanted_first = (held - anchor * next_count).round();
        let next_first = wanted_first.max(0.0).min(most_first);
        let hidden_after = most_first - next_first;
        Self {
            hidden_after: hidden_after as usize,
            count: next_count as usize,
        }
    }

    fn panned(&self, length: usize, candles: f64) -> Self {
        let most_hidden = length.saturating_sub(self.count) as f64;
        let wanted = self.hidden_after as f64 + candles;
        let hidden_after = wanted.max(0.0).min(most_hidden);
        Self {
            hidden_after: hidden_after as usize,
            count: self.count,
        }
    }

    fn revealing(&self, length: usize, index: usize) -> Self {
        let first = self.first(length);
        let end = first + self.count;
        if index < first {
            let missing = first - index;
            return self.panned(length, missing as f64);
        }
        if index >= end {
            let missing = index + 1 - end;
            return self.panned(length, -(missing as f64));
        }
        *self
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Pan {
    from_x: f64,
    window: ChartWindow,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct LineGrab {
    from_y: f64,
    price: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Extent {
    min: f64,
    max: f64,
}

impl Extent {
    fn top_of(&self, price: f64, height: f64) -> f64 {
        let span = self.max - self.min;
        if span <= 0.0 {
            return height / 2.0;
        }
        let share = (self.max - price) / span;
        share * height
    }

    fn price_at(&self, top: f64, height: f64) -> f64 {
        let share = top / height;
        let span = self.max - self.min;
        self.max - share * span
    }

    fn held(&self, price: f64) -> f64 {
        price.max(self.min).min(self.max)
    }
}

#[derive(Clone, Debug, PartialEq)]
struct LineHold {
    id: String,
    extent: Extent,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Frame {
    width: f64,
    height: f64,
    price_height: f64,
}

impl Frame {
    fn new(width: f64, height: f64, shows_volume: bool) -> Self {
        let mut price_height = height;
        if shows_volume {
            let volume_height = height * VOLUME_SHARE;
            price_height = height - volume_height - VOLUME_GAP;
        }
        Self {
            width,
            height,
            price_height,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct PriceTick {
    text: String,
    top: f64,
}

#[derive(Clone, Debug, PartialEq)]
struct TimeMark {
    text: String,
    left: f64,
}

/// A point of the chart, from its top left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Spot {
    x: f64,
    y: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct CandleShape {
    is_up: bool,
    center: f64,
    body_width: f64,
    high: f64,
    low: f64,
    body_top: f64,
    body_bottom: f64,
    volume_top: f64,
}

#[derive(Clone, Debug, PartialEq)]
struct Drawing {
    frame: Frame,
    extent: Extent,
    first: usize,
    count: usize,
    shapes: Vec<CandleShape>,
    averages: Vec<Vec<Spot>>,
    price_ticks: Vec<PriceTick>,
    time_marks: Vec<TimeMark>,
}

impl Drawing {
    fn slot(&self) -> f64 {
        let count = self.count.max(1) as f64;
        self.frame.width / count
    }

    fn center_of(&self, index: usize) -> f64 {
        let place = index.saturating_sub(self.first) as f64;
        self.slot() * (place + 0.5)
    }
}

fn widened_by_lines(extent: Extent, lines: &[PriceLine]) -> Extent {
    let reach = (extent.max - extent.min) * LINE_REACH;
    let lowest = extent.min - reach;
    let highest = extent.max + reach;
    let mut widened = extent;
    for line in lines {
        let is_near = line.price >= lowest && line.price <= highest;
        if line.is_draggable && is_near {
            widened.min = widened.min.min(line.price);
            widened.max = widened.max.max(line.price);
        }
    }
    widened
}

fn held_extent_of(hold: Option<LineHold>, lines: &[PriceLine]) -> Option<Extent> {
    let hold = hold?;
    let is_shown = lines.iter().any(|line| line.id == hold.id);
    is_shown.then_some(hold.extent)
}

fn extent_of(candles: &[Candle], lines: &[PriceLine]) -> Extent {
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    for candle in candles {
        min = min.min(candle.low);
        max = max.max(candle.high);
    }
    if candles.is_empty() {
        return Extent { min: 0.0, max: 1.0 };
    }
    let widened = widened_by_lines(Extent { min, max }, lines);
    let span = (widened.max - widened.min).max(0.01);
    let padding = span * EXTENT_PADDING;
    Extent {
        min: widened.min - padding,
        max: widened.max + padding,
    }
}

fn is_up(candle: &Candle) -> bool {
    candle.close >= candle.open
}

fn candle_shapes_of(candles: &[Candle], extent: Extent, frame: Frame) -> Vec<CandleShape> {
    let count = candles.len().max(1) as f64;
    let slot = frame.width / count;
    let body_width = (slot * BODY_SHARE).clamp(1.0, MAX_BODY);
    let volume_room = frame.height - frame.price_height - VOLUME_GAP;
    let mut highest_volume = 1.0_f64;
    for candle in candles {
        highest_volume = highest_volume.max(candle.volume);
    }
    let mut shapes = Vec::new();
    for (place, candle) in candles.iter().enumerate() {
        let open = extent.top_of(candle.open, frame.price_height);
        let close = extent.top_of(candle.close, frame.price_height);
        let body_top = open.min(close);
        let volume_height = candle.volume / highest_volume * volume_room.max(0.0);
        shapes.push(CandleShape {
            is_up: is_up(candle),
            center: slot * (place as f64 + 0.5),
            body_width,
            high: extent.top_of(candle.high, frame.price_height),
            low: extent.top_of(candle.low, frame.price_height),
            body_top,
            body_bottom: open.max(close).max(body_top + 1.0),
            volume_top: frame.height - volume_height,
        });
    }
    shapes
}

pub fn average_at(candles: &[Candle], index: usize, period: usize) -> Option<f64> {
    let taken = index + 1;
    let is_ready = period > 0 && taken >= period;
    if !is_ready {
        return None;
    }
    let slice = candles.get(taken - period..taken)?;
    let mut total = 0.0;
    for candle in slice {
        total += candle.close;
    }
    Some(total / period as f64)
}

fn average_spots_of(
    candles: &[Candle],
    first: usize,
    count: usize,
    period: usize,
    extent: Extent,
    frame: Frame,
) -> Vec<Spot> {
    let slot = frame.width / count.max(1) as f64;
    let mut spots = Vec::new();
    for place in 0..count {
        let Some(average) = average_at(candles, first + place, period) else {
            continue;
        };
        spots.push(Spot {
            x: slot * (place as f64 + 0.5),
            y: extent.top_of(average, frame.price_height),
        });
    }
    spots
}

fn nice_step_of(span: f64) -> f64 {
    let rough = (span / PRICE_TICKS).max(0.0001);
    let exponent = rough.log10().floor();
    let magnitude = 10_f64.powf(exponent);
    for factor in NICE_FACTORS {
        let step = factor * magnitude;
        if step >= rough {
            return step;
        }
    }
    magnitude * 10.0
}

fn price_ticks_of(extent: Extent, frame: Frame, decimals: usize) -> Vec<PriceTick> {
    let step = nice_step_of(extent.max - extent.min);
    let mut price = (extent.min / step).ceil() * step;
    let mut ticks = Vec::new();
    while price <= extent.max {
        let top = extent.top_of(price, frame.price_height);
        ticks.push(PriceTick {
            text: figure_of(price, decimals),
            top,
        });
        price += step;
    }
    ticks
}

fn is_under_tag(top: f64, tag_tops: &[f64]) -> bool {
    tag_tops
        .iter()
        .any(|tag_top| (top - tag_top).abs() < PRICE_TAG_HEIGHT)
}

fn time_marks_of(candles: &[Candle], first: usize, frame: Frame) -> Vec<TimeMark> {
    let count = candles.len().max(1);
    let slot = frame.width / count as f64;
    let stride = (TIME_MARK_WIDTH / slot).ceil().max(1.0) as usize;
    let mut marks = Vec::new();
    for (place, candle) in candles.iter().enumerate() {
        let index = first + place;
        if !index.is_multiple_of(stride) {
            continue;
        }
        let left = slot * (place as f64 + 0.5);
        let is_near_start = left < TIME_MARK_EDGE;
        let is_near_end = left > frame.width - TIME_MARK_EDGE;
        if is_near_start || is_near_end {
            continue;
        }
        marks.push(TimeMark {
            text: candle.label.clone(),
            left,
        });
    }
    marks
}

fn drawing_of(
    candles: &[Candle],
    window: ChartWindow,
    frame: Frame,
    averages: &[usize],
    decimals: usize,
    lines: &[PriceLine],
    held_extent: Option<Extent>,
) -> Drawing {
    let first = window.first(candles.len());
    let end = first + window.count;
    let visible = candles.get(first..end).unwrap_or(&[]);
    let extent = held_extent.unwrap_or_else(|| extent_of(visible, lines));
    let average_lines = averages
        .iter()
        .map(|period| average_spots_of(candles, first, window.count, *period, extent, frame))
        .collect();
    Drawing {
        frame,
        extent,
        first,
        count: visible.len(),
        shapes: candle_shapes_of(visible, extent, frame),
        averages: average_lines,
        price_ticks: price_ticks_of(extent, frame, decimals),
        time_marks: time_marks_of(visible, first, frame),
    }
}

fn line_ink_of(tone: LineTone) -> Hsla {
    let theme = theme();
    match tone {
        LineTone::Neutral => theme.muted_foreground,
        LineTone::Brand => theme.primary_ink,
        LineTone::Up => theme.success_foreground,
        LineTone::Down => theme.destructive_ink,
    }
}

fn line_ring_of(tone: LineTone) -> Hsla {
    let theme = theme();
    match tone {
        LineTone::Neutral => theme.foreground.opacity(0.15),
        LineTone::Brand => theme.primary.opacity(0.4),
        LineTone::Up => theme.success.opacity(0.4),
        LineTone::Down => theme.destructive.opacity(0.4),
    }
}

fn line_border_of(tone: LineTone) -> Hsla {
    let theme = theme();
    match tone {
        LineTone::Neutral => theme.foreground.opacity(0.3),
        LineTone::Brand => theme.primary,
        LineTone::Up => theme.success,
        LineTone::Down => theme.destructive,
    }
}

fn line_tag_of(tone: LineTone) -> Look {
    let theme = theme();
    let (ground, ink) = match tone {
        LineTone::Neutral => (theme.foreground, theme.background),
        LineTone::Brand => (theme.primary, theme.primary_foreground),
        LineTone::Up => {
            let tint = mix(theme.success, theme.card, 0.18);
            (tint, theme.success_foreground)
        }
        LineTone::Down => {
            let tint = mix(theme.destructive, theme.card, 0.18);
            (tint, theme.destructive_ink)
        }
    };
    Look::new().bg(ground).text_color(ink)
}

fn last_tone_of(candles: &[Candle]) -> LineTone {
    let is_rising = candles.last().is_none_or(is_up);
    if is_rising {
        return LineTone::Up;
    }
    LineTone::Down
}

fn stepped_index_of(key: &str, current: usize, length: usize) -> Option<usize> {
    let last_index = length.saturating_sub(1);
    match key {
        "ArrowRight" => {
            let next = current + 1;
            Some(next.min(last_index))
        }
        "ArrowLeft" => Some(current.saturating_sub(1)),
        "Home" => Some(0),
        "End" => Some(last_index),
        _ => None,
    }
}

fn zoom_of_key(key: &str) -> Option<f64> {
    match key {
        "+" | "=" => Some(ZOOM_IN),
        "-" | "_" => Some(ZOOM_OUT),
        _ => None,
    }
}

fn line_price_of_key(key: &str, price: f64, step: f64) -> Option<f64> {
    let page = step * LINE_STEPS_PER_PAGE;
    match key {
        "ArrowUp" | "ArrowRight" => Some(price + step),
        "ArrowDown" | "ArrowLeft" => Some(price - step),
        "PageUp" => Some(price + page),
        "PageDown" => Some(price - page),
        _ => None,
    }
}

/// A turn of the wheel away from the person zooms in.
fn wheel_factor_of(delta: f64) -> f64 {
    if delta > 0.0 {
        return WHEEL_ZOOM_IN;
    }
    WHEEL_ZOOM_OUT
}

fn stepped_price_of(price: f64, step: f64) -> f64 {
    let steps = (price / step).round();
    steps * step
}

fn spoken_of(candle: &Candle, decimals: usize) -> String {
    let label = &candle.label;
    let open = figure_of(candle.open, decimals);
    let high = figure_of(candle.high, decimals);
    let low = figure_of(candle.low, decimals);
    let close = figure_of(candle.close, decimals);
    let volume = compact_of(candle.volume);
    format!("{label}: open {open}, high {high}, low {low}, close {close}, volume {volume}")
}

fn summary_of(label: &str) -> String {
    format!(
        "{label}. Arrow keys read each candle, plus and minus zoom, drag to move through time. Filled candles close lower, hollow candles close higher."
    )
}

fn pixels(length: f64) -> Pixels {
    px(length as f32)
}

/// A box of the chart, moved to where the chart stands in the window.
fn placed(origin: Point<Pixels>, left: f64, top: f64, width: f64, height: f64) -> Bounds<Pixels> {
    let corner = origin + point(pixels(left), pixels(top));
    Bounds::new(corner, size(pixels(width), pixels(height)))
}

fn paint_volume(shape: &CandleShape, frame: Frame, origin: Point<Pixels>, window: &mut Window) {
    let theme = theme();
    let mut color = theme.destructive.opacity(0.25);
    if shape.is_up {
        color = theme.success.opacity(0.25);
    }
    let left = shape.center - shape.body_width / 2.0;
    let height = frame.height - shape.volume_top;
    let bar = placed(origin, left, shape.volume_top, shape.body_width, height);
    window.paint_quad(fill(bar, color));
}

fn paint_candle(shape: &CandleShape, origin: Point<Pixels>, window: &mut Window) {
    let theme = theme();
    let mut line = theme.destructive;
    let mut inside = theme.destructive;
    if shape.is_up {
        line = theme.success;
        inside = theme.card;
    }
    let wick_left = shape.center - 0.5;
    let above = shape.body_top - shape.high;
    let below = shape.low - shape.body_bottom;
    let upper = placed(origin, wick_left, shape.high, 1.0, above.max(0.0));
    let lower = placed(origin, wick_left, shape.body_bottom, 1.0, below.max(0.0));
    window.paint_quad(fill(upper, line));
    window.paint_quad(fill(lower, line));
    let left = shape.center - shape.body_width / 2.0 - 0.5;
    let top = shape.body_top - 0.5;
    let height = shape.body_bottom - shape.body_top + 1.0;
    let body = placed(origin, left, top, shape.body_width + 1.0, height);
    let outlined = quad(body, px(0.0), inside, px(1.0), line, BorderStyle::Solid);
    window.paint_quad(outlined);
}

fn paint_average(spots: &[Spot], color: Hsla, origin: Point<Pixels>, window: &mut Window) {
    let mut line = PathBuilder::stroke(px(1.5));
    for (index, spot) in spots.iter().enumerate() {
        let to = origin + point(pixels(spot.x), pixels(spot.y));
        let is_first = index == 0;
        if is_first {
            line.move_to(to);
        } else {
            line.line_to(to);
        }
    }
    if let Ok(path) = line.build() {
        window.paint_path(path, color);
    }
}

fn paint_drawing(drawing: &Drawing, origin: Point<Pixels>, window: &mut Window) {
    let frame = drawing.frame;
    let grid = theme().foreground.opacity(0.06);
    for tick in &drawing.price_ticks {
        let rule = placed(origin, 0.0, tick.top - 0.5, frame.width, 1.0);
        window.paint_quad(fill(rule, grid));
    }
    for shape in &drawing.shapes {
        paint_volume(shape, frame, origin, window);
    }
    for shape in &drawing.shapes {
        paint_candle(shape, origin, window);
    }
    for (place, spots) in drawing.averages.iter().enumerate() {
        paint_average(spots, average_color_of(place), origin, window);
    }
}

fn candle_layer(drawing: Drawing) -> impl IntoElement {
    let painted = canvas(
        |_, _, _| {},
        move |bounds, (), window, _| paint_drawing(&drawing, bounds.origin, window),
    );
    div()
        .absolute()
        .inset_0()
        .overflow_hidden()
        .child(painted.size_full())
}

fn dotted_rule(top: f64, color: Hsla) -> impl IntoElement {
    let painted = canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            let gaps = [px(1.0), px(2.0)];
            let mut line = PathBuilder::stroke(px(1.0)).dash_array(&gaps);
            let middle = bounds.origin.y + px(0.5);
            line.move_to(point(bounds.left(), middle));
            line.line_to(point(bounds.right(), middle));
            if let Ok(path) = line.build() {
                window.paint_path(path, color);
            }
        },
    );
    painted
        .absolute()
        .left_0()
        .right_0()
        .top(pixels(top))
        .h(px(1.0))
}

fn reading_view(name: &'static str, value: String) -> impl IntoElement {
    div()
        .flex()
        .gap(px(4.0))
        .child(div().text_color(theme().muted_foreground).child(name))
        .child(value)
}

struct LineRow {
    key: Key,
    line: PriceLine,
    extent: Extent,
    height: f64,
    decimals: usize,
    step: f64,
    on_move: Callback<LineMove>,
    on_hold: Callback<Option<LineHold>>,
}

component!(LineRow);

impl LineRow {
    fn move_to(&self, price: f64) {
        self.on_move.call(LineMove {
            id: self.line.id.clone(),
            price: stepped_price_of(price, self.step),
        });
    }

    fn receive(&self, step: PointerStep, spot: PointerSpot, grab: CopyValue<Option<LineGrab>>) {
        let y = f64::from(spot.position.y);
        match step {
            PointerStep::Press => {
                grab.set(Some(LineGrab {
                    from_y: y,
                    price: self.line.price,
                }));
                self.on_hold.call(Some(LineHold {
                    id: self.line.id.clone(),
                    extent: self.extent,
                }));
            }
            PointerStep::Drag => self.drag_to(y, grab.get()),
            PointerStep::Release => {
                grab.set(None);
                self.on_hold.call(None);
            }
            PointerStep::Hover | PointerStep::Leave => {}
        }
    }

    fn drag_to(&self, y: f64, held: Option<LineGrab>) {
        let Some(held) = held else {
            return;
        };
        let moved = y - held.from_y;
        let span = self.extent.max - self.extent.min;
        let price_per_pixel = span / self.height;
        let next = held.price - moved * price_per_pixel;
        self.move_to(self.extent.held(next));
    }

    fn press_key(&self, event: &KeyDownEvent, cx: &mut App) {
        let key = web_key(&event.keystroke);
        let next = line_price_of_key(&key, self.line.price, self.step);
        let Some(next) = next else {
            return;
        };
        cx.stop_propagation();
        self.move_to(next);
    }
}

impl RenderOnce for LineRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let area = use_pointer_area(window, cx);
        let grab = use_hook(window, cx, || CopyValue::new(None::<LineGrab>));
        let tone = self.line.tone;
        let shown_price = self.extent.held(self.line.price);
        let top = pixels(self.extent.top_of(shown_price, self.height));
        let rule = div().look(line_rule(tone, area.is_held()));
        let label = div().look(line_label(tone)).child(self.line.label.clone());
        if !self.line.is_draggable {
            return div()
                .look(line_row().top(top))
                .child(rule)
                .child(label)
                .into_any_element();
        }
        let price_text = figure_of(self.line.price, self.decimals);
        let handle = div()
            .id("line")
            .role(Role::Slider)
            .aria_label(self.line.label.clone())
            .aria_orientation(Orientation::Vertical)
            .aria_min_numeric_value(self.extent.min)
            .aria_max_numeric_value(self.extent.max)
            .aria_numeric_value(self.line.price)
            .aria_value(price_text)
            .focusable()
            .tab_index(0)
            .block_mouse_except_scroll();
        let row = Rc::new(self);
        let key_row = row.clone();
        handle
            .on_key_down(move |event, _, cx| key_row.press_key(event, cx))
            .look(line_handle().top(top))
            .child(rule)
            .child(label)
            .child(area.layer(move |step, spot| row.receive(step, spot, grab)))
            .into_any_element()
    }
}

fn axis_tag(top: f64, text: String, tone: LineTone) -> impl IntoElement {
    let middle = top - PRICE_TAG_HEIGHT / 2.0;
    let place = Look::new().top(pixels(middle));
    div()
        .look(cn([price_tag(), line_tag_of(tone), place]))
        .child(text)
}

pub struct CandleChart {
    key: Key,
    candles: Vec<Candle>,
    label: SharedString,
    height: f64,
    shows_volume: bool,
    shows_last_price: bool,
    averages: Vec<usize>,
    lines: Vec<PriceLine>,
    on_line_move: Option<EventHandler<LineMove>>,
    line_step: f64,
    decimals: usize,
    default_visible: usize,
    look: Look,
}

component!(CandleChart);
ndekoui_gpui::default_new!(CandleChart);

impl CandleChart {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            candles: Vec::new(),
            label: SharedString::default(),
            height: DEFAULT_HEIGHT,
            shows_volume: true,
            shows_last_price: true,
            averages: Vec::new(),
            lines: Vec::new(),
            on_line_move: None,
            line_step: 0.05,
            decimals: 2,
            default_visible: DEFAULT_VISIBLE,
            look: Look::new(),
        }
    }

    pub fn candles(mut self, candles: Vec<Candle>) -> Self {
        self.candles = candles;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn height(mut self, height: f64) -> Self {
        self.height = height;
        self
    }

    pub fn shows_volume(mut self, shows_volume: bool) -> Self {
        self.shows_volume = shows_volume;
        self
    }

    pub fn shows_last_price(mut self, shows_last_price: bool) -> Self {
        self.shows_last_price = shows_last_price;
        self
    }

    pub fn averages(mut self, averages: Vec<usize>) -> Self {
        self.averages = averages;
        self
    }

    pub fn lines(mut self, lines: Vec<PriceLine>) -> Self {
        self.lines = lines;
        self
    }

    pub fn on_line_move(mut self, on_line_move: impl Fn(LineMove) + 'static) -> Self {
        self.on_line_move = Some(EventHandler::new(on_line_move));
        self
    }

    pub fn line_step(mut self, line_step: f64) -> Self {
        self.line_step = line_step;
        self
    }

    pub fn decimals(mut self, decimals: usize) -> Self {
        self.decimals = decimals;
        self
    }

    pub fn default_visible(mut self, default_visible: usize) -> Self {
        self.default_visible = default_visible;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

/// What the person looks at, kept from one draw to the next.
#[derive(Clone, Copy)]
struct View {
    window: Signal<ChartWindow>,
    reading: Signal<Option<usize>>,
    pointer_top: Signal<Option<f64>>,
    is_reading_by_keys: Signal<bool>,
    pan: CopyValue<Option<Pan>>,
    wheel_rest: CopyValue<f64>,
}

impl View {
    fn stop_reading(self) {
        self.is_reading_by_keys.set(false);
        self.reading.set(None);
    }
}

#[track_caller]
fn use_view(window: &mut Window, cx: &mut App, default_visible: usize) -> View {
    let shown = ChartWindow {
        hidden_after: 0,
        count: default_visible,
    };
    View {
        window: use_signal(window, cx, || shown),
        reading: use_signal(window, cx, || None),
        pointer_top: use_signal(window, cx, || None),
        is_reading_by_keys: use_signal(window, cx, || false),
        pan: use_hook(window, cx, || CopyValue::new(None)),
        wheel_rest: use_hook(window, cx, || CopyValue::new(0.0)),
    }
}

/// The part of the chart on screen, as its handlers need it.
#[derive(Clone, Copy)]
struct Stage {
    view: View,
    window: ChartWindow,
    length: usize,
    first: usize,
    count: usize,
    width: f64,
    read_index: Option<usize>,
}

impl Stage {
    fn slot(self) -> f64 {
        self.width / self.count.max(1) as f64
    }

    fn index_at(self, x: f64) -> usize {
        let place = (x / self.slot()).floor().max(0.0) as usize;
        let last_place = self.count.saturating_sub(1);
        self.first + place.min(last_place)
    }

    fn zoom(self, factor: f64, anchor: f64) {
        let next = self.window.zoomed(self.length, factor, anchor);
        self.view.window.set(next);
    }

    fn show_latest(self) {
        self.view.window.set(ChartWindow {
            hidden_after: 0,
            count: self.window.count,
        });
    }

    fn receive(self, step: PointerStep, spot: PointerSpot) {
        match step {
            PointerStep::Press => {
                self.view.pan.set(Some(Pan {
                    from_x: spot.x(),
                    window: self.window,
                }));
                self.point_at(spot);
            }
            PointerStep::Hover => self.point_at(spot),
            PointerStep::Drag => {
                self.point_at(spot);
                self.pan_to(spot.x());
            }
            PointerStep::Release => self.view.pan.set(None),
            PointerStep::Leave => {
                self.view.reading.set(None);
                self.view.pointer_top.set(None);
            }
        }
    }

    fn point_at(self, spot: PointerSpot) {
        self.view.is_reading_by_keys.set(false);
        self.view.reading.set(Some(self.index_at(spot.x())));
        self.view.pointer_top.set(Some(spot.y()));
    }

    fn pan_to(self, x: f64) {
        let Some(held) = self.view.pan.get() else {
            return;
        };
        let moved = x - held.from_x;
        let candles_moved = (moved / self.slot()).round();
        let next = held.window.panned(self.length, candles_moved);
        self.view.window.set(next);
    }

    fn scroll(
        self,
        event: &ScrollEvent,
        left: f64,
        is_focused: bool,
        window: &Window,
        cx: &mut App,
    ) {
        let delta = event.delta.pixel_delta(window.line_height());
        let across = f64::from(delta.x);
        let down = f64::from(delta.y);
        let is_sideways = across.abs() > down.abs();
        if is_sideways {
            cx.stop_propagation();
            let rest = self.view.wheel_rest.get() + across / self.slot();
            let whole = rest.trunc();
            self.view.wheel_rest.set(rest - whole);
            let next = self.window.panned(self.length, whole);
            self.view.window.set(next);
            return;
        }
        let is_pinching = event.modifiers.control || event.modifiers.platform;
        let may_zoom = is_focused || is_pinching;
        let has_moved = down != 0.0;
        if !may_zoom || !has_moved {
            return;
        }
        cx.stop_propagation();
        let anchor = self.anchor_of(event.position, left);
        self.zoom(wheel_factor_of(down), anchor);
    }

    fn pinch(self, event: &PinchEvent, left: f64, cx: &mut App) {
        let growth = 1.0 + f64::from(event.delta);
        if growth <= 0.0 {
            return;
        }
        cx.stop_propagation();
        let anchor = self.anchor_of(event.position, left);
        self.zoom(1.0 / growth, anchor);
    }

    fn anchor_of(self, position: Point<Pixels>, left: f64) -> f64 {
        let offset = f64::from(position.x) - left;
        let share = offset / self.width;
        share.clamp(0.0, 1.0)
    }

    fn press_key(self, event: &KeyDownEvent, cx: &mut App) {
        let key = web_key(&event.keystroke);
        if key == "Escape" {
            self.view.stop_reading();
            return;
        }
        if let Some(factor) = zoom_of_key(&key) {
            cx.stop_propagation();
            self.zoom(factor, 0.5);
            return;
        }
        let hidden = self.window.hidden_after + 1;
        let visible_end = self.length.saturating_sub(hidden);
        let current = self.read_index.unwrap_or(visible_end);
        let Some(next) = stepped_index_of(&key, current, self.length) else {
            return;
        };
        cx.stop_propagation();
        self.view.pointer_top.set(None);
        self.view.is_reading_by_keys.set(true);
        self.view.reading.set(Some(next));
        self.view
            .window
            .set(self.window.revealing(self.length, next));
    }
}

#[track_caller]
fn use_plot_focus(window: &mut Window, cx: &mut App, view: View) -> FocusHandle {
    let new_focus = cx.focus_handle();
    let focus = use_hook(window, cx, || new_focus);
    let had_focus = use_hook(window, cx, || CopyValue::new(false));
    let has_focus = focus.is_focused(window);
    let has_left = had_focus.get() && !has_focus;
    had_focus.set(has_focus);
    if has_left {
        view.stop_reading();
    }
    focus
}

impl CandleChart {
    fn head_view(&self, shown_index: usize, stage: Stage) -> impl IntoElement + use<> {
        let decimals = self.decimals;
        let mut figures = div()
            .flex()
            .min_h(px(40.0))
            .min_w_0()
            .flex_wrap()
            .items_center()
            .gap_x(px(12.0))
            .gap_y(px(2.0))
            .text_xs()
            .look(Look::new().tabular());
        if let Some(candle) = self.candles.get(shown_index) {
            let change = percent_change_of(candle.open, candle.close);
            let name = div()
                .font_weight(FontWeight::MEDIUM)
                .child(candle.label.clone());
            figures = figures
                .child(name)
                .child(reading_view("O", figure_of(candle.open, decimals)))
                .child(reading_view("H", figure_of(candle.high, decimals)))
                .child(reading_view("L", figure_of(candle.low, decimals)))
                .child(reading_view("C", figure_of(candle.close, decimals)))
                .child(TrendText::new().value(change));
            if self.shows_volume {
                figures = figures.child(reading_view("Vol", compact_of(candle.volume)));
            }
        }
        for (place, period) in self.averages.iter().enumerate() {
            let average = average_at(&self.candles, shown_index, *period);
            if let Some(average) = average {
                figures = figures.child(average_view(place, *period, figure_of(average, decimals)));
            }
        }
        div()
            .flex()
            .items_start()
            .justify_between()
            .gap(px(12.0))
            .child(figures)
            .child(zoom_buttons(stage))
    }
}

fn average_view(place: usize, period: usize, text: String) -> impl IntoElement {
    let dot = div()
        .size(px(6.0))
        .rounded_full()
        .bg(average_color_of(place));
    let name = div()
        .text_color(theme().muted_foreground)
        .child(format!("MA {period}"));
    div()
        .flex()
        .items_center()
        .gap(px(4.0))
        .child(dot)
        .child(name)
        .child(text)
}

fn zoom_buttons(stage: Stage) -> impl IntoElement {
    let is_at_end = stage.window.hidden_after == 0;
    let is_closest = stage.window.count <= MIN_VISIBLE.min(stage.length);
    let is_widest = stage.window.count >= stage.length;
    let zoom_out = Button::new()
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::IconSm)
        .disabled(is_widest)
        .aria_label("Zoom out")
        .on_click(move |_| stage.zoom(ZOOM_OUT, 0.5))
        .child(ZoomOutIcon::new());
    let zoom_in = Button::new()
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::IconSm)
        .disabled(is_closest)
        .aria_label("Zoom in")
        .on_click(move |_| stage.zoom(ZOOM_IN, 0.5))
        .child(ZoomInIcon::new());
    let latest = Button::new()
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::IconSm)
        .disabled(is_at_end)
        .aria_label("Go to the latest candle")
        .on_click(move |_| stage.show_latest())
        .child(ChevronsRightIcon::new());
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(2.0))
        .child(zoom_out)
        .child(zoom_in)
        .child(latest)
}

impl RenderOnce for CandleChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let measured = use_measured_size(window, cx);
        let view = use_view(window, cx, self.default_visible);
        let line_hold = use_signal(window, cx, || None::<LineHold>);
        let area = use_pointer_area(window, cx);
        let plot_left = use_hook(window, cx, || CopyValue::new(0.0_f64));
        let focus = use_plot_focus(window, cx, view);
        let on_line_move = self.on_line_move.clone();
        let move_line = use_callback(window, cx, move |moved: LineMove| {
            if let Some(handler) = &on_line_move {
                handler.call(moved);
            }
        });
        let hold_line = use_callback(window, cx, move |hold: Option<LineHold>| {
            line_hold.set(hold);
        });

        let length = self.candles.len();
        let measured_size = measured.size();
        let width = measured_size.map_or(FALLBACK_WIDTH, |size| size.width);
        let width = width.max(1.0);
        let shown_window = view.window.get().bounded(length);
        let frame = Frame::new(width, self.height, self.shows_volume);
        let held_extent = held_extent_of(line_hold.get(), &self.lines);
        let drawing = drawing_of(
            &self.candles,
            shown_window,
            frame,
            &self.averages,
            self.decimals,
            &self.lines,
            held_extent,
        );
        let last_index = length.saturating_sub(1);
        let read_index = view.reading.get().map(|index| index.min(last_index));
        let read_candle = read_index.and_then(|index| self.candles.get(index));
        let stage = Stage {
            view,
            window: shown_window,
            length,
            first: drawing.first,
            count: drawing.count,
            width,
            read_index,
        };
        let is_spoken = view.is_reading_by_keys.get();
        let spoken = read_candle
            .filter(|_| is_spoken)
            .map(|candle| spoken_of(candle, self.decimals))
            .unwrap_or_default();
        let head = self.head_view(read_index.unwrap_or(last_index), stage);
        let guide_left = read_index.map(|index| drawing.center_of(index));
        let pointer_top = view.pointer_top.get();

        let scroll_focus = focus.clone();
        let mut plot_view = div()
            .id("plot")
            .role(Role::Group)
            .aria_label(summary_of(&self.label))
            .track_focus(&focus.tab_index(0).tab_stop(true))
            .on_scroll(move |event, window, cx| {
                let is_focused = scroll_focus.is_focused(window);
                stage.scroll(event, plot_left.get(), is_focused, window, cx);
            })
            .on_pinch(move |event, _, cx| stage.pinch(event, plot_left.get(), cx))
            .on_key_down(move |event, _, cx| stage.press_key(event, cx))
            .look(plot().h(pixels(self.height)))
            .data("panning", area.is_held())
            .child(measured.probe())
            .child(left_probe(plot_left))
            .child(candle_layer(drawing.clone()));
        if let Some(left) = guide_left {
            let line = guide().h_full().border_l_1().left(pixels(left));
            plot_view = plot_view.child(div().look(line));
        }
        if let Some(top) = pointer_top {
            let line = guide().w_full().border_t_1().top(pixels(top));
            plot_view = plot_view.child(div().look(line));
        }
        let plot_view = plot_view.child(area.layer(move |step, spot| stage.receive(step, spot)));

        let price_height = frame.price_height;
        let lines = self.lines_view(&drawing, &move_line, &hold_line);
        let prices = self.prices_view(&drawing, pointer_top.filter(|top| *top <= price_height));
        let times = times_view(&drawing, read_candle, guide_left);
        let board = div()
            .relative()
            .w_full()
            .h(pixels(self.height + TIME_AXIS_HEIGHT))
            .child(plot_view)
            .child(lines)
            .child(prices)
            .child(times);
        let root = Look::new()
            .container()
            .flex()
            .w_full()
            .min_w_0()
            .flex_col()
            .gap(px(8.0));
        div()
            .look(cn([root, self.look]))
            .child(head)
            .child(board)
            .child(LiveRegion::new().message(spoken))
    }
}

fn left_probe(plot_left: CopyValue<f64>) -> impl IntoElement {
    canvas(
        move |bounds, _, _| plot_left.set(f64::from(bounds.origin.x)),
        |_, (), _, _| {},
    )
    .absolute()
    .inset_0()
}

impl CandleChart {
    fn last_level(&self, extent: Extent) -> Option<(f64, f64)> {
        let last = self.candles.last()?;
        if !self.shows_last_price {
            return None;
        }
        Some((last.close, extent.held(last.close)))
    }

    fn lines_view(
        &self,
        drawing: &Drawing,
        on_move: &Callback<LineMove>,
        on_hold: &Callback<Option<LineHold>>,
    ) -> impl IntoElement + use<> {
        let extent = drawing.extent;
        let height = drawing.frame.price_height;
        let last = self.last_level(extent).map(|(_, level)| {
            let color = line_border_of(last_tone_of(&self.candles));
            dotted_rule(extent.top_of(level, height), color)
        });
        let rows = self.lines.iter().map(|line| LineRow {
            key: Key::here().named(line.id.clone()),
            line: line.clone(),
            extent,
            height,
            decimals: self.decimals,
            step: self.line_step,
            on_move: on_move.clone(),
            on_hold: on_hold.clone(),
        });
        div()
            .absolute()
            .top_0()
            .right(px(AXIS_WIDTH))
            .left_0()
            .h(pixels(height))
            .children(last)
            .children(rows)
    }

    fn prices_view(&self, drawing: &Drawing, pointer_top: Option<f64>) -> impl IntoElement + use<> {
        let extent = drawing.extent;
        let height = drawing.frame.price_height;
        let last = self.last_level(extent);
        let line_top = |line: &PriceLine| extent.top_of(extent.held(line.price), height);
        let mut tag_tops: Vec<f64> = self.lines.iter().map(line_top).collect();
        if let Some((_, level)) = last {
            tag_tops.push(extent.top_of(level, height));
        }
        let ticks = drawing
            .price_ticks
            .iter()
            .filter(|tick| !is_under_tag(tick.top, &tag_tops));
        let ticks = ticks.map(|tick| {
            let middle = tick.top - PRICE_TAG_HEIGHT / 2.0;
            let place = axis_label().right(px(4.0)).top(pixels(middle));
            div().look(place).child(tick.text.clone())
        });
        let last_tag = last.map(|(close, level)| {
            let text = figure_of(close, self.decimals);
            let tone = last_tone_of(&self.candles);
            axis_tag(extent.top_of(level, height), text, tone)
        });
        let line_tags = self.lines.iter().map(|line| {
            let text = figure_of(line.price, self.decimals);
            axis_tag(line_top(line), text, line.tone)
        });
        let pointer_tag = pointer_top.map(|top| {
            let price = extent.price_at(top, height);
            axis_tag(top, figure_of(price, self.decimals), LineTone::Neutral)
        });
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .right_0()
            .w(px(AXIS_WIDTH))
            .children(ticks)
            .children(last_tag)
            .children(line_tags)
            .children(pointer_tag)
    }
}

fn times_view(
    drawing: &Drawing,
    read_candle: Option<&Candle>,
    guide_left: Option<f64>,
) -> impl IntoElement + use<> {
    let marks = drawing.time_marks.iter().map(|mark| {
        let place = axis_label()
            .left(pixels(mark.left))
            .translate_x(relative(-0.5))
            .whitespace_nowrap();
        div().look(place).child(mark.text.clone())
    });
    let last_place = drawing.frame.width - TIME_MARK_EDGE;
    let guided_place = guide_left.unwrap_or(0.0);
    let tag_left = guided_place.max(TIME_MARK_EDGE).min(last_place);
    let tag = read_candle.map(|candle| {
        div()
            .look(time_tag().left(pixels(tag_left)))
            .child(candle.label.clone())
    });
    div()
        .absolute()
        .right(px(AXIS_WIDTH))
        .bottom_0()
        .left_0()
        .h(px(16.0))
        .children(marks)
        .children(tag)
}
