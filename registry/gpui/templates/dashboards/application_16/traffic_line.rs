use gpui::Role;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, paint};

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::chat_motion::Swap;

use super::chart_card::ChartCard;
use super::chart_math::{
    GRID_STEPS, area_path_of, line_path_of, nice_scale_of, points_of, share_of,
};
use super::format::{COMPACT_FORMAT, COUNT_FORMAT, format_count};
use super::morph_path::morph_path;
use super::period_data::{PeriodData, TRAFFIC_POINTS};
use super::use_reading::{ReadingMode, use_reading};

const PLOT_HEIGHT: f64 = 176.0;

fn plot_style_look() -> Look {
    Look::new().h(px(176.0))
}

const VIEW_BOX: &str = "0 0 1000 176";

const MIDDLE_POINT: usize = TRAFFIC_POINTS / 2;

fn line_stroke_look() -> Look {
    Look::new().fill_none().stroke_width(px(2.0))
}

fn guide_look() -> Look {
    Look::new()
        .pointer_events_none()
        .absolute()
        .top_0()
        .bottom_0()
        .left_0()
        .w_0()
        .transition(Moves::OPACITY | Moves::SIZE, 150, Curve::OutStrong)
}

fn plot_look() -> Look {
    Look::new()
        .container()
        .relative()
        .rounded(theme().radius_md)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn grid_top_of(step: usize) -> f64 {
    let share = step as f64 / GRID_STEPS as f64;
    PLOT_HEIGHT - share * PLOT_HEIGHT
}

fn top_style_of(top: f64) -> Look {
    if top == 0.0 {
        return Look::new().top_0();
    }
    Look::new().top(px(top as f32))
}

fn grid_style_of(step: usize) -> Look {
    let top = grid_top_of(step);
    top_style_of(top)
}

fn readout_look_of(is_reading: bool) -> Look {
    if is_reading {
        return Look::new().opacity(1.0);
    }
    Look::new().opacity(0.0)
}

fn reading_caption_of(
    is_reading: bool,
    data: &PeriodData,
    label: &str,
    current: f64,
    previous: f64,
) -> String {
    if !is_reading {
        return data.visits_change.clone();
    }
    let current_text = format_count(current);
    let previous_text = format_count(previous);
    format!("{label}: {current_text} a day, {previous_text} before")
}

fn largest_of(data: &PeriodData) -> f64 {
    let mut largest = f64::NEG_INFINITY;
    for value in &data.traffic {
        largest = largest.max(*value);
    }
    for value in &data.previous_traffic {
        largest = largest.max(*value);
    }
    largest
}

fn top_of(value: f64, max: f64) -> f64 {
    let share = share_of(value, max);
    PLOT_HEIGHT - share * PLOT_HEIGHT
}

pub struct TrafficLine {
    key: Key,
    data: &'static PeriodData,
}

component!(TrafficLine);

#[allow(dead_code)]
impl TrafficLine {
    #[track_caller]
    pub fn new(data: &'static PeriodData) -> Self {
        Self {
            key: Key::here(),
            data,
        }
    }
}

impl RenderOnce for TrafficLine {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { data, .. } = self;

        let reading = use_reading(window, cx, TRAFFIC_POINTS, ReadingMode::Point);
        let largest = largest_of(data);
        let scale = nice_scale_of(largest);
        let current_points = points_of(&data.traffic, scale.max, PLOT_HEIGHT);
        let previous_points = points_of(&data.previous_traffic, scale.max, PLOT_HEIGHT);
        let index = reading.shown_index;
        let is_reading = reading.is_reading;
        let current = data.traffic[index].round();
        let previous = data.previous_traffic[index].round();
        let label = data.bucket_labels[index].clone();
        let caption = reading_caption_of(is_reading, data, &label, current, previous);
        let last_point = TRAFFIC_POINTS - 1;
        let guide_share = index as f64 / last_point as f64;
        let guide_style = Look::new().left(relative(guide_share as f32));
        let readout_look = readout_look_of(is_reading);
        let own_guide_look = cn([guide_look(), readout_look]);
        let current_top = top_of(current, scale.max);
        let previous_top = top_of(previous, scale.max);
        let current_text = format_count(current);
        let previous_text = format_count(previous);
        let spoken =
            format!("{label}, {current_text} visits a day, {previous_text} in the period before");
        let reference_label = format!("The {} months before", data.months);
        let area = area_path_of(&current_points, PLOT_HEIGHT);
        let previous_line = line_path_of(&previous_points);
        let current_line = line_path_of(&current_points);
        let previous_look = cn([
            line_stroke_look(),
            Look::new()
                .stroke(theme().foreground.opacity(0.4))
                .stroke_dash(&[4.0, 4.0]),
        ]);
        let current_look = cn([line_stroke_look(), Look::new().stroke(theme().primary)]);
        let first_label = data.bucket_labels[0].clone();
        let middle_label = data.bucket_labels[MIDDLE_POINT].clone();
        let last_label = data.bucket_labels[last_point].clone();
        ChartCard::new()
            .title("Traffic")
            .section("traffic")
            .description(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Average visits per day")
                    .into_any_element(),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(Look::new().flex().items_baseline().gap_1p5())
                            .child(
                                MotionNumber::new()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .value(data.total_visits)
                                    .format(COUNT_FORMAT),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0)),
                                    )
                                    .child("visits"),
                            ),
                    )
                    .when(!is_reading, |parent| {
                        parent.child(
                            Swap::new()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .swap_key(caption.clone())
                                .content({
                                    let caption = caption.clone();
                                    move || caption.clone()
                                }),
                        )
                    })
                    .when(is_reading, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(caption),
                        )
                    }),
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
                            .aria_label("Visits per day. The arrow keys read each point")
                            .aria_min_numeric_value(0f64)
                            .aria_max_numeric_value((last_point) as f64)
                            .aria_numeric_value((index) as f64)
                            .aria_value(spoken)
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
                            .child(
                                paint::vector_in(VIEW_BOX)
                                    .look(
                                        Look::new()
                                            .pointer_events_none()
                                            .absolute()
                                            .inset_0()
                                            .size_full()
                                            .overflow_visible(),
                                    )
                                    .data("aria-hidden", true)
                                    .stretched()
                                    .shapes(morph_path(
                                        window,
                                        cx,
                                        area,
                                        Look::new().fill(theme().primary.opacity(0.1)),
                                    ))
                                    .shapes(morph_path(window, cx, previous_line, previous_look))
                                    .shapes(morph_path(window, cx, current_line, current_look)),
                            )
                            .child(
                                div()
                                    .look(cn([own_guide_look, guide_style]))
                                    .data("aria-hidden", true)
                                    .child(
                                        div().look(
                                            Look::new()
                                                .bg(theme().foreground.opacity(0.15))
                                                .absolute()
                                                .top_0()
                                                .bottom_0()
                                                .w_px()
                                                .translate_x(relative(-0.5)),
                                        ),
                                    )
                                    .child(
                                        div().look(cn([
                                            Look::new()
                                                .bg(theme().foreground.opacity(0.4))
                                                .ring(px(2.0), theme().card)
                                                .absolute()
                                                .size_2()
                                                .translate(relative(-0.5), relative(-0.5))
                                                .rounded_full(),
                                            top_style_of(previous_top),
                                        ])),
                                    )
                                    .child(
                                        div().look(cn([
                                            Look::new()
                                                .bg(theme().primary)
                                                .ring(px(2.0), theme().card)
                                                .absolute()
                                                .size_2p5()
                                                .translate(relative(-0.5), relative(-0.5))
                                                .rounded_full(),
                                            top_style_of(current_top),
                                        ])),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .col_start(2)
                                    .mt_2()
                                    .flex()
                                    .h_4()
                                    .justify_between()
                                    .text_size(px(11.0))
                                    .tabular(),
                            )
                            .data("aria-hidden", true)
                            .child(
                                Swap::new()
                                    .swap_key(first_label.clone())
                                    .content(move || first_label.clone()),
                            )
                            .child(
                                Swap::new()
                                    .swap_key(middle_label.clone())
                                    .content(move || middle_label.clone()),
                            )
                            .child(
                                Swap::new()
                                    .swap_key(last_label.clone())
                                    .content(move || last_label.clone()),
                            ),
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
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().primary)
                                            .h_0p5()
                                            .w_4()
                                            .rounded_full(),
                                    )
                                    .data("aria-hidden", true),
                            )
                            .child("This period"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .border_color(theme().foreground.opacity(0.4))
                                            .w_4()
                                            .border_t_2()
                                            .border_dashed(),
                                    )
                                    .data("aria-hidden", true),
                            )
                            .child(
                                Swap::new()
                                    .swap_key(reference_label.clone())
                                    .content(move || reference_label.clone()),
                            ),
                    ),
            )
    }
}
