use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::{SeriesSlot, series_color_of};

use super::chart_card::ChartCard;
use super::chart_math::{GRID_STEPS, nice_scale_of, share_of};
use super::data::CHANNELS;
use super::format::{COMPACT_FORMAT, format_count};
use super::period_data::{BAR_SLOTS, BarSlot, PeriodData};
use super::use_reading::{ReadingMode, use_reading};

const PLOT_HEIGHT: f64 = 176.0;

fn plot_style_look() -> Look {
    Look::new().h(px(176.0))
}

const GROUP_SHARE: f64 = 0.72;

/// The bar fills its place but for half a pixel on each side.
fn bar_look() -> Look {
    Look::new()
        .size_full()
        .rounded_t(px(2.0))
        .transition(Moves::OPACITY, 150, Curve::OutStrong)
}

fn bar_place_look() -> Look {
    Look::new()
        .pointer_events_none()
        .absolute()
        .bottom_0()
        .px(px(0.5))
        .transition(Moves::SIZE, 500, Curve::OutStrong)
}

fn month_label_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .absolute()
        .top_0()
        .translate_x(relative(-0.5))
        .whitespace_nowrap()
        .transition(Moves::SIZE | Moves::OPACITY, 500, Curve::OutStrong)
}

fn plot_look() -> Look {
    Look::new()
        .relative()
        .rounded(theme().radius_md)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn grid_style_of(step: usize) -> Look {
    let share = step as f64 / GRID_STEPS as f64;
    let top = PLOT_HEIGHT - share * PLOT_HEIGHT;
    if top == 0.0 {
        return Look::new().top_0();
    }
    Look::new().top(px(top as f32))
}

#[derive(Clone)]
struct BarPlace {
    position: f64,
    channel_index: usize,
    months: usize,
    value: f64,
    largest: f64,
}

fn bar_style_of(place: &BarPlace) -> Look {
    let slot_width = 1.0 / place.months as f64;
    let group_width = slot_width * GROUP_SHARE;
    let channel_count = CHANNELS.len() as f64;
    let bar_width = group_width / channel_count;
    let group_gap = (slot_width - group_width) / 2.0;
    let group_start = place.position * slot_width + group_gap;
    let channel_offset = place.channel_index as f64 * bar_width;
    let left = group_start + channel_offset;
    let height = share_of(place.value, place.largest);
    Look::new()
        .left(relative(left as f32))
        .w(relative(bar_width as f32))
        .h(relative(height as f32))
}

/// A month out of the period shrinks into the corner it comes back from.
fn collapsed_look() -> Look {
    Look::new()
        .left(relative(0.0))
        .w(relative(0.0))
        .h(relative(0.0))
}

fn place_style_of(is_present: bool, place: &BarPlace) -> Look {
    let style = match is_present {
        true => bar_style_of(place),
        false => collapsed_look(),
    };
    cn([bar_place_look(), style])
}

#[derive(Clone)]
struct BarSpec {
    key: String,
    slot: usize,
    place: Look,
    color: Look,
}

fn color_style_of(series: SeriesSlot) -> Look {
    let color = series_color_of(series);
    Look::new().bg(color)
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
            let place = place_style_of(bar.is_present, &place);
            let color = color_style_of(channel.series);
            let key = format!("{}-{}", bar.label, channel.name);
            specs.push(BarSpec {
                key,
                slot,
                place,
                color,
            });
        }
    }
    specs
}

fn dimmed_look_of(is_dimmed: bool) -> Look {
    if is_dimmed {
        return Look::new().opacity(0.3);
    }
    Look::new().opacity(1.0)
}

fn bar_look_of(is_reading: bool, slot: usize, read_slot: usize) -> Look {
    let is_other_slot = slot != read_slot;
    let is_dimmed = is_reading && is_other_slot;
    let dimmed = dimmed_look_of(is_dimmed);
    cn([bar_look(), dimmed])
}

fn absent_look_of(is_present: bool) -> Look {
    if is_present {
        return Look::new();
    }
    Look::new().opacity(0.0)
}

fn minor_look_of(is_minor: bool) -> Look {
    if is_minor {
        return Look::new().below_container_named("card", px(448.0), |look| look.opacity(0.0));
    }
    Look::new()
}

fn is_minor_label(position: isize, months: usize) -> bool {
    let is_crowded = months == BAR_SLOTS;
    let is_odd = position % 2 == 1;
    is_crowded && is_odd
}

#[derive(Clone)]
struct MonthLabel {
    label: &'static str,
    look: Look,
    style: Look,
}

