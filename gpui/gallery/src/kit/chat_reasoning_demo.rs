use ndekoui_gpui::prelude::*;

use crate::components::ui::chat_reasoning::{Reasoning, ReasoningContent, ReasoningTrigger};

const REASONING: &str = "The API reference was last edited before 2.4 shipped, so it is probably behind. I will read the 2.4 entry of the changelog first, then the parts of the reference it touches: **pagination**, rate limits and comments.";

pub struct ReasoningDemo {
    key: Key,
}

component!(ReasoningDemo);
ndekoui_gpui::default_new!(ReasoningDemo);

#[allow(dead_code)]
impl ReasoningDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ReasoningDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Reasoning::new()
            .look(Look::new().w_full().max_w_80())
            .default_open(true)
            .child(ReasoningTrigger::new().child("Thought for 6 seconds"))
            .child(ReasoningContent::new().markdown(REASONING))
    }
}
