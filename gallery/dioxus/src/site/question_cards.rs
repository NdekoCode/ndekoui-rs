use dioxus::prelude::*;

use super::tray_style::TRAY_CELL;
use ndekoui_dioxus::accordion::{
    Accordion, AccordionHeader, AccordionItem, AccordionPanel, AccordionTrigger,
};

#[derive(PartialEq, Eq)]
pub struct Question {
    pub id: &'static str,
    pub question: &'static str,
    pub answer: &'static str,
}

#[component]
fn PlusMinus() -> Element {
    rsx! {
        span {
            aria_hidden: "true",
            class: "bg-foreground/[0.05] group-data-[panel-open]:bg-primary group-data-[panel-open]:text-primary-foreground relative flex size-6 shrink-0 items-center justify-center rounded-md transition-colors duration-200",
            span { class: "absolute h-px w-2.5 bg-current" }
            span { class: "absolute h-2.5 w-px bg-current transition-transform duration-200 ease-out group-data-[panel-open]:scale-y-0" }
        }
    }
}

fn question_card_of(item: &'static Question) -> Element {
    let question = item.question;
    let answer = item.answer;
    rsx! {
        AccordionItem {
            value: item.id,
            class: TRAY_CELL,
            AccordionHeader {
                AccordionTrigger { class: "group focus-visible:ring-ring/25 data-[panel-open]:text-primary-ink flex w-full items-center justify-between gap-4 rounded-[inherit] px-5 py-4 text-left text-base font-medium outline-none focus-visible:ring-[3px]",
                    "{question}"
                    PlusMinus {}
                }
            }
            AccordionPanel { class: "h-[var(--accordion-panel-height)] overflow-hidden transition-[height] duration-200 ease-out data-[ending-style]:h-0 data-[starting-style]:h-0 motion-reduce:transition-none",
                p { class: "text-muted-foreground px-5 pb-5 text-sm leading-relaxed text-pretty",
                    "{answer}"
                }
            }
        }
    }
}

#[component]
pub fn QuestionCards(questions: &'static [Question]) -> Element {
    rsx! {
        Accordion { class: "flex flex-col gap-1.5", {questions.iter().map(question_card_of)} }
    }
}
