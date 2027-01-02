use ndekoui_gpui::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_gpui::paint::Shape;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, paint};

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chip::Chip;
use crate::components::ui::kbd::Kbd;
use crate::components::ui::switch::Switch;

use super::data::{DayHours, FeatureId, HOURS_BY_DAY, MINI_LANES, RULE, TIMELINE_BARS, WEEK_DAYS};

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_lg)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.05)))
}

fn lane_card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .rounded(theme().radius_lg)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.06)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.05)))
}

#[derive(Clone)]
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

fn runs_label_of(count: i32) -> String {
    if count == 1 {
        return "Ran once this week".to_string();
    }
    format!("Ran {count} times this week")
}

struct BarGeometry {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    center: f64,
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
    let plot_height = f64::from(plot_height_of());
    let offset = plot_height * (1.0 - ratio);
    f64::from(CHART.top) + offset
}

fn grid_hours_of() -> Vec<i32> {
    let mut grid_hours = Vec::new();
    let mut hours = 0;
    while hours <= CHART.max_hours {
        grid_hours.push(hours);
        hours += CHART.grid_step;
    }
    grid_hours
}

fn bar_geometry_of(entry: &DayHours, index: usize) -> BarGeometry {
    let slot_width = f64::from(plot_width_of()) / HOURS_BY_DAY.len() as f64;
    let width = slot_width * CHART.bar_ratio;
    let slot_start = f64::from(CHART.left) + slot_width * index as f64;
    let center = slot_start + slot_width / 2.0;
    let y = y_of(entry.hours);
    BarGeometry {
        x: center - width / 2.0,
        y,
        width,
        height: y_of(0.0) - y,
        center,
    }
}

fn chart_label(x: f64, y: f64, anchor: &str, words: &str) -> Shape {
    paint::text(x as f32, y as f32, 10.0, words)
        .look(Look::new().fill(theme().muted_foreground))
        .attribute("text-anchor", anchor)
}

fn grid_line(hours: i32) -> [Shape; 2] {
    let y = y_of(f64::from(hours));
    let left = CHART.left as f32;
    let right = (CHART.width - CHART.right) as f32;
    let line = paint::line((left, y as f32), (right, y as f32))
        .look(Look::new().stroke(theme().border).stroke_width(px(1.0)))
        .attribute("vector-effect", "non-scaling-stroke");
    let tick_x = f64::from(CHART.left - 6);
    let tick = chart_label(tick_x, y, "end", &format!("{hours}h"))
        .attribute("dominant-baseline", "middle");
    [line, tick]
}

fn day_bar(entry: &DayHours, index: usize) -> [Shape; 2] {
    let bar = bar_geometry_of(entry, index);
    let shape = paint::rect(
        bar.x as f32,
        bar.y as f32,
        bar.width as f32,
        bar.height as f32,
        5.0,
    )
    .look(Look::new().fill(theme().primary));
    let label_y = f64::from(CHART.height - 8);
    [shape, chart_label(bar.center, label_y, "middle", entry.day)]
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

fn preview_by_id_entry_of(preview_by_id_entry: FeatureId) -> AnyElement {
    match preview_by_id_entry {
        FeatureId::Boards => BoardsPreview::new().into_any_element(),
        FeatureId::Timeline => TimelinePreview::new().into_any_element(),
        FeatureId::Automations => AutomationsPreview::new().into_any_element(),
        FeatureId::Reports => ReportsPreview::new().into_any_element(),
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

struct BoardsPreview {
    key: Key,
}

component!(BoardsPreview);

impl BoardsPreview {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for BoardsPreview {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .grid()
                    .grid_cols(3)
                    .gap_2()
                    .sm(|look| look.gap_3()),
            )
            .children(MINI_LANES.iter().map(|lane| {
                div()
                    .id(lane.title)
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.03))
                            .flex()
                            .min_w_0()
                            .flex_col()
                            .gap_2()
                            .rounded(theme().radius_lg)
                            .p_1p5()
                            .sm(|look| look.p_2()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_1()
                                    .px_1()
                                    .pt_0p5(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(lane.title),
                            )
                            .child(Kbd::new().child(lane.cards.len().to_string())),
                    )
                    .children(lane.cards.iter().map(|card| {
                        div()
                            .id(card.title)
                            .look(cn([
                                lane_card_look(),
                                Look::new().flex().flex_col().gap_2().p_2(),
                            ]))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .line_clamp(2)
                                            .text_xs()
                                            .line_height(relative(1.375))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(card.title),
                            )
                            .child(
                                Badge::new()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .variant(BadgeVariant::Secondary)
                                    .child(card.label),
                            )
                    }))
            }))
    }
}

struct TimelinePreview {
    key: Key,
}

component!(TimelinePreview);

