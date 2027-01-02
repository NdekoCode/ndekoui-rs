use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

use crate::components::lib::agent_run::Timespan;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_duration::{ClockGate, LiveDuration};

fn action_label_of(is_running: bool) -> &'static str {
    if is_running {
        return "Stop";
    }
    "Run the tests"
}

fn is_running_of(timing: Timespan) -> bool {
    let has_started = timing.started_at.is_some();
    let has_ended = timing.ended_at.is_some();
    has_started && !has_ended
}

fn toggled(timing: Timespan, now: f64) -> Timespan {
    let is_running = is_running_of(timing);
    if is_running {
        return Timespan {
            ended_at: Some(now),
            ..timing
        };
    }
    Timespan {
        started_at: Some(now),
        ended_at: None,
    }
}

pub struct LiveDurationDemo {
    key: Key,
}

component!(LiveDurationDemo);
ndekoui_gpui::default_new!(LiveDurationDemo);

#[allow(dead_code)]
impl LiveDurationDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for LiveDurationDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let timing = use_signal(window, cx, Timespan::default);
        let current = timing();
        let is_running = is_running_of(current);
        let label = action_label_of(is_running);
        let toggle = move |_| {
            let now = now_ms();
            let current = timing();
            let next = toggled(current, now);
            timing.set(next);
        };

        ClockGate::new().is_active(true).child(
            div()
                .look(
                    Look::new()
                        .flex()
                        .items_center()
                        .gap_3()
                        .text_size(px(13.0)),
                )
                .child(
                    Button::new()
                        .r#type("button")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .on_click(toggle)
                        .child(label),
                )
                .child(
                    LiveDuration::new()
                        .look(Look::new().text_color(theme().muted_foreground))
                        .item(current)
                        .is_running(is_running),
                ),
        )
    }
}
