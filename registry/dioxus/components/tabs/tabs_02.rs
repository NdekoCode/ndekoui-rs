use dioxus::prelude::*;
use ndekoui_dioxus::tabs::{
    TabsIndicator as TabsIndicatorPrimitive, TabsList as TabsListPrimitive,
};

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

const INDICATOR: &str = "pointer-events-none absolute top-0 left-0 h-(--active-tab-height) w-(--active-tab-width) translate-x-(--active-tab-left) rounded-md bg-foreground/[0.06] transition-[translate,width] duration-200 ease-(--ease-out-strong)";

/// A soft tint slides to the active tab, with no track behind.
#[component]
pub fn Tabs02() -> Element {
    rsx! {
        Tabs { default_value: "overview", class: "items-center",
            TabsListPrimitive { class: "relative inline-flex items-center gap-0.5",
                for tab in TABS.iter() {
                    TabsTab {
                        key: "{tab.value}",
                        value: "{tab.value}",
                        class: "h-7 rounded-md px-3",
                        "{tab.label}"
                    }
                }
                TabsIndicatorPrimitive { class: INDICATOR }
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
