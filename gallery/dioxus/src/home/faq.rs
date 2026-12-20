//! The questions people ask first, as `app/_home/home-faq.tsx` draws them.
//! ndekoui's last group, on contributing, waits for a public repository.

use dioxus::prelude::*;
use ndekoui_dioxus::accordion::{
    Accordion, AccordionHeader, AccordionItem, AccordionPanel, AccordionTrigger,
};
use ndekoui_dioxus::icons::{CodeIcon, Icon, IconProps, InfoIcon, MessageCircleIcon};

use super::reveal::Reveal;
use super::section_heading::{STAGGER_MS, SectionHeading};

struct Question {
    id: &'static str,
    question: &'static str,
    answer: &'static str,
}

struct QuestionGroup {
    name: &'static str,
    icon: Icon,
    questions: &'static [Question],
}

const GROUPS: [QuestionGroup; 2] = [
    QuestionGroup {
        name: "General",
        icon: InfoIcon,
        questions: &[
            Question {
                id: "free",
                question: "Is ndekoui free?",
                answer: "Yes. Every primitive, component, block and template is free and open source, for personal and commercial projects.",
            },
            Question {
                id: "origin",
                question: "Where do the components come from?",
                answer: "They are the Rust port of ndekoui's React components, on the same data and design language.",
            },
        ],
    },
    QuestionGroup {
        name: "Using it",
        icon: CodeIcon,
        questions: &[
            Question {
                id: "install",
                question: "How do I install a component?",
                answer: "Run cargo ndekoui init in your project, then cargo ndekoui add with the name of the component. The theme and the pieces it uses come with it.",
            },
            Question {
                id: "frameworks",
                question: "Does it work with both Leptos and Dioxus?",
                answer: "Yes. Every item exists in both, and the command is the same: it reads your project's Cargo.toml and adds the version that fits. On this site, the switch beside the name draws every page in the framework you choose, and each code window shows both.",
            },
            Question {
                id: "stack",
                question: "Which libraries does it build on?",
                answer: "Leptos or Dioxus, with our own headless parts for behaviour and accessibility, our own motion module for animation, Tailwind CSS 4 for styling and Hugeicons for icons.",
            },
            Question {
                id: "colours",
                question: "Can I change the colours?",
                answer: "Yes. Every colour is a token of the theme. Change the primary colour and its ink pair, and the whole library follows in light and dark.",
            },
            Question {
                id: "motion",
                question: "What happens when someone turns motion off?",
                answer: "The theme keeps fades and colour changes and drops movement when the system asks for reduced motion. Components animated from Rust fall back to a fade or an instant change.",
            },
        ],
    },
];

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
            class: "bg-card hairline-ring ring-border rounded-2xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            AccordionHeader {
                AccordionTrigger { class: "group focus-visible:ring-ring/25 data-[panel-open]:text-primary-ink flex w-full items-center justify-between gap-4 rounded-2xl px-5 py-4 text-left text-base font-medium outline-none focus-visible:ring-[3px]",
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

fn group_view_of(index: usize, group: &'static QuestionGroup) -> Element {
    let props = IconProps {
        class: Some("size-4".to_string()),
        ..Default::default()
    };
    let glyph = (group.icon)(props);
    let name = group.name;
    rsx! {
        Reveal { delay: index * STAGGER_MS, class: "flex flex-col gap-3",
            p { class: "text-muted-foreground flex items-center gap-2 text-sm font-medium",
                {glyph}
                "{name}"
            }
            Accordion { class: "flex flex-col gap-3",
                {group.questions.iter().map(question_card_of)}
            }
        }
    }
}

#[component]
pub fn HomeFaq() -> Element {
    let groups = GROUPS
        .iter()
        .enumerate()
        .map(|(index, group)| group_view_of(index, group));
    rsx! {
        section { aria_labelledby: "faq-title", class: "flex flex-col gap-10 lg:gap-12",
            SectionHeading {
                id: "faq-title",
                icon: rsx! {
                    MessageCircleIcon { class: "size-4" }
                },
                eyebrow: "Questions",
                lead: "Everything",
                title: "people ask first",
                description: "The short answers.",
                is_centered: true,
            }
            div { class: "mx-auto flex w-full max-w-3xl flex-col gap-8", {groups} }
        }
    }
}
