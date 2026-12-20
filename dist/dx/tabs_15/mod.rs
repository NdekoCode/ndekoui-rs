use dioxus::prelude::*;

use crate::components::animated_size::AnimatedSize;
use crate::components::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel};
use crate::components::tooltip::{Tooltip, TooltipContent, TooltipStore, use_tooltip_handle};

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

/// Icon tabs whose names show in one tooltip that glides between them.
#[component]
pub fn Tabs15() -> Element {
    let tab_hint = use_tooltip_handle::<&'static str>();
    let shown = tab_hint.payload();
    rsx! {
        Tabs { default_value: "overview", class: "items-center",
            TabsList { variant: TabsListVariant::Segmented,
                HintedTabs { tab_hint }
            }
            Tooltip { handle: TooltipStore::from(tab_hint),
                TooltipContent { glide: true,
                    if let Some(hint) = shown {
                        "{hint}"
                    }
                }
            }
            AnimatedSize {
                for panel in PANELS.iter() {
                    TabsPanel { key: "{panel.value}", value: "{panel.value}",
                        p { class: "text-muted-foreground p-4 text-center text-xs",
                            "{panel.content}"
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
