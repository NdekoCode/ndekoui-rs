//! The accordion's demo, as `app/kit/_demos/data-display-demos.tsx` draws
//! it in ndekoui.

use dioxus::prelude::*;

use crate::components::ui::accordion::{
    Accordion, AccordionContent, AccordionItem, AccordionTrigger,
};

/// A question of the demo, with the value its item opens under.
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

/// Three questions, the first one open.
#[component]
pub fn AccordionDemo() -> Element {
    let first_open = vec!["plan".to_owned()];

    rsx! {
        Accordion { default_value: first_open, class: "max-w-md",
            for entry in QUESTIONS.iter() {
                AccordionItem { key: "{entry.value}", value: entry.value,
                    AccordionTrigger { "{entry.question}" }
                    AccordionContent { "{entry.answer}" }
                }
            }
        }
    }
}

pub fn render() -> Element {
    rsx! {
        AccordionDemo {}
    }
}
