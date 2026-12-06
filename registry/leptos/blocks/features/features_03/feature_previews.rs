use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_leptos::progress::number_text;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chip::Chip;
use crate::components::ui::kbd::Kbd;
use crate::components::ui::switch::Switch;

use super::data::{
    DayHours, FeatureId, HOURS_BY_DAY, MINI_LANES, MiniCard, MiniLane, RULE, TIMELINE_BARS,
    TimelineBar, WEEK_DAYS,
};

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.05] rounded-lg shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const LANE_CARD: &str =
    "bg-card dark:bg-foreground/[0.05] rounded-lg shadow-[0_1px_2px_rgb(0_0_0/0.06)]";

struct Chart {
    width: i32,
    height: i32,
    left: i32,
    right: i32,
    top: i32,
    bottom: i32,
    max_hours: i32,
    grid_step: i32,
    bar_ratio: f64,
}

const CHART: Chart = Chart {
    width: 320,
    height: 176,
    left: 30,
    right: 6,
    top: 10,
    bottom: 26,
    max_hours: 8,
    grid_step: 2,
    bar_ratio: 0.48,
};

fn grid_column_of(bar: &'static TimelineBar) -> String {
    format!("{} / span {}", bar.start_day, bar.day_count)
}

fn runs_label_of(count: i32) -> String {
    if count == 1 {
        return "Ran once this week".to_string();
    }
    format!("Ran {count} times this week")
}

fn plot_width_of() -> i32 {
    let horizontal_padding = CHART.left + CHART.right;
    CHART.width - horizontal_padding
}

fn plot_height_of() -> i32 {
    let vertical_padding = CHART.top + CHART.bottom;
    CHART.height - vertical_padding
}

fn y_of(hours: f64) -> f64 {
    let ratio = hours / f64::from(CHART.max_hours);
    let remaining = f64::from(1) - ratio;
    let plot_height = plot_height_of();
    let offset = f64::from(plot_height) * remaining;
    f64::from(CHART.top) + offset
}

fn grid_hours_of() -> Vec<i32> {
    let mut lines: Vec<i32> = Vec::new();
    let mut hours = 0;
    while hours <= CHART.max_hours {
        lines.push(hours);
        hours += CHART.grid_step;
    }
    lines
}

fn slot_width_of() -> f64 {
    f64::from(plot_width_of()) / f64::from(HOURS_BY_DAY.len() as i32)
}

fn bar_geometry_of(entry: &'static DayHours, index: i32) -> BarGeometry {
    let slot_width = slot_width_of();
    let width = slot_width * CHART.bar_ratio;
    let slot_offset = slot_width * f64::from(index);
    let slot_start = f64::from(CHART.left) + slot_offset;
    let free_space = slot_width - width;
    let inset = free_space / 2.0;
    let x = slot_start + inset;
    let y = y_of(entry.hours);
    let baseline = y_of(f64::from(0));
    let height = baseline - y;
    let half_slot = slot_width / 2.0;
    let center = slot_start + half_slot;
    BarGeometry {
        x,
        y,
        width,
        height,
        center,
    }
}

#[derive(Clone, Copy)]
struct BarGeometry {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    center: f64,
}

fn hours_label_of(hours: f64) -> String {
    let figure = hours_format(hours);
    format!("{figure} h")
}

fn total_hours_of(entries: &'static [DayHours]) -> f64 {
    let mut total = 0.0;
    for entry in entries.iter() {
        total += entry.hours;
    }
    total
}

fn preview_by_id_entry_of(preview_by_id_entry: FeatureId) -> AnyView {
    match preview_by_id_entry {
        FeatureId::Boards => view! { <BoardsPreview /> }.into_any(),
        FeatureId::Timeline => view! { <TimelinePreview /> }.into_any(),
        FeatureId::Automations => view! { <AutomationsPreview /> }.into_any(),
        FeatureId::Reports => view! { <ReportsPreview /> }.into_any(),
    }
}

