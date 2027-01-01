use ndekoui_gpui::prelude::*;

use crate::components::ui::live_duration::use_live_now;

const MINUTE_MS: f64 = 60_000.0;

const HOUR_MS: f64 = 60.0 * MINUTE_MS;

const DAY_MS: f64 = 24.0 * HOUR_MS;

pub fn relative_time_of(at: f64, now: f64) -> String {
    let age = now - at;
    let elapsed = age.max(0.0);
    if elapsed < MINUTE_MS {
        return "just now".to_string();
    }
    if elapsed < HOUR_MS {
        let minutes = (elapsed / MINUTE_MS).floor();
        return format!("{minutes} min ago");
    }
    if elapsed < DAY_MS {
        let hours = (elapsed / HOUR_MS).floor();
        return format!("{hours} h ago");
    }
    let days = (elapsed / DAY_MS).floor();
    if days == 1.0 {
        return "yesterday".to_string();
    }
    format!("{days} days ago")
}

pub struct RelativeTime {
    key: Key,
    at: f64,
    look: Option<Look>,
}

component!(RelativeTime);
ndekoui_gpui::default_new!(RelativeTime);

#[allow(dead_code)]
impl RelativeTime {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            at: 0.0,
            look: None,
        }
    }

    pub fn at(mut self, at: f64) -> Self {
        self.at = at;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for RelativeTime {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { at, look, .. } = self;

        let now = use_live_now(window, cx, 1000, true);
        let label = relative_time_of(at, now());
        let caller_look = look.unwrap_or_default();
        let looks = cn([Look::new().tabular(), caller_look]);
        div().look(looks).child(label)
    }
}
