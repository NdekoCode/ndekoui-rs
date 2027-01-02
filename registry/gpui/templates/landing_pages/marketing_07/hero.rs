use ndekoui_gpui::icons::ArrowRightIcon;
use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::SeriesSlot;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::settle::{Settle, SettleItem};

use super::coverflow::Coverflow;
use super::data::{FEED_ANCHOR, HERO, LAUNCH_ANCHOR};
use super::pop_shape::{PopShape, ShapeKind};
use super::section_link::follow_section;

pub struct Hero {
    key: Key,
}

component!(Hero);
ndekoui_gpui::default_new!(Hero);

#[allow(dead_code)]
impl Hero {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Hero {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let launch_href = format!("#{LAUNCH_ANCHOR}");
        let launch_section = launch_href.clone();
        let feed_href = format!("#{FEED_ANCHOR}");
        let feed_section = feed_href.clone();
        div()
            .look(
                Look::new()
                    .relative()
                    .overflow_x_clip()
                    .px_4()
                    .pt_12()
                    .pb_12()
                    .at_container(px(384.0), |look| look.px_6().pt_20())
                    .at_container(px(1024.0), |look| look.px_8()),
            )
            .child(
                PopShape::new(ShapeKind::Circle, SeriesSlot::Two).look(
                    Look::new()
                        .top_10()
                        .left_4()
                        .size_10()
                        .at_container(px(768.0), |look| look.top_16().left_16().size_16()),
                ),
            )
            .child(
                PopShape::new(ShapeKind::Ring, SeriesSlot::Three)
                    .look(
                        Look::new()
                            .top_24()
                            .right_4()
                            .size_12()
                            .at_container(px(768.0), |look| look.top_32().right_20().size_20()),
                    )
                    .delay(0.08),
            )
            .child(
                PopShape::new(ShapeKind::Square, SeriesSlot::Four)
                    .look(
                        Look::new()
                            .bottom_48()
                            .left_6()
                            .size_8()
                            .rotate(12.0)
                            .at_container(px(768.0), |look| {
                                look.bottom(rems(15.0)).left_24().size_12()
                            }),
                    )
                    .delay(0.16),
            )
            .child(
                Settle::new()
                    .look(
                        Look::new()
                            .relative()
                            .mx_auto()
                            .flex()
                            .max_w(rems(72.0))
                            .flex_col()
                            .items_center()
                            .gap_10(),
                    )
                    .is_shown(true)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .max_w(rems(42.0))
                                    .flex_col()
                                    .items_center()
                                    .gap_5()
                                    .text_center(),
                            )
                            .child(
                                SettleItem::new().child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().primary_ink)
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child(HERO.eyebrow),
                                ),
                            )
                            .child(
                                SettleItem::new().child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_size(rems(2.25))
                                                .line_height(rems(2.5))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .balance()
                                                .at_container(px(672.0), |look| {
                                                    look.text_size(rems(3.75))
                                                        .line_height(relative(1.0))
                                                }),
                                        )
                                        .child(HERO.title),
                                ),
                            )
                            .child(
                                SettleItem::new().child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_base()
                                                .line_height(rems(1.5)),
                                        )
                                        .child(HERO.description),
                                ),
                            )
                            .child(
                                SettleItem::new().child(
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
                                                .href(launch_href)
                                                .on_click(move |_| follow_section(&launch_section))
                                                .child(HERO.primary_action)
                                                .child(ArrowRightIcon::new()),
                                        )
                                        .child(
                                            Button::new()
                                                .size(ButtonSize::Lg)
                                                .variant(ButtonVariant::Outline)
                                                .href(feed_href)
                                                .on_click(move |_| follow_section(&feed_section))
                                                .child(HERO.secondary_action),
                                        ),
                                ),
                            ),
                    )
                    .child(
                        SettleItem::new()
                            .look(Look::new().w_full())
                            .child(Coverflow::new()),
                    ),
            )
    }
}
