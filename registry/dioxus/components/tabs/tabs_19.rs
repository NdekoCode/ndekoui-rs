use dioxus::prelude::*;
use ndekoui_dioxus::Orientation;
use ndekoui_dioxus::icons::{BoxIcon, HouseIcon, Icon, IconProps, PanelsTopLeftIcon};
use ndekoui_dioxus::tabs::{
    TabsIndicator as TabsIndicatorPrimitive, TabsList as TabsListPrimitive,
};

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

const INDICATOR: &str = "pointer-events-none absolute top-0 left-0 h-(--active-tab-height) w-0.5 translate-y-(--active-tab-top) rounded-full bg-primary transition-[translate,height] duration-300 ease-(--ease-out-strong)";

const TAB: &str = "h-8 w-full justify-start rounded-md px-2.5 hover:bg-foreground/5";

const PANEL_CARD: &str =
    "grow rounded-xl bg-card shadow-[0_1px_2px_rgb(0_0_0/0.04)] hairline-ring ring-border";

/// Icon rows that tint on hover, marked by a sliding primary line.
#[component]
pub fn Tabs19() -> Element {
    rsx! {
        Tabs {
            default_value: "overview",
            orientation: Orientation::Vertical,
            class: "w-full",
            TabsListPrimitive { class: "relative flex flex-col gap-1 self-start ps-1.5",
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
