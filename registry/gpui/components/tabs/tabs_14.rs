use ndekoui_gpui::prelude::*;
use ndekoui_gpui::tabs::{TabsIndicator as TabsIndicatorPrimitive, TabsList as TabsListPrimitive};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::tabs::{Tabs, TabsPanel, TabsTab};

#[derive(Clone)]
struct Queue {
    value: &'static str,
    label: &'static str,
    count: i32,
}

const QUEUES: [Queue; 3] = [
    Queue {
        value: "to-do",
        label: "To do",
        count: 3,
    },
    Queue {
        value: "in-review",
        label: "In review",
        count: 0,
    },
    Queue {
        value: "done",
        label: "Done",
        count: 7,
    },
];

fn indicator_look() -> Look {
    Look::new()
        .pointer_events_none()
        .absolute()
        .top_0()
        .left_0()
        .using(|look, vars| {
            look.h(vars.px("active-tab-height"))
                .w(vars.px("active-tab-width"))
                .translate_x(vars.px("active-tab-left"))
        })
        .rounded(theme().radius_lg)
        .bg(theme().foreground.opacity(0.05))
        .transition(Moves::MOVE | Moves::SIZE, 200, Curve::OutStrong)
}

fn stacked_tab_look() -> Look {
    Look::new()
        .group("tab")
        .flex_1()
        .flex_col()
        .gap_1p5()
        .rounded(theme().radius_lg)
        .p_3()
        .text_xs()
        .line_height(rems(1.0))
}

fn count_look() -> Look {
    Look::new()
        .keycap_3d()
        .flex()
        .h_5()
        .min_w_5()
        .items_center()
        .justify_center()
        .rounded(px(5.0))
        .px_1()
        .text_size(px(11.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .text_color(theme().muted_foreground)
        .opacity(0.5)
        .transition(Moves::OPACITY, 150, Curve::Default)
        .group_data("tab", "active", |look| look.opacity(1.0))
}

fn summary_of(count: i32) -> String {
    if count == 0 {
        return "No tasks in this list.".to_string();
    }
    if count == 1 {
        return "1 task in this list.".to_string();
    }
    format!("{count} tasks in this list.")
}

pub struct Tabs14 {
    key: Key,
}

component!(Tabs14);
ndekoui_gpui::default_new!(Tabs14);

#[allow(dead_code)]
impl Tabs14 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tabs14 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Tabs::new()
            .look(Look::new().w_full())
            .default_value("to-do")
            .child(
                TabsListPrimitive::new()
                    .look(Look::new().relative().mx_auto().flex().w_full().max_w_80())
                    .children(QUEUES.iter().map(|queue| {
                        TabsTab::new()
                            .key(queue.value)
                            .look(stacked_tab_look())
                            .value(queue.value)
                            .child(div().look(count_look()).child(queue.count.to_string()))
                            .child(queue.label)
                    }))
                    .child(TabsIndicatorPrimitive::new().look(indicator_look())),
            )
            .child(AnimatedSize::new().children(QUEUES.iter().map(|queue| {
                TabsPanel::new().key(queue.value).value(queue.value).child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .p_4()
                                .text_center()
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(summary_of(queue.count)),
                )
            })))
    }
}