fn card_of(card: &'static MiniCard) -> impl IntoView + use<> {
    let class = cn(&[LANE_CARD, "flex flex-col gap-2 p-2"]);
    let text = card.label;
    view! {
        <div class=class>
            <p class="line-clamp-2 text-xs leading-snug font-medium">{card.title}</p>
            <Badge variant=BadgeVariant::Secondary class="text-muted-foreground">{text}</Badge>
        </div>
    }
}

fn lane_of(lane: &'static MiniLane) -> impl IntoView + use<> {
    let cards = lane.cards.iter().map(card_of);
    let cards = cards.collect_view();
    let text = lane.cards.len();
    view! {
        <div class="bg-foreground/[0.03] flex min-w-0 flex-col gap-2 rounded-lg p-1.5 sm:p-2">
            <div class="flex items-center justify-between gap-1 px-1 pt-0.5">
                <span class="truncate text-xs font-medium">{lane.title}</span>
                <Kbd>{text}</Kbd>
            </div>
            {cards}
        </div>
    }
}

fn day_of(day: &'static str) -> impl IntoView + use<> {
    view! { <span class="text-muted-foreground px-1 text-xs font-medium">{day}</span> }
}

fn bar_of(bar: &'static TimelineBar) -> impl IntoView + use<> {
    let bar_style = format!("grid-column:{};--chip:var(--primary)", grid_column_of(bar));
    view! {
        <div
            style=bar_style
            class="chip-3d flex h-8 min-w-0 items-center rounded-md px-2.5 text-xs font-medium"
        >
            <span class="truncate">{bar.title}</span>
        </div>
    }
}

