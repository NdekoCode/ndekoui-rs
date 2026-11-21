use leptos::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel, TabsTab};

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

fn tab_of(tab: &Tab) -> impl IntoView + use<> {
    let value = tab.value;
    let text = tab.label;
    view! { <TabsTab value=value>{text}</TabsTab> }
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

/// A raised plate slides to the active tab on a grey track.
#[component]
pub fn Tabs01() -> impl IntoView {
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
            <TabsList variant=TabsListVariant::Segmented>{tabs}</TabsList>
            <AnimatedSize>{tabs_2}</AnimatedSize>
        </Tabs>
    }
}
