use ndekoui_gpui::motion::{InViewOptions, SpringOptions, use_in_view_within};
use ndekoui_gpui::prelude::*;

use crate::components::core::animated_number::AnimatedNumber;

const TARGET_VALUE: f64 = 10_000.0;

const ONCE: InViewOptions = InViewOptions {
    margin: None,
    amount: 0.0,
    once: true,
};

fn value_of(is_seen: bool) -> f64 {
    if is_seen {
        return TARGET_VALUE;
    }
    0.0
}

pub struct AnimatedNumberInView {
    key: Key,
}

component!(AnimatedNumberInView);
ndekoui_gpui::default_new!(AnimatedNumberInView);

#[allow(dead_code)]
impl AnimatedNumberInView {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AnimatedNumberInView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let view = use_in_view_within(window, cx, ONCE);

        div()
            .look(Look::new().flex().w_full().items_center().justify_center())
            .child(view.probe())
            .child(
                AnimatedNumber::new()
                    .look(
                        Look::new()
                            .text_color(theme().foreground)
                            .flex()
                            .items_center()
                            .text_2xl()
                            .line_height(rems(2.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .spring_options(SpringOptions::timed(10.0, 0.0))
                    .value(value_of(view.is_in_view())),
            )
    }
}
