use leptos::prelude::*;
use ndekoui_leptos::icons::{BoxIcon, HouseIcon, Icon, IconProps, PanelsTopLeftIcon};
use ndekoui_leptos::tabs::{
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

fn tab_of(tab: &Tab) -> impl IntoView + use<> {
    let value = tab.value;
    let glyph = (tab.icon)(IconProps::builder().class("-ms-0.5 opacity-60").build());
    let text = tab.label;
    view! { <TabsTab value=value class=TAB>{glyph} {text}</TabsTab> }
}

fn tab_of_2(tab: &Tab) -> impl IntoView + use<> {
    let value = tab.value;
    let text = tab.content;
    view! {
        <TabsPanel value=value>
            <p class="text-muted-foreground px-4 pb-4 text-center text-xs">{text}</p>
        </TabsPanel>
    }
}

/// A primary pill slides between tabs that carry an icon.
#[component]
pub fn Tabs09() -> impl IntoView {
    let tabs = move || {
        let tabs = TABS.iter().map(tab_of);
        tabs.collect_view()
    };
    let tabs_2 = move || {
        let tabs_2 = TABS.iter().map(tab_of_2);
        tabs_2.collect_view()
    };
    view! {
        <Tabs default_value="overview" class="w-full min-w-0">
            <ScrollArea>
                <TabsListPrimitive class="relative mb-2.5 inline-flex items-center gap-1">
                    {tabs}
                    <TabsIndicatorPrimitive class=INDICATOR />
                </TabsListPrimitive>
            </ScrollArea>
            <AnimatedSize>{tabs_2}</AnimatedSize>
        </Tabs>
    }
}
