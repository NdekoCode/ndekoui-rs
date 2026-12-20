use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::progress::number_text;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::{SeriesSlot, series_color_of};

use super::chart_card::ChartCard;
use super::chart_math::{GRID_STEPS, nice_scale_of, share_of};
use super::data::CHANNELS;
use super::format::{COMPACT_FORMAT, format_count};
use super::period_data::{BAR_SLOTS, BarSlot, PeriodData};
use super::use_reading::{ReadingMode, use_reading};

const PLOT_HEIGHT: f64 = 176.0;

const PLOT_STYLE: &str = "height:176px";

const GROUP_SHARE: f64 = 0.72;

/// A bar that is not in the period shrinks to the corner it grows out of when the period gets
/// longer.
const COLLAPSED: &str = "inset(100% 100% 0% 0% round 2px 2px 0 0)";

const BAR: &str = "pointer-events-none absolute inset-0 transition-[clip-path,opacity] duration-[500ms,150ms] ease-(--ease-out-strong)";

const MONTH_LABEL: &str = "text-muted-foreground absolute top-0 -translate-x-1/2 whitespace-nowrap transition-[left,opacity] duration-500 ease-(--ease-out-strong)";

const PLOT: &str = "focus-visible:ring-ring/25 relative touch-pan-y rounded-md outline-none focus-visible:ring-[3px]";

fn grid_style_of(step: usize) -> String {
    let share = step as f64 / GRID_STEPS as f64;
    let top = PLOT_HEIGHT - share * PLOT_HEIGHT;
    // React writes a number in pixels, and a bare 0.
    if top == 0.0 {
        return String::from("top:0");
    }
    let text = number_text(top);
    format!("top:{text}px")
}

fn percent_text(share: f64) -> String {
    let percent = share * 100.0;
    format!("{percent:.2}%")
}

/// Where a bar stands among the period's months, its channel and its height.
struct BarPlace {
    position: f64,
    channel_index: usize,
    months: usize,
    value: f64,
    largest: f64,
}

/// Every bar is a layer as big as the plot, clipped to its own rectangle: one property says
/// where it stands and how tall it is, so a bar glides to a new place and a new height in one
/// movement, with its corner radius intact.
fn bar_inset_of(place: &BarPlace) -> String {
    let slot_width = 1.0 / place.months as f64;
    let group_width = slot_width * GROUP_SHARE;
    let channel_count = CHANNELS.len() as f64;
    let bar_width = group_width / channel_count;
    let group_gap = (slot_width - group_width) / 2.0;
    let group_start = place.position * slot_width + group_gap;
    let channel_offset = place.channel_index as f64 * bar_width;
    let left = group_start + channel_offset;
    let right = left + bar_width;
    let height = share_of(place.value, place.largest);
    let top = 1.0 - height;
    let right_gap = 1.0 - right;
    let right_share = percent_text(right_gap);
    let left_share = percent_text(left);
    let top_share = percent_text(top);
    let right_edge = format!("calc({right_share} + 0.5px)");
    let left_edge = format!("calc({left_share} + 0.5px)");
    format!("inset({top_share} {right_edge} 0% {left_edge} round 2px 2px 0 0)")
}

fn clip_of(is_present: bool, place: &BarPlace) -> String {
    if !is_present {
        return COLLAPSED.to_string();
    }
    bar_inset_of(place)
}

/// One bar of the plot: the month slot it belongs to, and its style.
struct BarSpec {
    key: String,
    slot: usize,
    style: String,
}

fn color_style_of(series: SeriesSlot) -> String {
    let color = series_color_of(series);
    format!("background-color:{color}")
}

fn bar_specs_of(data: &PeriodData, largest: f64) -> Vec<BarSpec> {
    let first_present = BAR_SLOTS - data.months;
    let mut specs = Vec::new();
    for (slot, bar) in data.bars.iter().enumerate() {
        let position = slot as f64 - first_present as f64;
        for (channel_index, channel) in CHANNELS.iter().enumerate() {
            let place = BarPlace {
                position,
                channel_index,
                months: data.months,
                value: bar.values[channel_index],
                largest,
            };
            let clip = clip_of(bar.is_present, &place);
            let color = series_color_of(channel.series);
            let key = format!("{}-{}", bar.label, channel.name);
            let style = format!("background-color:{color};clip-path:{clip}");
            specs.push(BarSpec { key, slot, style });
        }
    }
    specs
}

fn dimmed_class_of(is_dimmed: bool) -> &'static str {
    if is_dimmed {
        return "opacity-30";
    }
    "opacity-100"
}

fn bar_class_of(is_reading: bool, slot: usize, read_slot: usize) -> String {
    let is_other_slot = slot != read_slot;
    let is_dimmed = is_reading && is_other_slot;
    let dimmed = dimmed_class_of(is_dimmed);
    cn(&[BAR, dimmed])
}

fn absent_class_of(is_present: bool) -> &'static str {
    if is_present {
        return "";
    }
    "opacity-0"
}

fn minor_class_of(is_minor: bool) -> &'static str {
    if is_minor {
        return "@max-md/card:opacity-0";
    }
    ""
}

fn is_minor_label(position: isize, months: usize) -> bool {
    let is_crowded = months == BAR_SLOTS;
    let is_odd = position % 2 == 1;
    is_crowded && is_odd
}

/// The month label of one slot: its class and where it stands.
struct MonthLabel {
    label: &'static str,
    class: String,
    style: String,
}

