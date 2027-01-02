use ndekoui_gpui::icons::RocketIcon;
use ndekoui_gpui::prelude::*;

use crate::components::core::confetti::ConfettiButton;

pub struct ConfettiButtonExample {
    key: Key,
}

component!(ConfettiButtonExample);
ndekoui_gpui::default_new!(ConfettiButtonExample);

#[allow(dead_code)]
impl ConfettiButtonExample {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ConfettiButtonExample {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        ConfettiButton::new()
            .child(RocketIcon::new())
            .child("Publish release")
    }
}
