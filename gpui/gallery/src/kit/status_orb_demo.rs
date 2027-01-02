use ndekoui_gpui::prelude::*;

use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

const TONES: [StatusOrbTone; 5] = [
    StatusOrbTone::Success,
    StatusOrbTone::Error,
    StatusOrbTone::Warning,
    StatusOrbTone::Info,
    StatusOrbTone::Loading,
];

pub struct StatusOrbDemo {
    key: Key,
}

component!(StatusOrbDemo);
ndekoui_gpui::default_new!(StatusOrbDemo);

#[allow(dead_code)]
impl StatusOrbDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for StatusOrbDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().flex_col().items_center().gap_6())
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_4())
                    .children(
                        TONES
                            .into_iter()
                            .map(|tone| StatusOrb::new().key(format!("{tone:?}")).tone(tone)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3())
                    .children(TONES.into_iter().map(|tone| {
                        StatusOrb::new()
                            .key(format!("{tone:?}"))
                            .tone(tone)
                            .size(StatusOrbSize::Sm)
                    })),
            )
    }
}
