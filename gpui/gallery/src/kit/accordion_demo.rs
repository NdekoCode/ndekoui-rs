use ndekoui_gpui::prelude::*;

use crate::components::ui::accordion::{
    Accordion, AccordionContent, AccordionItem, AccordionTrigger,
};

#[derive(Clone)]
struct Question {
    value: &'static str,
    question: &'static str,
    answer: &'static str,
}

static QUESTIONS: [Question; 3] = [
    Question {
        value: "plan",
        question: "Can I change my plan later?",
        answer: "Yes. The new price applies from the next billing date.",
    },
    Question {
        value: "private",
        question: "Who can see a private project?",
        answer: "Only the people you invite to it, and the workspace admins.",
    },
    Question {
        value: "export",
        question: "How do I export my tasks?",
        answer: "From the project menu, as a CSV or a JSON file.",
    },
];

pub struct AccordionDemo {
    key: Key,
}

component!(AccordionDemo);
ndekoui_gpui::default_new!(AccordionDemo);

#[allow(dead_code)]
impl AccordionDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AccordionDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let first_open = vec!["plan".to_owned()];

        Accordion::new()
            .look(Look::new().max_w(rems(28.0)))
            .default_value(first_open)
            .children(QUESTIONS.iter().map(|entry| {
                AccordionItem::new()
                    .key(entry.value)
                    .value(entry.value)
                    .child(AccordionTrigger::new().child(entry.question))
                    .child(AccordionContent::new().child(entry.answer))
            }))
    }
}
