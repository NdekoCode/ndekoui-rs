use leptos::prelude::*;
use ndekoui_leptos::Orientation;
use ndekoui_leptos::icons::{BoxIcon, HouseIcon, Icon, IconProps, PanelsTopLeftIcon};
use ndekoui_leptos::tabs::{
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
            <p class="text-muted-foreground px-4 py-3 text-xs">{text}</p>
        </TabsPanel>
    }
}

/// Icon rows that tint on hover, marked by a sliding primary line.
#[component]
pub fn Tabs19() -> impl IntoView {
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
            <TabsListPrimitive class="relative flex flex-col gap-1 self-start ps-1.5">
                {tabs}
                <TabsIndicatorPrimitive class=INDICATOR />
            </TabsListPrimitive>
            <div class=PANEL_CARD>{tabs_2}</div>
        </Tabs>
    }
}
