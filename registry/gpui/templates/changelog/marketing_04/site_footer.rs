use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::brand_mark::LoomboardMark;
use super::data::{BRAND, CATEGORIES, SOCIAL_LINKS};
use super::newsletter_form::NewsletterForm;

fn current_attribute_of(is_current: bool) -> Option<&'static str> {
    if is_current {
        return Some("page");
    }
    None
}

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
                    .pt_16()
                    .pb_10()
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
                            .gap(rems(3.5)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .grid()
                                    .gap_12()
                                    .lg(|look| {
                                        look
                                            .grid_columns(&[Track::Fr(1.0), Track::Fr(1.4)])
                                            .gap_16()
                                    }),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().items_start().gap_6())
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col().gap_3())
                                            .child(
                                                html::anchor()
                                                    .look(
                                                        Look::new()
                                                            .flex()
                                                            .items_center()
                                                            .gap_2()
                                                            .self_start()
                                                            .rounded(theme().radius_md)
                                                            .text_sm()
                                                            .line_height(rems(1.25))
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .focus_visible(|look| {
                                                                look.ring(px(3.0), theme().ring.opacity(0.25))
                                                            }),
                                                    )
                                                    .href("#")
                                                    .child(LoomboardMark::new())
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
                                            ),
                                    )
                                    .child(NewsletterForm::new()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .grid()
                                            .grid_cols(2)
                                            .gap_x_6()
                                            .gap_y_10()
                                            .sm(|look| look.grid_cols(4)),
                                    )
                                    .role(Role::Navigation)
                                    .aria_label("Footer")
                                    .children(
                                        CATEGORIES
                                            .iter()
                                            .map(|category| {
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
                                                            .children(
                                                                category
                                                                    .links
                                                                    .iter()
                                                                    .map(|link| {
                                                                        div()
                                                                            .id(link.label)
                                                                            .look(link_line_look())
                                                                            .child(
                                                                                html::anchor()
                                                                                    .look(
                                                                                        Look::new()
                                                                                            .text_color(theme().foreground.opacity(0.8))
                                                                                            .rounded(theme().radius_sm)
                                                                                            .text_size(px(13.0))
                                                                                            .transition(Moves::COLORS, 150, Curve::Default)
                                                                                            .hover(|look| look.text_color(theme().foreground))
                                                                                            .focus_visible(|look| {
                                                                                                look.ring(px(3.0), theme().ring.opacity(0.25))
                                                                                            })
                                                                                            .when_data(
                                                                                                "aria-current=page",
                                                                                                |look| {
                                                                                                    look
                                                                                                        .text_color(theme().foreground)
                                                                                                        .font_weight(FontWeight::MEDIUM)
                                                                                                },
                                                                                            ),
                                                                                    )
                                                                                    .href(link.href)
                                                                                    .when_some(
                                                                                        current_attribute_of(link.is_current),
                                                                                        |parent, text| parent.aria_current(text),
                                                                                    )
                                                                                    .child(link.label),
                                                                            )
                                                                    }),
                                                            ),
                                                    )
                                            }),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_col_reverse()
                                    .gap_4()
                                    .sm(|look| look.flex_row().items_center().justify_between()),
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
                                        Look::new()
                                            .ml_neg_2()
                                            .flex()
                                            .items_center()
                                            .gap_1()
                                            .sm(|look| look.ml_0()),
                                    )
                                    .role(Role::List)
                                    .children(
                                        SOCIAL_LINKS
                                            .iter()
                                            .map(|link| {
                                                div()
                                                    .id(link.label)
                                                    .child(
                                                        Button::new()
                                                            .look(Look::new().text_color(theme().muted_foreground))
                                                            .variant(ButtonVariant::Ghost)
                                                            .size(ButtonSize::Icon)
                                                            .aria_label(link.label)
                                                            .href(link.href)
                                                            .child((link.icon).draw().into_any_element()),
                                                    )
                                            }),
                                    ),
                            ),
                    ),
            )
    }
}
