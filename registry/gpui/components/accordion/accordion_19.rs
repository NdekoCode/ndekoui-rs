use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::accordion::{
    Accordion, AccordionContent, AccordionItem, AccordionTrigger,
};
use crate::components::ui::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};

#[derive(Clone)]
struct Answer {
    title: &'static str,
    content: &'static str,
    is_open_by_default: Option<bool>,
}

impl PartialEq for Answer {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

struct Question {
    value: &'static str,
    title: &'static str,
    answers: &'static [Answer],
}

const QUESTIONS: &[Question] = &[
    Question {
        value: "free-plan",
        title: "What is included in the free plan?",
        answers: &[
            Answer {
                title: "Is there a limit on teammates?",
                content: "No. Every plan lets you invite as many teammates as you need.",
                is_open_by_default: None,
            },
            Answer {
                title: "What happens at the fourth project?",
                content: "You are asked to upgrade before creating it. Existing projects stay as they are.",
                is_open_by_default: None,
            },
        ],
    },
    Question {
        value: "change-plan",
        title: "Can I change my plan later?",
        answers: &[
            Answer {
                title: "Are upgrades prorated?",
                content: "Yes. You pay only for the days left in the current billing period.",
                is_open_by_default: None,
            },
            Answer {
                title: "Can I switch to yearly billing?",
                content: "Yes, at any time from the Billing page. The switch applies at the next renewal.",
                is_open_by_default: None,
            },
        ],
    },
    Question {
        value: "export",
        title: "How do I export my data?",
        answers: &[
            Answer {
                title: "Which formats are available?",
                content: "CSV for projects and tasks, and the original files for attachments.",
                is_open_by_default: Some(true),
            },
            Answer {
                title: "Can exports run on a schedule?",
                content: "Yes. A weekly or monthly export can be sent to the workspace owner by email.",
                is_open_by_default: None,
            },
        ],
    },
    Question {
        value: "access",
        title: "Who can see my projects?",
        answers: &[
            Answer {
                title: "Can I share a project with a guest?",
                content: "Yes. A guest sees only the projects they are invited to.",
                is_open_by_default: None,
            },
            Answer {
                title: "Can I make a project private?",
                content: "Yes. A private project is hidden from everyone who is not a member.",
                is_open_by_default: None,
            },
        ],
    },
];

fn rows_look() -> Look {
    Look::new()
        .rounded(theme().radius_xl)
        .bg(theme().card)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().border)
}

fn row_item_look() -> Look {
    Look::new()
        .relative()
        .overflow_hidden()
        .first(|look| look.rounded_t(theme().radius_xl))
        .last(|look| look.rounded_b(theme().radius_xl))
        .has_focus_visible(|look| look.z(10).ring(px(3.0), theme().ring.opacity(0.25)))
}

fn answer_trigger_look() -> Look {
    Look::new()
        .group("answer")
        .flex()
        .w_full()
        .cursor_pointer()
        .gap_2()
        .rounded(theme().radius_md)
        .text_left()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme().foreground)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

struct AnswerRow {
    key: Key,
    answer: &'static Answer,
}

component!(AnswerRow);

impl AnswerRow {
    #[track_caller]
    pub fn new(answer: &'static Answer) -> Self {
        Self {
            key: Key::here(),
            answer,
        }
    }
}

impl RenderOnce for AnswerRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { answer, .. } = self;

        let default_open = answer.is_open_by_default.unwrap_or_default();
        Collapsible::new()
            .look(
                Look::new()
                    .hairline_t()
                    .border_color(theme().border)
                    .bg(theme().foreground.opacity(0.025))
                    .px_4()
                    .py_3(),
            )
            .default_open(default_open)
            .child(
                CollapsibleTrigger::new()
                    .look(answer_trigger_look())
                    .child(
                        ChevronDownIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .mt_0p5()
                                .size_4()
                                .flex_shrink_0()
                                .transition(Moves::MOVE, 200, Curve::OutStrong)
                                .group_data("answer", "panel-open", |look| look.rotate(180.0)),
                        ),
                    )
                    .child(answer.title),
            )
            .child(
                CollapsibleContent::new()
                    .child(div().look(Look::new().pl_6().pt_1()).child(answer.content)),
            )
    }
}

pub struct Accordion19 {
    key: Key,
}

component!(Accordion19);
ndekoui_gpui::default_new!(Accordion19);

#[allow(dead_code)]
impl Accordion19 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Accordion19 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let default_value = vec!["export".to_string()];
        Accordion::new()
            .look(rows_look())
            .default_value(default_value)
            .children(QUESTIONS.iter().map(|question| {
                AccordionItem::new()
                    .key(question.value)
                    .look(row_item_look())
                    .value(question.value)
                    .child(
                        AccordionTrigger::new()
                            .look(
                                Look::new()
                                    .px_4()
                                    .focus_visible(|look| look.ring_width(px(0.0))),
                            )
                            .child(question.title),
                    )
                    .child(
                        AccordionContent::new().look(Look::new().pb_0()).children(
                            question
                                .answers
                                .iter()
                                .map(|answer| AnswerRow::new(answer).key(answer.title)),
                        ),
                    )
            }))
    }
}