fn hours_format(value: f64) -> String {
    let options = NumberFormatOptions {
        maximum_fraction_digits: Some(1),
        ..NumberFormatOptions::new()
    };
    let format = NumberFormat::new(NumberLocale::En, &options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

fn hours_of(hours: i32, chart_right: i32, tick_x: i32) -> impl IntoView + use<> {
    let y = y_of(f64::from(hours));
    let x1 = CHART.left;
    let y1 = number_text(y);
    let y2 = number_text(y);
    let y_2 = number_text(y);
    view! {
        <g>
            <line
                x1=x1
                x2=chart_right
                y1=y1
                y2=y2
                class="stroke-border"
                stroke-width=1
                vector-effect="non-scaling-stroke"
            />
            <text
                x=tick_x
                y=y_2
                text-anchor="end"
                dominant-baseline="middle"
                class="fill-muted-foreground text-[10px] tabular-nums"
            >
                {hours}
                "h"
            </text>
        </g>
    }
}

fn entry_of((index, entry): (i32, &'static DayHours), label_y: i32) -> impl IntoView + use<> {
    let bar = bar_geometry_of(entry, index);
    let x = number_text(bar.x);
    let y = number_text(bar.y);
    let width = number_text(bar.width);
    let height = number_text(bar.height);
    let x_2 = number_text(bar.center);
    view! {
        <g>
            <rect x=x y=y width=width height=height rx=5 class="fill-primary" />
            <text x=x_2 y=label_y text-anchor="middle" class="fill-muted-foreground text-[10px]">
                {entry.day}
            </text>
        </g>
    }
}

fn hours_by_day_entry_of(entry: &'static DayHours) -> impl IntoView + use<> {
    let text = hours_label_of(entry.hours);
    view! {
        <tr>
            <th scope="row">{entry.day}</th>
            <td>{text}</td>
        </tr>
    }
}

#[component]
fn BoardsPreview() -> impl IntoView {
    let mini_lanes = MINI_LANES.iter().map(lane_of);
    let mini_lanes = mini_lanes.collect_view();
    view! { <div class="grid grid-cols-3 gap-2 sm:gap-3">{mini_lanes}</div> }
}

#[component]
fn TimelinePreview() -> impl IntoView {
    let week_days = WEEK_DAYS.iter().copied().map(day_of);
    let week_days = week_days.collect_view();
    let timeline_bars = TIMELINE_BARS.iter().map(bar_of);
    let timeline_bars = timeline_bars.collect_view();
    view! {
        <div class="flex flex-col gap-2">
            <div class="grid grid-cols-5 gap-1.5">{week_days}</div>
            <div class="bg-foreground/[0.03] grid grid-cols-5 gap-x-1.5 gap-y-2 rounded-lg p-1.5">
                {timeline_bars}
            </div>
        </div>
    }
}

#[component]
fn AutomationsPreview() -> impl IntoView {
    let class = cn(&[CARD, "flex flex-col gap-4 rounded-xl p-4"]);
    let aria_label = format!("Turn {} on or off", RULE.name);
    let text = runs_label_of(RULE.runs_this_week);
    view! {
        <div class=class>
            <div class="flex items-center justify-between gap-3">
                <p class="text-sm font-medium">{RULE.name}</p>
                <Switch default_checked=true attr:aria-label=aria_label />
            </div>
            <dl class="flex flex-col gap-2.5 text-[13px]">
                <div class="flex flex-wrap items-center gap-2">
                    <dt class="text-muted-foreground w-12">"When"</dt>
                    <dd class="flex flex-wrap items-center gap-1.5">
                        <Badge variant=BadgeVariant::Secondary class="text-muted-foreground">
                            {RULE.trigger_field}
                        </Badge>
                        "is"
                        <Chip color="var(--success)">{RULE.trigger_value}</Chip>
                    </dd>
                </div>
                <div class="flex flex-wrap items-center gap-2">
                    <dt class="text-muted-foreground w-12">"Then"</dt>
                    <dd class="flex flex-wrap items-center gap-1.5">
                        {RULE.action}
                        <Badge variant=BadgeVariant::Secondary class="text-muted-foreground">
                            {RULE.channel}
                        </Badge>
                    </dd>
                </div>
            </dl>
            <p class="text-muted-foreground text-xs tabular-nums">{text}</p>
        </div>
    }
}

#[component]
fn ReportsPreview() -> impl IntoView {
    let grid_hours = grid_hours_of();
    let chart_right = CHART.width - CHART.right;
    let label_y = CHART.height - 8;
    let tick_x = CHART.left - 6;
    let view_box = format!("0 0 {} {}", CHART.width, CHART.height);
    let total_hours = total_hours_of(HOURS_BY_DAY);
    let grid_hours_2 = grid_hours
        .iter()
        .copied()
        .map(|entry| hours_of(entry, chart_right, tick_x));
    let grid_hours_2 = grid_hours_2.collect_view();
    let hours_by_day = (0..)
        .zip(HOURS_BY_DAY.iter())
        .map(|entry| entry_of(entry, label_y));
    let hours_by_day = hours_by_day.collect_view();
    let hours_by_day_2 = HOURS_BY_DAY.iter().map(hours_by_day_entry_of);
    let hours_by_day_2 = hours_by_day_2.collect_view();
    let class = cn(&[CARD, "flex flex-col gap-3 rounded-xl p-4"]);
    let text = hours_label_of(total_hours);
    view! {
        <div class=class>
            <div class="flex items-baseline justify-between gap-3">
                <div class="flex flex-col">
                    <p class="text-sm font-medium">"Hours this week"</p>
                    <p class="text-muted-foreground text-xs tabular-nums">{text} " logged"</p>
                </div>
                <Badge variant=BadgeVariant::Secondary class="text-muted-foreground">
                    "Illustrative"
                </Badge>
            </div>
            <svg viewBox=view_box.clone() aria-hidden="true" class="h-auto w-full">
                {grid_hours_2}
                {hours_by_day}
            </svg>
            <div class="sr-only">
                <table>
                    <caption>"Hours logged per day this week, illustrative"</caption>
                    <thead>
                        <tr>
                            <th scope="col">"Day"</th>
                            <th scope="col">"Hours"</th>
                        </tr>
                    </thead>
                    <tbody>{hours_by_day_2}</tbody>
                </table>
            </div>
        </div>
    }
}

#[component]
pub fn FeaturePreview(id: FeatureId) -> impl IntoView {
    view! { {preview_by_id_entry_of(id)} }
}
