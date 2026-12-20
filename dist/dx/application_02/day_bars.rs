use dioxus::prelude::*;
use ndekoui_dioxus::motion::{CubicBezier, Transition};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use super::chart_kit::{
    ChartBubble, bubble_align_of, column_center_of, nice_scale, percent_of, px_of, use_active_index,
};
use super::weekly_figures::{DayBar, format_duration};

const PLOT_HEIGHT: f64 = 180.0;

const PLOT_STYLE: &str = "height:180px";

const MAX_LINES: f64 = 4.0;

const EMPTY_SCALE_HOURS: f64 = 8.0;

const STUB_PX: f64 = 3.0;

const BUBBLE_GAP_PX: f64 = 8.0;

const MINUTES_PER_HOUR: f64 = 60.0;

const MOVE_TRANSITION: Transition = Transition::tween(0.3, CubicBezier::new(0.77, 0.0, 0.175, 1.0));

/// The bar's own dimming fade, as `transition-opacity duration-150`, kept next to the move
/// the inline transition adds.
const DIM_FADE: &str = "opacity 150ms var(--default-transition-timing-function)";

const BAR: &str = "absolute inset-0 rounded-t-[5px] transition-opacity duration-150";

const AXIS_LABEL: &str =
    "text-muted-foreground flex-1 text-center text-[11px] whitespace-nowrap tabular-nums";

fn move_transition_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    MOVE_TRANSITION
}

fn max_minutes_of(bars: &[DayBar]) -> u32 {
    let mut max = 0;
    for bar in bars {
        max = max.max(bar.minutes);
    }
    max
}

fn scale_hours_of(bars: &[DayBar]) -> f64 {
    let max_minutes = max_minutes_of(bars);
    if max_minutes == 0 {
        return EMPTY_SCALE_HOURS;
    }
    f64::from(max_minutes) / MINUTES_PER_HOUR
}

fn filled_ratio_of(bar: &DayBar, top_minutes: f64) -> f64 {
    if bar.minutes == 0 {
        return STUB_PX / PLOT_HEIGHT;
    }
    f64::from(bar.minutes) / top_minutes
}

/// The bar slides up from below its slot, as motion writes `y`: `none` once fully up.
fn bar_transform_of(ratio: f64) -> String {
    let hidden = 1.0 - ratio;
    if hidden == 0.0 {
        return "none".to_string();
    }
    let offset = percent_of(hidden);
    format!("translateY({offset})")
}

fn bar_style_of(ratio: f64, transition: Transition) -> String {
    let transform = bar_transform_of(ratio);
    let timing = transition.css_timing();
    let glide = timing.transition("transform");
    format!("transform:{transform};transition:{glide}, {DIM_FADE}")
}

fn tick_top_of(tick_hours: f64, top_hours: f64) -> f64 {
    let ratio = tick_hours / top_hours;
    let from_bottom = ratio * PLOT_HEIGHT;
    PLOT_HEIGHT - from_bottom
}

fn tick_style_of(tick_hours: f64, top_hours: f64) -> String {
    let top = tick_top_of(tick_hours, top_hours);
    let top_px = px_of(top);
    format!("top:{top_px}")
}

fn bubble_top_of(bar: &DayBar, top_minutes: f64) -> f64 {
    if bar.is_ahead {
        let middle = PLOT_HEIGHT / 2.0;
        return middle - BUBBLE_GAP_PX;
    }
    let ratio = filled_ratio_of(bar, top_minutes);
    let bar_height = ratio * PLOT_HEIGHT;
    let bar_top = PLOT_HEIGHT - bar_height;
    bar_top - BUBBLE_GAP_PX
}

fn bubble_value_of(bar: &DayBar) -> String {
    if bar.is_ahead {
        return "Day ahead".to_string();
    }
    format_duration(bar.minutes)
}

fn bubble_label_of(bar: &DayBar) -> String {
    if bar.is_today {
        return format!("{}, so far", bar.label);
    }
    bar.label.clone()
}

fn table_value_of(bar: &DayBar) -> String {
    if bar.is_ahead {
        return "Day ahead".to_string();
    }
    format_duration(bar.minutes)
}

/// The bubble opens on today, or on the last day with time when the week is over.
fn default_index_of(bars: &[DayBar]) -> usize {
    let today_index = bars.iter().position(|bar| bar.is_today);
    if let Some(today_index) = today_index {
        return today_index;
    }
    let mut last_worked_index = 0;
    for (index, bar) in bars.iter().enumerate() {
        if bar.minutes > 0 {
            last_worked_index = index;
        }
    }
    last_worked_index
}

fn tone_of(is_empty_day: bool) -> &'static str {
    if is_empty_day {
        return "bg-foreground/15";
    }
    "bg-primary"
}

fn dimmed_class_of(is_dimmed: bool) -> &'static str {
    if is_dimmed {
        return "opacity-55";
    }
    ""
}

fn axis_class_of(is_today: bool) -> String {
    if is_today {
        return cn(&[AXIS_LABEL, "text-foreground font-medium"]);
    }
    AXIS_LABEL.to_string()
}

fn is_dimmed_of(is_active: bool, shown_index: usize, index: usize) -> bool {
    let is_shown = index == shown_index;
    is_active && !is_shown
}

