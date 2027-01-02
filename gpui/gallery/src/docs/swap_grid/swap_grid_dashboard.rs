use ndekoui_gpui::prelude::*;

use crate::components::core::swap_grid::{SwapGrid, SwapGridItem};

#[derive(Clone)]
struct Metric {
    id: &'static str,
    label: &'static str,
    value: &'static str,
    change: &'static str,
}

const METRICS: [Metric; 6] = [
    Metric {
        id: "revenue",
        label: "Revenue",
        value: "€48,210",
        change: "+6.2% this month",
    },
    Metric {
        id: "members",
        label: "Active members",
        value: "1,284",
        change: "+38 this week",
    },
    Metric {
        id: "tickets",
        label: "Open tickets",
        value: "27",
        change: "9 waiting on you",
    },
    Metric {
        id: "uptime",
        label: "Uptime",
        value: "99.94%",
        change: "Last 30 days",
    },
    Metric {
        id: "response",
        label: "First response",
        value: "2 h 10 min",
        change: "Median",
    },
    Metric {
        id: "renewals",
        label: "Renewals due",
        value: "12",
        change: "Before 1 December",
    },
];

fn metric_tile(metric: &Metric) -> AnyElement {
    div()
        .look(
            Look::new()
                .flex()
                .h_full()
                .flex_col()
                .justify_between()
                .p_3(),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .child(metric.label),
        )
        .child(
            div()
                .look(Look::new().flex().flex_col())
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().foreground)
                                .text_lg()
                                .line_height(rems(1.75))
                                .font_weight(FontWeight::SEMIBOLD)
                                .tabular(),
                        )
                        .child(metric.value),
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
                        .child(metric.change),
                ),
        )
        .into_any_element()
}

fn item_of(metric: &Metric) -> SwapGridItem {
    SwapGridItem {
        id: metric.id.to_string(),
        label: metric.label.to_string(),
        content: metric_tile(&metric),
    }
}

pub struct SwapGridDashboard {
    key: Key,
}

component!(SwapGridDashboard);
ndekoui_gpui::default_new!(SwapGridDashboard);

#[allow(dead_code)]
impl SwapGridDashboard {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SwapGridDashboard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let items: Vec<SwapGridItem> = METRICS.iter().map(item_of).collect();
        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(36.0))
                    .flex_col()
                    .gap_2(),
            )
            .child(
                SwapGrid::new()
                    .row_height(px(104.0))
                    .aria_label("Dashboard widgets")
                    .items(items)
                    .columns(3),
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
            )
    }
}
