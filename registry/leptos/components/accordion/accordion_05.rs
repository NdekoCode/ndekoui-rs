use leptos::prelude::*;
use ndekoui_leptos::icons::{BoxIcon, CreditCardIcon, DownloadIcon, EyeIcon, Icon, IconProps};

use crate::components::ui::accordion::{
    Accordion, AccordionContent, AccordionItem, AccordionTrigger,
};

struct Question {
    value: &'static str,
    icon: Icon,
    title: &'static str,
    content: &'static str,
}

const QUESTIONS: [Question; 4] = [
    Question {
        value: "free-plan",
        icon: BoxIcon,
        title: "What is included in the free plan?",
        content: "Three projects, unlimited tasks and 30 days of activity history. Invite as many teammates as you need; billing starts only when you create a fourth project.",
    },
    Question {
        value: "change-plan",
        icon: CreditCardIcon,
        title: "Can I change my plan later?",
        content: "Yes. An upgrade applies right away and the difference is prorated on the next invoice. A downgrade takes effect at the end of the current billing period.",
    },
    Question {
        value: "export",
        icon: DownloadIcon,
        title: "How do I export my data?",
        content: "Open Settings, then Export. You receive a ZIP archive with every project as a CSV file and every attachment in its original format, usually within a few minutes.",
    },
    Question {
        value: "access",
        icon: EyeIcon,
        title: "Who can see my projects?",
        content: "Only the members you invite. Each project keeps its own access list, and a guest sees only the projects they were added to.",
    },
];

fn question_of(question: &Question) -> impl IntoView + use<> {
    let value = question.value;
    let glyph = (question.icon)(
        IconProps::builder()
            .class("text-muted-foreground size-4 shrink-0")
            .build(),
    );
    let text = question.title;
    let text_2 = question.content;
    view! {
        <AccordionItem value=value>
            <AccordionTrigger>
                <span class="flex items-center gap-3">{glyph} {text}</span>
            </AccordionTrigger>
            <AccordionContent class="ps-7">{text_2}</AccordionContent>
        </AccordionItem>
    }
}

/// An icon in front of each question and a chevron at the end.
#[component]
pub fn Accordion05() -> impl IntoView {
    let questions = move || {
        let questions = QUESTIONS.iter().map(question_of);
        questions.collect_view()
    };
    let default_value = vec!["export".to_string()];
    view! { <Accordion default_value=default_value>{questions}</Accordion> }
}
