use ndekoui_gpui::icons::ThumbsUpIcon;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::button::{Button, ButtonVariant};

const BASE_LIKES: i32 = 86;

pub struct Button43 {
    key: Key,
}

component!(Button43);
ndekoui_gpui::default_new!(Button43);

#[allow(dead_code)]
impl Button43 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button43 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_liked = use_signal(window, cx, || false);
        let own_like = i32::from(is_liked());
        let like_count = BASE_LIKES + own_like;
        let like_count_value = f64::from(like_count);
        let toggle_like = {
            let is_liked = is_liked.clone();
            move |_| is_liked.toggle()
        };
        Button::new()
            .look(Look::new().py_0().pr_0())
            .variant(ButtonVariant::Outline)
            .aria_pressed(is_liked())
            .on_click(toggle_like)
            .child(
                ThumbsUpIcon::new().look(
                    Look::new()
                        .opacity(0.6)
                        .transition(Moves::OPACITY | Moves::COLORS, 150, Curve::Default)
                        .group_data("button", "aria-pressed", |look| {
                            look.text_color(theme().primary_ink).opacity(1.0)
                        }),
                ),
            )
            .child("Like")
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_l()
                            .border_color(theme().foreground.opacity(0.12))
                            .text_color(theme().muted_foreground)
                            .ml_1()
                            .flex()
                            .h_full()
                            .items_center()
                            .px_3()
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM)
                            .tabular()
                            .dark(|look| look.border_color(theme().foreground.opacity(0.15))),
                    )
                    .child(
                        div()
                            .look(Look::new().flex())
                            .data("aria-hidden", true)
                            .child(MotionNumber::new().value(like_count_value)),
                    )
                    .child(
                        div()
                            .look(Look::new().sr_only())
                            .child(format!("{like_count} likes")),
                    ),
            )
    }
}
