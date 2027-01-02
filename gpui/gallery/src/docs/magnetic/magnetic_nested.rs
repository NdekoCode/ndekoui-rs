use ndekoui_gpui::motion::SpringOptions;
use ndekoui_gpui::prelude::*;

use crate::components::core::magnetic::{Magnetic, MagneticActionArea};
use crate::components::ui::button::{Button, ButtonVariant};

const PULL_SPRING: SpringOptions = SpringOptions {
    bounce: Some(0.1),
    ..SpringOptions::NONE
};

pub struct MagneticNested {
    key: Key,
}

component!(MagneticNested);
ndekoui_gpui::default_new!(MagneticNested);

#[allow(dead_code)]
impl MagneticNested {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for MagneticNested {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Magnetic::new()
            .intensity(0.2)
            .spring_options(PULL_SPRING)
            .action_area(MagneticActionArea::Global)
            .range(200.0)
            .child(
                Button::new().variant(ButtonVariant::Secondary).child(
                    Magnetic::new()
                        .intensity(0.1)
                        .spring_options(PULL_SPRING)
                        .action_area(MagneticActionArea::Global)
                        .range(200.0)
                        .child(div().child("Request access")),
                ),
            )
    }
}
