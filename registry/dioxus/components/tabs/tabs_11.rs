use dioxus::prelude::*;
use ndekoui_dioxus::icons::{BoxIcon, HouseIcon, Icon, IconProps, PanelsTopLeftIcon};
use ndekoui_dioxus::tabs::TabsList as TabsListPrimitive;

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

const LIST: &str = "relative mb-2.5 flex w-max min-w-full gap-0.5 before:pointer-events-none before:absolute before:inset-x-0 before:bottom-0 before:h-(--hairline) before:bg-border";

const FOLDER_TAB: &str = concat!(
    "h-8 rounded-t-lg px-3 hairline-x hairline-t border-border bg-foreground/[0.03] ",
    "data-active:bg-card",
);

/// Folder tabs with an icon before each label.
#[component]
pub fn Tabs11() -> Element {
    rsx! {
        Tabs { default_value: "overview", class: "w-full min-w-0",
            ScrollArea {
                TabsListPrimitive { class: LIST,
                    for tab in TABS.iter() {
                        TabsTab {
                            key: "{tab.value}",
                            value: "{tab.value}",
                            class: FOLDER_TAB,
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
