use dioxus::prelude::*;
use ndekoui_dioxus::Orientation;

use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel, TabsTab};

struct Tab {
    value: &'static str,
    label: &'static str,
    content: &'static str,
}

const TABS: [Tab; 3] = [
    Tab {
        value: "overview",
        label: "Overview",
        content: "Open tasks, recent activity and the next deadlines.",
    },
    Tab {
        value: "projects",
        label: "Projects",
        content: "Three active projects, sorted by their latest update.",
    },
    Tab {
        value: "packages",
        label: "Packages",
        content: "Packages published from this workspace, with their latest version.",
    },
];

const PANEL_CARD: &str =
    "grow rounded-xl bg-card shadow-[0_1px_2px_rgb(0_0_0/0.04)] hairline-ring ring-border";

/// A segmented column of tabs next to a content card.
#[component]
pub fn Tabs17() -> Element {
    rsx! {
        Tabs {
            default_value: "overview",
            orientation: Orientation::Vertical,
            class: "w-full",
            TabsList {
                variant: TabsListVariant::Segmented,
                class: "flex-col self-start",
                for tab in TABS.iter() {
                    TabsTab {
                        key: "{tab.value}",
                        value: "{tab.value}",
                        class: "w-full",
                        "{tab.label}"
                    }
                }
            }
            div { class: PANEL_CARD,
                for tab in TABS.iter() {
                    TabsPanel { key: "{tab.value}", value: "{tab.value}",
                        p { class: "text-muted-foreground px-4 py-3 text-xs", "{tab.content}" }
                    }
                }
            }
        }
    }
}
