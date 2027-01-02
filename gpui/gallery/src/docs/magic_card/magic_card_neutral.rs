use ndekoui_gpui::icons::ShieldCheckIcon;
use ndekoui_gpui::prelude::*;

use crate::components::core::magic_card::{MagicCard, MagicCardTint};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

pub struct MagicCardNeutral {
    key: Key,
}

component!(MagicCardNeutral);
ndekoui_gpui::default_new!(MagicCardNeutral);

#[allow(dead_code)]
impl MagicCardNeutral {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for MagicCardNeutral {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().w_full().max_w_96().p_6())
            .child(
                MagicCard::new()
                    .look(Look::new().p_5())
                    .tint(MagicCardTint::Neutral)
                    .proximity(160.0)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .keycap_3d()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .size_9()
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme().radius_lg),
                            )
                            .child(ShieldCheckIcon::new().look(Look::new().size_4())),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mt_4()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Two-step sign in"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .mt_1()
                                    .text_size(px(13.0)),
                            )
                            .child(
                                "Ask for a code from an authenticator app each time someone signs in from a new device",
                            ),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().mt_4())
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .child("Turn on"),
                    ),
            )
    }
}