fn month_labels_of(data: &PeriodData) -> Vec<MonthLabel> {
    let first_present = BAR_SLOTS - data.months;
    let months = data.months as f64;
    let mut labels = Vec::new();
    for (slot, bar) in data.bars.iter().enumerate() {
        let position = slot as isize - first_present as isize;
        let is_minor = is_minor_label(position, data.months);
        let absent = absent_class_of(bar.is_present);
        let minor = minor_class_of(is_minor);
        let kept_position = position.max(0) as f64;
        let middle = kept_position + 0.5;
        let share = middle / months;
        let left = percent_text(share);
        let class = cn(&[MONTH_LABEL, absent, minor]);
        let style = format!("left:{left}");
        labels.push(MonthLabel {
            label: bar.label,
            class,
            style,
        });
    }
    labels
}

fn reading_caption_of(bar: &BarSlot) -> String {
    let mut parts = Vec::new();
    for (channel, value) in CHANNELS.iter().zip(&bar.values) {
        let count = format_count(*value);
        parts.push(format!("{} {count}", channel.name));
    }
    let joined = parts.join(", ");
    format!("{}: {joined}", bar.label)
}

/// Each present month's figures, formatted for the table screen readers read.
fn present_rows_of(data: &PeriodData) -> Vec<(&'static str, Vec<String>)> {
    let mut rows = Vec::new();
    for bar in &data.bars {
        if !bar.is_present {
            continue;
        }
        let mut figures = Vec::new();
        for value in &bar.values {
            figures.push(format_count(*value));
        }
        rows.push((bar.label, figures));
    }
    rows
}

/// The clicks of each channel by month, read month by month with the pointer or the arrow
/// keys. A longer period slides the bars aside to make room for the new months.
#[component]
pub fn ChannelBars(data: &'static PeriodData) -> Element {
    let months = data.months;
    let first_present = BAR_SLOTS - months;
    let reading = use_reading(months, ReadingMode::Column);
    let scale = nice_scale_of(data.largest_bar);
    let read_slot = reading.shown_index + first_present;
    let caption = reading_caption_of(&data.bars[read_slot]);
    let bar_specs = bar_specs_of(data, scale.max);
    let is_reading = reading.is_reading;
    let month_labels = month_labels_of(data);
    let present_rows = present_rows_of(data);
    let last_month = months - 1;
    rsx! {
        ChartCard {
            title: "Clicks by channel and month",
            section: "channels",
            description: rsx! {
                p { class: "text-muted-foreground text-xs", "Clicks per month" }
            },
            p { class: "text-muted-foreground min-h-5 text-xs", "{caption}" }
            div { class: "grid grid-cols-[auto_minmax(0,1fr)] gap-x-2",
                div {
                    "aria-hidden": "true",
                    class: "relative w-9 shrink-0",
                    style: PLOT_STYLE,
                    for step in 0..=GRID_STEPS {
                        span {
                            key: "{step}",
                            class: "text-muted-foreground absolute right-0 -translate-y-1/2 text-[11px]",
                            style: grid_style_of(step),
                            MotionNumber {
                                value: scale.ticks[step],
                                format: COMPACT_FORMAT,
                            }
                        }
                    }
                }
                div {
                    role: "slider",
                    tabindex: "0",
                    "aria-label": "Clicks by channel and month. The arrow keys read each month",
                    "aria-orientation": "horizontal",
                    "aria-valuemin": "0",
                    "aria-valuemax": "{last_month}",
                    "aria-valuenow": "{reading.shown_index}",
                    "aria-valuetext": caption.clone(),
                    class: PLOT,
                    style: PLOT_STYLE,
                    onmounted: move |event| reading.mount(event),
                    onpointermove: move |event| reading.read_from_pointer(event),
                    onpointerleave: move |_| reading.stop_reading(),
                    onkeydown: move |event| reading.read_from_keys(event),
                    onblur: move |_| reading.stop_reading(),
                    for step in 0..=GRID_STEPS {
                        span {
                            key: "{step}",
                            "aria-hidden": "true",
                            class: "hairline-t border-border pointer-events-none absolute inset-x-0",
                            style: grid_style_of(step),
                        }
                    }
                    for spec in bar_specs {
                        span {
                            key: "{spec.key}",
                            "aria-hidden": "true",
                            class: bar_class_of(is_reading, spec.slot, read_slot),
                            style: spec.style,
                        }
                    }
                }
                div {
                    "aria-hidden": "true",
                    class: "relative col-start-2 mt-2 h-4 text-[11px]",
                    for month in month_labels {
                        span {
                            key: "{month.label}",
                            class: month.class,
                            style: month.style,
                            "{month.label}"
                        }
                    }
                }
            }
            div { class: "sr-only",
                table {
                    caption { "Clicks by channel and month" }
                    thead {
                        tr {
                            th { scope: "col", "Month" }
                            for channel in CHANNELS.iter() {
                                th { key: "{channel.name}", scope: "col", "{channel.name}" }
                            }
                        }
                    }
                    tbody {
                        for (label, figures) in present_rows {
                            tr { key: "{label}",
                                th { scope: "row", "{label}" }
                                for (channel, figure) in CHANNELS.iter().zip(figures) {
                                    td { key: "{channel.name}", "{figure}" }
                                }
                            }
                        }
                    }
                }
            }
            ul { class: "text-muted-foreground flex flex-wrap items-center gap-x-4 gap-y-1 text-xs",
                for channel in CHANNELS.iter() {
                    li {
                        key: "{channel.name}",
                        class: "flex items-center gap-1.5",
                        span {
                            "aria-hidden": "true",
                            class: "size-2 rounded-full",
                            style: color_style_of(channel.series),
                        }
                        "{channel.name}"
                    }
                }
            }
        }
    }
}
