pub mod data;

use gpui::Role;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::ui::accordion::{
    Accordion, AccordionContent, AccordionItem, AccordionTrigger,
};
use crate::components::ui::button::{Button, ButtonVariant};

use self::data::{QUESTION_GROUPS, SECTION};

/// Left above a topic when its link brings it to the top.
const TOPIC_MARGIN_PX: f64 = 32.0;

const FIRST_QUESTION_ID: &str = QUESTION_GROUPS[0].questions[0].id;

pub struct Faqs01 {
    key: Key,
}

component!(Faqs01);
ndekoui_gpui::default_new!(Faqs01);

#[allow(dead_code)]
impl Faqs01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

fn go_to_topic(topic_id: &str) {
    let topic = format!("#{topic_id}");
    page::start_on(&topic, TOPIC_MARGIN_PX, false);
}

impl RenderOnce for Faqs01 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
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
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_col()
                                    .items_start()
                                    .gap_6()
                                    .lg(|look| look.sticky().top_12().self_start()),
                            )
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
                                            .child(SECTION.title),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .max_w_96()
                                                    .text_base()
                                                    .line_height(rems(1.5)),
                                            )
                                            .child(SECTION.description),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().hidden().lg(|look| look.block()))
                                    .role(Role::Navigation)
                                    .aria_label("Question topics")
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col().gap_0p5())
                                            .role(Role::List)
                                            .children(QUESTION_GROUPS.iter().map(|group| {
                                                div().id(group.id).child(
                                                    html::anchor()
                                                        .look(
                                                            Look::new()
                                                                .text_color(
                                                                    theme().muted_foreground,
                                                                )
                                                                .mx_neg_2()
                                                                .flex()
                                                                .h_8()
                                                                .items_center()
                                                                .rounded(theme().radius_md)
                                                                .px_2()
                                                                .text_size(px(13.0))
                                                                .transition(
                                                                    Moves::COLORS,
                                                                    150,
                                                                    Curve::Default,
                                                                )
                                                                .hover(|look| {
                                                                    look.text_color(
                                                                        theme().foreground,
                                                                    )
                                                                    .bg(theme()
                                                                        .foreground
                                                                        .opacity(0.05))
                                                                })
                                                                .focus_visible(|look| {
                                                                    look.ring(
                                                                        px(3.0),
                                                                        theme().ring.opacity(0.25),
                                                                    )
                                                                }),
                                                        )
                                                        .href(format!("#{}", group.id))
                                                        .on_click(move |_| go_to_topic(group.id))
                                                        .child(group.title),
                                                )
                                            })),
                                    ),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .href(SECTION.contact_href)
                                    .child(SECTION.contact_label),
                            ),
                    )
                    .child(div().look(Look::new().flex().flex_col().gap_10()).children(
                        QUESTION_GROUPS.iter().map(|group| {
                            div()
                                .id(group.id)
                                .look(Look::new().flex().flex_col().gap_1())
                                .child(page::name_place(group.id))
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().primary_ink)
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child(group.title),
                                )
                                .child(
                                    Accordion::new()
                                        .default_value(vec![FIRST_QUESTION_ID.to_string()])
                                        .children(group.questions.iter().map(|item| {
                                            AccordionItem::new()
                                                .key(item.id)
                                                .value(item.id)
                                                .child(
                                                    AccordionTrigger::new()
                                                        .look(
                                                            Look::new()
                                                                .text_sm()
                                                                .line_height(rems(1.25)),
                                                        )
                                                        .child(item.question),
                                                )
                                                .child(
                                                    AccordionContent::new()
                                                        .look(
                                                            Look::new()
                                                                .text_sm()
                                                                .line_height(relative(1.625)),
                                                        )
                                                        .child(item.answer),
                                                )
                                        })),
                                )
                        }),
                    )),
            )
    }
}
