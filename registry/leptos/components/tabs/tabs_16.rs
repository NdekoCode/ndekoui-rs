use leptos::prelude::*;
use ndekoui_leptos::Orientation;

use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel};
use crate::components::ui::tooltip::{Side, Tooltip, TooltipContent, use_tooltip_handle};

use super::parts::hinted_tabs::HintedTabs;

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

fn panel_of(panel: &Panel) -> impl IntoView + use<> {
    let value = panel.value;
    let text = panel.content;
    view! {
        <TabsPanel value=value>
            <p class="text-muted-foreground px-4 py-3 text-xs">{text}</p>
        </TabsPanel>
    }
}

/// A column of icon tabs next to a content card; their names show in one
/// tooltip that glides beside them.
#[component]
pub fn Tabs16() -> impl IntoView {
    let tab_hint = use_tooltip_handle::<&'static str>();
    let panels = move || {
        let panels = PANELS.iter().map(panel_of);
        panels.collect_view()
    };
    view! {
        <Tabs default_value="overview" orientation=Orientation::Vertical class="w-full">
            <TabsList variant=TabsListVariant::Segmented class="flex-col self-start">
                <HintedTabs tab_hint=tab_hint />
            </TabsList>
            <Tooltip handle=tab_hint>
                <TooltipContent glide=true side=Side::Right>
                    {move || tab_hint.payload()}
                </TooltipContent>
            </Tooltip>
            <div class=PANEL_CARD>{panels}</div>
        </Tabs>
    }
}
