use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::Badge;

pub struct Badge02 {
    key: Key,
}

component!(Badge02);
ndekoui_gpui::default_new!(Badge02);

#[allow(dead_code)]
impl Badge02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Badge02 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Badge::new().look(Look::new().rounded_full()).child("Beta")
    }
}
