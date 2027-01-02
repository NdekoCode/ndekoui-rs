use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use super::brand_mark::TallypotMark;
use super::data::{BRAND, FOOTER_LINKS};
use super::section_link::follow_section;

/// The line of a link is as high as a line of the page, as on the web.
fn link_line_look() -> Look {
    Look::new().flex().min_h_6().items_center()
}

pub struct SiteFooter {
    key: Key,
}

component!(SiteFooter);
ndekoui_gpui::default_new!(SiteFooter);

#[allow(dead_code)]
impl SiteFooter {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SiteFooter {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .px_4()
                    .py_8()
                    .at_container(px(384.0), |look| look.px_6())
                    .at_container(px(1024.0), |look| look.px_8()),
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
                            .at_container(px(768.0), |look| {
                                look.flex_row().justify_between().gap_8()
                            }),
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
                                    .child(TallypotMark::new())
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
                        html::tag()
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
                                    .children(FOOTER_LINKS.iter().map(|link| {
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
                                                .on_click(move |_| follow_section(link.href))
                                                .child(link.label),
                                        )
                                    })),
                            ),
                    ),
            )
    }
}
