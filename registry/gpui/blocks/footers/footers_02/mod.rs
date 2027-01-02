pub mod brand_mark;
pub mod data;

use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use self::brand_mark::TallyfoldMark;
use self::data::{BRAND, LINKS, SOCIAL_LINKS};

/// The line of a link is as high as a line of the page, as on the web.
fn link_line_look() -> Look {
    Look::new().flex().min_h_6().items_center()
}

pub struct Footers02 {
    key: Key,
}

component!(Footers02);
ndekoui_gpui::default_new!(Footers02);

#[allow(dead_code)]
impl Footers02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Footers02 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .px_4()
                    .py_8()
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
                            .items_center()
                            .gap_6()
                            .md(|look| look.flex_row().justify_between().gap_8()),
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
                                                look.ring(px(3.0), theme().ring.opacity(0.25))
                                            }),
                                    )
                                    .href("#")
                                    .child(TallyfoldMark::new())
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
                                        Look::new()
                                            .flex()
                                            .flex_wrap()
                                            .justify_center()
                                            .gap_x_5()
                                            .gap_y_2(),
                                    )
                                    .role(Role::List)
                                    .children(LINKS.iter().map(|link| {
                                        div().id(link.label).look(link_line_look()).child(
                                            html::anchor()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .rounded(theme().radius_sm)
                                                        .text_size(px(13.0))
                                                        .transition(
                                                            Moves::COLORS,
                                                            150,
                                                            Curve::Default,
                                                        )
                                                        .hover(|look| {
                                                            look.text_color(theme().foreground)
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
                            .look(Look::new().flex().items_center().gap_1())
                            .role(Role::List)
                            .children(SOCIAL_LINKS.iter().map(|link| {
                                div().id(link.label).child(
                                    Button::new()
                                        .look(Look::new().text_color(theme().muted_foreground))
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Icon)
                                        .aria_label(link.label)
                                        .href(link.href)
                                        .child((link.icon).draw().into_any_element()),
                                )
                            })),
                    ),
            )
    }
}
