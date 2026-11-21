use leptos::prelude::*;
use ndekoui_leptos::icons::{
    BoxIcon, ChartLineIcon, HouseIcon, PanelsTopLeftIcon, SettingsIcon, UsersRoundIcon,
};
use ndekoui_leptos::tabs::{
    TabsIndicator as TabsIndicatorPrimitive, TabsList as TabsListPrimitive,
};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::Badge;
use crate::components::ui::scroll_area::ScrollArea;
use crate::components::ui::tabs::{Tabs, TabsPanel, TabsTab};

struct Panel {
    value: &'static str,
    content: &'static str,
}

const PANELS: [Panel; 6] = [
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
    Panel {
        value: "team",
        content: "Members of the workspace and the role of each one.",
    },
    Panel {
        value: "insights",
        content: "Weekly throughput and cycle time for every project.",
    },
    Panel {
        value: "settings",
        content: "Workspace name, billing contact and connected apps.",
    },
];

const LIST: &str =
    "hairline-b border-border relative mb-2.5 flex w-max min-w-full items-center gap-1 py-1";

const INDICATOR: &str = "pointer-events-none absolute bottom-0 left-0 h-0.5 w-(--active-tab-width) translate-x-(--active-tab-left) rounded-full bg-primary transition-[translate,width] duration-300 ease-(--ease-out-strong)";

const TAB: &str = "h-8 rounded-md px-2.5 hover:bg-foreground/5";

const COUNT: &str = "keycap-3d inline-flex h-5 min-w-5 items-center justify-center rounded-[5px] px-1 text-[11px] font-medium tabular-nums text-muted-foreground";

fn panel_of(panel: &Panel) -> impl IntoView + use<> {
    let value = panel.value;
    let text = panel.content;
    view! {
        <TabsPanel value=value>
            <p class="text-muted-foreground px-4 pb-4 text-center text-xs">{text}</p>
        </TabsPanel>
    }
}

/// Six tabs with icons, a count and a badge that scroll sideways when space
/// runs out.
#[component]
pub fn Tabs12() -> impl IntoView {
    let panels = move || {
        let panels = PANELS.iter().map(panel_of);
        panels.collect_view()
    };
    view! {
        <Tabs default_value="overview" class="w-full min-w-0">
            <ScrollArea>
                <TabsListPrimitive class=LIST>
                    <TabsTab value="overview" class=TAB>
                        <HouseIcon class="-ms-0.5 opacity-60" />
                        "Overview"
                    </TabsTab>
                    <TabsTab value="projects" class=TAB>
                        <PanelsTopLeftIcon class="-ms-0.5 opacity-60" />
                        "Projects"
                        <span class=COUNT>"3"</span>
                    </TabsTab>
                    <TabsTab value="packages" class=TAB>
                        <BoxIcon class="-ms-0.5 opacity-60" />
                        "Packages"
                        <Badge>"New"</Badge>
                    </TabsTab>
                    <TabsTab value="team" class=TAB>
                        <UsersRoundIcon class="-ms-0.5 opacity-60" />
                        "Team"
                    </TabsTab>
                    <TabsTab value="insights" class=TAB>
                        <ChartLineIcon class="-ms-0.5 opacity-60" />
                        "Insights"
                    </TabsTab>
                    <TabsTab value="settings" class=TAB>
                        <SettingsIcon class="-ms-0.5 opacity-60" />
                        "Settings"
                    </TabsTab>
                    <TabsIndicatorPrimitive class=INDICATOR />
                </TabsListPrimitive>
            </ScrollArea>
            <AnimatedSize>{panels}</AnimatedSize>
        </Tabs>
    }
}
