use ndekoui_gpui::prelude::*;

use crate::components::core::magnetic::Magnetic;
use crate::components::ui::button::{Button, ButtonVariant};

pub struct MagneticBasic {
    key: Key,
}

component!(MagneticBasic);
ndekoui_gpui::default_new!(MagneticBasic);

#[allow(dead_code)]
impl MagneticBasic {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for MagneticBasic {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Magnetic::new().child(
            Button::new()
                .variant(ButtonVariant::Outline)
                .child("Request access"),
        )
    }
}
