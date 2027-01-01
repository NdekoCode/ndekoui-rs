use ndekoui_gpui::icons::LoaderIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::Button;

pub struct Button13 {
    key: Key,
}

component!(Button13);
ndekoui_gpui::default_new!(Button13);

#[allow(dead_code)]
impl Button13 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button13 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Button::new()
            .disabled(true)
            .child(LoaderIcon::new().look(Look::new().ml_neg_1().animate(Animation::Spin)))
            .child("Saving")
    }
}
