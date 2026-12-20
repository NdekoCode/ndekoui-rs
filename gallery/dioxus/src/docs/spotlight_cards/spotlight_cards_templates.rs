//! The templates of ndekoui's Spotlight Cards page, as
//! `app/docs/spotlight-cards/spotlight-cards-templates.tsx` draws them.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    BellIcon, CalendarCheckIcon, GitPullRequestIcon, Icon, IconProps, InboxIcon, RocketIcon,
    UsersIcon,
};

use crate::components::core::spotlight_cards::{SpotlightCard, SpotlightCards};

struct Template {
    name: &'static str,
    description: &'static str,
    steps: u32,
    icon: Icon,
}

const TEMPLATES: [Template; 6] = [
    Template {
        name: "Sprint board",
        description: "Two-week cycles with a backlog and a review column",
        steps: 5,
        icon: CalendarCheckIcon,
    },
    Template {
        name: "Bug triage",
        description: "Sort new reports by impact before they reach a sprint",
        steps: 4,
        icon: InboxIcon,
    },
    Template {
        name: "Launch checklist",
        description: "Everything that has to be true on release day",
        steps: 9,
        icon: RocketIcon,
    },
    Template {
        name: "Code review rota",
        description: "Share reviews fairly across the team each week",
        steps: 3,
        icon: GitPullRequestIcon,
    },
    Template {
        name: "Onboarding",
        description: "A first week plan for someone joining the team",
        steps: 7,
        icon: UsersIcon,
    },
    Template {
        name: "Incident follow-up",
        description: "Timeline, causes and actions after an outage",
        steps: 1,
        icon: BellIcon,
    },
];

fn steps_label(count: u32) -> String {
    if count == 1 {
        return "1 step".to_string();
    }
    format!("{count} steps")
}

fn template_card_of(template: Template) -> Element {
    let icon_props = IconProps {
        class: Some("size-4".to_string()),
        ..Default::default()
    };
    let icon = (template.icon)(icon_props);

    rsx! {
        SpotlightCard {
            href: "#",
            class: "p-4",
            span { class: "keycap-3d text-muted-foreground grid size-8 place-items-center rounded-lg",
                {icon}
            }
            span { class: "text-foreground mt-4 text-sm font-medium",
                {template.name}
            }
            span { class: "text-muted-foreground mt-1 text-[13px]",
                {template.description}
            }
            span { class: "text-muted-foreground mt-3 text-xs tabular-nums",
                {steps_label(template.steps)}
            }
        }
    }
}

#[component]
pub fn SpotlightCardsTemplates() -> Element {
    rsx! {
        SpotlightCards { class: "w-full max-w-3xl sm:grid-cols-2 lg:grid-cols-3",
            for item in TEMPLATES {
                {template_card_of(item)}
            }
        }
    }
}
