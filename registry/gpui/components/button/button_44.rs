use ndekoui_gpui::icons::StarIcon;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::button::Button;

const BASE_STARS: i32 = 729;

pub struct Button44 {
    key: Key,
}

component!(Button44);
ndekoui_gpui::default_new!(Button44);

#[allow(dead_code)]
impl Button44 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button44 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_starred = use_signal(window, cx, || false);
        let own_star = i32::from(is_starred());
        let star_count = BASE_STARS + own_star;
        let star_count_value = f64::from(star_count);
        let toggle_star = {
            let is_starred = is_starred.clone();
            move |_| is_starred.toggle()
        };
        Button::new()
            .aria_pressed(is_starred())
            .on_click(toggle_star)
            .child(
                StarIcon::new().look(
                    Look::new()
                        .ml_neg_1()
                        .opacity(0.6)
                        .transition(Moves::OPACITY, 150, Curve::Default)
                        .group_data("button", "aria-pressed", |look| look.opacity(1.0)),
                ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_baseline().gap_2())
                    .child("Star")
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().primary_foreground.opacity(0.7))
                                    .relative()
                                    .flex()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex())
                                    .data("aria-hidden", true)
                                    .child(MotionNumber::new().value(star_count_value)),
                            )
                            .child(
                                div()
                                    .look(Look::new().sr_only())
                                    .child(format!("{star_count} stars")),
                            ),
                    ),
            )
    }
}
