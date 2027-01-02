use ndekoui_gpui::icons::{
    BoxIcon, ChartLineIcon, HouseIcon, PanelsTopLeftIcon, SettingsIcon, UsersRoundIcon,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::tabs::{TabsIndicator as TabsIndicatorPrimitive, TabsList as TabsListPrimitive};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::Badge;
use crate::components::ui::scroll_area::ScrollArea;
use crate::components::ui::tabs::{Tabs, TabsPanel, TabsTab};

#[derive(Clone)]
struct Panel {
    value: &'static str,
    content: &'static str,
}

const PANELS: [Panel; 6] = [
    Panel {
        value: "overview",
        content: "Open tasks, recent activity and the next deadlines.",
    },
    Panel {
        value: "projects",
        content: "Three active projects, sorted by their latest update.",
    },
    Panel {
        value: "packages",
        content: "Packages published from this workspace, with their latest version.",
    },
    Panel {
        value: "team",
        content: "Members of the workspace and the role of each one.",
    },
    Panel {
        value: "insights",
        content: "Weekly throughput and cycle time for every project.",
    },
    Panel {
        value: "settings",
        content: "Workspace name, billing contact and connected apps.",
    },
];

fn list_look() -> Look {
    Look::new()
        .hairline_b()
        .border_color(theme().border)
        .relative()
        .mb_2p5()
        .flex()
        .w_fit()
        .min_w_full()
        .items_center()
        .gap_1()
        .py_1()
}

fn indicator_look() -> Look {
    Look::new()
        .pointer_events_none()
        .absolute()
        .bottom_0()
        .left_0()
        .h_0p5()
        .using(|look, vars| {
            look.w(vars.px("active-tab-width"))
                .translate_x(vars.px("active-tab-left"))
        })
        .rounded_full()
        .bg(theme().primary)
        .transition(Moves::MOVE | Moves::SIZE, 300, Curve::OutStrong)
}

fn tab_look() -> Look {
    Look::new()
        .h_8()
        .rounded(theme().radius_md)
        .px_2p5()
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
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
}

pub struct Tabs12 {
    key: Key,
}

component!(Tabs12);
ndekoui_gpui::default_new!(Tabs12);

#[allow(dead_code)]
impl Tabs12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tabs12 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Tabs::new()
            .look(Look::new().w_full().min_w_0())
            .default_value("overview")
            .child(
                ScrollArea::new().child(
                    TabsListPrimitive::new()
                        .look(list_look())
                        .child(
                            TabsTab::new()
                                .look(tab_look())
                                .value("overview")
                                .child(HouseIcon::new().look(Look::new().ml_neg_0p5().opacity(0.6)))
                                .child("Overview"),
                        )
                        .child(
                            TabsTab::new()
                                .look(tab_look())
                                .value("projects")
                                .child(
                                    PanelsTopLeftIcon::new()
                                        .look(Look::new().ml_neg_0p5().opacity(0.6)),
                                )
                                .child("Projects")
                                .child(div().look(count_look()).child("3")),
                        )
                        .child(
                            TabsTab::new()
                                .look(tab_look())
                                .value("packages")
                                .child(BoxIcon::new().look(Look::new().ml_neg_0p5().opacity(0.6)))
                                .child("Packages")
                                .child(Badge::new().child("New")),
                        )
                        .child(
                            TabsTab::new()
                                .look(tab_look())
                                .value("team")
                                .child(
                                    UsersRoundIcon::new()
                                        .look(Look::new().ml_neg_0p5().opacity(0.6)),
                                )
                                .child("Team"),
                        )
                        .child(
                            TabsTab::new()
                                .look(tab_look())
                                .value("insights")
                                .child(
                                    ChartLineIcon::new()
                                        .look(Look::new().ml_neg_0p5().opacity(0.6)),
                                )
                                .child("Insights"),
                        )
                        .child(
                            TabsTab::new()
                                .look(tab_look())
                                .value("settings")
                                .child(
                                    SettingsIcon::new().look(Look::new().ml_neg_0p5().opacity(0.6)),
                                )
                                .child("Settings"),
                        )
                        .child(TabsIndicatorPrimitive::new().look(indicator_look())),
                ),
            )
            .child(AnimatedSize::new().children(PANELS.iter().map(|panel| {
                TabsPanel::new().key(panel.value).value(panel.value).child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .px_4()
                                .pb_4()
                                .text_center()
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(panel.content),
                )
            })))
    }
}
