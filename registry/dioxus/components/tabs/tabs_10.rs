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

const LIST: &str = concat!(
    "relative mb-2.5 inline-flex h-8 overflow-hidden rounded-full bg-card shadow-[0_1px_2px_rgb(0_0_0/0.05)] hairline-ring ring-foreground/12 ",
    "dark:bg-foreground/[0.04] dark:ring-foreground/15",
);

const INDICATOR: &str = "pointer-events-none absolute inset-y-0 left-0 w-(--active-tab-width) translate-x-(--active-tab-left) bg-foreground/[0.06] transition-[translate,width] duration-200 ease-(--ease-out-strong)";

const SEGMENT: &str = concat!(
    "h-full px-3.5 first-of-type:rounded-s-full last-of-type:rounded-e-full focus-visible:ring-inset ",
    "not-first-of-type:hairline-l border-foreground/12 dark:border-foreground/15",
);

/// An outlined pill of tabs with icons, the active segment tinted.
#[component]
pub fn Tabs10() -> Element {
    rsx! {
        Tabs { default_value: "overview", class: "w-full min-w-0",
            ScrollArea {
                TabsListPrimitive { class: LIST,
                    for tab in TABS.iter() {
                        TabsTab {
                            key: "{tab.value}",
                            value: "{tab.value}",
                            class: SEGMENT,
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
