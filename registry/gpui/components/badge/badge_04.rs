use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::Badge;

pub struct Badge04 {
    key: Key,
}

component!(Badge04);
ndekoui_gpui::default_new!(Badge04);

#[allow(dead_code)]
impl Badge04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Badge04 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Badge::new()
            .look(Look::new().min_w_5().px_1().tabular())
            .child("6")
    }
}
