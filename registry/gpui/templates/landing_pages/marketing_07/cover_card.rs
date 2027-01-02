use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::series_color_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};

use super::cover_math::{cover_opacity_of, cover_place_of, cover_stack_of};
use super::data::{GROUP_CARDS, GroupCard};

fn face_look() -> Look {
    Look::new()
        .text_color(theme().primary_foreground)
        .relative()
        .flex()
        .aspect_ratio(1.586 / 1.0)
        .w_full()
        .flex_col()
        .justify_between()
        .overflow_hidden()
        .rounded(theme().radius_2xl)
        .p_4()
        .shadow_css(&[
            BoxShadow::new(px(0.0), px(1.0), black().opacity(0.2)).blur_radius(px(2.0)),
            BoxShadow::new(px(0.0), px(16.0), black().opacity(0.35))
                .blur_radius(px(32.0))
                .spread_radius(px(-12.0)),
        ])
        .at_container(px(384.0), |look| look.p_5())
}

fn cover_look() -> Look {
    Look::new()
        .absolute()
        .top_0()
        .left_1_2()
        .cursor_grab()
        .select_none()
        .active(|look| look.cursor_grabbing())
}

fn cover_look_at(offset: f64, card_width: f64) -> Look {
    let place = cover_place_of(offset);
    let half = card_width / 2.0;
    let left = place.shift * card_width;
    Look::new()
        .w(px(card_width as f32))
        .ml(px(-half as f32))
        .translate_x(px(left as f32))
        .scale_x(place.width as f32)
        .scale_y(place.height as f32)
        .opacity(cover_opacity_of(offset) as f32)
        .z(cover_stack_of(offset))
}

const SHOWN_MEMBERS: usize = 4;

fn face_paint_of(card: &GroupCard) -> Look {
    let hue = series_color_of(card.series);
    Look::new().bg(mix(hue, black(), 0.78))
}

struct CardFace {
    key: Key,
    index: usize,
}

component!(CardFace);

impl CardFace {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            index: 0,
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }
}

impl RenderOnce for CardFace {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { index, .. } = self;

        let card = &GROUP_CARDS[index];
        let paint = face_paint_of(card);
        let shown = card.members.iter().take(SHOWN_MEMBERS);
        div()
            .look(cn([face_look(), paint]))
            .child(
                div().look(
                    Look::new()
                        .bg(theme().primary_foreground.opacity(0.1))
                        .absolute()
                        .top_neg_10()
                        .right_neg_10()
                        .size_40()
                        .rounded_full(),
                ),
            )
            .child(
                div().look(
                    Look::new()
                        .bg(theme().primary_foreground.opacity(0.07))
                        .absolute()
                        .bottom_neg_16()
                        .left_neg_8()
                        .size(rems(9.0))
                        .rounded_full(),
                ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .relative()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .border_color(theme().primary_foreground.opacity(0.9))
                                            .flex()
                                            .size_5()
                                            .items_center()
                                            .justify_center()
                                            .rounded_full()
                                            .border_2(),
                                    )
                                    .child(
                                        div().look(
                                            Look::new()
                                                .bg(theme().primary_foreground.opacity(0.9))
                                                .size_1p5()
                                                .rounded_full(),
                                        ),
                                    ),
                            )
                            .child("Tallypot"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().primary_foreground.opacity(0.9))
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(card.name),
                    ),
            )
            .child(
                div()
                    .look(Look::new().relative().flex().flex_col().gap_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().primary_foreground.opacity(0.9))
                                    .font_family(MONO)
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .tabular(),
                            )
                            .child(format!("•••• •••• •••• {}", card.last4)),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_end().justify_between().gap_3())
                            .child(
                                div()
                                    .look(Look::new().flex().children_look(|look| {
                                        look.not_first(|look| look.ml_neg_2())
                                    }))
                                    .children(shown.map(|member| {
                                        Avatar::new()
                                            .key(*member)
                                            .look(
                                                Look::new()
                                                    .ring(
                                                        px(2.0),
                                                        theme().primary_foreground.opacity(0.4),
                                                    )
                                                    .size_6(),
                                            )
                                            .seed((*member).to_string())
                                            .role(Role::Image)
                                            .aria_label((*member).to_string())
                                    })),
                            )
                            .child(
                                BrandTile::new()
                                    .brand(card.network)
                                    .size(BrandTileSize::Xl)
                                    .title(card.network_name),
                            ),
                    ),
            )
    }
}

pub struct CoverCard {
    key: Key,
    index: usize,
    position: Signal<f64>,
    card_width: f64,
    on_pick: EventHandler<usize>,
}

component!(CoverCard);

#[allow(dead_code)]
impl CoverCard {
    #[track_caller]
    pub fn new(position: Signal<f64>, card_width: f64) -> Self {
        Self {
            key: Key::here(),
            index: 0,
            position,
            card_width,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(usize) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for CoverCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            index,
            position,
            card_width,
            on_pick,
            ..
        } = self;

        let place = index as f64;
        let offset = place - position();
        html::tag()
            .look(cn([cover_look(), cover_look_at(offset, card_width)]))
            .on_click(move |_| on_pick.call(index))
            .child(CardFace::new().index(index))
    }
}
