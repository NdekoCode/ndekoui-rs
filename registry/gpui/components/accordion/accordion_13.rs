use ndekoui_gpui::prelude::*;

use crate::components::ui::accordion::{
    Accordion, AccordionContent, AccordionItem, AccordionTrigger,
};

#[derive(Clone)]
struct Question {
    value: &'static str,
    title: &'static str,
    content: &'static str,
}

const QUESTIONS: [Question; 4] = [
    Question {
        value: "free-plan",
        title: "What is included in the free plan?",
        content: "Three projects, unlimited tasks and 30 days of activity history. Invite as many teammates as you need; billing starts only when you create a fourth project.",
    },
    Question {
        value: "change-plan",
        title: "Can I change my plan later?",
        content: "Yes. An upgrade applies right away and the difference is prorated on the next invoice. A downgrade takes effect at the end of the current billing period.",
    },
    Question {
        value: "export",
        title: "How do I export my data?",
        content: "Open Settings, then Export. You receive a ZIP archive with every project as a CSV file and every attachment in its original format, usually within a few minutes.",
    },
    Question {
        value: "access",
        title: "Who can see my projects?",
        content: "Only the members you invite. Each project keeps its own access list, and a guest sees only the projects they were added to.",
    },
];

fn card_item_look() -> Look {
    Look::new()
        .rounded(theme().radius_xl)
        .border_b_0()
        .bg(theme().card)
        .px_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().border)
        .has_focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

pub struct Accordion13 {
    key: Key,
}

component!(Accordion13);
ndekoui_gpui::default_new!(Accordion13);

#[allow(dead_code)]
impl Accordion13 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Accordion13 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let default_value = vec!["export".to_string()];
        Accordion::new()
            .look(Look::new().gap_2())
            .default_value(default_value)
            .children(QUESTIONS.iter().map(|question| {
                AccordionItem::new()
                    .key(question.value)
                    .look(card_item_look())
                    .value(question.value)
                    .child(
                        AccordionTrigger::new()
                            .chevron_first(true)
                            .look(
                                Look::new()
                                    .justify_start()
                                    .gap_3()
                                    .focus_visible(|look| look.ring_width(px(0.0))),
                            )
                            .child(question.title),
                    )
                    .child(
                        AccordionContent::new()
                            .look(Look::new().pl_7())
                            .child(question.content),
                    )
            }))
    }
}
