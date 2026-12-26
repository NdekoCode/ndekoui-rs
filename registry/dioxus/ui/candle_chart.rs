#![allow(dead_code, reason = "a screen uses only some of the parts")]

use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ChevronsRightIcon, ZoomInIcon, ZoomOutIcon};
use ndekoui_dioxus::motion::use_measured_size;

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

const PLOT: &str = "focus-visible:ring-ring/25 absolute top-0 right-14 left-0 cursor-crosshair touch-pan-y rounded-md outline-none select-none focus-visible:ring-[3px] data-panning:cursor-grabbing";

const AXIS_LABEL: &str =
    "text-muted-foreground pointer-events-none absolute text-[11px] leading-4 tabular-nums";

const PRICE_TAG: &str = "pointer-events-none absolute right-0 w-[3.25rem] rounded-sm px-1 text-center text-[11px] leading-4 font-medium tabular-nums";

const LINE_LABEL: &str = "bg-card hairline-ring absolute left-1 inline-flex max-w-[60%] -translate-y-1/2 items-center gap-1 rounded-sm px-1.5 text-[11px] leading-5 font-medium tabular-nums";

const LINE_HANDLE: &str = "group/line focus-visible:ring-ring/25 pointer-events-auto absolute inset-x-0 -mt-3 h-6 cursor-ns-resize touch-none rounded-sm outline-none focus-visible:ring-[3px]";

const LINE_RULE: &str = "absolute inset-x-0 top-3 border-t border-dashed transition-[border-color] duration-150 group-active/line:border-solid";

const AVERAGE_COLORS: [&str; 3] = [
    "background-color:var(--series-1)",
    "background-color:var(--series-2)",
    "background-color:var(--series-3)",
];

const AVERAGE_LINES: [&str; 3] = [
    "stroke:var(--series-1)",
    "stroke:var(--series-2)",
    "stroke:var(--series-3)",
];

const CAPTURE: &str = r#"
const pressed = document.elementFromPoint(__X__, __Y__)?.closest("[data-grab]");
try {
  pressed?.setPointerCapture(__POINTER__);
} catch (error) {}
"#;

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

#[derive(Clone, Debug, Default, PartialEq)]
struct CandlePaths {
    up_wicks: String,
    up_bodies: String,
    down_wicks: String,
    down_bodies: String,
    up_volume: String,
    down_volume: String,
}

#[derive(Clone, Debug, PartialEq)]
struct Drawing {
    frame: Frame,
    extent: Extent,
    first: usize,
    count: usize,
    paths: CandlePaths,
    averages: Vec<String>,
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

