use dioxus::prelude::*;
use ndekoui_dioxus::Orientation;

use crate::components::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel};
use crate::components::tooltip::{
    Side, Tooltip, TooltipContent, TooltipStore, use_tooltip_handle,
};

use self::parts::hinted_tabs::HintedTabs;

struct Panel {
    value: &'static str,
    content: &'static str,
}

const PANELS: [Panel; 3] = [
    Panel {
        value: "overview",
        content: "Open tasks, recent activity and the next deadlines.",
    },
    Panel {
        value: "projects",
        content: "Three active projects, sorted by their latest update.",
    },
    Panel {
        value: "packages",
        content: "Packages published from this workspace, with their latest version.",
    },
];

const PANEL_CARD: &str =
    "grow rounded-xl bg-card shadow-[0_1px_2px_rgb(0_0_0/0.04)] hairline-ring ring-border";

/// A column of icon tabs next to a content card; their names show in one
/// tooltip that glides beside them.
#[component]
pub fn Tabs16() -> Element {
    let tab_hint = use_tooltip_handle::<&'static str>();
    let shown = tab_hint.payload();
    rsx! {
        Tabs {
            default_value: "overview",
            orientation: Orientation::Vertical,
            class: "w-full",
            TabsList {
                variant: TabsListVariant::Segmented,
                class: "flex-col self-start",
                HintedTabs { tab_hint }
            }
            Tooltip { handle: TooltipStore::from(tab_hint),
                TooltipContent { glide: true, side: Side::Right,
                    if let Some(hint) = shown {
                        "{hint}"
                    }
                }
            }
            div { class: PANEL_CARD,
                for panel in PANELS.iter() {
                    TabsPanel { key: "{panel.value}", value: "{panel.value}",
                        p { class: "text-muted-foreground px-4 py-3 text-xs", "{panel.content}" }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
