use ndekoui_gpui::icons::RocketIcon;
use ndekoui_gpui::prelude::*;

use crate::components::core::shine_border::ShineBorder;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

pub struct ShineBorderUpdate {
    key: Key,
}

component!(ShineBorderUpdate);
ndekoui_gpui::default_new!(ShineBorderUpdate);

#[allow(dead_code)]
impl ShineBorderUpdate {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ShineBorderUpdate {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .relative()
                    .w_full()
                    .max_w_96()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .gem_plate(theme().primary)
                                    .flex()
                                    .size_9()
                                    .flex_shrink_0()
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme().radius_lg),
                            )
                            .child(RocketIcon::new().look(Look::new().size_4())),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Version 4.2 is ready"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .mt_0p5()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Restart the app to get offline mode and faster search"),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().mt_4().flex().justify_end().gap_2())
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .child("Later"),
                    )
                    .child(Button::new().size(ButtonSize::Sm).child("Restart now")),
            )
            .child(ShineBorder::new())
    }
}
