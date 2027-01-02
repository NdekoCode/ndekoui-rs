pub mod brand_mark;
pub mod data;

use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ArrowUpRightIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use self::brand_mark::TidepostMark;
use self::data::{ACTIONS, BRAND, LINKS, STATUS};

fn travel_look() -> Look {
    Look::new().transition(Moves::MOVE, 150, Curve::OutStrong)
}

fn leaving_arrow_look() -> Look {
    Look::new()
        .transition_duration(250)
        .group_hover("button", |look| {
            look.translate(rems(1.5), rems(-1.5))
                .transition_duration(200)
        })
}

fn arriving_arrow_look() -> Look {
    Look::new()
        .absolute()
        .translate(rems(-1.5), rems(1.5))
        .transition_duration(200)
        .group_hover("button", |look| {
            look.translate(px(0.0), px(0.0)).transition_duration(250)
        })
}

fn quiet_link_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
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

pub struct Footers05 {
    key: Key,
}

component!(Footers05);
ndekoui_gpui::default_new!(Footers05);

#[allow(dead_code)]
impl Footers05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Footers05 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let icon_look = cn([travel_look(), leaving_arrow_look()]);
        let icon_look_2 = cn([travel_look(), arriving_arrow_look()]);
        let look = cn([
            quiet_link_look(),
            Look::new().flex().items_center().gap_2().self_start(),
        ]);
        div()
            .look(
                Look::new()
                    .px_4()
                    .pt_16()
                    .pb_8()
                    .sm(|look| look.px_6())
                    .lg(|look| look.px_8()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(72.0))
                            .flex_col()
                            .gap_16(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new().flex().flex_col().gap_6().md(|look| {
                                    look.flex_row().items_end().justify_between().gap_12()
                                }),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().max_w(rems(36.0)).flex_col().gap_3())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_2xl()
                                                    .line_height(rems(2.0))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .balance()
                                                    .sm(|look| {
                                                        look.text_3xl().line_height(rems(2.25))
                                                    }),
                                            )
                                            .child(BRAND.headline),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_sm()
                                                    .line_height(rems(1.25)),
                                            )
                                            .child(BRAND.description),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_wrap().gap_2())
                                    .child(
                                        Button::new()
                                            .look(Look::new().pr_1())
                                            .size(ButtonSize::Lg)
                                            .href(ACTIONS.primary.href)
                                            .child(ACTIONS.primary.label)
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .bg(theme()
                                                                .primary_foreground
                                                                .opacity(0.15))
                                                            .relative()
                                                            .flex()
                                                            .size_7()
                                                            .items_center()
                                                            .justify_center()
                                                            .overflow_hidden()
                                                            .rounded_full(),
                                                    )
                                                    .data("aria-hidden", true)
                                                    .child(ArrowUpRightIcon::new().look(icon_look))
                                                    .child(
                                                        ArrowUpRightIcon::new().look(icon_look_2),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        Button::new()
                                            .size(ButtonSize::Lg)
                                            .variant(ButtonVariant::Outline)
                                            .href(ACTIONS.secondary.href)
                                            .child(ACTIONS.secondary.label),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_col()
                                    .gap_6()
                                    .lg(|look| look.flex_row().items_center().justify_between()),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_3())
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
                                            .child(TidepostMark::new())
                                            .child(BRAND.name),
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
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new())
                                    .role(Role::Navigation)
                                    .aria_label("Footer")
                                    .child(
                                        div()
                                            .look(
                                                Look::new().flex().flex_wrap().gap_x_5().gap_y_2(),
                                            )
                                            .role(Role::List)
                                            .children(LINKS.iter().map(|link| {
                                                div().id(link.label).look(link_line_look()).child(
                                                    html::anchor()
                                                        .look(quiet_link_look())
                                                        .href(link.href)
                                                        .child(link.label),
                                                )
                                            })),
                                    ),
                            )
                            .child(
                                html::anchor()
                                    .look(look)
                                    .href(STATUS.href)
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .bg(theme().success)
                                                    .size_2()
                                                    .rounded_full(),
                                            )
                                            .data("aria-hidden", true),
                                    )
                                    .child(STATUS.label),
                            ),
                    ),
            )
    }
}
