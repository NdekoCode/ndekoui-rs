use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    BoxIcon, CalendarIcon, ChevronDownIcon, ClockIcon, CreditCardIcon, DownloadIcon, EyeIcon,
    FileSpreadsheetIcon, FolderPlusIcon, Icon, IconProps, LockIcon, RefreshCwIcon,
    UserRoundPlusIcon, UsersIcon,
};

use crate::components::ui::accordion::{
    Accordion, AccordionContent, AccordionItem, AccordionTrigger,
};
use crate::components::ui::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};

struct Answer {
    title: &'static str,
    content: &'static str,
    icon: Icon,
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
    icon: Icon,
    answers: &'static [Answer],
}

const QUESTIONS: &[Question] = &[
    Question {
        value: "free-plan",
        title: "What is included in the free plan?",
        icon: BoxIcon,
        answers: &[
            Answer {
                title: "Is there a limit on teammates?",
                content: "No. Every plan lets you invite as many teammates as you need.",
                icon: UsersIcon,
                is_open_by_default: None,
            },
            Answer {
                title: "What happens at the fourth project?",
                content: "You are asked to upgrade before creating it. Existing projects stay as they are.",
                icon: FolderPlusIcon,
                is_open_by_default: None,
            },
        ],
    },
    Question {
        value: "change-plan",
        title: "Can I change my plan later?",
        icon: CreditCardIcon,
        answers: &[
            Answer {
                title: "Are upgrades prorated?",
                content: "Yes. You pay only for the days left in the current billing period.",
                icon: CalendarIcon,
                is_open_by_default: None,
            },
            Answer {
                title: "Can I switch to yearly billing?",
                content: "Yes, at any time from the Billing page. The switch applies at the next renewal.",
                icon: RefreshCwIcon,
                is_open_by_default: None,
            },
        ],
    },
    Question {
        value: "export",
        title: "How do I export my data?",
        icon: DownloadIcon,
        answers: &[
            Answer {
                title: "Which formats are available?",
                content: "CSV for projects and tasks, and the original files for attachments.",
                icon: FileSpreadsheetIcon,
                is_open_by_default: Some(true),
            },
            Answer {
                title: "Can exports run on a schedule?",
                content: "Yes. A weekly or monthly export can be sent to the workspace owner by email.",
                icon: ClockIcon,
                is_open_by_default: None,
            },
        ],
    },
    Question {
        value: "access",
        title: "Who can see my projects?",
        icon: EyeIcon,
        answers: &[
            Answer {
                title: "Can I share a project with a guest?",
                content: "Yes. A guest sees only the projects they are invited to.",
                icon: UserRoundPlusIcon,
                is_open_by_default: None,
            },
            Answer {
                title: "Can I make a project private?",
                content: "Yes. A private project is hidden from everyone who is not a member.",
                icon: LockIcon,
                is_open_by_default: None,
            },
        ],
    },
];

const ANSWER_TRIGGER: &str = concat!(
    "group/answer flex w-full cursor-pointer gap-2 rounded-md text-left text-[13px] font-medium text-foreground ",
    "focus-visible:outline-none focus-visible:ring-[3px] focus-visible:ring-ring/25",
);

#[component]
fn AnswerRow(answer: &'static Answer) -> Element {
    let default_open = answer.is_open_by_default.unwrap_or_default();
    rsx! {
        Collapsible {
            default_open,
            class: "hairline-t border-border py-3 ps-6 pe-4",
            CollapsibleTrigger { class: ANSWER_TRIGGER,
                ChevronDownIcon { class: "text-muted-foreground mt-0.5 size-4 shrink-0 transition-[rotate] duration-200 ease-(--ease-out-strong) group-data-panel-open/answer:rotate-180" }
                span { class: "flex items-center gap-3",
                    {
                        (answer
                            .icon)(IconProps {
                            class: Some("text-muted-foreground size-4 shrink-0".to_string()),
                            ..Default::default()
                        })
                    }
                    "{answer.title}"
                }
            }
            CollapsibleContent {
                p { class: "ps-6 pt-1", "{answer.content}" }
            }
        }
    }
}

/// Questions and follow-up questions, each with its own icon.
#[component]
pub fn Accordion20() -> Element {
    let default_value = vec!["export".to_string()];
    rsx! {
        Accordion { default_value,
            for question in QUESTIONS.iter() {
                AccordionItem { key: "{question.value}", value: "{question.value}",
                    AccordionTrigger { class: "justify-start gap-3 [&>svg]:-order-1",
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
                    AccordionContent { class: "pb-0",
                        for answer in question.answers.iter() {
                            AnswerRow { key: "{answer.title}", answer }
                        }
                    }
                }
            }
        }
    }
}
