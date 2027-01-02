use ndekoui_gpui::prelude::*;

use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

pub struct AppToggle {
    key: Key,
}

component!(AppToggle);
ndekoui_gpui::default_new!(AppToggle);

#[allow(dead_code)]
impl AppToggle {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AppToggle {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Tabs::new().default_value("wireframe").child(
            TabsList::new()
                .variant(TabsListVariant::Segmented)
                .aria_label("View")
                .child(TabsTab::new().value("sitemap").child("Sitemap"))
                .child(TabsTab::new().value("wireframe").child("Wireframe")),
        )
    }
}
