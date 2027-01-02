use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::recipes::focus_ring;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::chip::Chip;
use crate::components::ui::wash::Wash;

use super::cover::{Cover, CoverSize};
use super::data::{Post, topic_of};

fn link_look() -> Look {
    Look::new()
        .group("group")
        .flex()
        .h_full()
        .rounded(theme().radius_xl)
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::OutStrong)
        .active(|look| look.scale(0.97))
}

fn card_link_look() -> Look {
    Look::new()
        .flex_col()
        .gap_3()
        .p_2()
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn featured_link_look() -> Look {
    Look::new()
        .flex_col()
        .gap_4()
        .p_2()
        .active(|look| look.scale(0.99))
        .at_container(px(768.0), |look| {
            look.grid()
                .grid_columns(&[Track::Fr(1.1), Track::Fr(1.0)])
                .gap_6()
        })
}

fn featured_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .relative()
        .rounded(theme().radius_2xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn topic_line_of(post: &'static Post) -> AnyElement {
    let topic = topic_of(post.topic);
    let color = series_color_of(topic.series);
    div()
        .look(
            Look::new()
                .flex()
                .items_center()
                .gap_2()
                .text_xs()
                .line_height(rems(1.0)),
        )
        .child(Chip::new().color(color).child(topic.label))
        .child(
            div()
                .look(Look::new().text_color(theme().muted_foreground).tabular())
                .child(format!("{} min read", post.minutes)),
        )
        .into_any_element()
}

fn byline_of(post: &'static Post) -> AnyElement {
    div()
        .look(
            Look::new()
                .flex()
                .min_w_0()
                .items_center()
                .gap_2()
                .text_xs()
                .line_height(rems(1.0)),
        )
        .child(Avatar::new().look(Look::new().size_5()).seed(post.author))
        .child(div().look(Look::new().truncate()).child(post.author))
        .child(
            div()
                .look(Look::new().text_color(theme().muted_foreground))
                .data("aria-hidden", true)
                .child("·"),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .flex_shrink_0(),
                )
                .child(post.date),
        )
        .into_any_element()
}

pub struct PostCard {
    key: Key,
    post: &'static Post,
}

component!(PostCard);

#[allow(dead_code)]
impl PostCard {
    #[track_caller]
    pub fn new(post: &'static Post) -> Self {
        Self {
            key: Key::here(),
            post,
        }
    }
}

impl RenderOnce for PostCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { post, .. } = self;

        let own_link_look = cn([link_look(), card_link_look(), focus_ring()]);
        div().look(Look::new().h_full()).child(
            html::anchor()
                .look(own_link_look)
                .href(post.href)
                .child(Cover::new(post.topic).seed(post.id))
                .child(
                    div()
                        .look(Look::new().flex().flex_1().flex_col().gap_2().px_1().pb_1())
                        .child(topic_line_of(post))
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_base()
                                        .line_height(rems(1.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .balance(),
                                )
                                .child(post.title),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .line_clamp(3)
                                        .text_size(px(13.0)),
                                )
                                .child(post.excerpt),
                        )
                        .child(
                            div()
                                .look(Look::new().mt_auto().pt_1())
                                .child(byline_of(post)),
                        ),
                ),
        )
    }
}

pub struct FeaturedPost {
    key: Key,
    post: &'static Post,
}

component!(FeaturedPost);

#[allow(dead_code)]
impl FeaturedPost {
    #[track_caller]
    pub fn new(post: &'static Post) -> Self {
        Self {
            key: Key::here(),
            post,
        }
    }
}

impl RenderOnce for FeaturedPost {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { post, .. } = self;

        let own_link_look = cn([link_look(), featured_link_look(), focus_ring()]);
        div().look(featured_look()).child(Wash::new()).child(
            html::anchor()
                .look(own_link_look)
                .href(post.href)
                .child(
                    Cover::new(post.topic)
                        .seed(post.id)
                        .size(CoverSize::Featured),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .flex_col()
                                .gap_3()
                                .px_2()
                                .pb_2()
                                .at_container(px(768.0), |look| look.py_6().pr_6()),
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
                                .child("Latest post"),
                        )
                        .child(topic_line_of(post))
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_xl()
                                        .line_height(rems(1.75))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .balance()
                                        .at_container(px(768.0), |look| {
                                            look.text_2xl().line_height(rems(2.0))
                                        }),
                                )
                                .child(post.title),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_sm()
                                        .line_height(rems(1.25)),
                                )
                                .child(post.excerpt),
                        )
                        .child(
                            div()
                                .look(Look::new().mt_auto().pt_2())
                                .child(byline_of(post)),
                        ),
                ),
        )
    }
}
