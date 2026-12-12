use leptos::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel};
use crate::components::ui::tooltip::{Tooltip, TooltipContent, use_tooltip_handle};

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

fn panel_of(panel: &Panel) -> impl IntoView + use<> {
    let value = panel.value;
    let text = panel.content;
    view! {
        <TabsPanel value=value>
            <p class="text-muted-foreground p-4 text-center text-xs">{text}</p>
        </TabsPanel>
    }
}

/// Icon tabs whose names show in one tooltip that glides between them.
#[component]
pub fn Tabs15() -> impl IntoView {
    let tab_hint = use_tooltip_handle::<&'static str>();
    let panels = move || {
        let panels = PANELS.iter().map(panel_of);
        panels.collect_view()
    };
    view! {
        <Tabs default_value="overview" class="items-center">
            <TabsList variant=TabsListVariant::Segmented>
                <HintedTabs tab_hint=tab_hint />
            </TabsList>
            <Tooltip handle=tab_hint>
                <TooltipContent glide=true>{move || tab_hint.payload()}</TooltipContent>
            </Tooltip>
            <AnimatedSize>{panels}</AnimatedSize>
        </Tabs>
    }
}
