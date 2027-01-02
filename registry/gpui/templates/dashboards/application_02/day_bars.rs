use gpui::Role;
use ndekoui_gpui::css::css_length;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use super::chart_kit::{
    ChartBubble, bubble_align_of, column_center_of, nice_scale, percent_of, px_of, use_active_index,
};
use super::weekly_figures::{DayBar, format_duration};

const PLOT_HEIGHT: f64 = 180.0;

fn plot_style_look() -> Look {
    Look::new().h(px(180.0))
}

const MAX_LINES: f64 = 4.0;

const EMPTY_SCALE_HOURS: f64 = 8.0;

const STUB_PX: f64 = 3.0;

const BUBBLE_GAP_PX: f64 = 8.0;

const MINUTES_PER_HOUR: f64 = 60.0;

const MOVE_MS: u64 = 300;

fn bar_look() -> Look {
    Look::new()
        .absolute()
        .inset_0()
        .rounded_t(px(5.0))
        .transition(Moves::OPACITY, 150, Curve::Default)
}

fn axis_label_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex_1()
        .text_center()
        .text_size(px(11.0))
        .whitespace_nowrap()
        .tabular()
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

fn bar_style_of(ratio: f64) -> Look {
    let hidden_share = 1.0 - ratio;
    Look::new()
        .translate_y(relative(hidden_share as f32))
        .transition(Moves::MOVE | Moves::OPACITY, MOVE_MS, Curve::InOutStrong)
}

fn tick_top_of(tick_hours: f64, top_hours: f64) -> f64 {
    let ratio = tick_hours / top_hours;
    let from_bottom = ratio * PLOT_HEIGHT;
    PLOT_HEIGHT - from_bottom
}

fn tick_style_of(tick_hours: f64, top_hours: f64) -> Look {
    let top = tick_top_of(tick_hours, top_hours);
    let top_px = px_of(top);
    Look::new().top(css_length(&top_px))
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

fn tone_of(is_empty_day: bool) -> Look {
    if is_empty_day {
        return Look::new().bg(theme().foreground.opacity(0.15));
    }
    Look::new().bg(theme().primary)
}

fn dimmed_look_of(is_dimmed: bool) -> Look {
    if is_dimmed {
        return Look::new().opacity(0.55);
    }
    Look::new()
}

fn axis_look_of(is_today: bool) -> Look {
    if is_today {
        return cn([
            axis_label_look(),
            Look::new()
                .text_color(theme().foreground)
                .font_weight(FontWeight::MEDIUM),
        ]);
    }
    axis_label_look()
}

fn is_dimmed_of(is_active: bool, shown_index: usize, index: usize) -> bool {
    let is_shown = index == shown_index;
    is_active && !is_shown
}

struct DayColumn {
    key: Key,
    bar: DayBar,
    is_dimmed: bool,
    top_minutes: f64,
}

component!(DayColumn);

impl DayColumn {
    #[track_caller]
    pub fn new(bar: DayBar) -> Self {
        Self {
            key: Key::here(),
            bar,
            is_dimmed: false,
            top_minutes: 0.0,
        }
    }

    pub fn is_dimmed(mut self, is_dimmed: bool) -> Self {
        self.is_dimmed = is_dimmed;
        self
    }

    pub fn top_minutes(mut self, top_minutes: f64) -> Self {
        self.top_minutes = top_minutes;
        self
    }
}

impl RenderOnce for DayColumn {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            bar,
            is_dimmed,
            top_minutes,
            ..
        } = self;

        let is_empty_day = bar.minutes == 0;
        let tone = tone_of(is_empty_day);
        let dimmed = dimmed_look_of(is_dimmed);
        let own_bar_look = cn([bar_look(), tone, dimmed]);
        let ratio = filled_ratio_of(&bar, top_minutes);
        let bar_style = bar_style_of(ratio);
        div()
            .look(Look::new().flex().flex_1().justify_center())
            .map(|parent| {
                if bar.is_ahead {
                    return parent.child(
                        div().look(
                            Look::new()
                                .hairline_border()
                                .border_color(theme().foreground.opacity(0.15))
                                .h_full()
                                .w(relative(0.56))
                                .max_w_10()
                                .rounded(theme().radius_md)
                                .border_dashed(),
                        ),
                    );
                }
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .relative()
                                .h_full()
                                .w(relative(0.56))
                                .max_w_10()
                                .overflow_hidden(),
                        )
                        .child(div().look(cn([own_bar_look, bar_style]))),
                )
            })
    }
}

pub struct DayBars {
    key: Key,
    title: String,
    bars: Vec<DayBar>,
    is_empty: bool,
    children: Vec<AnyElement>,
}

component!(DayBars);

