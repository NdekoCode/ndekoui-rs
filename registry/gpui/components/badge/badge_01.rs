use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::Badge;

pub struct Badge01 {
    key: Key,
}

component!(Badge01);
ndekoui_gpui::default_new!(Badge01);

#[allow(dead_code)]
impl Badge01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Badge01 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Badge::new().child("Beta")
    }
}
