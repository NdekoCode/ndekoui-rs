use ndekoui_gpui::icons::StarIcon;
use ndekoui_gpui::motion::SpringOptions;
use ndekoui_gpui::prelude::*;

use crate::components::core::animated_number::AnimatedNumber;

const STAR_COUNT: f64 = 2082.0;

pub struct AnimatedNumberBasic {
    key: Key,
}

component!(AnimatedNumberBasic);
ndekoui_gpui::default_new!(AnimatedNumberBasic);

#[allow(dead_code)]
impl AnimatedNumberBasic {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AnimatedNumberBasic {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let value = use_signal(window, cx, || 0.0);
        use_effect(window, cx, move || value.set(STAR_COUNT));

        div()
            .look(
                Look::new()
                    .text_color(theme().foreground)
                    .flex()
                    .w_full()
                    .items_center()
                    .justify_center(),
            )
            .child(
                StarIcon::new().look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .mr_2()
                        .size_4(),
                ),
            )
            .child(
                AnimatedNumber::new()
                    .look(
                        Look::new()
                            .flex()
                            .items_center()
                            .text_2xl()
                            .line_height(rems(2.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .spring_options(SpringOptions::timed(2.0, 0.0))
                    .value(value()),
            )
    }
}
