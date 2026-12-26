#![allow(dead_code, reason = "a screen uses only some of the parts")]

use leptos::ev::{FocusEvent, KeyboardEvent, MouseEvent, PointerEvent, WheelEvent};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::Element;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ChevronsRightIcon, ZoomInIcon, ZoomOutIcon};
use ndekoui_leptos::motion::use_measured_size;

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
    let target = event.current_target();
    let element = target.and_then(|target| target.dyn_into::<Element>().ok());
    let Some(element) = element else {
        return;
    };
    let _ = element.set_pointer_capture(event.pointer_id());
}

#[component]
fn CandleLayer(#[prop(into)] drawing: Signal<Drawing>) -> impl IntoView {
    let view_box = move || {
        let frame = drawing.with(|drawing| drawing.frame);
        format!("0 0 {} {}", frame.width, frame.height)
    };
    let grid = move || {
        drawing.with(|drawing| {
            let width = drawing.frame.width;
            let mut path = String::new();
            for tick in &drawing.price_ticks {
                let rule = format!("M0 {:.1}H{width}", tick.top);
                path.push_str(&rule);
            }
            path
        })
    };
    let averages = move || {
        let paths = drawing.with(|drawing| drawing.averages.clone());
        paths
            .into_iter()
            .enumerate()
            .map(|(index, path)| {
                let color = AVERAGE_LINES[index % AVERAGE_LINES.len()];
                view! {
                    <path
                        d=path
                        class="fill-none stroke-[1.5] [stroke-linejoin:round]"
                        style=color
                    />
                }
            })
            .collect_view()
    };
    view! {
        <svg
            aria-hidden="true"
            viewBox=view_box
            preserveAspectRatio="none"
            class="pointer-events-none absolute inset-0 size-full overflow-hidden"
        >
            <path d=grid class="stroke-foreground/[0.06] fill-none" />
            <path
                d=move || drawing.with(|drawing| drawing.paths.up_volume.clone())
                class="fill-success/25"
            />
            <path
                d=move || drawing.with(|drawing| drawing.paths.down_volume.clone())
                class="fill-destructive/25"
            />
            <path
                d=move || drawing.with(|drawing| drawing.paths.up_wicks.clone())
                class="stroke-success fill-none"
            />
            <path
                d=move || drawing.with(|drawing| drawing.paths.down_wicks.clone())
                class="stroke-destructive fill-none"
            />
            <path
                d=move || drawing.with(|drawing| drawing.paths.up_bodies.clone())
                class="fill-card stroke-success"
            />
            <path
                d=move || drawing.with(|drawing| drawing.paths.down_bodies.clone())
                class="fill-destructive stroke-destructive"
            />
            {averages}
        </svg>
    }
}

#[component]
fn Reading(name: &'static str, #[prop(into)] value: Signal<String>) -> impl IntoView {
    view! {
        <span class="inline-flex gap-1">
            <span class="text-muted-foreground">{name}</span>
            <span>{value}</span>
        </span>
    }
}

