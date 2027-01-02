use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::prelude::*;

use crate::components::core::sliding_number::SlidingNumber;

const LAST_VALUE: f64 = 100.0;

const STEP_MS: u64 = 10;

pub struct SlidingNumberBasic {
    key: Key,
}

component!(SlidingNumberBasic);
ndekoui_gpui::default_new!(SlidingNumberBasic);

#[allow(dead_code)]
impl SlidingNumberBasic {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SlidingNumberBasic {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let value = use_signal(window, cx, || 0.0);
        use_cleanup_effect(window, cx, move || {
            let current = value();
            if current == LAST_VALUE {
                return;
            }
            let timer = start_timeout(move || value.set(current + 1.0), STEP_MS);
            on_cleanup(move || timer.clear());
        });

        div()
            .look(cn([
                Look::new()
                    .text_color(theme().foreground)
                    .line_height(relative(1.0)),
                Look::new().text_size(px(24.0)),
            ]))
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_1().tabular())
                    .child(SlidingNumber::new().value(value()))
                    .child("%"),
            )
    }
}
