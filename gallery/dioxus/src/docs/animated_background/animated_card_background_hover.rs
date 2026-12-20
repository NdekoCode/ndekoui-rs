//! The hovered cards of ndekoui's Animated Background page, as
//! `app/docs/animated-background/animated-card-background-hover.tsx` draws
//! them: one background follows the pointer from card to card.

use dioxus::prelude::*;
use ndekoui_dioxus::motion::Transition;

use crate::components::core::animated_background::{AnimatedBackground, AnimatedBackgroundItem};

const TRAVEL: Transition = Transition::spring(0.6, 0.2);

struct Item {
    id: &'static str,
    title: &'static str,
    description: &'static str,
}

const ITEMS: [Item; 6] = [
    Item {
        id: "inbox",
        title: "Inbox",
        description: "Mentions and replies waiting for you.",
    },
    Item {
        id: "calendar",
        title: "Calendar",
        description: "Every meeting of the team in one week view.",
    },
    Item {
        id: "boards",
        title: "Boards",
        description: "Plan a launch from first idea to release.",
    },
    Item {
        id: "documents",
        title: "Documents",
        description: "Specs and notes that stay next to the work.",
    },
    Item {
        id: "reports",
        title: "Reports",
        description: "Time spent per project, updated each night.",
    },
    Item {
        id: "automations",
        title: "Automations",
        description: "Move a card when a pull request is merged.",
    },
];

#[component]
pub fn AnimatedCardBackgroundHover() -> Element {
    rsx! {
        div { class: "grid grid-cols-2 p-10 md:grid-cols-3",
            AnimatedBackground {
                class: "bg-foreground/[0.04] rounded-lg",
                transition: TRAVEL,
                enable_hover: true,
                for item in ITEMS {
                    AnimatedBackgroundItem { key: "{item.id}", id: "card-{item.id}",
                        div { class: "flex flex-col space-y-1 p-4 select-none",
                            h3 { class: "text-foreground text-sm font-medium", {item.title} }
                            p { class: "text-muted-foreground text-[13px]", {item.description} }
                        }
                    }
                }
            }
        }
    }
}
