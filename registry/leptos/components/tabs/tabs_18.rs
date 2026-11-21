use leptos::prelude::*;
use ndekoui_leptos::Orientation;
use ndekoui_leptos::tabs::{
    TabsIndicator as TabsIndicatorPrimitive, TabsList as TabsListPrimitive,
};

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

const INDICATOR: &str = "pointer-events-none absolute top-0 left-0 h-(--active-tab-height) w-0.5 translate-y-(--active-tab-top) rounded-full bg-primary transition-[translate,height] duration-300 ease-(--ease-out-strong)";

const PANEL_CARD: &str =
    "grow rounded-xl bg-card shadow-[0_1px_2px_rgb(0_0_0/0.04)] hairline-ring ring-border";

fn tab_of(tab: &Tab) -> impl IntoView + use<> {
    let value = tab.value;
    let text = tab.label;
    view! { <TabsTab value=value class="h-8 w-full justify-start px-3">{text}</TabsTab> }
}

fn tab_of_2(tab: &Tab) -> impl IntoView + use<> {
    let value = tab.value;
    let text = tab.content;
    view! {
        <TabsPanel value=value>
            <p class="text-muted-foreground px-4 py-3 text-xs">{text}</p>
        </TabsPanel>
    }
}

/// A primary line slides along the start edge of a tab column.
#[component]
pub fn Tabs18() -> impl IntoView {
    let tabs = move || {
        let tabs = TABS.iter().map(tab_of);
        tabs.collect_view()
    };
    let tabs_2 = move || {
        let tabs_2 = TABS.iter().map(tab_of_2);
        tabs_2.collect_view()
    };
    view! {
        <Tabs default_value="overview" orientation=Orientation::Vertical class="w-full">
            <TabsListPrimitive class="hairline-l border-border relative flex flex-col self-start">
                {tabs}
                <TabsIndicatorPrimitive class=INDICATOR />
            </TabsListPrimitive>
            <div class=PANEL_CARD>{tabs_2}</div>
        </Tabs>
    }
}