impl TimelinePreview {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TimelinePreview {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(
                div()
                    .look(Look::new().grid().grid_cols(5).gap_1p5())
                    .children(WEEK_DAYS.iter().copied().map(|day| {
                        div()
                            .id(day)
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .px_1()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(day)
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.03))
                            .grid()
                            .grid_cols(5)
                            .gap_x_1p5()
                            .gap_y_2()
                            .rounded(theme().radius_lg)
                            .p_1p5(),
                    )
                    .children(TIMELINE_BARS.iter().map(|bar| {
                        div()
                            .id(bar.title)
                            .look(
                                Look::new()
                                    .col_start(bar.start_day)
                                    .col_span(bar.day_count)
                                    .chip_3d(theme().primary)
                                    .flex()
                                    .h_8()
                                    .min_w_0()
                                    .items_center()
                                    .rounded(theme().radius_md)
                                    .px_2p5()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(div().look(Look::new().truncate()).child(bar.title))
                            .into_any_element()
                    })),
            )
    }
}

struct AutomationsPreview {
    key: Key,
}

component!(AutomationsPreview);

impl AutomationsPreview {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AutomationsPreview {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = cn([
            card_look(),
            Look::new()
                .flex()
                .flex_col()
                .gap_4()
                .rounded(theme().radius_xl)
                .p_4(),
        ]);
        let aria_label = format!("Turn {} on or off", RULE.name);
        let text = runs_label_of(RULE.runs_this_week);
        div()
            .look(look)
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(RULE.name),
                    )
                    .child(Switch::new().default_checked(true).aria_label(aria_label)),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2p5().text_size(px(13.0)))
                    .child(
                        div()
                            .look(Look::new().flex().flex_wrap().items_center().gap_2())
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground).w_12())
                                    .child("When"),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_wrap().items_center().gap_1p5())
                                    .child(
                                        Badge::new()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .variant(BadgeVariant::Secondary)
                                            .child(RULE.trigger_field),
                                    )
                                    .child("is")
                                    .child(
                                        Chip::new()
                                            .color(theme().success)
                                            .child(RULE.trigger_value),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_wrap().items_center().gap_2())
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground).w_12())
                                    .child("Then"),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_wrap().items_center().gap_1p5())
                                    .child(RULE.action)
                                    .child(
                                        Badge::new()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .variant(BadgeVariant::Secondary)
                                            .child(RULE.channel),
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(text),
            )
    }
}

struct ReportsPreview {
    key: Key,
}

component!(ReportsPreview);

impl ReportsPreview {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ReportsPreview {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let view_box = format!("0 0 {} {}", CHART.width, CHART.height);
        let total_hours = total_hours_of(HOURS_BY_DAY);
        let look = cn([
            card_look(),
            Look::new()
                .flex()
                .flex_col()
                .gap_3()
                .rounded(theme().radius_xl)
                .p_4(),
        ]);
        let text = hours_label_of(total_hours);
        div()
            .look(look)
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Hours this week"),
                            )
                            .child(
                                html::inline()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(text)
                                    .child(" logged"),
                            ),
                    )
                    .child(
                        Badge::new()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .variant(BadgeVariant::Secondary)
                            .child("Illustrative"),
                    ),
            )
            .child(
                paint::vector_in(&view_box)
                    .look(Look::new().h_auto().w_full())
                    .shapes(grid_hours_of().into_iter().flat_map(grid_line))
                    .shapes(
                        HOURS_BY_DAY
                            .iter()
                            .enumerate()
                            .flat_map(|(index, entry)| day_bar(entry, index)),
                    ),
            )
            .child(
                div().look(Look::new().sr_only()).child(
                    html::table()
                        .child(
                            html::caption().child("Hours logged per day this week, illustrative"),
                        )
                        .child(
                            html::table_part().child(
                                html::table_row()
                                    .child(html::table_cell().child("Day"))
                                    .child(html::table_cell().child("Hours")),
                            ),
                        )
                        .child(
                            html::table_part().children(HOURS_BY_DAY.iter().map(|entry| {
                                html::table_row()
                                    .key(entry.day)
                                    .child(html::table_cell().child(entry.day))
                                    .child(html::table_cell().child(hours_label_of(entry.hours)))
                            })),
                        ),
                ),
            )
    }
}

pub struct FeaturePreview {
    key: Key,
    id: FeatureId,
}

component!(FeaturePreview);

#[allow(dead_code)]
impl FeaturePreview {
    #[track_caller]
    pub fn new(id: FeatureId) -> Self {
        Self {
            key: Key::here(),
            id,
        }
    }
}

impl RenderOnce for FeaturePreview {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { id, .. } = self;

        preview_by_id_entry_of(id)
    }
}
