use ndekoui_gpui::icons::{ArrowRightIcon, UserRoundPlusIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::OPENING;

pub struct OpeningCard {
    key: Key,
}

component!(OpeningCard);
ndekoui_gpui::default_new!(OpeningCard);

#[allow(dead_code)]
impl OpeningCard {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for OpeningCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .hairline_border()
                    .border_color(theme().foreground.opacity(0.2))
                    .flex()
                    .h_full()
                    .flex_col()
                    .items_start()
                    .gap_4()
                    .rounded(theme().radius_xl)
                    .border_dashed()
                    .p_5(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .keycap_3d()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .size_12()
                            .items_center()
                            .justify_center()
                            .rounded_full(),
                    )
                    .child(UserRoundPlusIcon::new()),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(OPENING.title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0))
                                    .line_height(rems(1.25)),
                            )
                            .child(OPENING.text),
                    ),
            )
            .child(
                Button::new()
                    .look(Look::new().mt_auto())
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .href(OPENING.href)
                    .child(OPENING.link_label)
                    .child(ArrowRightIcon::new()),
            )
    }
}
