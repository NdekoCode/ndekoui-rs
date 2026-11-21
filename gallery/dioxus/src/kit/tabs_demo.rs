//! The tabs' demo, as `app/kit/_demos/navigation-demos.tsx` draws it in
//! ndekoui.

use dioxus::prelude::*;

use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel, TabsTab};

const TAB_PANEL: &str = "text-muted-foreground text-[13px]";

/// Two tab lists side by side: tabs on a hairline, and tabs in a tray.
#[component]
pub fn TabsDemo() -> Element {
    rsx! {
        div { class: "grid w-full gap-8 sm:grid-cols-2",
            Tabs { default_value: "overview",
                TabsList {
                    TabsTab { value: "overview", "Overview" }
                    TabsTab { value: "activity", "Activity" }
                    TabsTab { value: "settings", "Settings" }
                }
                TabsPanel { value: "overview", class: TAB_PANEL, "The project at a glance." }
                TabsPanel { value: "activity", class: TAB_PANEL, "What changed, newest first." }
                TabsPanel { value: "settings", class: TAB_PANEL, "Name, members and access." }
            }
            Tabs { default_value: "list",
                TabsList { variant: TabsListVariant::Segmented,
                    TabsTab { value: "list", "List" }
                    TabsTab { value: "board", "Board" }
                    TabsTab { value: "timeline", "Timeline" }
                }
                TabsPanel { value: "list", class: TAB_PANEL, "Rows grouped by status." }
                TabsPanel { value: "board", class: TAB_PANEL, "Columns you can drag cards across." }
                TabsPanel { value: "timeline", class: TAB_PANEL, "Bars on a calendar." }
            }
        }
    }
}

/// The demo, for its tile on the kit page.
pub fn render() -> Element {
    rsx! {
        TabsDemo {}
    }
}