    fn index_at(&self, x: f64) -> usize {
        let place = (x / self.slot()).floor().max(0.0) as usize;
        let last_place = self.count.saturating_sub(1);
        self.first + place.min(last_place)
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

fn candle_paths_of(candles: &[Candle], extent: Extent, frame: Frame) -> CandlePaths {
    let mut paths = CandlePaths::default();
    let count = candles.len().max(1) as f64;
    let slot = frame.width / count;
    let body_width = (slot * BODY_SHARE).clamp(1.0, MAX_BODY);
    let volume_room = frame.height - frame.price_height - VOLUME_GAP;
    let mut highest_volume = 1.0_f64;
    for candle in candles {
        highest_volume = highest_volume.max(candle.volume);
    }
    for (place, candle) in candles.iter().enumerate() {
        let center = slot * (place as f64 + 0.5);
        let left = center - body_width / 2.0;
        let right = center + body_width / 2.0;
        let high = extent.top_of(candle.high, frame.price_height);
        let low = extent.top_of(candle.low, frame.price_height);
        let open = extent.top_of(candle.open, frame.price_height);
        let close = extent.top_of(candle.close, frame.price_height);
        let body_top = open.min(close);
        let body_bottom = open.max(close).max(body_top + 1.0);
        let wick =
            format!("M{center:.1} {high:.1}V{body_top:.1}M{center:.1} {body_bottom:.1}V{low:.1}");
        let body = format!("M{left:.1} {body_top:.1}H{right:.1}V{body_bottom:.1}H{left:.1}Z");
        let volume_height = candle.volume / highest_volume * volume_room.max(0.0);
        let volume_top = frame.height - volume_height;
        let bottom = frame.height;
        let volume = format!("M{left:.1} {bottom:.1}V{volume_top:.1}H{right:.1}V{bottom:.1}Z");
        if is_up(candle) {
            paths.up_wicks.push_str(&wick);
            paths.up_bodies.push_str(&body);
            paths.up_volume.push_str(&volume);
        } else {
            paths.down_wicks.push_str(&wick);
            paths.down_bodies.push_str(&body);
            paths.down_volume.push_str(&volume);
        }
    }
    paths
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

fn average_path_of(
    candles: &[Candle],
    first: usize,
    count: usize,
    period: usize,
    extent: Extent,
    frame: Frame,
) -> String {
    let slot = frame.width / count.max(1) as f64;
    let mut path = String::new();
    for place in 0..count {
        let Some(average) = average_at(candles, first + place, period) else {
            continue;
        };
        let x = slot * (place as f64 + 0.5);
        let y = extent.top_of(average, frame.price_height);
        let mut command = 'L';
        if path.is_empty() {
            command = 'M';
        }
        let point = format!("{command}{x:.1} {y:.1}");
        path.push_str(&point);
    }
    path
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
    let average_paths = averages
        .iter()
        .map(|period| average_path_of(candles, first, window.count, *period, extent, frame))
        .collect();
    Drawing {
        frame,
        extent,
        first,
        count: visible.len(),
        paths: candle_paths_of(visible, extent, frame),
        averages: average_paths,
        price_ticks: price_ticks_of(extent, frame, decimals),
        time_marks: time_marks_of(visible, first, frame),
    }
}

fn line_ink_of(tone: LineTone) -> &'static str {
    match tone {
        LineTone::Neutral => "text-muted-foreground ring-foreground/15",
        LineTone::Brand => "text-primary-ink ring-primary/40",
        LineTone::Up => "text-success-foreground ring-success/40",
        LineTone::Down => "text-destructive-ink ring-destructive/40",
    }
}

fn line_border_of(tone: LineTone) -> &'static str {
    match tone {
        LineTone::Neutral => "border-foreground/30",
        LineTone::Brand => "border-primary",
        LineTone::Up => "border-success",
        LineTone::Down => "border-destructive",
    }
}

fn line_tag_of(tone: LineTone) -> &'static str {
    match tone {
        LineTone::Neutral => "bg-foreground text-background",
        LineTone::Brand => "bg-primary text-primary-foreground",
        LineTone::Up => {
            "bg-[color-mix(in_oklab,var(--success)_18%,var(--card))] text-success-foreground"
        }
        LineTone::Down => {
            "bg-[color-mix(in_oklab,var(--destructive)_18%,var(--card))] text-destructive-ink"
        }
    }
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

fn wheel_factor_of(delta: f64) -> f64 {
    if delta < 0.0 {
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

fn capture_pointer(event: &PointerEvent) {
    let point = event.client_coordinates();
    let x = point.x.to_string();
    let y = point.y.to_string();
    let pointer = event.pointer_id().to_string();
    let with_x = CAPTURE.replace("__X__", &x);
    let with_y = with_x.replace("__Y__", &y);
    let script = with_y.replace("__POINTER__", &pointer);
    let _ = document::eval(&script);
}

#[component]
fn CandleLayer(drawing: Drawing) -> Element {
    let frame = drawing.frame;
    let paths = drawing.paths;
    rsx! {
        svg {
            "aria-hidden": "true",
            "viewBox": "0 0 {frame.width} {frame.height}",
            "preserveAspectRatio": "none",
            class: "pointer-events-none absolute inset-0 size-full overflow-hidden",
            for (index , tick) in drawing.price_ticks.into_iter().enumerate() {
                path {
                    key: "{index}",
                    "d": "M0 {tick.top:.1}H{frame.width}",
                    class: "stroke-foreground/[0.06] fill-none",
                }
            }
            path { "d": "{paths.up_volume}", class: "fill-success/25" }
            path { "d": "{paths.down_volume}", class: "fill-destructive/25" }
            path { "d": "{paths.up_wicks}", class: "stroke-success fill-none" }
            path { "d": "{paths.down_wicks}", class: "stroke-destructive fill-none" }
            path { "d": "{paths.up_bodies}", class: "fill-card stroke-success" }
            path { "d": "{paths.down_bodies}", class: "fill-destructive stroke-destructive" }
            for (index , average) in drawing.averages.into_iter().enumerate() {
                path {
                    key: "{index}",
                    "d": "{average}",
                    class: "fill-none stroke-[1.5] [stroke-linejoin:round]",
                    style: AVERAGE_LINES[index % AVERAGE_LINES.len()],
                }
            }
        }
    }
}

#[component]
fn Reading(name: &'static str, value: String) -> Element {
    rsx! {
        span { class: "inline-flex gap-1",
            span { class: "text-muted-foreground", "{name}" }
            span { "{value}" }
        }
    }
}

#[component]
fn LineRow(
    line: PriceLine,
    extent: Extent,
    height: f64,
    decimals: usize,
    step: f64,
    on_move: Callback<LineMove>,
    on_hold: Callback<Option<LineHold>>,
) -> Element {
    let mut grab = use_signal(|| None::<LineGrab>);
    let shown_price = extent.held(line.price);
    let top = extent.top_of(shown_price, height);
    let price_text = figure_of(line.price, decimals);
    let label_class = cn(&[LINE_LABEL, line_ink_of(line.tone)]);
    let rule_class = cn(&[LINE_RULE, line_border_of(line.tone)]);
    let place = format!("top:{top:.1}px");
    let price = line.price;
    let id = line.id.clone();
    let dragged_id = line.id.clone();
    let held_id = line.id.clone();
    let start = move |event: PointerEvent| {
        event.stop_propagation();
        capture_pointer(&event);
        let from_y = event.client_coordinates().y;
        grab.set(Some(LineGrab { from_y, price }));
        let id = held_id.clone();
        on_hold.call(Some(LineHold { id, extent }));
    };
    let mut release = move || {
        grab.set(None);
        on_hold.call(None);
    };
    let drag = move |event: PointerEvent| {
        let held = *grab.peek();
        let Some(held) = held else {
            return;
        };
        let moved = event.client_coordinates().y - held.from_y;
        let price_per_pixel = (extent.max - extent.min) / height;
        let next = held.price - moved * price_per_pixel;
        let id = dragged_id.clone();
        let price = stepped_price_of(extent.held(next), step);
        on_move.call(LineMove { id, price });
    };
    let press_key = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        let Some(next) = line_price_of_key(&key, price, step) else {
            return;
        };
        event.prevent_default();
        let id = id.clone();
        let price = stepped_price_of(next, step);
        on_move.call(LineMove { id, price });
    };
    if !line.is_draggable {
        return rsx! {
            div { class: "absolute inset-x-0 -mt-3 h-6", style: "{place}",
                span { class: "{rule_class}" }
                span { class: cn(&[&label_class, "top-3"]), "{line.label}" }
            }
        };
    }
    rsx! {
        div {
            role: "slider",
            tabindex: "0",
            "data-grab": "line",
            "aria-label": "{line.label}",
            "aria-orientation": "vertical",
            "aria-valuemin": "{extent.min:.2}",
            "aria-valuemax": "{extent.max:.2}",
            "aria-valuenow": "{price:.2}",
            "aria-valuetext": "{price_text}",
            class: LINE_HANDLE,
            style: "{place}",
            onpointerdown: start,
            onpointermove: drag,
            onpointerup: move |_| release(),
            onpointercancel: move |_| release(),
            onkeydown: press_key,
            span { class: "{rule_class}" }
            span { class: cn(&[&label_class, "top-3"]), "{line.label}" }
        }
    }
}

#[component]
fn AxisTag(top: f64, text: String, tone: LineTone) -> Element {
    let classes = cn(&[PRICE_TAG, line_tag_of(tone)]);
    rsx! {
        span {
            class: "{classes}",
            style: "top:0;transform:translateY(calc({top:.1}px - 50%))",
            "{text}"
        }
    }
}

#[component]
pub fn CandleChart(
    candles: Vec<Candle>,
    #[props(into)] label: String,
    #[props(default = DEFAULT_HEIGHT)] height: f64,
    #[props(default = true)] shows_volume: bool,
    #[props(default = true)] shows_last_price: bool,
    #[props(default)] averages: Vec<usize>,
    #[props(default)] lines: Vec<PriceLine>,
    on_line_move: Option<EventHandler<LineMove>>,
    #[props(default = 0.05)] line_step: f64,
    #[props(default = 2)] decimals: usize,
    #[props(default = DEFAULT_VISIBLE)] default_visible: usize,
    #[props(into)] class: Option<String>,
) -> Element {
    let measured = use_measured_size();
    let mut wanted_window = use_signal(|| ChartWindow {
        hidden_after: 0,
        count: default_visible,
    });
    let mut reading = use_signal(|| None::<usize>);
    let mut pointer_top = use_signal(|| None::<f64>);
    let mut is_reading_by_keys = use_signal(|| false);
    let mut pan = use_signal(|| None::<Pan>);
    let mut line_hold = use_signal(|| None::<LineHold>);
    let mut is_focused = use_signal(|| false);
    let mut wheel_rest = use_signal(|| 0.0_f64);

    let length = candles.len();
    let size = measured.size();
    let width = size.map_or(FALLBACK_WIDTH, |size| size.width).max(1.0);
    let window = wanted_window().bounded(length);
    let frame = Frame::new(width, height, shows_volume);
    let held_extent = held_extent_of(line_hold(), &lines);
    let drawing = drawing_of(
        &candles,
        window,
        frame,
        &averages,
        decimals,
        &lines,
        held_extent,
    );
    let extent = drawing.extent;
    let slot = drawing.slot();
    let last_index = length.saturating_sub(1);
    let read_index = reading().map(|index| index.min(last_index));
    let shown_index = read_index.unwrap_or(last_index);
    let shown = candles.get(shown_index).cloned();
    let read_candle = read_index.and_then(|index| candles.get(index).cloned());
    let guide_left = read_index.map(|index| drawing.center_of(index));
    let last_close = candles.last().map(|candle| candle.close);
    let last_tone = last_tone_of(&candles);
    let last_level = extent.held(last_close.unwrap_or(0.0));
    let last_top = extent.top_of(last_level, frame.price_height);
    let guided_place = guide_left.unwrap_or(0.0);
    let last_place = width - TIME_MARK_EDGE;
    let time_tag_left = guided_place.max(TIME_MARK_EDGE).min(last_place);
    let price_top = pointer_top().filter(|top| *top <= frame.price_height);
    let mut tag_tops: Vec<f64> = lines
        .iter()
        .map(|line| extent.top_of(extent.held(line.price), frame.price_height))
        .collect();
    if shows_last_price {
        tag_tops.push(last_top);
    }
    let mut price_ticks = drawing.price_ticks.clone();
    price_ticks.retain(|tick| !is_under_tag(tick.top, &tag_tops));
    let is_at_end = window.hidden_after == 0;
    let is_closest = window.count <= MIN_VISIBLE.min(length);
    let is_widest = window.count >= length;
    let spoken = read_candle
        .as_ref()
        .filter(|_| is_reading_by_keys())
        .map(|candle| spoken_of(candle, decimals))
        .unwrap_or_default();
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[
        "@container flex w-full min-w-0 flex-col gap-2",
        &caller_classes,
    ]);
    let total_height = height + TIME_AXIS_HEIGHT;
    let pointed = drawing.clone();
    let move_line = use_callback(move |moved: LineMove| {
        let Some(on_line_move) = on_line_move else {
            return;
        };
        on_line_move.call(moved);
    });
    let hold_line = use_callback(move |hold: Option<LineHold>| line_hold.set(hold));

    let mut zoom = move |factor: f64, anchor: f64| {
        let next = window.zoomed(length, factor, anchor);
        wanted_window.set(next);
    };
    let press = move |event: PointerEvent| {
        let button = event.trigger_button();
        let is_primary = button == Some(MouseButton::Primary);
        if !is_primary {
            return;
        }
        capture_pointer(&event);
        let from_x = event.client_coordinates().x;
        pan.set(Some(Pan { from_x, window }));
    };
    let point = move |event: PointerEvent| {
        let place = event.element_coordinates();
        is_reading_by_keys.set(false);
        reading.set(Some(pointed.index_at(place.x)));
        pointer_top.set(Some(place.y));
        let held = *pan.peek();
        let Some(held) = held else {
            return;
        };
        let moved = event.client_coordinates().x - held.from_x;
        let candles_moved = (moved / slot).round();
        let next = held.window.panned(length, candles_moved);
        wanted_window.set(next);
    };
    let leave = move |event: PointerEvent| {
        let is_mouse = event.pointer_type() == "mouse";
        if !is_mouse {
            return;
        }
        reading.set(None);
        pointer_top.set(None);
    };
    let turn_wheel = move |event: WheelEvent| {
        let delta = event.delta().strip_units();
        let is_sideways = delta.x.abs() > delta.y.abs();
        if is_sideways {
            event.prevent_default();
            let rest = *wheel_rest.peek() - delta.x / slot;
            let whole = rest.trunc();
            wheel_rest.set(rest - whole);
            let next = window.panned(length, whole);
            wanted_window.set(next);
            return;
        }
        let modifiers = event.modifiers();
        let is_pinching = modifiers.ctrl() || modifiers.meta();
        let may_zoom = is_focused() || is_pinching;
        if !may_zoom {
            return;
        }
        event.prevent_default();
        let anchor = event.element_coordinates().x / width;
        let factor = wheel_factor_of(delta.y);
        zoom(factor, anchor.clamp(0.0, 1.0));
    };
    let press_key = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        if key == "Escape" {
            reading.set(None);
            is_reading_by_keys.set(false);
            return;
        }
        if let Some(factor) = zoom_of_key(&key) {
            event.prevent_default();
            zoom(factor, 0.5);
            return;
        }
        let visible_end = length.saturating_sub(window.hidden_after + 1);
        let current = read_index.unwrap_or(visible_end);
        let Some(next) = stepped_index_of(&key, current, length) else {
            return;
        };
        event.prevent_default();
        pointer_top.set(None);
        is_reading_by_keys.set(true);
        reading.set(Some(next));
        wanted_window.set(window.revealing(length, next));
    };
    let average_rows: Vec<(usize, usize, String)> = averages
        .iter()
        .enumerate()
        .filter_map(|(place, period)| {
            let average = average_at(&candles, shown_index, *period)?;
            Some((place, *period, figure_of(average, decimals)))
        })
        .collect();

