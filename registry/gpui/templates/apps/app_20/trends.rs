use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use super::model::{Journal, TrendBar, column_of, height_of};

fn metric_look() -> Look {
    Look::new()
        .h_8()
        .flex_shrink_0()
        .cursor_pointer()
        .rounded_full()
        .px_3()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn column_look() -> Look {
    Look::new()
        .block()
        .h_full()
        .w_full()
        .max_w_9()
        .origin(0.5, 1.0)
        .rounded_t(theme().radius_md)
        .transition(Moves::MOVE | Moves::COLORS, 300, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

fn metric_look_of(is_shown: bool) -> Look {
    if is_shown {
        return Look::new().bg(theme().foreground.opacity(0.07));
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
}

fn column_look_of(is_met: bool) -> Look {
    if is_met {
        return Look::new().bg(theme().primary);
    }
    Look::new().bg(theme().primary.opacity(0.35))
}

struct MetricButton {
    key: Key,
    label: &'static str,
    metric: Option<usize>,
    journal: Signal<Journal>,
}

component!(MetricButton);

impl MetricButton {
    #[track_caller]
    pub fn new(journal: Signal<Journal>) -> Self {
        Self {
            key: Key::here(),
            label: "",
            metric: None,
            journal,
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn metric(mut self, metric: usize) -> Self {
        self.metric = Some(metric);
        self
    }
}

impl RenderOnce for MetricButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            metric,
            journal,
            ..
        } = self;

        let journal = journal;
        let is_shown = journal.read().metric == metric;
        html::button()
            .look(cn([metric_look(), metric_look_of(is_shown)]))
            .aria_pressed(is_shown)
            .on_click(move |_| journal.write().metric = metric)
            .child(label)
    }
}

struct Column {
    key: Key,
    bar: TrendBar,
}

component!(Column);

impl Column {
    #[track_caller]
    pub fn new(bar: TrendBar) -> Self {
        Self {
            key: Key::here(),
            bar,
        }
    }
}

impl RenderOnce for Column {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { bar, .. } = self;

        let initial = &bar.name[..1];
        div()
            .look(
                Look::new()
                    .group("group")
                    .relative()
                    .flex()
                    .h_full()
                    .min_w_0()
                    .flex_1()
                    .flex_col()
                    .items_center(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().popover)
                            .text_color(theme().popover_foreground)
                            .ring(theme().hairline, theme().border)
                            .pointer_events_none()
                            .absolute()
                            .top_neg_7()
                            .z(10)
                            .rounded(theme().radius_md)
                            .px_2()
                            .py_1()
                            .text_xs()
                            .line_height(rems(1.0))
                            .whitespace_nowrap()
                            .tabular()
                            .opacity(0.0)
                            .transition(Moves::OPACITY, 150, Curve::Default)
                            .group_hover("group", |look| look.opacity(1.0)),
                    )
                    .data("aria-hidden", true)
                    .child(bar.value.clone()),
            )
            .child(
                div()
                    .look(Look::new().sr_only())
                    .child(format!("{}, {}", bar.name, bar.value)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_0()
                            .w_full()
                            .flex_1()
                            .justify_center(),
                    )
                    .data("aria-hidden", true)
                    .child(div().look(cn([
                        cn([column_look(), column_look_of(bar.is_met)]),
                        column_of(bar.share),
                    ]))),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .h_6()
                            .pt_1p5()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .data("aria-hidden", true)
                    .child(initial.to_string()),
            )
    }
}

pub struct Trends {
    key: Key,
    journal: Signal<Journal>,
}

component!(Trends);

#[allow(dead_code)]
impl Trends {
    #[track_caller]
    pub fn new(journal: Signal<Journal>) -> Self {
        Self {
            key: Key::here(),
            journal,
        }
    }
}

impl RenderOnce for Trends {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { journal, .. } = self;

        let bars = journal.read().bars();
        let habits = journal.read().habits;
        let average = journal.read().average_text();
        let change = journal.read().change_text();
        let target_share = journal.read().target_share();
        let target = journal.read().metric_target().unwrap_or_default();
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .flex_col()
                    .gap_5()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .role(Role::Region)
            .aria_label("Trends")
            .child(
                div()
                    .look(Look::new().mx_neg_1().flex().flex_wrap().gap_1().p_1())
                    .role(Role::Group)
                    .aria_label("What to show")
                    .child(
                        MetricButton::new(journal)
                            .label("Sleep")
                            .when_some(None, |parent, metric| parent.metric(metric)),
                    )
                    .children(habits.into_iter().enumerate().map(|(index, habit)| {
                        MetricButton::new(journal)
                            .key(index)
                            .label(habit.name)
                            .metric(index)
                    })),
            )
            .child(
                div()
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_2xl()
                                    .line_height(rems(2.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .tabular(),
                            )
                            .child(average),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child(format!("A day on average, last 7 days. {change}.")),
                    ),
            )
            .child(
                div()
                    .look(Look::new().relative().mt_4().h_56())
                    .when_some(target_share, |parent, share| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .pointer_events_none()
                                        .absolute()
                                        .left_0()
                                        .right_0()
                                        .top_0()
                                        .bottom_6()
                                        .z(10),
                                )
                                .data("aria-hidden", true)
                                .child(
                                    div()
                                        .look(cn([
                                            Look::new()
                                                .border_color(theme().foreground.opacity(0.25))
                                                .absolute()
                                                .left_0()
                                                .right_0()
                                                .border_t_1()
                                                .border_dashed(),
                                            height_of(share),
                                        ]))
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .bg(theme().card)
                                                        .text_color(theme().muted_foreground)
                                                        .absolute()
                                                        .right_0()
                                                        .top_neg_2()
                                                        .pl_2()
                                                        .text_xs()
                                                        .line_height(rems(1.0))
                                                        .tabular(),
                                                )
                                                .child(format!("Goal {target}")),
                                        ),
                                ),
                        )
                    })
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .h_full()
                                    .gap_1()
                                    .at_container(px(768.0), |look| look.gap_2()),
                            )
                            .role(Role::List)
                            .aria_label("Last 14 days")
                            .children(
                                bars.into_iter()
                                    .map(|bar| Column::new(bar.clone()).key(bar.day)),
                            ),
                    ),
            )
    }
}
