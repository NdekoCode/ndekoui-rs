use ndekoui_gpui::icons::ZapIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::Badge;

pub struct Badge03 {
    key: Key,
}

component!(Badge03);
ndekoui_gpui::default_new!(Badge03);

#[allow(dead_code)]
impl Badge03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Badge03 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Badge::new()
            .child(ZapIcon::new().look(Look::new().ml_neg_0p5().opacity(0.6)))
            .child("Pro")
    }
}