#[component]
fn LineRow(
    line: Signal<PriceLine>,
    extent: Signal<Extent>,
    height: Signal<f64>,
    decimals: usize,
    step: f64,
    on_move: Callback<LineMove>,
    on_hold: Callback<Option<LineHold>>,
) -> impl IntoView {
    let grab = StoredValue::new(None::<LineGrab>);
    let price = Signal::derive(move || line.with(|line| line.price));
    let label = Signal::derive(move || line.with(|line| line.label.clone()));
    let tone = Signal::derive(move || line.with(|line| line.tone));
    let is_draggable = line.with_untracked(|line| line.is_draggable);
    let place = move || {
        let extent = extent.get();
        let shown_price = extent.held(price.get());
        let top = extent.top_of(shown_price, height.get());
        format!("top:{top:.1}px")
    };
    let label_class = move || cn(&[LINE_LABEL, line_ink_of(tone.get()), "top-3"]);
    let rule_class = move || cn(&[LINE_RULE, line_border_of(tone.get())]);
    let move_to = move |next: f64| {
        let id = line.with_untracked(|line| line.id.clone());
        let stepped = stepped_price_of(next, step);
        on_move.run(LineMove { id, price: stepped });
    };
    let start = move |event: PointerEvent| {
        event.stop_propagation();
        capture_pointer(&event);
        let from_y = f64::from(event.client_y());
        let price = price.get_untracked();
        grab.set_value(Some(LineGrab { from_y, price }));
        let id = line.with_untracked(|line| line.id.clone());
        let extent = extent.get_untracked();
        on_hold.run(Some(LineHold { id, extent }));
    };
    let release = move |_: PointerEvent| {
        grab.set_value(None);
        on_hold.run(None);
    };
    let drag = move |event: PointerEvent| {
        let Some(held) = grab.get_value() else {
            return;
        };
        let extent = extent.get_untracked();
        let moved = f64::from(event.client_y()) - held.from_y;
        let price_per_pixel = (extent.max - extent.min) / height.get_untracked();
        let next = held.price - moved * price_per_pixel;
        move_to(extent.held(next));
    };
    let press_key = move |event: KeyboardEvent| {
        let key = event.key();
        let Some(next) = line_price_of_key(&key, price.get_untracked(), step) else {
            return;
        };
        event.prevent_default();
        move_to(next);
    };
    let value_min = move || format!("{:.2}", extent.get().min);
    let value_max = move || format!("{:.2}", extent.get().max);
    let value_now = move || format!("{:.2}", price.get());
    let value_text = move || figure_of(price.get(), decimals);
    if !is_draggable {
        return view! {
            <div class="absolute inset-x-0 -mt-3 h-6" style=place>
                <span class=rule_class></span>
                <span class=label_class>{label}</span>
            </div>
        }
        .into_any();
    }
    view! {
        <div
            role="slider"
            tabindex="0"
            aria-label=label
            aria-orientation="vertical"
            aria-valuemin=value_min
            aria-valuemax=value_max
            aria-valuenow=value_now
            aria-valuetext=value_text
            class=LINE_HANDLE
            style=place
            on:pointerdown=start
            on:pointermove=drag
            on:pointerup=release
            on:pointercancel=release
            on:keydown=press_key
        >
            <span class=rule_class></span>
            <span class=label_class>{label}</span>
        </div>
    }
    .into_any()
}

#[component]
fn AxisTag(
    #[prop(into)] top: Signal<f64>,
    #[prop(into)] text: Signal<String>,
    #[prop(into)] tone: Signal<LineTone>,
) -> impl IntoView {
    let classes = move || cn(&[PRICE_TAG, line_tag_of(tone.get())]);
    let place = move || {
        let top = top.get();
        format!("top:0;transform:translateY(calc({top:.1}px - 50%))")
    };
    view! {
        <span class=classes style=place>
            {text}
        </span>
    }
}

