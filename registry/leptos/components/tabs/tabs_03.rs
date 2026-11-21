use leptos::prelude::*;
use ndekoui_leptos::tabs::{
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

fn tab_of(tab: &Tab) -> impl IntoView + use<> {
    let value = tab.value;
    let text = tab.label;
    view! { <TabsTab value=value class=TAB>{text}</TabsTab> }
}

fn tab_of_2(tab: &Tab) -> impl IntoView + use<> {
    let value = tab.value;
    let text = tab.content;
    view! {
        <TabsPanel value=value>
            <p class="text-muted-foreground p-4 text-center text-xs">{text}</p>
        </TabsPanel>
    }
}

/// A primary pill slides under the active tab.
#[component]
pub fn Tabs03() -> impl IntoView {
    let tabs = move || {
        let tabs = TABS.iter().map(tab_of);
        tabs.collect_view()
    };
    let tabs_2 = move || {
        let tabs_2 = TABS.iter().map(tab_of_2);
        tabs_2.collect_view()
    };
    view! {
        <Tabs default_value="overview" class="items-center">
            <TabsListPrimitive class="relative inline-flex items-center gap-1">
                {tabs}
                <TabsIndicatorPrimitive class=INDICATOR />
            </TabsListPrimitive>
            <AnimatedSize>{tabs_2}</AnimatedSize>
        </Tabs>
    }
}
