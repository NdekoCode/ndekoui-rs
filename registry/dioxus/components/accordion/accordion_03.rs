use dioxus::prelude::*;

use crate::components::ui::accordion::{
    Accordion, AccordionContent, AccordionItem, AccordionTrigger,
};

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

/// The chevron sits before the question and the answer lines up with the text.
#[component]
pub fn Accordion03() -> Element {
    let default_value = vec!["export".to_string()];
    rsx! {
        Accordion { default_value,
            for question in QUESTIONS.iter() {
                AccordionItem { key: "{question.value}", value: "{question.value}",
                    AccordionTrigger { class: "justify-start gap-3 [&>svg]:-order-1", "{question.title}" }
                    AccordionContent { class: "ps-7", "{question.content}" }
                }
            }
        }
    }
}
