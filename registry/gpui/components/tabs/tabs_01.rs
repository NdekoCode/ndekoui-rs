use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel, TabsTab};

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

pub struct Tabs01 {
    key: Key,
}

component!(Tabs01);
ndekoui_gpui::default_new!(Tabs01);

#[allow(dead_code)]
impl Tabs01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tabs01 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Tabs::new()
            .look(Look::new().items_center())
            .default_value("overview")
            .child(
                TabsList::new()
                    .variant(TabsListVariant::Segmented)
                    .children(TABS.iter().map(|tab| {
                        TabsTab::new()
                            .key(tab.value)
                            .value(tab.value)
                            .child(tab.label)
                    })),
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
