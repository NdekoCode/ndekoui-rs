use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::Button;

pub struct Button11 {
    key: Key,
}

component!(Button11);
ndekoui_gpui::default_new!(Button11);

#[allow(dead_code)]
impl Button11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button11 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Button::new()
            .child("Export")
            .child(ChevronDownIcon::new().look(Look::new().mr_neg_1().opacity(0.6)))
    }
}