fn month_labels_of(data: &PeriodData) -> Vec<MonthLabel> {
    let first_present = BAR_SLOTS - data.months;
    let months = data.months as f64;
    let mut labels = Vec::new();
    for (slot, bar) in data.bars.iter().enumerate() {
        let position = slot as isize - first_present as isize;
        let is_minor = is_minor_label(position, data.months);
        let absent = absent_look_of(bar.is_present);
        let minor = minor_look_of(is_minor);
        let kept_position = position.max(0) as f64;
        let middle = kept_position + 0.5;
        let share = middle / months;
        let look = cn([month_label_look(), absent, minor]);
        let style = Look::new().left(relative(share as f32));
        labels.push(MonthLabel {
            label: bar.label,
            look,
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

pub struct ChannelBars {
    key: Key,
    data: &'static PeriodData,
}

component!(ChannelBars);

#[allow(dead_code)]
impl ChannelBars {
    #[track_caller]
    pub fn new(data: &'static PeriodData) -> Self {
        Self {
            key: Key::here(),
            data,
        }
    }
}

impl RenderOnce for ChannelBars {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { data, .. } = self;

        let months = data.months;
        let first_present = BAR_SLOTS - months;
        let reading = use_reading(window, cx, months, ReadingMode::Column);
        let scale = nice_scale_of(data.largest_bar);
        let read_slot = reading.shown_index + first_present;
        let caption = reading_caption_of(&data.bars[read_slot]);
        let bar_specs = bar_specs_of(data, scale.max);
        let is_reading = reading.is_reading;
        let month_labels = month_labels_of(data);
        let present_rows = present_rows_of(data);
        let last_month = months - 1;
        ChartCard::new()
            .title("Clicks by channel and month")
            .section("channels")
            .description(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Clicks per month")
                    .into_any_element(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .min_h_5()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(caption.clone()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .grid_columns(&[Track::Auto, Track::Fr(1.0)])
                            .gap_x_2(),
                    )
                    .child(
                        div()
                            .look(cn([
                                Look::new().relative().w_9().flex_shrink_0(),
                                plot_style_look(),
                            ]))
                            .data("aria-hidden", true)
                            .children((0..=GRID_STEPS).map(|step| {
                                div()
                                    .id(step)
                                    .look(cn([
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .absolute()
                                            .right_0()
                                            .translate_y(relative(-0.5))
                                            .text_size(px(11.0)),
                                        grid_style_of(step),
                                    ]))
                                    .child(
                                        MotionNumber::new()
                                            .value(scale.ticks[step])
                                            .format(COMPACT_FORMAT),
                                    )
                            })),
                    )
                    .child(
                        html::tag()
                            .look(cn([plot_look(), plot_style_look()]))
                            .role(Role::Slider)
                            .tabindex(0)
                            .aria_label(
                                "Clicks by channel and month. The arrow keys read each month",
                            )
                            .aria_min_numeric_value(0f64)
                            .aria_max_numeric_value((last_month) as f64)
                            .aria_numeric_value((reading.shown_index) as f64)
                            .aria_value(caption.clone())
                            .on_mounted(move |event| reading.mount(event))
                            .on_pointer_move(move |event| reading.read_from_pointer(event))
                            .on_pointer_leave(move |_| reading.stop_reading())
                            .on_key_down(move |event| reading.read_from_keys(event))
                            .on_blur(move |_| reading.stop_reading())
                            .children((0..=GRID_STEPS).map(|step| {
                                div()
                                    .id(step)
                                    .look(cn([
                                        Look::new()
                                            .hairline_t()
                                            .border_color(theme().border)
                                            .pointer_events_none()
                                            .absolute()
                                            .left_0()
                                            .right_0(),
                                        grid_style_of(step),
                                    ]))
                                    .data("aria-hidden", true)
                            }))
                            .children(bar_specs.into_iter().map(|spec| {
                                div()
                                    .id(spec.key.clone())
                                    .look(spec.place)
                                    .data("aria-hidden", true)
                                    .child(div().look(cn([
                                        bar_look_of(is_reading, spec.slot, read_slot),
                                        spec.color,
                                    ])))
                            })),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .relative()
                                    .col_start(2)
                                    .mt_2()
                                    .h_4()
                                    .text_size(px(11.0)),
                            )
                            .data("aria-hidden", true)
                            .children(month_labels.into_iter().map(|month| {
                                div()
                                    .id(month.label)
                                    .look(cn([month.look.clone(), month.style.clone()]))
                                    .child(month.label)
                            })),
                    ),
            )
            .child(
                div().look(Look::new().sr_only()).child(
                    html::table()
                        .child(html::caption().child("Clicks by channel and month"))
                        .child(
                            html::table_part().child(
                                html::table_row()
                                    .child(html::table_cell().child("Month"))
                                    .children(CHANNELS.iter().map(|channel| {
                                        html::table_cell().key(channel.name).child(channel.name)
                                    })),
                            ),
                        )
                        .child(html::table_part().children(present_rows.into_iter().map(
                            |(label, figures)| {
                                html::table_row()
                                    .key(label)
                                    .child(html::table_cell().child(label))
                                    .children(CHANNELS.iter().zip(figures).map(
                                        |(channel, figure)| {
                                            html::table_cell().key(channel.name).child(figure)
                                        },
                                    ))
                            },
                        ))),
                ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_x_4()
                            .gap_y_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .role(Role::List)
                    .children(CHANNELS.iter().map(|channel| {
                        div()
                            .id(channel.name)
                            .look(Look::new().flex().items_center().gap_1p5())
                            .child(
                                div()
                                    .look(cn([
                                        Look::new().size_2().rounded_full(),
                                        color_style_of(channel.series),
                                    ]))
                                    .data("aria-hidden", true),
                            )
                            .child(channel.name)
                    })),
            )
    }
}
