use ndekoui_gpui::Orientation;
use ndekoui_gpui::prelude::*;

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

fn panel_card_look() -> Look {
    Look::new()
        .flex_grow_1()
        .rounded(theme().radius_xl)
        .bg(theme().card)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().border)
}

pub struct Tabs17 {
    key: Key,
}

component!(Tabs17);
ndekoui_gpui::default_new!(Tabs17);

#[allow(dead_code)]
impl Tabs17 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tabs17 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Tabs::new()
            .look(Look::new().w_full())
            .default_value("overview")
            .orientation(Orientation::Vertical)
            .child(
                TabsList::new()
                    .look(Look::new().flex_col().self_start())
                    .variant(TabsListVariant::Segmented)
                    .children(TABS.iter().map(|tab| {
                        TabsTab::new()
                            .key(tab.value)
                            .look(Look::new().w_full())
                            .value(tab.value)
                            .child(tab.label)
                    })),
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
