use ndekoui_gpui::prelude::*;

use crate::components::ui::chat_thinking_bar::ThinkingBar;

pub struct ThinkingBarDemo {
    key: Key,
}

component!(ThinkingBarDemo);
ndekoui_gpui::default_new!(ThinkingBarDemo);

#[allow(dead_code)]
impl ThinkingBarDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ThinkingBarDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        ThinkingBar::new()
            .look(Look::new().max_w_80())
            .text("Reading the changelog")
    }
}
