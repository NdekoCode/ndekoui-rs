pub mod board_stage;
pub mod data;

use ndekoui_gpui::icons::ArrowRightIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use self::board_stage::BoardStage;
use self::data::HERO;

pub struct Heroes02 {
    key: Key,
}

component!(Heroes02);
ndekoui_gpui::default_new!(Heroes02);

#[allow(dead_code)]
impl Heroes02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Heroes02 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .px_4()
                    .pt_16()
                    .pb_12()
                    .sm(|look| look.px_6().pt_24().pb_16())
                    .lg(|look| look.px_8()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(48.0))
                            .flex_col()
                            .items_center()
                            .gap_5()
                            .text_center(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().primary_ink)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(HERO.eyebrow),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(rems(2.25))
                                    .line_height(rems(2.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .balance()
                                    .sm(|look| {
                                        look.text_size(rems(3.0)).line_height(relative(1.0))
                                    }),
                            )
                            .child(HERO.title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .max_w(rems(36.0))
                                    .text_base()
                                    .line_height(rems(1.5)),
                            )
                            .child(HERO.description),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .justify_center()
                                    .gap_2()
                                    .pt_1(),
                            )
                            .child(
                                Button::new()
                                    .size(ButtonSize::Lg)
                                    .href("#")
                                    .child(HERO.primary_action)
                                    .child(ArrowRightIcon::new()),
                            )
                            .child(
                                Button::new()
                                    .size(ButtonSize::Lg)
                                    .variant(ButtonVariant::Outline)
                                    .href("#")
                                    .child(HERO.secondary_action),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .mt_12()
                            .max_w(rems(64.0))
                            .sm(|look| look.mt_16()),
                    )
                    .child(BoardStage::new()),
            )
    }
}
