use ndekoui_gpui::icons::{MinusIcon, PlusIcon};
use ndekoui_gpui::motion::SpringOptions;
use ndekoui_gpui::prelude::*;

use crate::components::core::animated_number::AnimatedNumber;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const STEP: f64 = 100.0;

pub struct AnimatedNumberCounter {
    key: Key,
}

component!(AnimatedNumberCounter);
ndekoui_gpui::default_new!(AnimatedNumberCounter);

#[allow(dead_code)]
impl AnimatedNumberCounter {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AnimatedNumberCounter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let value = use_signal(window, cx, || 1000.0);

        div()
            .look(
                Look::new()
                    .text_color(theme().foreground)
                    .flex()
                    .w_full()
                    .items_center()
                    .justify_center()
                    .gap_x_3(),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::IconSm)
                    .aria_label("Decrease by 100")
                    .on_click(move |_| *value.write() -= STEP)
                    .child(MinusIcon::new()),
            )
            .child(
                AnimatedNumber::new()
                    .look(
                        Look::new()
                            .flex()
                            .using(|look, vars| look.min_w(vars.em(3.0)))
                            .items_center()
                            .justify_center()
                            .text_2xl()
                            .line_height(rems(2.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .spring_options(SpringOptions::timed(1.0, 0.0))
                    .value(value()),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::IconSm)
                    .aria_label("Increase by 100")
                    .on_click(move |_| *value.write() += STEP)
                    .child(PlusIcon::new()),
            )
    }
}
