use ndekoui_gpui::html;
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;

use super::contact_form::ContactForm;
use super::data::{CONTACT, CONTACT_ANCHOR, CONTACT_DETAILS};

fn detail_link_look() -> Look {
    Look::new()
        .text_color(theme().primary_ink)
        .rounded(theme().radius_sm)
        .hover(|look| look.underline())
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

pub struct Contact {
    key: Key,
}

component!(Contact);
ndekoui_gpui::default_new!(Contact);

#[allow(dead_code)]
impl Contact {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Contact {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .relative()
                    .px_4()
                    .py_16()
                    .sm(|look| look.px_6().py_24())
                    .lg(|look| look.px_8()),
            )
            .child(page::name_place(CONTACT_ANCHOR))
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .grid()
                            .max_w(rems(72.0))
                            .gap_10()
                            .lg(|look| {
                                look.grid_columns(&[Track::Fr(2.0), Track::Fr(3.0)])
                                    .gap_16()
                            }),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_8())
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_3())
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
                                            .child(CONTACT.title),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .max_w(rems(28.0))
                                                    .text_base()
                                                    .line_height(rems(1.5)),
                                            )
                                            .child(CONTACT.description),
                                    ),
                            )
                            .child(div().look(Look::new().flex().flex_col().gap_4()).children(
                                CONTACT_DETAILS.iter().map(|detail| {
                                    div()
                                        .id(detail.label)
                                        .look(Look::new().flex().items_center().gap_3())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .keycap_3d()
                                                        .text_color(theme().muted_foreground)
                                                        .flex()
                                                        .size_8()
                                                        .flex_shrink_0()
                                                        .items_center()
                                                        .justify_center()
                                                        .rounded(theme().radius_lg),
                                                )
                                                .child((detail.icon).draw().into_any_element()),
                                        )
                                        .child(
                                            div()
                                                .look(Look::new().flex().min_w_0().flex_col())
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(
                                                                    theme().muted_foreground,
                                                                )
                                                                .text_xs()
                                                                .line_height(rems(1.0)),
                                                        )
                                                        .child(detail.label),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_size(px(13.0))
                                                                .font_weight(FontWeight::MEDIUM),
                                                        )
                                                        .map(|parent| {
                                                            if let Some(href) = detail.href {
                                                                return parent.child(
                                                                    html::anchor()
                                                                        .look(detail_link_look())
                                                                        .href(href)
                                                                        .child(detail.value),
                                                                );
                                                            }
                                                            parent.child(detail.value)
                                                        }),
                                                ),
                                        )
                                }),
                            )),
                    )
                    .child(ContactForm::new()),
            )
    }
}
