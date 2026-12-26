#![allow(dead_code, reason = "a screen uses only some of the parts")]

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ArrowDownRightIcon, ArrowUpRightIcon, MinusIcon};

const VIEW_WIDTH: f64 = 100.0;

const DEFAULT_HEIGHT: f64 = 28.0;

const INSET: f64 = 3.0;

const LINE: &str = "fill-none stroke-[1.5] [stroke-linecap:round] [stroke-linejoin:round] transition-[stroke] duration-200";

const AREA: &str = "stroke-none transition-[fill] duration-200";

const TREND: &str = "inline-flex items-center gap-0.5 whitespace-nowrap tabular-nums transition-colors duration-150 [&_svg]:size-3 [&_svg]:shrink-0";

const TREND_CHIP: &str = "rounded-sm px-1.5 py-0.5 text-xs font-medium";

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

pub fn trend_ink_of(trend: Trend) -> &'static str {
    match trend {
        Trend::Up => "text-success-foreground",
        Trend::Down => "text-destructive-ink",
        Trend::Flat => "text-muted-foreground",
    }
}

fn trend_chip_of(trend: Trend) -> &'static str {
    match trend {
        Trend::Up => "bg-success/10",
        Trend::Down => "bg-destructive/10",
        Trend::Flat => "bg-foreground/5",
    }
}

fn trend_class_of(trend: Trend, is_chip: bool, caller_classes: &str) -> String {
    let ink = trend_ink_of(trend);
    if !is_chip {
        return cn(&[TREND, ink, caller_classes]);
    }
    let tint = trend_chip_of(trend);
    cn(&[TREND, TREND_CHIP, ink, tint, caller_classes])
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

fn stroke_of(tone: SparklineTone) -> &'static str {
    match tone {
        SparklineTone::Up => "stroke-success",
        SparklineTone::Down => "stroke-destructive",
        SparklineTone::Brand => "stroke-primary",
        SparklineTone::Auto | SparklineTone::Neutral => "stroke-foreground/40",
    }
}

fn fill_of(tone: SparklineTone) -> &'static str {
    match tone {
        SparklineTone::Up => "fill-success/10",
        SparklineTone::Down => "fill-destructive/10",
        SparklineTone::Brand => "fill-primary/10",
        SparklineTone::Auto | SparklineTone::Neutral => "fill-foreground/5",
    }
}

fn line_path_of(values: &[f64], height: f64) -> String {
    let mut lowest = f64::INFINITY;
    let mut highest = f64::NEG_INFINITY;
    for value in values {
        lowest = lowest.min(*value);
        highest = highest.max(*value);
    }
    let span = highest - lowest;
    let last_index = values.len().saturating_sub(1).max(1);
    let step = VIEW_WIDTH / last_index as f64;
    let drawn_height = height - INSET * 2.0;
    let mut path = String::new();
    for (index, value) in values.iter().enumerate() {
        let x = step * index as f64;
        let mut share = 0.5;
        if span > 0.0 {
            share = (highest - value) / span;
        }
        let y = INSET + share * drawn_height;
        let mut command = 'L';
        if index == 0 {
            command = 'M';
        }
        let point = format!("{command}{x:.2} {y:.2}");
        path.push_str(&point);
    }
    path
}

fn area_path_of(line: &str, height: f64) -> String {
    if line.is_empty() {
        return String::new();
    }
    format!("{line}V{height}H0Z")
}

#[component]
pub fn Sparkline(
    #[prop(into)] values: Signal<Vec<f64>>,
    #[prop(into)] label: Signal<String>,
    #[prop(into, optional)] tone: Signal<SparklineTone>,
    #[prop(optional)] is_area: bool,
    #[prop(default = DEFAULT_HEIGHT)] height: f64,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&["relative block w-full", &caller_classes])
    };
    let shown_tone = Memo::new(move |_| {
        let wanted = tone.get();
        values.with(|values| shown_tone_of(wanted, values))
    });
    let line = Memo::new(move |_| values.with(|values| line_path_of(values, height)));
    let area_d = move || line.with(|line| area_path_of(line, height));
    let area_class = move || cn(&[AREA, fill_of(shown_tone.get())]);
    let line_class = move || cn(&[LINE, stroke_of(shown_tone.get())]);
    let area = is_area.then(|| view! { <path d=area_d class=area_class /> });
    view! {
        <span role="img" aria-label=label class=classes style=format!("height:{height}px")>
            <svg
                aria-hidden="true"
                viewBox=format!("0 0 {VIEW_WIDTH} {height}")
                preserveAspectRatio="none"
                class="absolute inset-0 size-full overflow-visible"
            >
                {area}
                <path d=move || line.get() vector-effect="non-scaling-stroke" class=line_class />
            </svg>
        </span>
    }
}

fn trend_icon_of(trend: Trend) -> AnyView {
    match trend {
        Trend::Up => view! { <ArrowUpRightIcon /> }.into_any(),
        Trend::Down => view! { <ArrowDownRightIcon /> }.into_any(),
        Trend::Flat => view! { <MinusIcon /> }.into_any(),
    }
}

#[component]
pub fn TrendText(
    #[prop(into)] value: Signal<f64>,
    #[prop(into, optional)] text: MaybeProp<String>,
    #[prop(optional)] is_chip: bool,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let trend = Memo::new(move |_| trend_of(value.get()));
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        trend_class_of(trend.get(), is_chip, &caller_classes)
    };
    let shown = move || {
        let caller_text = text.get();
        caller_text.unwrap_or_else(|| signed_percent_of(value.get()))
    };
    view! {
        <span class=classes>
            {move || trend_icon_of(trend.get())}
            {shown}
        </span>
    }
}
