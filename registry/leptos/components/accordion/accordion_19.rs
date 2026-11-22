use leptos::prelude::*;
use ndekoui_leptos::icons::ChevronDownIcon;

use crate::components::ui::accordion::{
    Accordion, AccordionContent, AccordionItem, AccordionTrigger,
};
use crate::components::ui::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};

struct Answer {
    title: &'static str,
    content: &'static str,
    is_open_by_default: Option<bool>,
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

const ROWS: &str =
    "rounded-xl bg-card shadow-[0_1px_2px_rgb(0_0_0/0.04)] hairline-ring ring-border";

const ROW_ITEM: &str = concat!(
    "relative overflow-hidden outline-none first:rounded-t-xl last:rounded-b-xl ",
    "has-[[data-slot=accordion-trigger]:focus-visible]:z-10 ",
    "has-[[data-slot=accordion-trigger]:focus-visible]:ring-[3px] ",
    "has-[[data-slot=accordion-trigger]:focus-visible]:ring-ring/25",
);

const ANSWER_TRIGGER: &str = concat!(
    "group/answer flex w-full cursor-pointer gap-2 rounded-md text-left text-[13px] font-medium text-foreground ",
    "focus-visible:outline-none focus-visible:ring-[3px] focus-visible:ring-ring/25",
);

fn answer_of(answer: &'static Answer) -> impl IntoView + use<> {
    view! { <AnswerRow answer=answer /> }
}

fn question_of(question: &'static Question) -> impl IntoView + use<> {
    let answers = move || {
        let answers = question.answers.iter().map(answer_of);
        answers.collect_view()
    };
    let value = question.value;
    let text = question.title;
    view! {
        <AccordionItem value=value class=ROW_ITEM>
            <AccordionTrigger class="px-4 focus-visible:ring-0">{text}</AccordionTrigger>
            <AccordionContent class="pb-0">{answers}</AccordionContent>
        </AccordionItem>
    }
}

#[component]
fn AnswerRow(answer: &'static Answer) -> impl IntoView {
    let text = answer.title;
    let text_2 = answer.content;
    view! {
        <Collapsible
            default_open=answer.is_open_by_default.unwrap_or_default()
            class="hairline-t border-border bg-foreground/[0.025] px-4 py-3"
        >
            <CollapsibleTrigger class=ANSWER_TRIGGER>
                <ChevronDownIcon
                    class="text-muted-foreground mt-0.5 size-4 shrink-0 transition-[rotate] duration-200 ease-(--ease-out-strong) group-data-panel-open/answer:rotate-180"
                />
                {text}
            </CollapsibleTrigger>
            <CollapsibleContent>
                <p class="ps-6 pt-1">{text_2}</p>
            </CollapsibleContent>
        </Collapsible>
    }
}

/// Each question opens on follow-up questions that open on their own.
#[component]
pub fn Accordion19() -> impl IntoView {
    let questions = move || {
        let questions = QUESTIONS.iter().map(question_of);
        questions.collect_view()
    };
    let default_value = vec!["export".to_string()];
    view! { <Accordion default_value=default_value class=ROWS>{questions}</Accordion> }
}
