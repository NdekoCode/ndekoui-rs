use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::progress::number_text;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::series_color_of;

use super::chart_card::ChartCard;
use super::chart_math::{GRID_STEPS, Scale, nice_scale_of, share_of};
use super::data::{CHANNELS, Channel, SectionId};
use super::format::{COMPACT_FORMAT, format_count};
use super::period_data::{BAR_SLOTS, BarSlot, PeriodData};
use super::use_reading::{Reading, ReadingMode, use_reading};

const PLOT_HEIGHT: f64 = 176.0;

const PLOT_STYLE: &str = "height:176px";

const GROUP_SHARE: f64 = 0.72;

/// A bar that is not in the period shrinks to the corner it grows out of when the period gets
/// longer.
const COLLAPSED: &str = "inset(100% 100% 0% 0% round 2px 2px 0 0)";

const BAR: &str = "pointer-events-none absolute inset-0 transition-[clip-path,opacity] duration-[500ms,150ms] ease-(--ease-out-strong)";

const MONTH_LABEL: &str = "text-muted-foreground absolute top-0 -translate-x-1/2 whitespace-nowrap transition-[left,opacity] duration-500 ease-(--ease-out-strong)";

const SLIDER: &str = "focus-visible:ring-ring/25 relative touch-pan-y rounded-md outline-none focus-visible:ring-[3px]";

fn grid_top_of(step: usize) -> f64 {
    let share = step as f64 / GRID_STEPS as f64;
    PLOT_HEIGHT - share * PLOT_HEIGHT
}

/// A `top` as React writes a number: in pixels, and a bare 0.
fn top_style_of(top: f64) -> String {
    if top == 0.0 {
        return String::from("top:0");
    }
    let number = number_text(top);
    format!("top:{number}px")
}

fn percent_text(share: f64) -> String {
    let percent = share * 100.0;
    format!("{percent:.2}%")
}

/// Every bar is a layer as big as the plot, clipped to its own rectangle: one property says
/// where it stands and how tall it is, so a bar glides to a new place and a new height in one
/// movement, with its corner radius intact.
fn bar_inset_of(
    position: i64,
    channel_index: usize,
    months: usize,
    value: f64,
    largest: f64,
) -> String {
    let slot_width = 1.0 / months as f64;
    let group_width = slot_width * GROUP_SHARE;
    let bar_width = group_width / CHANNELS.len() as f64;
    let group_margin = (slot_width - group_width) / 2.0;
    let group_start = position as f64 * slot_width + group_margin;
    let left = group_start + channel_index as f64 * bar_width;
    let right = left + bar_width;
    let height = share_of(value, largest);
    let top = 1.0 - height;
    let right_text = percent_text(1.0 - right);
    let left_text = percent_text(left);
    let top_text = percent_text(top);
    let right_edge = format!("calc({right_text} + 0.5px)");
    let left_edge = format!("calc({left_text} + 0.5px)");
    format!("inset({top_text} {right_edge} 0% {left_edge} round 2px 2px 0 0)")
}

fn clip_of(
    bar: &BarSlot,
    position: i64,
    channel_index: usize,
    months: usize,
    largest: f64,
) -> String {
    if !bar.is_present {
        return COLLAPSED.to_string();
    }
    let value = bar.values[channel_index];
    bar_inset_of(position, channel_index, months, value, largest)
}

fn dimmed_class_of(is_dimmed: bool) -> &'static str {
    if is_dimmed {
        return "opacity-30";
    }
    "opacity-100"
}

fn label_left_of(position: i64, months: usize) -> String {
    let middle = position as f64 + 0.5;
    let share = middle / months as f64;
    percent_text(share)
}

fn is_minor_label(position: i64, months: usize) -> bool {
    let is_crowded = months == BAR_SLOTS;
    let is_odd = position % 2 == 1;
    is_crowded && is_odd
}

fn hidden_class_of(is_hidden: bool) -> &'static str {
    if is_hidden {
        return "opacity-0";
    }
    ""
}

fn minor_class_of(is_minor: bool) -> &'static str {
    if is_minor {
        return "@max-md/card:opacity-0";
    }
    ""
}

