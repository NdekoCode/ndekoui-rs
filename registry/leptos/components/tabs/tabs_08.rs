use leptos::prelude::*;
use ndekoui_leptos::icons::{BoxIcon, HouseIcon, PanelsTopLeftIcon};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::Badge;
use crate::components::ui::scroll_area::ScrollArea;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel, TabsTab};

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

const DIMMED_WHEN_INACTIVE: &str =
    "opacity-50 transition-opacity group-data-active/tab:opacity-100";

const COUNT: &str = concat!(
    "keycap-3d inline-flex h-5 min-w-5 items-center justify-center rounded-[5px] px-1 text-[11px] font-medium tabular-nums text-muted-foreground ",
    "opacity-50 transition-opacity group-data-active/tab:opacity-100",
);

fn panel_of(panel: &Panel) -> impl IntoView + use<> {
    let value = panel.value;
    let text = panel.content;
    view! {
        <TabsPanel value=value>
            <p class="text-muted-foreground px-4 pb-4 text-center text-xs">{text}</p>
        </TabsPanel>
    }
}

/// Icons, a count and a New badge that dim on inactive tabs.
#[component]
pub fn Tabs08() -> impl IntoView {
    let panels = move || {
        let panels = PANELS.iter().map(panel_of);
        panels.collect_view()
    };
    view! {
        <Tabs default_value="overview" class="w-full min-w-0">
            <ScrollArea>
                <TabsList variant=TabsListVariant::Segmented class="mb-2.5">
                    <TabsTab value="overview">
                        <HouseIcon class="-ms-0.5 opacity-60" />
                        "Overview"
                    </TabsTab>
                    <TabsTab value="projects" class="group/tab">
                        <PanelsTopLeftIcon class="-ms-0.5 opacity-60" />
                        "Projects"
                        <span class=COUNT>"3"</span>
                    </TabsTab>
                    <TabsTab value="packages" class="group/tab">
                        <BoxIcon class="-ms-0.5 opacity-60" />
                        "Packages"
                        <Badge class=DIMMED_WHEN_INACTIVE>"New"</Badge>
                    </TabsTab>
                </TabsList>
            </ScrollArea>
            <AnimatedSize>{panels}</AnimatedSize>
        </Tabs>
    }
}
