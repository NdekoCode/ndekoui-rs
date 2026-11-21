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

const INDICATOR: &str = "pointer-events-none absolute top-0 left-0 h-(--active-tab-height) w-(--active-tab-width) translate-x-(--active-tab-left) rounded-full bg-primary transition-[translate,width] duration-200 ease-(--ease-out-strong)";

const TAB: &str = "h-7 rounded-full px-3 data-active:text-primary-foreground";

/// A primary pill slides under the active tab.
#[component]
pub fn Tabs03() -> Element {
    rsx! {
        Tabs { default_value: "overview", class: "items-center",
            TabsListPrimitive { class: "relative inline-flex items-center gap-1",
                for tab in TABS.iter() {
                    TabsTab {
                        key: "{tab.value}",
                        value: "{tab.value}",
                        class: TAB,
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
