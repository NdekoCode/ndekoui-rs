use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};

use super::data::handle_of;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .w_full()
        .max_w_80()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .p_6()
        .shadow_css(&[
            BoxShadow::new(px(0.0), px(4.0), black().opacity(0.05))
                .blur_radius(px(6.0))
                .spread_radius(px(-1.0)),
            BoxShadow::new(px(0.0), px(2.0), black().opacity(0.05))
                .blur_radius(px(4.0))
                .spread_radius(px(-2.0)),
        ])
}

fn line_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.07))
        .block()
        .h_3()
        .rounded_full()
}

fn arrive_look() -> Look {
    Look::new()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.starting(|look| look.translate_y(px(0.0))))
        .starting(|look| look.translate_y(rems(0.25)).opacity(0.0))
}

pub struct ProfileCard {
    key: Key,
    name: Signal<String>,
    headline: Signal<String>,
    topics: Signal<Vec<&'static str>>,
}

component!(ProfileCard);

#[allow(dead_code)]
impl ProfileCard {
    #[track_caller]
    pub fn new(
        name: Signal<String>,
        headline: Signal<String>,
        topics: Signal<Vec<&'static str>>,
    ) -> Self {
        Self {
            key: Key::here(),
            name,
            headline,
            topics,
        }
    }
}

impl RenderOnce for ProfileCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            name,
            headline,
            topics,
            ..
        } = self;

        let shown_name = name.read().trim().to_string();
        let shown_headline = headline.read().trim().to_string();
        let handle = handle_of(&shown_name);
        let has_name = !shown_name.is_empty();
        let has_headline = !shown_headline.is_empty();
        let has_topics = !topics.read().is_empty();
        div().look(card_look()).child(
            div()
                .look(
                    Look::new()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_4()
                        .text_center(),
                )
                .map(|parent| {
                    if has_name {
                        return parent.child(
                            Avatar::new()
                                .look(Look::new().size_20())
                                .seed(shown_name.clone()),
                        );
                    }
                    parent.child(
                        div().look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.06))
                                .size_20()
                                .rounded_full(),
                        ),
                    )
                })
                .child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .min_h_11()
                                .w_full()
                                .flex_col()
                                .items_center()
                                .justify_center()
                                .gap_1p5(),
                        )
                        .map(|parent| {
                            if has_name {
                                return parent.child(
                                    div()
                                        .look(arrive_look())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .block()
                                                        .max_w(rems(15.0))
                                                        .truncate()
                                                        .text_base()
                                                        .line_height(rems(1.5))
                                                        .font_weight(FontWeight::SEMIBOLD),
                                                )
                                                .child(shown_name),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .block()
                                                        .max_w(rems(15.0))
                                                        .truncate()
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child(format!("@{handle}")),
                                        ),
                                );
                            }
                            parent
                                .child(div().look(cn([line_look(), Look::new().w(relative(0.55))])))
                                .child(div().look(cn([line_look(), Look::new().w(relative(0.35))])))
                        }),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .min_h_10()
                                .w_full()
                                .flex_col()
                                .items_center()
                                .justify_center()
                                .gap_1p5(),
                        )
                        .map(|parent| {
                            if has_headline {
                                return parent.child(
                                    div()
                                        .look(Look::new().w_full().text_size(px(13.0)))
                                        .child(shown_headline),
                                );
                            }
                            parent
                                .child(div().look(cn([line_look(), Look::new().w(relative(0.85))])))
                                .child(div().look(cn([line_look(), Look::new().w_3_5()])))
                        }),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .min_h_6()
                                .flex_wrap()
                                .justify_center()
                                .gap_1p5(),
                        )
                        .map(|parent| {
                            if has_topics {
                                return parent.children(topics().into_iter().map(|topic| {
                                    div().id(topic).look(arrive_look()).child(
                                        Badge::new().variant(BadgeVariant::Secondary).child(topic),
                                    )
                                }));
                            }
                            parent
                                .child(
                                    div().look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.07))
                                            .h_5()
                                            .w(rems(3.5))
                                            .rounded_full(),
                                    ),
                                )
                                .child(
                                    div().look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.07))
                                            .h_5()
                                            .w(rems(4.5))
                                            .rounded_full(),
                                    ),
                                )
                        }),
                ),
        )
    }
}
