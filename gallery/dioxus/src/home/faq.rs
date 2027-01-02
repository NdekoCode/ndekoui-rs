use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CodeIcon, Icon, IconProps, InfoIcon};

use super::reveal::Reveal;
use super::section_heading::SectionHeading;
use crate::site::question_cards::{Question, QuestionCards};
use crate::site::tray_style::TRAY;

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
            Question {
                id: "react",
                question: "Should I use this edition or the React one?",
                answer: "Use Rust when your server is in Rust already, or when you ship a desktop or mobile app from the same code. Choose React instead when your app is in React today, when you count on npm packages, or when your team writes TypeScript. The Why Rust page of the docs compares the two.",
            },
            Question {
                id: "versions",
                question: "Which versions does it support?",
                answer: "Leptos 0.8, Dioxus 0.7 and GPUI 0.3, with Tailwind CSS 4 for the first two. Leptos 0.9 and Dioxus 0.8 are still pre-releases: the components will follow once they are stable.",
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
                answer: "Install the command once with cargo install ndekoui, or put npx in front of it and install nothing. In your project, run ndekoui init, then ndekoui add with the name of the component. The theme and the pieces it uses come with it.",
            },
            Question {
                id: "frameworks",
                question: "Does it work with Leptos, Dioxus and GPUI?",
                answer: "Yes. Every item exists for the three. The command is the same for all three: it reads your project's Cargo.toml and adds the version that fits. On this site, the switch beside the name draws every page with Leptos or with Dioxus. Choose GPUI there, and each item is drawn by GPUI itself, with its GPUI code.",
            },
            Question {
                id: "stack",
                question: "Which libraries does it build on?",
                answer: "Leptos and Dioxus, with our own headless parts for behaviour and accessibility, our own motion module for animation, Tailwind CSS 4 for styling and Hugeicons for icons. The GPUI version takes its behaviour from gpui-base and is styled in Rust, without Tailwind.",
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

fn group_view_of(group: &'static QuestionGroup) -> Element {
    let props = IconProps {
        class: Some("size-4".to_string()),
        ..Default::default()
    };
    let glyph = (group.icon)(props);
    let name = group.name;
    rsx! {
        div { class: "flex flex-col gap-1.5",
            p { class: "text-muted-foreground flex items-center gap-2 px-5 pt-2.5 pb-1 text-[13px] font-medium",
                {glyph}
                "{name}"
            }
            QuestionCards { questions: group.questions }
        }
    }
}

#[component]
pub fn HomeFaq() -> Element {
    let classes = cn(&[TRAY, "flex flex-col gap-1.5"]);
    rsx! {
        section {
            aria_labelledby: "faq-title",
            class: "grid gap-8 lg:grid-cols-[minmax(0,2fr)_minmax(0,3fr)] lg:gap-6",
            SectionHeading {
                id: "faq-title",
                title: "What people ask first",
                lead: "The short answers.",
                description: "The repository has the long ones.",
                class: "content-start lg:pt-5",
            }
            Reveal { is_large: true,
                div { class: classes, {GROUPS.iter().map(group_view_of)} }
            }
        }
    }
}