fn reading_caption_of(data: &PeriodData, slot: usize) -> String {
    let bar = &data.bars[slot];
    let mut parts = Vec::new();
    for (index, channel) in CHANNELS.iter().enumerate() {
        let count = format_count(bar.values[index]);
        parts.push(format!("{} {count}", channel.name));
    }
    let joined = parts.join(", ");
    format!("{}: {joined}", bar.label)
}

fn first_present_of(months: usize) -> usize {
    BAR_SLOTS - months
}

fn tick_label(scale: Memo<Scale>, step: usize) -> impl IntoView {
    let tick = Signal::derive(move || scale.with(|current| current.ticks[step]));
    let top = grid_top_of(step);
    let style = top_style_of(top);
    view! {
        <span
            class="text-muted-foreground absolute right-0 -translate-y-1/2 text-[11px]"
            style=style
        >
            <MotionNumber value=tick format=COMPACT_FORMAT />
        </span>
    }
}

fn grid_line(step: usize) -> impl IntoView {
    let top = grid_top_of(step);
    let style = top_style_of(top);
    view! {
        <span
            aria-hidden="true"
            class="hairline-t border-border pointer-events-none absolute inset-x-0"
            style=style
        ></span>
    }
}

/// One bar: the clicks of one channel in one month slot.
fn bar_view(
    data: Signal<&'static PeriodData>,
    scale: Memo<Scale>,
    reading: Reading,
    read_slot: Memo<usize>,
    slot: usize,
    channel_index: usize,
    channel: &'static Channel,
) -> impl IntoView {
    let color = series_color_of(channel.series);
    let class = move || {
        let is_read = reading.is_reading();
        let is_other_slot = slot != read_slot.get();
        let is_dimmed = is_read && is_other_slot;
        let dimmed = dimmed_class_of(is_dimmed);
        cn(&[BAR, dimmed])
    };
    let style = move || {
        let current = data.get();
        let months = current.months;
        let first_present = first_present_of(months) as i64;
        let position = slot as i64 - first_present;
        let largest = scale.with(|current_scale| current_scale.max);
        let bar = &current.bars[slot];
        let clip = clip_of(bar, position, channel_index, months, largest);
        format!("background-color:{color};clip-path:{clip}")
    };
    view! { <span aria-hidden="true" class=class style=style></span> }
}

fn month_label(data: Signal<&'static PeriodData>, slot: usize) -> impl IntoView {
    let label = data.get_untracked().bars[slot].label;
    let class = move || {
        let current = data.get();
        let months = current.months;
        let first_present = first_present_of(months) as i64;
        let position = slot as i64 - first_present;
        let is_hidden = !current.bars[slot].is_present;
        let is_minor = is_minor_label(position, months);
        let hidden = hidden_class_of(is_hidden);
        let minor = minor_class_of(is_minor);
        cn(&[MONTH_LABEL, hidden, minor])
    };
    let style = move || {
        let current = data.get();
        let months = current.months;
        let first_present = first_present_of(months) as i64;
        let position = slot as i64 - first_present;
        let shown_position = position.max(0);
        let left = label_left_of(shown_position, months);
        format!("left:{left}")
    };
    view! {
        <span class=class style=style>
            {label}
        </span>
    }
}

fn table_row(bar: &BarSlot) -> impl IntoView {
    let label = bar.label;
    let cells = bar.values.iter().map(|value| {
        let count = format_count(*value);
        view! { <td>{count}</td> }
    });
    let cells = cells.collect_view();
    view! {
        <tr>
            <th scope="row">{label}</th>
            {cells}
        </tr>
    }
}