    rsx! {
        div { "data-slot": "candle-chart", class: "{classes}",
            div { class: "flex items-start justify-between gap-3",
                div { class: "flex min-h-10 min-w-0 flex-wrap items-center gap-x-3 gap-y-0.5 text-xs tabular-nums",
                    if let Some(candle) = shown {
                        span { class: "font-medium", "{candle.label}" }
                        Reading { name: "O", value: figure_of(candle.open, decimals) }
                        Reading { name: "H", value: figure_of(candle.high, decimals) }
                        Reading { name: "L", value: figure_of(candle.low, decimals) }
                        Reading { name: "C", value: figure_of(candle.close, decimals) }
                        TrendText { value: percent_change_of(candle.open, candle.close) }
                        if shows_volume {
                            Reading { name: "Vol", value: compact_of(candle.volume) }
                        }
                    }
                    for (place , period , text) in average_rows {
                        span { key: "{period}", class: "inline-flex items-center gap-1",
                            span {
                                "aria-hidden": "true",
                                class: "size-1.5 rounded-full",
                                style: AVERAGE_COLORS[place % AVERAGE_COLORS.len()],
                            }
                            span { class: "text-muted-foreground", "MA {period}" }
                            span { "{text}" }
                        }
                    }
                }
                div { class: "flex shrink-0 items-center gap-0.5",
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        disabled: is_widest,
                        aria_label: "Zoom out",
                        onclick: move |_| zoom(ZOOM_OUT, 0.5),
                        ZoomOutIcon {}
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        disabled: is_closest,
                        aria_label: "Zoom in",
                        onclick: move |_| zoom(ZOOM_IN, 0.5),
                        ZoomInIcon {}
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        disabled: is_at_end,
                        aria_label: "Go to the latest candle",
                        onclick: move |_| {
                            wanted_window.set(ChartWindow { hidden_after: 0, count: window.count });
                        },
                        ChevronsRightIcon {}
                    }
                }
            }
            div { class: "relative w-full", style: "height:{total_height}px",
                div {
                    role: "group",
                    tabindex: "0",
                    "data-grab": "plot",
                    "data-panning": pan().map(|_| "true"),
                    "aria-label": summary_of(&label),
                    class: PLOT,
                    style: "height:{height}px",
                    onresize: move |event| measured.measure(event),
                    onpointerdown: press,
                    onpointermove: point,
                    onpointerup: move |_| pan.set(None),
                    onpointercancel: move |_| pan.set(None),
                    onpointerleave: leave,
                    onwheel: turn_wheel,
                    onkeydown: press_key,
                    onfocus: move |_| is_focused.set(true),
                    onblur: move |_| {
                        is_focused.set(false);
                        is_reading_by_keys.set(false);
                        reading.set(None);
                    },
                    CandleLayer { drawing: drawing.clone() }
                    if let Some(left) = guide_left {
                        span {
                            "aria-hidden": "true",
                            class: "border-foreground/30 pointer-events-none absolute inset-y-0 left-0 border-l border-dashed",
                            style: "transform:translateX({left:.1}px)",
                        }
                    }
                    if let Some(top) = pointer_top() {
                        span {
                            "aria-hidden": "true",
                            class: "border-foreground/30 pointer-events-none absolute inset-x-0 top-0 border-t border-dashed",
                            style: "transform:translateY({top:.1}px)",
                        }
                    }
                }
                div {
                    class: "pointer-events-none absolute top-0 right-14 left-0",
                    style: "height:{frame.price_height}px",
                    if shows_last_price {
                        if last_close.is_some() {
                            span {
                                "aria-hidden": "true",
                                class: cn(&["absolute inset-x-0 top-0 border-t border-dotted", line_border_of(last_tone)]),
                                style: "transform:translateY({last_top:.1}px)",
                            }
                        }
                    }
                    for line in lines.clone() {
                        LineRow {
                            key: "{line.id}",
                            line,
                            extent,
                            height: frame.price_height,
                            decimals,
                            step: line_step,
                            on_move: move_line,
                            on_hold: hold_line,
                        }
                    }
                }
                div { "aria-hidden": "true", class: "pointer-events-none absolute inset-y-0 right-0 w-14",
                    for (index , tick) in price_ticks.into_iter().enumerate() {
                        span {
                            key: "{index}",
                            class: cn(&[AXIS_LABEL, "top-0 right-1"]),
                            style: "transform:translateY(calc({tick.top:.1}px - 50%))",
                            "{tick.text}"
                        }
                    }
                    if let Some(close) = last_close {
                        if shows_last_price {
                            AxisTag {
                                top: last_top,
                                text: figure_of(close, decimals),
                                tone: last_tone,
                            }
                        }
                    }
                    for line in lines {
                        AxisTag {
                            key: "{line.id}",
                            top: extent.top_of(extent.held(line.price), frame.price_height),
                            text: figure_of(line.price, decimals),
                            tone: line.tone,
                        }
                    }
                    if let Some(top) = price_top {
                        AxisTag {
                            top,
                            text: figure_of(extent.price_at(top, frame.price_height), decimals),
                            tone: LineTone::Neutral,
                        }
                    }
                }
                div { "aria-hidden": "true", class: "pointer-events-none absolute right-14 bottom-0 left-0 h-4",
                    for (index , mark) in drawing.time_marks.clone().into_iter().enumerate() {
                        span {
                            key: "{index}",
                            class: cn(&[AXIS_LABEL, "top-0 left-0 whitespace-nowrap"]),
                            style: "transform:translateX(calc({mark.left:.1}px - 50%))",
                            "{mark.text}"
                        }
                    }
                    if let Some(candle) = read_candle {
                        span {
                            class: "bg-foreground text-background absolute top-0 left-0 rounded-sm px-1 text-[11px] leading-4 font-medium whitespace-nowrap tabular-nums",
                            style: "transform:translateX(calc({time_tag_left:.1}px - 50%))",
                            "{candle.label}"
                        }
                    }
                }
            }
            LiveRegion { message: spoken }
        }
    }
}
