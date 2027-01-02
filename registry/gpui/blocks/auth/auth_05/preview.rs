use gpui::Role;
use ndekoui_gpui::icons::{BriefcaseIcon, CalendarIcon, GaugeIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::wash::{Wash, WashShape};

use super::data::{FIGURES, JOBS, PRODUCT_NAME, SHIFTS, VIEWS, WEEK};

fn aside_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .relative()
        .hidden()
        .min_h(rems(44.0))
        .overflow_hidden()
        .rounded(theme().radius_2xl)
        .lg(|look| look.flex().flex_col().justify_between())
}

fn stage_look() -> Look {
    Look::new()
        .pointer_events_none()
        .absolute()
        .top_40()
        .left(rems(3.5))
        .w(rems(50.0))
        .select_none()
}

fn window_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .h(rems(33.0))
        .origin(0.0, 0.0)
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .shadow_css(&[
            BoxShadow::new(px(0.0), px(20.0), black().opacity(0.08))
                .blur_radius(px(25.0))
                .spread_radius(px(-5.0)),
            BoxShadow::new(px(0.0), px(8.0), black().opacity(0.08))
                .blur_radius(px(10.0))
                .spread_radius(px(-6.0)),
        ])
}

fn panel_look() -> Look {
    Look::new()
        .flex()
        .flex_col()
        .gap_4()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.starting(|look| look.translate_y(px(0.0))))
        .starting(|look| look.translate_y(rems(0.5)).opacity(0.0))
}

fn tile_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.035))
        .rounded(theme().radius_lg)
        .p_3p5()
}

fn nav_look_of(is_active: bool) -> Look {
    if is_active {
        return Look::new()
            .bg(theme().foreground.opacity(0.06))
            .text_color(theme().foreground)
            .flex()
            .items_center()
            .gap_2p5()
            .rounded(theme().radius_md)
            .px_2p5()
            .py_2()
            .text_size(px(13.0))
            .font_weight(FontWeight::MEDIUM)
            .transition(Moves::COLORS, 150, Curve::Default);
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_md)
        .px_2p5()
        .py_2()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn badge_of(status: &str) -> BadgeVariant {
    match status {
        "On site" => BadgeVariant::Info,
        "Done" => BadgeVariant::Success,
        _ => BadgeVariant::Secondary,
    }
}

fn nav_icon_of(view: &str) -> AnyElement {
    match view {
        "Overview" => GaugeIcon::new()
            .look(Look::new().size_4())
            .into_any_element(),
        "Schedule" => CalendarIcon::new()
            .look(Look::new().size_4())
            .into_any_element(),
        _ => BriefcaseIcon::new()
            .look(Look::new().size_4())
            .into_any_element(),
    }
}

fn segments_of() -> Vec<Segment> {
    let segments = VIEWS.iter().map(|view| Segment::new(*view, *view));
    segments.collect()
}

struct OverviewPanel {
    key: Key,
}

component!(OverviewPanel);

impl OverviewPanel {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for OverviewPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(panel_look())
            .child(
                div()
                    .look(Look::new().grid().grid_cols(3).gap_3())
                    .children(FIGURES.into_iter().map(|figure| {
                        div()
                            .id(figure.label)
                            .look(tile_look())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(figure.label),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .mt_1()
                                            .text_xl()
                                            .line_height(rems(1.75))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .tabular(),
                                    )
                                    .child(figure.value),
                            )
                    })),
            )
            .child(
                div()
                    .look(tile_look())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Crew hours booked"),
                    )
                    .child(
                        div()
                            .look(Look::new().mt_4().flex().h(rems(11.0)).items_end().gap_3())
                            .children(WEEK.into_iter().map(|load| {
                                div()
                                    .id(load.day)
                                    .look(
                                        Look::new()
                                            .flex()
                                            .h_full()
                                            .flex_1()
                                            .flex_col()
                                            .justify_end()
                                            .gap_2(),
                                    )
                                    .child(
                                        div().look(cn([
                                            Look::new()
                                                .bg(theme().primary.opacity(0.7))
                                                .rounded(theme().radius_sm),
                                            Look::new().h(relative(load.share as f32 / 100.0)),
                                        ])),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_center()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(load.day),
                                    )
                            })),
                    ),
            )
    }
}

struct SchedulePanel {
    key: Key,
}

component!(SchedulePanel);

