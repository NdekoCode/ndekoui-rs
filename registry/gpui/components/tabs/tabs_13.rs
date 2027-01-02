use ndekoui_gpui::icons::{BoxIcon, HouseIcon, Icon, PanelsTopLeftIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::tabs::{TabsIndicator as TabsIndicatorPrimitive, TabsList as TabsListPrimitive};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::tabs::{Tabs, TabsPanel, TabsTab};

struct Tab {
    value: &'static str,
    label: &'static str,
    icon: Icon,
    content: &'static str,
}

const TABS: [Tab; 3] = [
    Tab {
        value: "overview",
        label: "Overview",
        icon: HouseIcon,
        content: "Open tasks, recent activity and the next deadlines.",
    },
    Tab {
        value: "projects",
        label: "Projects",
        icon: PanelsTopLeftIcon,
        content: "Three active projects, sorted by their latest update.",
    },
    Tab {
        value: "packages",
        label: "Packages",
        icon: BoxIcon,
        content: "Packages published from this workspace, with their latest version.",
    },
];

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

fn stacked_tab_look() -> Look {
    Look::new()
        .flex_col()
        .gap_1p5()
        .rounded(theme().radius_md)
        .px_4()
        .py_2()
        .text_xs()
        .line_height(rems(1.0))
}

pub struct Tabs13 {
    key: Key,
}

component!(Tabs13);
ndekoui_gpui::default_new!(Tabs13);

#[allow(dead_code)]
impl Tabs13 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tabs13 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Tabs::new()
            .look(Look::new().items_center())
            .default_value("overview")
            .child(
                TabsListPrimitive::new()
                    .look(
                        Look::new()
                            .hairline_b()
                            .border_color(theme().border)
                            .relative()
                            .flex()
                            .items_center(),
                    )
                    .children(TABS.iter().map(|tab| {
                        TabsTab::new()
                            .key(tab.value)
                            .look(stacked_tab_look())
                            .value(tab.value)
                            .child(
                                (tab.icon)
                                    .draw()
                                    .look(Look::new().opacity(0.6))
                                    .into_any_element(),
                            )
                            .child(tab.label)
                    }))
                    .child(TabsIndicatorPrimitive::new().look(indicator_look())),
            )
            .child(AnimatedSize::new().children(TABS.iter().map(|tab| {
                TabsPanel::new().key(tab.value).value(tab.value).child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .p_4()
                                .text_center()
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(tab.content),
                )
            })))
    }
}
