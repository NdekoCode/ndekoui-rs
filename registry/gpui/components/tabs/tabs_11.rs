use ndekoui_gpui::icons::{BoxIcon, HouseIcon, Icon, PanelsTopLeftIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::tabs::TabsList as TabsListPrimitive;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::scroll_area::ScrollArea;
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

fn list_look() -> Look {
    Look::new()
        .relative()
        .mb_2p5()
        .flex()
        .w_fit()
        .min_w_full()
        .gap_0p5()
        .before(|look| {
            look.pointer_events_none()
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .h(theme().hairline)
                .bg(theme().border)
        })
}

fn folder_tab_look() -> Look {
    Look::new()
        .h_8()
        .rounded_t(theme().radius_lg)
        .px_3()
        .hairline_x()
        .hairline_t()
        .border_color(theme().border)
        .bg(theme().foreground.opacity(0.03))
        .when_data("active", |look| look.bg(theme().card))
}

pub struct Tabs11 {
    key: Key,
}

component!(Tabs11);
ndekoui_gpui::default_new!(Tabs11);

#[allow(dead_code)]
impl Tabs11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tabs11 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Tabs::new()
            .look(Look::new().w_full().min_w_0())
            .default_value("overview")
            .child(
                ScrollArea::new().child(TabsListPrimitive::new().look(list_look()).children(
                    TABS.iter().map(|tab| {
                        TabsTab::new()
                            .key(tab.value)
                            .look(folder_tab_look())
                            .value(tab.value)
                            .child(
                                (tab.icon)
                                    .draw()
                                    .look(Look::new().ml_neg_0p5().opacity(0.6))
                                    .into_any_element(),
                            )
                            .child(tab.label)
                    }),
                )),
            )
            .child(AnimatedSize::new().children(TABS.iter().map(|tab| {
                TabsPanel::new().key(tab.value).value(tab.value).child(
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
                        .child(tab.content),
                )
            })))
    }
}
