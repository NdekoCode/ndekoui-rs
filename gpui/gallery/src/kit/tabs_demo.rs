use ndekoui_gpui::prelude::*;

use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel, TabsTab};

fn tab_panel_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .text_size(px(13.0))
}

pub struct TabsDemo {
    key: Key,
}

component!(TabsDemo);
ndekoui_gpui::default_new!(TabsDemo);

#[allow(dead_code)]
impl TabsDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TabsDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .grid()
                    .w_full()
                    .gap_8()
                    .sm(|look| look.grid_cols(2)),
            )
            .child(
                Tabs::new()
                    .default_value("overview")
                    .child(
                        TabsList::new()
                            .child(TabsTab::new().value("overview").child("Overview"))
                            .child(TabsTab::new().value("activity").child("Activity"))
                            .child(TabsTab::new().value("settings").child("Settings")),
                    )
                    .child(
                        TabsPanel::new()
                            .look(tab_panel_look())
                            .value("overview")
                            .child("The project at a glance."),
                    )
                    .child(
                        TabsPanel::new()
                            .look(tab_panel_look())
                            .value("activity")
                            .child("What changed, newest first."),
                    )
                    .child(
                        TabsPanel::new()
                            .look(tab_panel_look())
                            .value("settings")
                            .child("Name, members and access."),
                    ),
            )
            .child(
                Tabs::new()
                    .default_value("list")
                    .child(
                        TabsList::new()
                            .variant(TabsListVariant::Segmented)
                            .child(TabsTab::new().value("list").child("List"))
                            .child(TabsTab::new().value("board").child("Board"))
                            .child(TabsTab::new().value("timeline").child("Timeline")),
                    )
                    .child(
                        TabsPanel::new()
                            .look(tab_panel_look())
                            .value("list")
                            .child("Rows grouped by status."),
                    )
                    .child(
                        TabsPanel::new()
                            .look(tab_panel_look())
                            .value("board")
                            .child("Columns you can drag cards across."),
                    )
                    .child(
                        TabsPanel::new()
                            .look(tab_panel_look())
                            .value("timeline")
                            .child("Bars on a calendar."),
                    ),
            )
    }
}
