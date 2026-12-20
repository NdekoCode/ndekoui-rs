//! Questions whose answers grow out of the left edge on a spring.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::ChevronRightIcon;
use ndekoui_dioxus::motion::{SpringOptions, Target, Transition};

use crate::components::core::accordion::{
    Accordion, AccordionContent, AccordionItem, AccordionTrigger, AccordionVariants,
};

const TRANSITION: Transition = Transition::Spring(SpringOptions::physical(120.0, 20.0, 1.0));

const VARIANTS: AccordionVariants = AccordionVariants {
    expanded: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    collapsed: Target {
        opacity: Some(0.0),
        scale: Some(0.7),
        ..Target::NONE
    },
};

/// One item: what names it, its trigger and its text.
struct Item {
    value: &'static str,
    title: &'static str,
    text: &'static str,
}

const ITEMS: [Item; 4] = [
    Item {
        value: "getting-started",
        title: "How do I move my team to Tidewell?",
        text: "Import your boards from a CSV file or connect your old tool from the import page. Members keep their assignments, and due dates land on the same days in every time zone.",
    },
    Item {
        value: "notifications",
        title: "Can I choose which notifications I get?",
        text: "Yes. Pick a channel for each kind of update: mentions by email, assignments in the app, a daily summary at 9 am. Quiet hours mute everything except direct mentions.",
    },
    Item {
        value: "offline",
        title: "Does it work offline?",
        text: "The desktop app keeps the last 30 days of boards on your device. Changes made offline sync as soon as you are back online, and conflicts are listed for you to review.",
    },
    Item {
        value: "cancel-plan",
        title: "What happens if I cancel my plan?",
        text: "Your workspace switches to the free plan at the end of the billing period. Nothing is deleted: boards over the free limit become read only until you upgrade again.",
    },
];

#[component]
pub fn AccordionVariant() -> Element {
    rsx! {
        Accordion {
            class: "flex w-full flex-col",
            transition: TRANSITION,
            variants: VARIANTS,
            for item in ITEMS {
                AccordionItem {
                    key: "{item.value}",
                    value: item.value,
                    class: "py-2",
                    AccordionTrigger { class: "text-foreground w-full py-0.5 text-left text-sm font-medium",
                        div { class: "flex items-center",
                            ChevronRightIcon { class: "text-muted-foreground size-4 transition-transform duration-200 group-data-expanded:rotate-90",
                            }
                            div { class: "ml-2", {item.title} }
                        }
                    }
                    AccordionContent { class: "origin-left",
                        p { class: "text-muted-foreground pt-1 pr-2 pl-6 text-[13px]", {item.text} }
                    }
                }
            }
        }
    }
}
