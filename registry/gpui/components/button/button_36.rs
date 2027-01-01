use ndekoui_gpui::icons::QrCodeIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize};

fn segment_look() -> Look {
    Look::new()
        .rounded_none()
        .first(|look| look.rounded_l(theme().radius_md))
        .last(|look| look.rounded_r(theme().radius_md))
        .focus_visible(|look| look.z(10))
}

pub struct Button36 {
    key: Key,
}

component!(Button36);
ndekoui_gpui::default_new!(Button36);

#[allow(dead_code)]
impl Button36 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button36 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .flex()
                    .children_look(|look| look.not_first(|look| look.ml_neg_px())),
            )
            .child(
                Button::new()
                    .look(segment_look())
                    .size(ButtonSize::Icon)
                    .aria_label("Sign in with a QR code")
                    .child(QrCodeIcon::new()),
            )
            .child(Button::new().look(segment_look()).child("Sign in"))
    }
}
