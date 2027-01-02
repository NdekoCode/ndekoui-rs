use ndekoui_gpui::prelude::*;

use crate::components::ui::chat_feedback_bar::FeedbackBar;

pub struct FeedbackBarDemo {
    key: Key,
}

component!(FeedbackBarDemo);
ndekoui_gpui::default_new!(FeedbackBarDemo);

#[allow(dead_code)]
impl FeedbackBarDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for FeedbackBarDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        FeedbackBar::new()
    }
}
