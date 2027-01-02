use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::timer_ring::TimerRing;

const RING_SECONDS: f64 = 5.0;

pub struct TimerRingDemo {
    key: Key,
}

component!(TimerRingDemo);
ndekoui_gpui::default_new!(TimerRingDemo);

#[allow(dead_code)]
impl TimerRingDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TimerRingDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let round = use_signal(window, cx, || 1_u32);
        let restart = move |_| *round.write() += 1;

        Button::new()
            .variant(ButtonVariant::Outline)
            .on_click(restart)
            .child("Start again")
            .children([round()].into_iter().map(|current| {
                TimerRing::new()
                    .key(current.to_string())
                    .look(Look::new().text_color(theme().primary))
                    .share(0.0)
                    .from(1.0)
                    .seconds(RING_SECONDS)
            }))
    }
}