/// The clicks of each channel, month by month, as grouped bars. The plot reads each month
/// under the pointer or the arrow keys, and a table says the same to a screen reader.
#[component]
pub fn ChannelBars(#[prop(into)] data: Signal<&'static PeriodData>) -> impl IntoView {
    let months = Signal::derive(move || data.get().months);
    let reading = use_reading(months, ReadingMode::Column);
    let scale = Memo::new(move |_| {
        let current = data.get();
        nice_scale_of(current.largest_bar)
    });
    let read_slot = Memo::new(move |_| {
        let first_present = first_present_of(months.get());
        let shown = reading.shown_index();
        shown + first_present
    });
    let caption = Signal::derive(move || {
        let current = data.get();
        let slot = read_slot.get();
        reading_caption_of(current, slot)
    });
    let last_month = move || {
        let count = months.get();
        let last = count.saturating_sub(1);
        last.to_string()
    };
    let shown_month = move || {
        let shown = reading.shown_index();
        shown.to_string()
    };
    let ticks = move || {
        let steps = 0..=GRID_STEPS;
        let views = steps.map(|step| tick_label(scale, step));
        views.collect_view()
    };
    let lines = move || {
        let steps = 0..=GRID_STEPS;
        let views = steps.map(grid_line);
        views.collect_view()
    };
    let bars = move || {
        let mut views = Vec::new();
        for slot in 0..BAR_SLOTS {
            for (channel_index, channel) in CHANNELS.iter().enumerate() {
                let bar = bar_view(
                    data,
                    scale,
                    reading,
                    read_slot,
                    slot,
                    channel_index,
                    channel,
                );
                views.push(bar);
            }
        }
        views.collect_view()
    };
    let labels = move || {
        let slots = 0..BAR_SLOTS;
        let views = slots.map(|slot| month_label(data, slot));
        views.collect_view()
    };
    let table_rows = move || {
        let current = data.get();
        let present = current.bars.iter().filter(|bar| bar.is_present);
        let rows = present.map(table_row);
        rows.collect_view()
    };
    let channel_heads = move || {
        let channels = CHANNELS.iter();
        let heads = channels.map(|channel| view! { <th scope="col">{channel.name}</th> });
        heads.collect_view()
    };
    let legend = move || {
        let channels = CHANNELS.iter();
        let items = channels.map(|channel| {
            let color = series_color_of(channel.series);
            let style = format!("background-color:{color}");
            view! {
                <li class="flex items-center gap-1.5">
                    <span aria-hidden="true" class="size-2 rounded-full" style=style></span>
                    {channel.name}
                </li>
            }
        });
        items.collect_view()
    };
    let description = move || {
        view! { <p class="text-muted-foreground text-xs">"Clicks per month"</p> }
    };
    view! {
        <ChartCard
            title="Clicks by channel and month"
            section=SectionId::Channels
            description=description
        >
            <p class="text-muted-foreground min-h-5 text-xs">{move || caption.get()}</p>
            <div class="grid grid-cols-[auto_minmax(0,1fr)] gap-x-2">
                <div aria-hidden="true" class="relative w-9 shrink-0" style=PLOT_STYLE>
                    {ticks}
                </div>
                <div
                    role="slider"
                    tabindex="0"
                    aria-label="Clicks by channel and month. The arrow keys read each month"
                    aria-orientation="horizontal"
                    aria-valuemin="0"
                    aria-valuemax=last_month
                    aria-valuenow=shown_month
                    aria-valuetext=move || caption.get()
                    class=SLIDER
                    style=PLOT_STYLE
                    on:pointermove=move |event| reading.read_from_pointer(&event)
                    on:pointerleave=move |_| reading.stop_reading()
                    on:keydown=move |event| reading.read_from_keys(&event)
                    on:blur=move |_| reading.stop_reading()
                >
                    {lines}
                    {bars}
                </div>
                <div aria-hidden="true" class="relative col-start-2 mt-2 h-4 text-[11px]">
                    {labels}
                </div>
            </div>
            <div class="sr-only">
                <table>
                    <caption>"Clicks by channel and month"</caption>
                    <thead>
                        <tr>
                            <th scope="col">"Month"</th>
                            {channel_heads}
                        </tr>
                    </thead>
                    <tbody>{table_rows}</tbody>
                </table>
            </div>
            <ul class="text-muted-foreground flex flex-wrap items-center gap-x-4 gap-y-1 text-xs">
                {legend}
            </ul>
        </ChartCard>
    }
}
