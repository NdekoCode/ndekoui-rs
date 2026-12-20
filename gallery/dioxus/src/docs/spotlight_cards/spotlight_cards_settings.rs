//! The settings of ndekoui's Spotlight Cards page, as
//! `app/docs/spotlight-cards/spotlight-cards-settings.tsx` draws them.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::ChevronRightIcon;

use crate::components::core::spotlight_cards::{SpotlightCard, SpotlightCards, SpotlightTint};

struct Section {
    title: &'static str,
    description: &'static str,
}

const SECTIONS: [Section; 4] = [
    Section {
        title: "Workspace",
        description: "Name, address and the default view for new members",
    },
    Section {
        title: "Members and roles",
        description: "Invite people and decide who can change billing",
    },
    Section {
        title: "Notifications",
        description: "Choose what reaches your inbox and what stays in the app",
    },
    Section {
        title: "Security",
        description: "Two-step sign-in, sessions and allowed domains",
    },
];

fn section_card_of(section: Section) -> Element {
    rsx! {
        SpotlightCard {
            href: "#",
            class: "px-4 py-3.5",
            span { class: "flex items-center gap-3",
                span { class: "flex flex-1 flex-col gap-0.5",
                    span { class: "text-foreground text-sm font-medium",
                        {section.title}
                    }
                    span { class: "text-muted-foreground text-[13px]",
                        {section.description}
                    }
                }
                ChevronRightIcon { class: "text-muted-foreground size-4" }
            }
        }
    }
}

#[component]
pub fn SpotlightCardsSettings() -> Element {
    rsx! {
        SpotlightCards {
            tint: SpotlightTint::Neutral,
            class: "w-full max-w-2xl sm:grid-cols-2",
            for item in SECTIONS {
                {section_card_of(item)}
            }
        }
    }
}
