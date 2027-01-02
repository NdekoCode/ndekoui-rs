use gpui::Empty;
use ndekoui_gpui::prelude::*;

use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};

use super::data::{ARTICLE, SITE_NAME};

pub struct SitePage {
    key: Key,
    aside: AnyElement,
}

component!(SitePage);
ndekoui_gpui::default_new!(SitePage);

#[allow(dead_code)]
impl SitePage {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            aside: Empty.into_any_element(),
        }
    }

    pub fn aside(mut self, aside: impl IntoElement) -> Self {
        self.aside = aside.into_any_element();
        self
    }
}

impl RenderOnce for SitePage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { aside, .. } = self;

        div()
            .look(Look::new().flex().flex_col())
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_b()
                            .border_color(theme().border)
                            .flex()
                            .h(rems(3.5))
                            .flex_shrink_0()
                            .items_center()
                            .gap_2p5()
                            .px_4()
                            .at_container(px(576.0), |look| look.px_8()),
                    )
                    .child(CompanyMark::new().seed(SITE_NAME).size(CompanyMarkSize::Lg))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child(SITE_NAME),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .ml_3()
                                    .hidden()
                                    .text_size(px(13.0))
                                    .at_container(px(448.0), |look| look.block()),
                            )
                            .child(ARTICLE.section),
                    )
                    .child(
                        div()
                            .look(Look::new().ml_auto().flex().items_center())
                            .child(aside),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .w_full()
                            .max_w(rems(42.0))
                            .flex_col()
                            .gap_5()
                            .px_4()
                            .pt_10()
                            .pb_56()
                            .at_container(px(576.0), |look| look.px_8().pt(rems(3.5))),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().primary_ink)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(ARTICLE.section),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance()
                                            .at_container(px(576.0), |look| {
                                                look.text_3xl().line_height(rems(2.25))
                                            }),
                                    )
                                    .child(ARTICLE.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(ARTICLE.meta),
                            ),
                    )
                    .children(ARTICLE.paragraphs.iter().map(|paragraph| {
                        div()
                            .id(*paragraph)
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_base()
                                    .line_height(relative(1.625)),
                            )
                            .child(*paragraph)
                    })),
            )
    }
}
