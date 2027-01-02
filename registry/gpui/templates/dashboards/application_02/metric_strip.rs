use ndekoui_gpui::prelude::*;
use ndekoui_gpui::tabs::{
    Tabs as TabsPrimitive, TabsIndicator as TabsIndicatorPrimitive, TabsList as TabsListPrimitive,
    TabsTab as TabsTabPrimitive,
};

use crate::components::core::motion_number::MotionNumber;

use super::data::{METRICS, MetricId};
use super::overview_figures::MetricFigure;

fn tab_look() -> Look {
    Look::new()
        .group("metric")
        .flex()
        .min_w_0()
        .cursor_pointer()
        .flex_col()
        .items_start()
        .gap_1()
        .rounded(theme().radius_lg)
        .px_3()
        .pt_2p5()
        .pb_3p5()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .sm(|look| look.px_4())
}

fn label_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 150, Curve::Default)
        .group_data("metric", "active", |look| {
            look.text_color(theme().foreground)
        })
}

fn indicator_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .pointer_events_none()
        .absolute()
        .top_0()
        .left_0()
        .h_0p5()
        .using(|look, vars| {
            look.w(vars.px("active-tab-width") + px(-24.0)).translate(
                vars.px("active-tab-left") + px(12.0),
                vars.px("active-tab-top") + vars.px("active-tab-height") + px(-2.0),
            )
        })
        .rounded_full()
        .transition(Moves::MOVE | Moves::SIZE, 300, Curve::OutQuint)
        .sm(|look| {
            look.using(|look, vars| {
                look.w(vars.px("active-tab-width") + px(-32.0))
                    .translate_x(vars.px("active-tab-left") + px(16.0))
            })
        })
}

fn metric_id_of(value: &str) -> Option<MetricId> {
    let metric = METRICS
        .iter()
        .find(|candidate| candidate.id.value() == value)?;
    Some(metric.id)
}

pub struct MetricStrip {
    key: Key,
    figures: Vec<MetricFigure>,
    value: MetricId,
    on_value_change: EventHandler<MetricId>,
}

component!(MetricStrip);

#[allow(dead_code)]
impl MetricStrip {
    #[track_caller]
    pub fn new(figures: Vec<MetricFigure>, value: MetricId) -> Self {
        Self {
            key: Key::here(),
            figures,
            value,
            on_value_change: Callback::new(|_| {}),
        }
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(MetricId) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }
}

impl RenderOnce for MetricStrip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            figures,
            value,
            on_value_change,
            ..
        } = self;

        let tab_value = value.value();
        let change_value = move |next_value: String| {
            let Some(metric_id) = metric_id_of(&next_value) else {
                return;
            };
            on_value_change.call(metric_id);
        };
        TabsPrimitive::new()
            .value(tab_value)
            .on_value_change(change_value)
            .child(
                TabsListPrimitive::new()
                    .look(
                        Look::new()
                            .relative()
                            .grid()
                            .grid_cols(2)
                            .gap_1()
                            .lg(|look| look.grid_cols(4)),
                    )
                    .aria_label("Figure drawn in the chart")
                    .children(figures.iter().map(|figure| {
                        TabsTabPrimitive::new()
                            .key(figure.metric.label)
                            .look(tab_look())
                            .value(figure.metric.id.value())
                            .child(div().look(label_look()).child(figure.metric.label))
                            .child(
                                MotionNumber::new()
                                    .look(
                                        Look::new()
                                            .text_lg()
                                            .line_height(rems(1.75))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .value(figure.total)
                                    .suffix(figure.metric.suffix),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(figure.hint.clone()),
                            )
                    }))
                    .child(TabsIndicatorPrimitive::new().look(indicator_look())),
            )
    }
}