/// One day's column. The bar moves to its new height when the day's time changes.
#[component]
fn DayColumn(bar: DayBar, is_dimmed: bool, top_minutes: f64, transition: Transition) -> Element {
    let is_empty_day = bar.minutes == 0;
    let tone = tone_of(is_empty_day);
    let dimmed = dimmed_class_of(is_dimmed);
    let bar_class = cn(&[BAR, tone, dimmed]);
    let ratio = filled_ratio_of(&bar, top_minutes);
    let bar_style = bar_style_of(ratio, transition);
    rsx! {
        div { class: "flex flex-1 justify-center",
            if bar.is_ahead {
                span { class: "hairline-border border-foreground/15 h-full w-[56%] max-w-10 rounded-md border-dashed" }
            } else {
                span { class: "relative h-full w-[56%] max-w-10 overflow-hidden",
                    span { class: bar_class, style: bar_style }
                }
            }
        }
    }
}

/// Hours per day as rounded bars. Bars move to their new height when the data changes, never
/// on mount. The children show over the empty plot, which keeps its hour lines and day slots.
#[component]
pub fn DayBars(title: String, bars: Vec<DayBar>, is_empty: bool, children: Element) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let transition = move_transition_of(should_reduce_motion());
    let count = bars.len();
    let scale_hours = scale_hours_of(&bars);
    let scale = nice_scale(scale_hours, MAX_LINES);
    let top_minutes = scale.top * MINUTES_PER_HOUR;
    let default_index = default_index_of(&bars);
    let reading = use_active_index(count, default_index);
    let shown_index = reading.shown_index();
    let is_active = reading.is_active();
    let shown_bar = &bars[shown_index];
    let shown_center = column_center_of(shown_index, count);
    let shown_left = percent_of(shown_center);
    let bubble_top = bubble_top_of(shown_bar, top_minutes);
    let bubble_align = bubble_align_of(shown_index, count);
    let bubble_label = bubble_label_of(shown_bar);
    let bubble_value = bubble_value_of(shown_bar);
    let reading_text = format!("{bubble_label}: {bubble_value}");
    let is_reading_by_keys = reading.is_reading_by_keys();
    let plot_label = format!("{title}. Use the arrow keys to read each day.");
    rsx! {
        div { class: "flex flex-col",
            div { class: "grid grid-cols-[2.5rem_minmax(0,1fr)]",
                div {
                    "aria-hidden": "true",
                    class: "relative",
                    style: PLOT_STYLE,
                    for tick in scale.ticks.iter() {
                        span {
                            key: "{tick}",
                            class: "text-muted-foreground absolute right-2.5 -translate-y-1/2 text-[11px] tabular-nums",
                            style: tick_style_of(*tick, scale.top),
                            "{tick}h"
                        }
                    }
                }
                div {
                    role: "group",
                    tabindex: "0",
                    "aria-label": plot_label,
                    class: "focus-visible:ring-ring/25 relative touch-pan-y rounded-md outline-none focus-visible:ring-[3px]",
                    style: PLOT_STYLE,
                    onmounted: move |event| reading.mount(event),
                    onpointermove: move |event| reading.point_at(event),
                    onpointerdown: move |event| reading.point_at(event),
                    onpointerleave: move |event| reading.leave(event),
                    onfocus: move |_| reading.focus(),
                    onblur: move |_| reading.blur(),
                    onkeydown: move |event| reading.step(event),
                    for tick in scale.ticks.iter() {
                        span {
                            key: "{tick}",
                            "aria-hidden": "true",
                            class: "hairline-t border-border absolute inset-x-0",
                            style: tick_style_of(*tick, scale.top),
                        }
                    }
                    div { "aria-hidden": "true", class: "absolute inset-0 flex",
                        for (index, bar) in bars.iter().enumerate() {
                            DayColumn {
                                key: "{bar.label}",
                                bar: bar.clone(),
                                is_dimmed: is_dimmed_of(is_active, shown_index, index),
                                top_minutes,
                                transition,
                            }
                        }
                    }
                    if is_empty {
                        div { class: "pointer-events-none absolute inset-0 flex items-center justify-center px-4 text-center *:pointer-events-auto",
                            {children}
                        }
                    }
                    ChartBubble {
                        left: shown_left,
                        top: bubble_top,
                        align: bubble_align,
                        is_visible: is_active,
                        span { class: "text-muted-foreground", "{bubble_label}" }
                        span { class: "text-[13px] font-medium tabular-nums", "{bubble_value}" }
                    }
                }
                span { "aria-hidden": "true" }
                div { "aria-hidden": "true", class: "mt-2 flex",
                    for bar in bars.iter() {
                        span {
                            key: "{bar.label}",
                            class: axis_class_of(bar.is_today),
                            "{bar.axis_label}"
                        }
                    }
                }
            }
            span { "aria-live": "polite", class: "sr-only",
                if is_reading_by_keys {
                    "{reading_text}"
                }
            }
            div { class: "sr-only",
                table {
                    caption { "{title}" }
                    thead {
                        tr {
                            th { scope: "col", "Day" }
                            th { scope: "col", "Tracked time" }
                        }
                    }
                    tbody {
                        for bar in bars.iter() {
                            tr { key: "{bar.label}",
                                th { scope: "row", {bubble_label_of(bar)} }
                                td { {table_value_of(bar)} }
                            }
                        }
                    }
                }
            }
        }
    }
}
