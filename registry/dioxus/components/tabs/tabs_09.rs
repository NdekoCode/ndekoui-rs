use dioxus::prelude::*;
use ndekoui_dioxus::icons::{BoxIcon, HouseIcon, Icon, IconProps, PanelsTopLeftIcon};
use ndekoui_dioxus::tabs::{
    TabsIndicator as TabsIndicatorPrimitive, TabsList as TabsListPrimitive,
};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::scroll_area::ScrollArea;
use crate::components::ui::tabs::{Tabs, TabsPanel, TabsTab};

struct Tab {
    value: &'static str,
    label: &'static str,
    icon: Icon,
    content: &'static str,
}

const TABS: [Tab; 3] = [
    Tab {
        value: "overview",
        label: "Overview",
        icon: HouseIcon,
        content: "Open tasks, recent activity and the next deadlines.",
    },
    Tab {
        value: "projects",
        label: "Projects",
        icon: PanelsTopLeftIcon,
        content: "Three active projects, sorted by their latest update.",
    },
    Tab {
        value: "packages",
        label: "Packages",
        icon: BoxIcon,
        content: "Packages published from this workspace, with their latest version.",
    },
];

const INDICATOR: &str = "pointer-events-none absolute top-0 left-0 h-(--active-tab-height) w-(--active-tab-width) translate-x-(--active-tab-left) rounded-full bg-primary transition-[translate,width] duration-200 ease-(--ease-out-strong)";

const TAB: &str = "h-7 rounded-full px-3 data-active:text-primary-foreground";

/// A primary pill slides between tabs that carry an icon.
#[component]
pub fn Tabs09() -> Element {
    rsx! {
        Tabs { default_value: "overview", class: "w-full min-w-0",
            ScrollArea {
                TabsListPrimitive { class: "relative mb-2.5 inline-flex items-center gap-1",
                    for tab in TABS.iter() {
                        TabsTab {
                            key: "{tab.value}",
                            value: "{tab.value}",
                            class: TAB,
                            {
                                (tab
                                    .icon)(IconProps {
                                    class: Some("-ms-0.5 opacity-60".to_string()),
                                    ..Default::default()
                                })
                            }
                            "{tab.label}"
                        }
                    }
                    TabsIndicatorPrimitive { class: INDICATOR }
                }
            }
            AnimatedSize {
                for tab in TABS.iter() {
                    TabsPanel { key: "{tab.value}", value: "{tab.value}",
                        p { class: "text-muted-foreground px-4 pb-4 text-center text-xs",
                            "{tab.content}"
                        }
                    }
                }
            }
        }
    }
}