impl SchedulePanel {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SchedulePanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(panel_look())
            .children(SHIFTS.into_iter().map(|shift| {
                div()
                    .id(shift.crew)
                    .look(Look::new().flex().items_center().gap_4())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .w_24()
                                    .flex_shrink_0()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(shift.crew),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.035))
                                    .relative()
                                    .h_12()
                                    .flex_1()
                                    .rounded(theme().radius_lg),
                            )
                            .child(
                                div()
                                    .look(cn([
                                        Look::new()
                                            .bg(theme().primary.opacity(0.15))
                                            .text_color(theme().primary_ink)
                                            .absolute()
                                            .top_1p5()
                                            .bottom_1p5()
                                            .flex()
                                            .items_center()
                                            .truncate()
                                            .rounded(theme().radius_md)
                                            .px_2p5()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .font_weight(FontWeight::MEDIUM),
                                        Look::new()
                                            .left(relative(shift.start as f32 / 100.0))
                                            .w(relative(shift.length as f32 / 100.0)),
                                    ]))
                                    .child(shift.job),
                            ),
                    )
            }))
    }
}

struct JobsPanel {
    key: Key,
}

component!(JobsPanel);

impl JobsPanel {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for JobsPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(panel_look())
            .children(JOBS.into_iter().map(|job| {
                div()
                    .id(job.title)
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.035))
                            .flex()
                            .items_center()
                            .gap_3()
                            .rounded(theme().radius_lg)
                            .p_3(),
                    )
                    .child(Avatar::new().seed(job.owner))
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(job.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(job.owner),
                            ),
                    )
                    .child(Badge::new().variant(badge_of(job.status)).child(job.status))
            }))
    }
}

pub struct ProductPreview {
    key: Key,
}

component!(ProductPreview);
ndekoui_gpui::default_new!(ProductPreview);

#[allow(dead_code)]
impl ProductPreview {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ProductPreview {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let view = use_signal(window, cx, || VIEWS[0].to_string());
        let current = view();
        let panel = match current.as_str() {
            "Overview" => OverviewPanel::new().into_any_element(),
            "Schedule" => SchedulePanel::new().into_any_element(),
            _ => JobsPanel::new().into_any_element(),
        };
        div()
            .look(aside_look())
            .role(Role::Complementary)
            .aria_label(format!("A look at {PRODUCT_NAME}"))
            .child(Wash::new().shape(WashShape::Cover))
            .child(
                div().look(Look::new().max_w(rems(28.0)).p_10()).child(
                    div()
                        .look(
                            Look::new()
                                .text_xl()
                                .line_height(rems(1.75))
                                .font_weight(FontWeight::SEMIBOLD)
                                .balance(),
                        )
                        .child("Every crew, job and quote of the week on one board"),
                ),
            )
            .child(
                div().look(stage_look()).data("aria-hidden", true).child(
                    div()
                        .look(window_look())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .bg(theme().sidebar)
                                        .flex()
                                        .w(rems(11.0))
                                        .flex_shrink_0()
                                        .flex_col()
                                        .gap_1()
                                        .p_3(),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .px_2p5()
                                                .pt_1()
                                                .pb_3()
                                                .text_size(px(13.0))
                                                .font_weight(FontWeight::SEMIBOLD),
                                        )
                                        .child(PRODUCT_NAME),
                                )
                                .children(VIEWS.into_iter().map(|item| {
                                    div()
                                        .id(item)
                                        .look(nav_look_of(item == current))
                                        .child(nav_icon_of(item))
                                        .child(item)
                                })),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .min_w_0()
                                        .flex_1()
                                        .flex_col()
                                        .gap_5()
                                        .p_6(),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_sm()
                                                .line_height(rems(1.25))
                                                .font_weight(FontWeight::SEMIBOLD),
                                        )
                                        .child(current.clone()),
                                )
                                .child(panel),
                        ),
                ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .gradient(
                                0.0,
                                &[
                                    (theme().background.opacity(0.9), 0.0),
                                    (theme().background.opacity(0.0), 1.0),
                                ],
                            )
                            .relative()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_4()
                            .p_6(),
                    )
                    .child(
                        Segments::new()
                            .look(Look::new().bg(theme().card))
                            .value(current.clone())
                            .segments(segments_of())
                            .on_value_change(move |next: String| view.set(next))
                            .label("Part of the app shown"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Illustrative figures"),
                    ),
            )
    }
}
