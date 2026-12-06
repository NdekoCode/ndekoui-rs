use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_dioxus::progress::number_text;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chip::Chip;
use crate::components::ui::kbd::Kbd;
use crate::components::ui::switch::Switch;

use super::data::{
    DayHours, FeatureId, HOURS_BY_DAY, MINI_LANES, RULE, TIMELINE_BARS, TimelineBar, WEEK_DAYS,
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

fn preview_by_id_entry_of(preview_by_id_entry: FeatureId) -> Element {
    match preview_by_id_entry {
        FeatureId::Boards => rsx! {
            BoardsPreview {}
        },
        FeatureId::Timeline => rsx! {
            TimelinePreview {}
        },
        FeatureId::Automations => rsx! {
            AutomationsPreview {}
        },
        FeatureId::Reports => rsx! {
            ReportsPreview {}
        },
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

#[component]
fn BoardsPreview() -> Element {
    rsx! {
        div { class: "grid grid-cols-3 gap-2 sm:gap-3",
            for lane in MINI_LANES.iter() {
                div {
                    key: "{lane.title}",
                    class: "bg-foreground/[0.03] flex min-w-0 flex-col gap-2 rounded-lg p-1.5 sm:p-2",
                    div { class: "flex items-center justify-between gap-1 px-1 pt-0.5",
                        span { class: "truncate text-xs font-medium", "{lane.title}" }
                        Kbd { "{lane.cards.len()}" }
                    }
                    for card in lane.cards.iter() {
                        div {
                            key: "{card.title}",
                            class: cn(&[LANE_CARD, "flex flex-col gap-2 p-2"]),
                            p { class: "line-clamp-2 text-xs leading-snug font-medium",
                                "{card.title}"
                            }
                            Badge {
                                variant: BadgeVariant::Secondary,
                                class: "text-muted-foreground",
                                "{card.label}"
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn TimelinePreview() -> Element {
    rsx! {
        div { class: "flex flex-col gap-2",
            div { class: "grid grid-cols-5 gap-1.5",
                for day in WEEK_DAYS.iter().copied() {
                    span {
                        key: "{day}",
                        class: "text-muted-foreground px-1 text-xs font-medium",
                        "{day}"
                    }
                }
            }
            div { class: "bg-foreground/[0.03] grid grid-cols-5 gap-x-1.5 gap-y-2 rounded-lg p-1.5",
                {
                    TIMELINE_BARS
                        .iter()
                        .map(|bar| {
                            let bar_style = format!(
                                "grid-column:{};--chip:var(--primary)",
                                grid_column_of(bar),
                            );
                            rsx! {
                                div {
                                    key: "{bar.title}",
                                    style: bar_style,
                                    class: "chip-3d flex h-8 min-w-0 items-center rounded-md px-2.5 text-xs font-medium",
                                    span { class: "truncate", "{bar.title}" }
                                }
                            }
                        })
                }
            }
        }
    }
}

#[component]
fn AutomationsPreview() -> Element {
    let class = cn(&[CARD, "flex flex-col gap-4 rounded-xl p-4"]);
    let aria_label = format!("Turn {} on or off", RULE.name);
    let text = runs_label_of(RULE.runs_this_week);
    rsx! {
        div { class,
            div { class: "flex items-center justify-between gap-3",
                p { class: "text-sm font-medium", "{RULE.name}" }
                Switch { default_checked: true, aria_label }
            }
            dl { class: "flex flex-col gap-2.5 text-[13px]",
                div { class: "flex flex-wrap items-center gap-2",
                    dt { class: "text-muted-foreground w-12", "When" }
                    dd { class: "flex flex-wrap items-center gap-1.5",
                        Badge {
                            variant: BadgeVariant::Secondary,
                            class: "text-muted-foreground",
                            "{RULE.trigger_field}"
                        }
                        "is"
                        Chip { color: "var(--success)", "{RULE.trigger_value}" }
                    }
                }
                div { class: "flex flex-wrap items-center gap-2",
                    dt { class: "text-muted-foreground w-12", "Then" }
                    dd { class: "flex flex-wrap items-center gap-1.5",
                        "{RULE.action}"
                        Badge {
                            variant: BadgeVariant::Secondary,
                            class: "text-muted-foreground",
                            "{RULE.channel}"
                        }
                    }
                }
            }
            p { class: "text-muted-foreground text-xs tabular-nums", {text} }
        }
    }
}

#[component]
fn ReportsPreview() -> Element {
    let grid_hours = grid_hours_of();
    let chart_right = CHART.width - CHART.right;
    let label_y = CHART.height - 8;
    let tick_x = CHART.left - 6;
    let view_box = format!("0 0 {} {}", CHART.width, CHART.height);
    let total_hours = total_hours_of(HOURS_BY_DAY);
    let class = cn(&[CARD, "flex flex-col gap-3 rounded-xl p-4"]);
    let text = hours_label_of(total_hours);
    rsx! {
        div { class,
            div { class: "flex items-baseline justify-between gap-3",
                div { class: "flex flex-col",
                    p { class: "text-sm font-medium", "Hours this week" }
                    p { class: "text-muted-foreground text-xs tabular-nums",
                        {text}
                        " logged"
                    }
                }
                Badge {
                    variant: BadgeVariant::Secondary,
                    class: "text-muted-foreground",
                    "Illustrative"
                }
            }
            svg {
                "viewBox": "{view_box}",
                "aria-hidden": "true",
                class: "h-auto w-full",
                {
                    grid_hours
                        .iter()
                        .copied()
                        .map(|hours| {
                            let y = y_of(f64::from(hours));
                            rsx! {
                                g { key: "{hours}",
                                    line {
                                        "x1": "{CHART.left}",
                                        "x2": "{chart_right}",
                                        "y1": number_text(y),
                                        "y2": number_text(y),
                                        class: "stroke-border",
                                        "stroke-width": "1",
                                        "vector-effect": "non-scaling-stroke",
                                    }
                                    text {
                                        "x": "{tick_x}",
                                        "y": number_text(y),
                                        "text-anchor": "end",
                                        "dominant-baseline": "middle",
                                        class: "fill-muted-foreground text-[10px] tabular-nums",
                                        "{hours}"
                                        "h"
                                    }
                                }
                            }
                        })
                }
                {
                    (0..)
                        .zip(HOURS_BY_DAY.iter())
                        .map(|(index, entry)| {
                            let bar = bar_geometry_of(entry, index);
                            rsx! {
                                g { key: "{entry.day}",
                                    rect {
                                        "x": number_text(bar.x),
                                        "y": number_text(bar.y),
                                        width: number_text(bar.width),
                                        height: number_text(bar.height),
                                        "rx": "5",
                                        class: "fill-primary",
                                    }
                                    text {
                                        "x": number_text(bar.center),
                                        "y": "{label_y}",
                                        "text-anchor": "middle",
                                        class: "fill-muted-foreground text-[10px]",
                                        "{entry.day}"
                                    }
                                }
                            }
                        })
                }
            }
            div { class: "sr-only",
                table {
                    caption { "Hours logged per day this week, illustrative" }
                    thead {
                        tr {
                            th { "scope": "col", "Day" }
                            th { "scope": "col", "Hours" }
                        }
                    }
                    tbody {
                        for entry in HOURS_BY_DAY.iter() {
                            tr { key: "{entry.day}",
                                th { "scope": "row", "{entry.day}" }
                                td { {hours_label_of(entry.hours)} }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn FeaturePreview(id: FeatureId) -> Element {
    rsx! {
        {preview_by_id_entry_of(id)}
    }
}
