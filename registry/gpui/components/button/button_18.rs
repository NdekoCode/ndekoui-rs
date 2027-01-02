use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonVariant};

pub struct Button18 {
    key: Key,
}

component!(Button18);
ndekoui_gpui::default_new!(Button18);

#[allow(dead_code)]
impl Button18 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button18 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Button::new()
            .look(
                Look::new()
                    .h_auto()
                    .p_0()
                    .hover(|look| look.bg(transparent_black())),
            )
            .variant(ButtonVariant::Ghost)
            .aria_label("Open account menu")
            .child(Avatar::new().seed("Keith Kennedy"))
            .child(ChevronDownIcon::new().look(Look::new().opacity(0.6)))
    }
}
