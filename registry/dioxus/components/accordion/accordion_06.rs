use dioxus::prelude::*;
use ndekoui_dioxus::accordion::{
    AccordionHeader as AccordionHeaderPrimitive, AccordionTrigger as AccordionTriggerPrimitive,
};
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    BoxIcon, CreditCardIcon, DownloadIcon, EyeIcon, Icon, IconProps, PlusIcon,
};

use crate::components::ui::accordion::{Accordion, AccordionContent, AccordionItem};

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

const TRIGGER: &str = concat!(
    "group/accordion-trigger flex flex-1 cursor-pointer items-center justify-between gap-4 rounded-md py-3 text-left text-[13px] font-medium text-foreground transition-colors ",
    "data-disabled:pointer-events-none data-disabled:opacity-50 ",
    "focus-visible:outline-none focus-visible:ring-[3px] focus-visible:ring-ring/25",
);

const PLUS_MINUS: &str = concat!(
    "size-4 shrink-0 text-muted-foreground transition-[rotate] duration-200 ease-(--ease-out-strong) group-data-panel-open/accordion-trigger:rotate-180 ",
    "[&>path:first-child]:origin-center [&>path:first-child]:transition-[rotate,opacity] [&>path:first-child]:duration-200 [&>path:first-child]:ease-(--ease-out-strong) ",
    "group-data-panel-open/accordion-trigger:[&>path:first-child]:rotate-90 group-data-panel-open/accordion-trigger:[&>path:first-child]:opacity-0",
);

#[component]
fn PlusMinusTrigger(#[props(into)] class: Option<String>, children: Element) -> Element {
    let caller_classes = class.unwrap_or_default();
    let class = cn(&[TRIGGER, &caller_classes]);
    rsx! {
        AccordionHeaderPrimitive { class: "flex",
            AccordionTriggerPrimitive { class,
                {children}
                PlusIcon { class: PLUS_MINUS }
            }
        }
    }
}

/// An icon in front of each question and a plus that becomes a minus.
#[component]
pub fn Accordion06() -> Element {
    let default_value = vec!["export".to_string()];
    rsx! {
        Accordion { default_value,
            for question in QUESTIONS.iter() {
                AccordionItem { key: "{question.value}", value: "{question.value}",
                    PlusMinusTrigger {
                        span { class: "flex items-center gap-3",
                            {
                                (question
                                    .icon)(IconProps {
                                    class: Some("text-muted-foreground size-4 shrink-0".to_string()),
                                    ..Default::default()
                                })
                            }
                            "{question.title}"
                        }
                    }
                    AccordionContent { class: "ps-7", "{question.content}" }
                }
            }
        }
    }
}