#[component]
pub fn CandleChart(
    #[prop(into)] candles: Signal<Vec<Candle>>,
    #[prop(into)] label: Signal<String>,
    #[prop(default = DEFAULT_HEIGHT)] height: f64,
    #[prop(into, default = Signal::stored(true))] shows_volume: Signal<bool>,
    #[prop(default = true)] shows_last_price: bool,
    #[prop(into, optional)] averages: Signal<Vec<usize>>,
    #[prop(into, optional)] lines: Signal<Vec<PriceLine>>,
    #[prop(into, optional)] on_line_move: Option<Callback<LineMove>>,
    #[prop(default = 0.05)] line_step: f64,
    #[prop(default = 2)] decimals: usize,
    #[prop(default = DEFAULT_VISIBLE)] default_visible: usize,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let measured = use_measured_size();
    let wanted_window = RwSignal::new(ChartWindow {
        hidden_after: 0,
        count: default_visible,
    });
    let reading = RwSignal::new(None::<usize>);
    let pointer_top = RwSignal::new(None::<f64>);
    let is_reading_by_keys = RwSignal::new(false);
    let pan = RwSignal::new(None::<Pan>);
    let line_hold = RwSignal::new(None::<LineHold>);
    let is_focused = StoredValue::new(false);
    let wheel_rest = StoredValue::new(0.0_f64);

    let length = Memo::new(move |_| candles.with(Vec::len));
    let width = Memo::new(move |_| {
        let size = measured.size();
        size.map_or(FALLBACK_WIDTH, |size| size.width).max(1.0)
    });
    let window = Memo::new(move |_| wanted_window.get().bounded(length.get()));
    let frame = Memo::new(move |_| Frame::new(width.get(), height, shows_volume.get()));
    let drawing = Memo::new(move |_| {
        let window = window.get();
        let frame = frame.get();
        let averages = averages.get();
        let lines = lines.get();
        let held_extent = held_extent_of(line_hold.get(), &lines);
        candles.with(|candles| {
            drawing_of(
                candles,
                window,
                frame,
                &averages,
                decimals,
                &lines,
                held_extent,
            )
        })
    });
    let extent = Memo::new(move |_| drawing.with(|drawing| drawing.extent));
    let price_height = Memo::new(move |_| frame.get().price_height);
    let last_index = move || length.get().saturating_sub(1);
    let read_index = Memo::new(move |_| {
        let last_index = last_index();
        reading.get().map(|index| index.min(last_index))
    });
    let shown_index = Memo::new(move |_| read_index.get().unwrap_or_else(last_index));
    let shown = Memo::new(move |_| {
        let index = shown_index.get();
        candles.with(|candles| candles.get(index).cloned())
    });
    let read_candle = Memo::new(move |_| {
        let index = read_index.get()?;
        candles.with(|candles| candles.get(index).cloned())
    });
    let guide_left = Memo::new(move |_| {
        let index = read_index.get()?;
        let left = drawing.with(|drawing| drawing.center_of(index));
        Some(left)
    });
    let last_close = Memo::new(move |_| {
        candles.with(|candles| candles.last().map(|candle| candle.close).unwrap_or(0.0))
    });
    let last_tone = Memo::new(move |_| candles.with(|candles| last_tone_of(candles)));
    let last_top = Signal::derive(move || {
        let extent = extent.get();
        extent.top_of(extent.held(last_close.get()), price_height.get())
    });
    let is_at_end = Signal::derive(move || window.get().hidden_after == 0);
    let is_closest = Signal::derive(move || {
        let lowest = MIN_VISIBLE.min(length.get());
        window.get().count <= lowest
    });
    let is_widest = Signal::derive(move || window.get().count >= length.get());
    let spoken = Signal::derive(move || {
        if !is_reading_by_keys.get() {
            return String::new();
        }
        let candle = read_candle.get();
        candle
            .map(|candle| spoken_of(&candle, decimals))
            .unwrap_or_default()
    });
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&[
            "@container flex w-full min-w-0 flex-col gap-2",
            &caller_classes,
        ])
    };
    let total_height = height + TIME_AXIS_HEIGHT;
    let move_line = Callback::new(move |moved: LineMove| {
        let Some(on_line_move) = on_line_move else {
            return;
        };
        on_line_move.run(moved);
    });
    let hold_line = Callback::new(move |hold: Option<LineHold>| line_hold.set(hold));

    let zoom = move |factor: f64, anchor: f64| {
        let window = window.get_untracked();
        let next = window.zoomed(length.get_untracked(), factor, anchor);
        wanted_window.set(next);
    };
    let press = move |event: PointerEvent| {
        if event.button() != 0 {
            return;
        }
        capture_pointer(&event);
        let from_x = f64::from(event.client_x());
        let window = window.get_untracked();
        pan.set(Some(Pan { from_x, window }));
    };
    let point = move |event: PointerEvent| {
        let x = f64::from(event.offset_x());
        let y = f64::from(event.offset_y());
        let index = drawing.with_untracked(|drawing| drawing.index_at(x));
        is_reading_by_keys.set(false);
        reading.set(Some(index));
        pointer_top.set(Some(y));
        let Some(held) = pan.get_untracked() else {
            return;
        };
        let moved = f64::from(event.client_x()) - held.from_x;
        let slot = drawing.with_untracked(Drawing::slot);
        let candles_moved = (moved / slot).round();
        let next = held.window.panned(length.get_untracked(), candles_moved);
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
        let delta_x = event.delta_x();
        let delta_y = event.delta_y();
        let is_sideways = delta_x.abs() > delta_y.abs();
        if is_sideways {
            event.prevent_default();
            let slot = drawing.with_untracked(Drawing::slot);
            let rest = wheel_rest.get_value() - delta_x / slot;
            let whole = rest.trunc();
            wheel_rest.set_value(rest - whole);
            let window = window.get_untracked();
            let next = window.panned(length.get_untracked(), whole);
            wanted_window.set(next);
            return;
        }
        let is_pinching = event.ctrl_key() || event.meta_key();
        let may_zoom = is_focused.get_value() || is_pinching;
        if !may_zoom {
            return;
        }
        event.prevent_default();
        let anchor = f64::from(event.offset_x()) / width.get_untracked();
        let factor = wheel_factor_of(delta_y);
        zoom(factor, anchor.clamp(0.0, 1.0));
    };
    let press_key = move |event: KeyboardEvent| {
        let key = event.key();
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
        let length = length.get_untracked();
        let window = window.get_untracked();
        let visible_end = length.saturating_sub(window.hidden_after + 1);
        let current = read_index.get_untracked().unwrap_or(visible_end);
        let Some(next) = stepped_index_of(&key, current, length) else {
            return;
        };
        event.prevent_default();
        pointer_top.set(None);
        is_reading_by_keys.set(true);
        reading.set(Some(next));
        wanted_window.set(window.revealing(length, next));
    };
    let lose_focus = move |_: FocusEvent| {
        is_focused.set_value(false);
        is_reading_by_keys.set(false);
        reading.set(None);
    };
    let zoom_out = move |_: MouseEvent| zoom(ZOOM_OUT, 0.5);
    let zoom_in = move |_: MouseEvent| zoom(ZOOM_IN, 0.5);
    let go_to_end = move |_: MouseEvent| {
        let count = window.get_untracked().count;
        wanted_window.set(ChartWindow {
            hidden_after: 0,
            count,
        });
    };
    let shown_figure = move |read: fn(&Candle) -> f64| {
        Signal::derive(move || {
            let figure = shown.with(|candle| candle.as_ref().map(read).unwrap_or(0.0));
            figure_of(figure, decimals)
        })
    };
    let shown_label = move || {
        shown.with(|candle| {
            candle
                .as_ref()
                .map(|candle| candle.label.clone())
                .unwrap_or_default()
        })
    };
    let shown_change = Signal::derive(move || {
        shown.with(|candle| {
            candle
                .as_ref()
                .map(|candle| percent_change_of(candle.open, candle.close))
                .unwrap_or(0.0)
        })
    });
    let shown_volume = Signal::derive(move || {
        let volume = shown.with(|candle| candle.as_ref().map_or(0.0, |candle| candle.volume));
        compact_of(volume)
    });
    let average_rows = move || {
        let index = shown_index.get();
        averages
            .get()
            .into_iter()
            .enumerate()
            .filter_map(|(place, period)| {
                let average = candles.with(|candles| average_at(candles, index, period))?;
                let text = figure_of(average, decimals);
                let color = AVERAGE_COLORS[place % AVERAGE_COLORS.len()];
                let row = view! {
                    <span class="inline-flex items-center gap-1">
                        <span aria-hidden="true" class="size-1.5 rounded-full" style=color></span>
                        <span class="text-muted-foreground">{format!("MA {period}")}</span>
                        <span>{text}</span>
                    </span>
                };
                Some(row)
            })
            .collect_view()
    };
    let guide = move || {
        guide_left.get().map(|left| {
            view! {
                <span
                    aria-hidden="true"
                    class="border-foreground/30 pointer-events-none absolute inset-y-0 left-0 border-l border-dashed"
                    style=format!("transform:translateX({left:.1}px)")
                ></span>
            }
        })
    };
    let level = move || {
        pointer_top.get().map(|top| {
            view! {
                <span
                    aria-hidden="true"
                    class="border-foreground/30 pointer-events-none absolute inset-x-0 top-0 border-t border-dashed"
                    style=format!("transform:translateY({top:.1}px)")
                ></span>
            }
        })
    };
    let level_tag = move || {
        let top = pointer_top.get()?;
        let height = price_height.get();
        if top > height {
            return None;
        }
        let text = figure_of(extent.get().price_at(top, height), decimals);
        Some(view! { <AxisTag top=top text=text tone=LineTone::Neutral /> })
    };
    let last_rule = shows_last_price.then(|| {
        let rule_class = move || {
            cn(&[
                "absolute inset-x-0 top-0 border-t border-dotted",
                line_border_of(last_tone.get()),
            ])
        };
        let place = move || {
            let top = last_top.get();
            format!("transform:translateY({top:.1}px)")
        };
        view! { <span aria-hidden="true" class=rule_class style=place></span> }
    });
    let last_tag = shows_last_price.then(|| {
        let text = Signal::derive(move || figure_of(last_close.get(), decimals));
        view! { <AxisTag top=last_top text=text tone=last_tone /> }
    });
    let line_ids =
        move || lines.with(|lines| lines.iter().map(|line| line.id.clone()).collect::<Vec<_>>());
    let line_of = move |id: String| {
        let first = lines.with_untracked(|lines| lines.iter().find(|line| line.id == id).cloned());
        let fallback = first.unwrap_or_else(|| PriceLine::new("", "", 0.0, LineTone::Neutral));
        let line = Memo::new(move |last: Option<&PriceLine>| {
            let found = lines.with(|lines| lines.iter().find(|line| line.id == id).cloned());
            let kept = last.cloned().unwrap_or_else(|| fallback.clone());
            found.unwrap_or(kept)
        });
        Signal::from(line)
    };
    let line_tags = move || {
        let extent = extent.get();
        let height = price_height.get();
        lines
            .get()
            .into_iter()
            .map(|line| {
                let top = extent.top_of(extent.held(line.price), height);
                let text = figure_of(line.price, decimals);
                view! { <AxisTag top=top text=text tone=line.tone /> }
            })
            .collect_view()
    };
    let price_labels = move || {
        let extent = extent.get();
        let height = price_height.get();
        let mut tag_tops: Vec<f64> = lines.with(|lines| {
            lines
                .iter()
                .map(|line| extent.top_of(extent.held(line.price), height))
                .collect()
        });
        if shows_last_price {
            tag_tops.push(last_top.get());
        }
        let mut ticks = drawing.with(|drawing| drawing.price_ticks.clone());
        ticks.retain(|tick| !is_under_tag(tick.top, &tag_tops));
        ticks
            .into_iter()
            .map(|tick| {
                let top = tick.top;
                view! {
                    <span
                        class=cn(&[AXIS_LABEL, "top-0 right-1"])
                        style=format!("transform:translateY(calc({top:.1}px - 50%))")
                    >
                        {tick.text}
                    </span>
                }
            })
            .collect_view()
    };
    let time_labels = move || {
        let marks = drawing.with(|drawing| drawing.time_marks.clone());
        marks
            .into_iter()
            .map(|mark| {
                let left = mark.left;
                view! {
                    <span
                        class=cn(&[AXIS_LABEL, "top-0 left-0 whitespace-nowrap"])
                        style=format!("transform:translateX(calc({left:.1}px - 50%))")
                    >
                        {mark.text}
                    </span>
                }
            })
            .collect_view()
    };
    let time_tag = move || {
        let candle = read_candle.get()?;
        let left = guide_left.get().unwrap_or(0.0);
        let last_place = width.get() - TIME_MARK_EDGE;
        let held = left.max(TIME_MARK_EDGE).min(last_place);
        let tag = view! {
            <span
                class="bg-foreground text-background absolute top-0 left-0 rounded-sm px-1 text-[11px] leading-4 font-medium whitespace-nowrap tabular-nums"
                style=format!("transform:translateX(calc({held:.1}px - 50%))")
            >
                {candle.label}
            </span>
        };
        Some(tag)
    };
    let panning = move || pan.get().map(|_| "true");

    view! {
        <div data-slot="candle-chart" class=classes>
            <div class="flex items-start justify-between gap-3">
                <div class="flex min-h-10 min-w-0 flex-wrap items-center gap-x-3 gap-y-0.5 text-xs tabular-nums">
                    <span class="font-medium">{shown_label}</span>
                    <Reading name="O" value=shown_figure(|candle| candle.open) />
                    <Reading name="H" value=shown_figure(|candle| candle.high) />
                    <Reading name="L" value=shown_figure(|candle| candle.low) />
                    <Reading name="C" value=shown_figure(|candle| candle.close) />
                    <TrendText value=shown_change />
                    <Show when=move || shows_volume.get()>
                        <Reading name="Vol" value=shown_volume />
                    </Show>
                    {average_rows}
                </div>
                <div class="flex shrink-0 items-center gap-0.5">
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        disabled=is_widest
                        on_click=zoom_out
                        attr:aria-label="Zoom out"
                    >
                        <ZoomOutIcon />
                    </Button>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        disabled=is_closest
                        on_click=zoom_in
                        attr:aria-label="Zoom in"
                    >
                        <ZoomInIcon />
                    </Button>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        disabled=is_at_end
                        on_click=go_to_end
                        attr:aria-label="Go to the latest candle"
                    >
                        <ChevronsRightIcon />
                    </Button>
                </div>
            </div>
            <div class="relative w-full" style=format!("height:{total_height}px")>
                <div
                    node_ref=measured.node()
                    role="group"
                    tabindex="0"
                    data-panning=panning
                    aria-label=move || summary_of(&label.get())
                    class=PLOT
                    style=format!("height:{height}px")
                    on:pointerdown=press
                    on:pointermove=point
                    on:pointerup=move |_| pan.set(None)
                    on:pointercancel=move |_| pan.set(None)
                    on:pointerleave=leave
                    on:wheel=turn_wheel
                    on:keydown=press_key
                    on:focus=move |_| is_focused.set_value(true)
                    on:blur=lose_focus
                >
                    <CandleLayer drawing=drawing />
                    {guide}
                    {level}
                </div>
                <div
                    class="pointer-events-none absolute top-0 right-14 left-0"
                    style=move || format!("height:{}px", price_height.get())
                >
                    {last_rule}
                    <For each=line_ids key=|id| id.clone() let:id>
                        <LineRow
                            line=line_of(id)
                            extent=Signal::from(extent)
                            height=Signal::from(price_height)
                            decimals=decimals
                            step=line_step
                            on_move=move_line
                            on_hold=hold_line
                        />
                    </For>
                </div>
                <div
                    aria-hidden="true"
                    class="pointer-events-none absolute inset-y-0 right-0 w-14"
                >
                    {price_labels}
                    {last_tag}
                    {line_tags}
                    {level_tag}
                </div>
                <div
                    aria-hidden="true"
                    class="pointer-events-none absolute right-14 bottom-0 left-0 h-4"
                >
                    {time_labels}
                    {time_tag}
                </div>
            </div>
            <LiveRegion message=spoken />
        </div>
    }
}
