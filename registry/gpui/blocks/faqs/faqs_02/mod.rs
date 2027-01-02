pub mod data;

use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::accordion::{
    Accordion, AccordionContent, AccordionItem, AccordionTrigger,
};
use crate::components::ui::avatar::Avatar;

use self::data::{CONTACT, QUESTIONS, SECTION};

const FIRST_QUESTION_ID: &str = QUESTIONS[0].id;

pub struct Faqs02 {
    key: Key,
}

component!(Faqs02);
ndekoui_gpui::default_new!(Faqs02);

#[allow(dead_code)]
impl Faqs02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Faqs02 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let default_value = vec![FIRST_QUESTION_ID.to_string()];
        div()
            .look(
                Look::new()
                    .px_4()
                    .py_16()
                    .sm(|look| look.px_6().py_24())
                    .lg(|look| look.px_8()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(42.0))
                            .flex_col()
                            .items_center()
                            .gap_10(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .gap_3()
                                    .text_center(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance()
                                            .sm(|look| look.text_3xl().line_height(rems(2.25))),
                                    )
                                    .child(SECTION.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_base()
                                            .line_height(rems(1.5)),
                                    )
                                    .child(SECTION.description),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().card)
                                    .ring(theme().hairline, theme().border)
                                    .w_full()
                                    .rounded(theme().radius_xl)
                                    .px_5()
                                    .py_1()
                                    .shadow_css(&[BoxShadow::new(
                                        px(0.0),
                                        px(1.0),
                                        black().opacity(0.04),
                                    )
                                    .blur_radius(px(2.0))])
                                    .dark(|look| look.bg(theme().foreground.opacity(0.03))),
                            )
                            .child(Accordion::new().default_value(default_value).children(
                                QUESTIONS.iter().map(|item| {
                                    AccordionItem::new()
                                        .key(item.id)
                                        .value(item.id)
                                        .child(
                                            AccordionTrigger::new()
                                                .look(
                                                    Look::new()
                                                        .py_4()
                                                        .text_sm()
                                                        .line_height(rems(1.25)),
                                                )
                                                .child(item.question),
                                        )
                                        .child(
                                            AccordionContent::new()
                                                .look(
                                                    Look::new()
                                                        .pb_4()
                                                        .text_sm()
                                                        .line_height(relative(1.625)),
                                                )
                                                .child(item.answer),
                                        )
                                }),
                            )),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .gap_3()
                                    .text_center()
                                    .sm(|look| look.flex_row().text_left()),
                            )
                            .child(
                                Avatar::new()
                                    .look(Look::new().size_8())
                                    .seed(CONTACT.person.name)
                                    .role(Role::Image)
                                    .aria_label(CONTACT.person.name),
                            )
                            .child(
                                html::inline()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0)),
                                    )
                                    .child(CONTACT.lead)
                                    .child(" ")
                                    .child(
                                        html::anchor()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().primary_ink)
                                                    .rounded(theme().radius_sm)
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .hover(|look| look.underline())
                                                    .focus_visible(|look| {
                                                        look.ring(
                                                            px(3.0),
                                                            theme().ring.opacity(0.25),
                                                        )
                                                    }),
                                            )
                                            .href(CONTACT.href)
                                            .child(CONTACT.link_label),
                                    )
                                    .child(" ")
                                    .child(CONTACT.tail),
                            ),
                    ),
            )
    }
}
