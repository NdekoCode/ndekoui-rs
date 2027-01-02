use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_agent_run::use_now;
use crate::components::lib::media_clock::format_clock;

pub struct ClockSince {
    key: Key,
    started_at: f64,
    is_running: bool,
    look: Option<Look>,
}

component!(ClockSince);
ndekoui_gpui::default_new!(ClockSince);

#[allow(dead_code)]
impl ClockSince {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            started_at: 0.0,
            is_running: false,
            look: None,
        }
    }

    pub fn started_at(mut self, started_at: f64) -> Self {
        self.started_at = started_at;
        self
    }

    pub fn is_running(mut self, is_running: bool) -> Self {
        self.is_running = is_running;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for ClockSince {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            started_at,
            is_running,
            look,
            ..
        } = self;

        let now = use_now(window, cx, 250, is_running);
        let elapsed = now() - started_at;
        let text = format_clock(elapsed);
        let caller_looks = look.unwrap_or_default();
        let looks = cn([Look::new().tabular(), caller_looks]);
        div().look(looks).child(text)
    }
}
