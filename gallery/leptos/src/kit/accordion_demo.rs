use leptos::prelude::*;

use crate::components::ui::accordion::{
    Accordion, AccordionContent, AccordionItem, AccordionTrigger,
};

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

fn question_item(entry: &'static Question) -> impl IntoView {
    view! {
        <AccordionItem value=entry.value>
            <AccordionTrigger>{entry.question}</AccordionTrigger>
            <AccordionContent>{entry.answer}</AccordionContent>
        </AccordionItem>
    }
}

#[component]
pub fn AccordionDemo() -> impl IntoView {
    let first_open = vec!["plan".to_owned()];

    view! {
        <Accordion default_value=first_open class="max-w-md">
            {QUESTIONS.iter().map(question_item).collect_view()}
        </Accordion>
    }
}

pub fn render() -> AnyView {
    view! { <AccordionDemo /> }.into_any()
}
