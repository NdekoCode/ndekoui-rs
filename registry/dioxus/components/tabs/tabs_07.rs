use dioxus::prelude::*;
use ndekoui_dioxus::tabs::TabsList as TabsListPrimitive;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::tabs::{Tabs, TabsPanel, TabsTab};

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

const LIST: &str = "relative flex w-full gap-0.5 before:pointer-events-none before:absolute before:inset-x-0 before:bottom-0 before:h-(--hairline) before:bg-border";

const FOLDER_TAB: &str = concat!(
    "h-8 rounded-t-lg px-3 hairline-x hairline-t border-border bg-foreground/[0.03] ",
    "data-active:bg-card",
);

/// The active tab opens onto the content below its baseline.
#[component]
pub fn Tabs07() -> Element {
    rsx! {
        Tabs { default_value: "overview", class: "w-full",
            TabsListPrimitive { class: LIST,
                for tab in TABS.iter() {
                    TabsTab {
                        key: "{tab.value}",
                        value: "{tab.value}",
                        class: FOLDER_TAB,
                        "{tab.label}"
                    }
                }
            }
            AnimatedSize {
                for tab in TABS.iter() {
                    TabsPanel { key: "{tab.value}", value: "{tab.value}",
                        p { class: "text-muted-foreground p-4 text-center text-xs",
                            "{tab.content}"
                        }
                    }
                }
            }
        }
    }
}
