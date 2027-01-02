pub mod back_to_top;
pub mod brand_mark;
pub mod data;

use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use self::back_to_top::BackToTop;
use self::brand_mark::FernwickMark;
use self::data::{BRAND, CATEGORIES, LEGAL_LINKS};

fn link_look() -> Look {
    Look::new()
        .text_color(theme().foreground.opacity(0.8))
        .rounded(theme().radius_sm)
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

/// The line of a link is as high as a line of the page, as on the web.
fn link_line_look() -> Look {
    Look::new().flex().min_h_6().items_center()
}

pub struct Footers03 {
    key: Key,
}

component!(Footers03);
ndekoui_gpui::default_new!(Footers03);

#[allow(dead_code)]
impl Footers03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Footers03 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let href = format!("mailto:{}", BRAND.email);
        div()
            .look(
                Look::new()
                    .overflow_hidden()
                    .px_4()
                    .pt_16()
                    .sm(|look| look.px_6())
                    .lg(|look| look.px_8()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .container()
                            .mx_auto()
                            .flex()
                            .max_w(rems(72.0))
                            .flex_col(),
                    )
                    .child(
                        div()
                            .look(Look::new().grid().gap_12().md(|look| {
                                look.grid_columns(&[Track::Fr(1.0), Track::Fr(1.5)])
                                    .gap_16()
                            }))
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().items_start().gap_4())
                                    .child(
                                        html::anchor()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .items_center()
                                                    .gap_2()
                                                    .rounded(theme().radius_md)
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .focus_visible(|look| {
                                                        look.ring(
                                                            px(3.0),
                                                            theme().ring.opacity(0.25),
                                                        )
                                                    }),
                                            )
                                            .href("#")
                                            .child(FernwickMark::new())
                                            .child(BRAND.name),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .max_w_80()
                                                    .text_size(px(13.0)),
                                            )
                                            .child(BRAND.tagline),
                                    )
                                    .child(
                                        html::anchor()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().primary_ink)
                                                    .rounded(theme().radius_sm)
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .hover(|look| look.underline())
                                                    .focus_visible(|look| {
                                                        look.ring(
                                                            px(3.0),
                                                            theme().ring.opacity(0.25),
                                                        )
                                                    }),
                                            )
                                            .href(href)
                                            .child(BRAND.email),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .grid()
                                            .grid_cols(2)
                                            .gap_x_6()
                                            .gap_y_10()
                                            .sm(|look| look.grid_cols(3)),
                                    )
                                    .role(Role::Navigation)
                                    .aria_label("Footer")
                                    .children(CATEGORIES.iter().map(|category| {
                                        div()
                                            .id(category.title)
                                            .look(Look::new().flex().flex_col().gap_3())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child(category.title),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().flex().flex_col().gap_2())
                                                    .role(Role::List)
                                                    .children(category.links.iter().map(|link| {
                                                        div()
                                                            .id(link.label)
                                                            .look(link_line_look())
                                                            .child(
                                                                html::anchor()
                                                                    .look(link_look())
                                                                    .href(link.href)
                                                                    .child(link.label),
                                                            )
                                                    })),
                                            )
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mt(rems(3.5))
                                    .flex()
                                    .flex_col()
                                    .gap_4()
                                    .sm(|look| look.flex_row().items_center().justify_between()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_col()
                                            .gap_3()
                                            .sm(|look| look.flex_row().items_center().gap_6()),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(BRAND.copyright),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new().flex().flex_wrap().gap_x_5().gap_y_2(),
                                            )
                                            .role(Role::List)
                                            .children(LEGAL_LINKS.iter().map(|link| {
                                                div().id(link.label).look(link_line_look()).child(
                                                    html::anchor()
                                                        .look(
                                                            Look::new()
                                                                .text_color(
                                                                    theme().muted_foreground,
                                                                )
                                                                .rounded(theme().radius_sm)
                                                                .text_xs()
                                                                .line_height(rems(1.0))
                                                                .transition(
                                                                    Moves::COLORS,
                                                                    150,
                                                                    Curve::Default,
                                                                )
                                                                .hover(|look| {
                                                                    look.text_color(
                                                                        theme().foreground,
                                                                    )
                                                                })
                                                                .focus_visible(|look| {
                                                                    look.ring(
                                                                        px(3.0),
                                                                        theme().ring.opacity(0.25),
                                                                    )
                                                                }),
                                                        )
                                                        .href(link.href)
                                                        .child(link.label),
                                                )
                                            })),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .ml_neg_2p5()
                                            .sm(|look| look.ml_0().mr_neg_2p5()),
                                    )
                                    .child(BackToTop::new()),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground.opacity(0.07))
                                    .pointer_events_none()
                                    .mt_6()
                                    .text_center()
                                    .using(|look, vars| look.text_size(vars.cqw(20.0)))
                                    .using(|look, vars| look.h(vars.cqw(16.0)))
                                    .overflow_hidden()
                                    .line_height(relative(1.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .whitespace_nowrap()
                                    .select_none(),
                            )
                            .data("aria-hidden", true)
                            .child(BRAND.wordmark),
                    ),
            )
    }
}
