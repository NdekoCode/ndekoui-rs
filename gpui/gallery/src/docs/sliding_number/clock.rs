use ndekoui_gpui::effect::{on_cleanup, start_interval, use_cleanup_effect};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::{local_offset_ms, now_ms};

use crate::components::core::sliding_number::SlidingNumber;

const SECOND_MS: u64 = 1000;

const SECONDS_PER_HOUR: f64 = 3600.0;

const SECONDS_PER_DAY: f64 = 86_400.0;

fn second_of_day() -> f64 {
    let now = now_ms();
    let local = now + local_offset_ms(now);
    let seconds = (local / 1000.0).floor();
    seconds.rem_euclid(SECONDS_PER_DAY)
}

fn hours_of(second: f64) -> f64 {
    let hours = second / SECONDS_PER_HOUR;
    hours.floor()
}

fn minutes_of(second: f64) -> f64 {
    let into_hour = second % SECONDS_PER_HOUR;
    let minutes = into_hour / 60.0;
    minutes.floor()
}

pub struct Clock {
    key: Key,
}

component!(Clock);
ndekoui_gpui::default_new!(Clock);

#[allow(dead_code)]
impl Clock {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Clock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let second = use_signal(window, cx, second_of_day);
        use_cleanup_effect(window, cx, move || {
            let timer = start_interval(move || second.set(second_of_day()), SECOND_MS);
            on_cleanup(move || timer.clear());
        });
        let hours = hours_of(second());
        let minutes = minutes_of(second());
        let seconds = second() % 60.0;

        div()
            .look(
                Look::new()
                    .text_color(theme().foreground)
                    .flex()
                    .items_center()
                    .gap_0p5()
                    .tabular(),
            )
            .child(SlidingNumber::new().value(hours).pad_start(true))
            .child(
                div()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .child(":"),
            )
            .child(SlidingNumber::new().value(minutes).pad_start(true))
            .child(
                div()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .child(":"),
            )
            .child(SlidingNumber::new().value(seconds).pad_start(true))
    }
}
