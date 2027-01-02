use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::level_bars::LevelBars;

fn listen_label_of(is_listening: bool) -> &'static str {
    if is_listening {
        return "Stop";
    }
    "Speak"
}

pub struct LevelBarsDemo {
    key: Key,
}

component!(LevelBarsDemo);
ndekoui_gpui::default_new!(LevelBarsDemo);

#[allow(dead_code)]
impl LevelBarsDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for LevelBarsDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_listening = use_signal(window, cx, || false);
        let listening = is_listening();
        let label = listen_label_of(listening);

        div()
            .look(
                Look::new()
                    .flex()
                    .items_center()
                    .gap_3()
                    .text_size(px(13.0)),
            )
            .child(
                LevelBars::new()
                    .is_active(listening)
                    .intensity(1.0)
                    .count(20),
            )
            .child(
                Button::new()
                    .r#type("button")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .aria_pressed(listening)
                    .on_click(move |_| is_listening.toggle())
                    .child(label),
            )
    }
}