#[allow(dead_code)]
impl DayBars {
    #[track_caller]
    pub fn new(bars: Vec<DayBar>) -> Self {
        Self {
            key: Key::here(),
            title: String::new(),
            bars,
            is_empty: false,
            children: Vec::new(),
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn is_empty(mut self, is_empty: bool) -> Self {
        self.is_empty = is_empty;
        self
    }
}

impl ParentElement for DayBars {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for DayBars {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            title,
            bars,
            is_empty,
            children,
            ..
        } = self;

        let count = bars.len();
        let scale_hours = scale_hours_of(&bars);
        let scale = nice_scale(scale_hours, MAX_LINES);
        let top_minutes = scale.top * MINUTES_PER_HOUR;
        let default_index = default_index_of(&bars);
        let reading = use_active_index(window, cx, count, default_index);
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
        div()
            .look(Look::new().flex().flex_col())
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .grid_columns(&[Track::Rem(2.5), Track::Fr(1.0)]),
                    )
                    .child(
                        div()
                            .look(cn([Look::new().relative(), plot_style_look()]))
                            .data("aria-hidden", true)
                            .children(scale.ticks.iter().map(|tick| {
                                div()
                                    .id(tick.to_string())
                                    .look(cn([
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .absolute()
                                            .right_2p5()
                                            .translate_y(relative(-0.5))
                                            .text_size(px(11.0))
                                            .tabular(),
                                        tick_style_of(*tick, scale.top),
                                    ]))
                                    .child(format!("{tick}h"))
                            })),
                    )
                    .child(
                        html::tag()
                            .look(cn([
                                Look::new()
                                    .relative()
                                    .rounded(theme().radius_md)
                                    .focus_visible(|look| {
                                        look.ring(px(3.0), theme().ring.opacity(0.25))
                                    }),
                                plot_style_look(),
                            ]))
                            .role(Role::Group)
                            .tabindex(0)
                            .aria_label(plot_label)
                            .on_mounted({
                                let reading = reading.clone();
                                move |event| reading.mount(event)
                            })
                            .on_pointer_move({
                                let reading = reading.clone();
                                move |event| reading.point_at(event)
                            })
                            .on_pointer_down({
                                let reading = reading.clone();
                                move |event| reading.point_at(event)
                            })
                            .on_pointer_leave({
                                let reading = reading.clone();
                                move |event| reading.leave(event)
                            })
                            .on_focus({
                                let reading = reading.clone();
                                move |_| reading.focus()
                            })
                            .on_blur({
                                let reading = reading.clone();
                                move |_| reading.blur()
                            })
                            .on_key_down(move |event| reading.step(event))
                            .children(scale.ticks.iter().map(|tick| {
                                div()
                                    .id(tick.to_string())
                                    .look(cn([
                                        Look::new()
                                            .hairline_t()
                                            .border_color(theme().border)
                                            .absolute()
                                            .left_0()
                                            .right_0(),
                                        tick_style_of(*tick, scale.top),
                                    ]))
                                    .data("aria-hidden", true)
                            }))
                            .child(
                                div()
                                    .look(Look::new().absolute().inset_0().flex())
                                    .data("aria-hidden", true)
                                    .children(bars.iter().enumerate().map(|(index, bar)| {
                                        DayColumn::new(bar.clone())
                                            .key(bar.label.clone())
                                            .is_dimmed(is_dimmed_of(is_active, shown_index, index))
                                            .top_minutes(top_minutes)
                                    })),
                            )
                            .when(is_empty, |parent| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .pointer_events_none()
                                                .absolute()
                                                .inset_0()
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .px_4()
                                                .text_center(),
                                        )
                                        .children(children),
                                )
                            })
                            .child(
                                ChartBubble::new(bubble_align)
                                    .left(shown_left)
                                    .top(bubble_top)
                                    .is_visible(is_active)
                                    .child(
                                        div()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .child(bubble_label),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .tabular(),
                                            )
                                            .child(bubble_value),
                                    ),
                            ),
                    )
                    .child(div().look(Look::new()).data("aria-hidden", true))
                    .child(
                        div()
                            .look(Look::new().mt_2().flex())
                            .data("aria-hidden", true)
                            .children(bars.iter().map(|bar| {
                                div()
                                    .id(bar.label.clone())
                                    .look(axis_look_of(bar.is_today))
                                    .child(bar.axis_label.clone())
                            })),
                    ),
            )
            .child(
                div()
                    .look(Look::new().sr_only())
                    .when(is_reading_by_keys, |parent| parent.child(reading_text)),
            )
            .child(
                div().look(Look::new().sr_only()).child(
                    html::table()
                        .child(html::caption().child(title))
                        .child(
                            html::table_part().child(
                                html::table_row()
                                    .child(html::table_cell().child("Day"))
                                    .child(html::table_cell().child("Tracked time")),
                            ),
                        )
                        .child(html::table_part().children(bars.iter().map(|bar| {
                            html::table_row()
                                .key(bar.label.clone())
                                .child(html::table_cell().child(bubble_label_of(bar)))
                                .child(html::table_cell().child(table_value_of(bar)))
                        }))),
                ),
            )
    }
}
