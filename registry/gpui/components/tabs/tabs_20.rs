use ndekoui_gpui::Orientation;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::tabs::{TabsIndicator as TabsIndicatorPrimitive, TabsList as TabsListPrimitive};

use crate::components::ui::tabs::{Tabs, TabsPanel, TabsTab};

#[derive(Clone)]
struct Tab {
    value: &'static str,
    label: &'static str,
    content: &'static str,
}

const TABS: [Tab; 3] = [
    Tab {
        value: "overview",
        label: "Overview",
        content: "Open tasks, recent activity and the next deadlines.",
    },
    Tab {
        value: "projects",
        label: "Projects",
        content: "Three active projects, sorted by their latest update.",
    },
    Tab {
        value: "packages",
        label: "Packages",
        content: "Packages published from this workspace, with their latest version.",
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
                .translate_y(vars.px("active-tab-top"))
        })
        .rounded(theme().radius_md)
        .bg(theme().foreground.opacity(0.06))
        .transition(Moves::MOVE | Moves::SIZE, 200, Curve::OutStrong)
}

fn panel_card_look() -> Look {
    Look::new()
        .flex_grow_1()
        .rounded(theme().radius_xl)
        .bg(theme().card)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().border)
}

pub struct Tabs20 {
    key: Key,
}

component!(Tabs20);
ndekoui_gpui::default_new!(Tabs20);

#[allow(dead_code)]
impl Tabs20 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tabs20 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Tabs::new()
            .look(Look::new().w_full())
            .default_value("overview")
            .orientation(Orientation::Vertical)
            .child(
                TabsListPrimitive::new()
                    .look(
                        Look::new()
                            .relative()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .self_start(),
                    )
                    .children(TABS.iter().map(|tab| {
                        TabsTab::new()
                            .key(tab.value)
                            .look(
                                Look::new()
                                    .h_8()
                                    .w_full()
                                    .justify_start()
                                    .rounded(theme().radius_md)
                                    .px_3(),
                            )
                            .value(tab.value)
                            .child(tab.label)
                    }))
                    .child(TabsIndicatorPrimitive::new().look(indicator_look())),
            )
            .child(
                div()
                    .look(panel_card_look())
                    .children(TABS.iter().map(|tab| {
                        TabsPanel::new().key(tab.value).value(tab.value).child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .px_4()
                                        .py_3()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(tab.content),
                        )
                    })),
            )
    }
}
