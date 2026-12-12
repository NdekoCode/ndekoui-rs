//! Icon tabs that name themselves in one tooltip gliding between them.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{BoxIcon, HouseIcon, PanelsTopLeftIcon};
use ndekoui_dioxus::tabs::TabsTab as TabsTabPrimitive;

use crate::components::ui::tabs::TAB;
use crate::components::ui::tooltip::{
    TOOLTIP_GLIDE_CLOSE_DELAY, TooltipHandle, TooltipPayload, TooltipStore, TooltipTrigger,
    TriggerRender,
};

const ICON_COUNT: &str = "keycap-3d absolute -top-1.5 left-full inline-flex h-4 min-w-4 -translate-x-2 items-center justify-center rounded-[4px] px-0.5 text-[10px] font-medium tabular-nums text-muted-foreground";

const HINT_DELAY: u32 = 0;

/// The tab a hint trigger draws: the trigger's id becomes the tab's.
fn tab_of(value: &'static str, label: &'static str, trigger: TriggerRender) -> Element {
    let TriggerRender {
        id,
        attributes,
        children,
    } = trigger;
    rsx! {
        TabsTabPrimitive {
            value,
            id,
            class: TAB,
            attributes,
            aria_label: label,
            {children}
        }
    }
}

/// A tab that hands its name to the shared hint tooltip.
#[component]
fn HintedTab(
    value: &'static str,
    label: &'static str,
    hint: &'static str,
    tab_hint: TooltipHandle<&'static str>,
    children: Element,
) -> Element {
    let render = use_callback(move |trigger: TriggerRender| tab_of(value, label, trigger));
    rsx! {
        TooltipTrigger {
            handle: TooltipStore::from(tab_hint),
            payload: TooltipPayload::new(hint),
            delay: HINT_DELAY,
            close_delay: TOOLTIP_GLIDE_CLOSE_DELAY,
            render,
            {children}
        }
    }
}

/// The overview, projects and packages tabs, drawn as icons that name
/// themselves in `tab_hint`.
#[component]
pub fn HintedTabs(tab_hint: TooltipHandle<&'static str>) -> Element {
    rsx! {
        HintedTab {
            value: "overview",
            label: "Overview",
            hint: "Overview",
            tab_hint,
            HouseIcon {}
        }
        HintedTab {
            value: "projects",
            label: "Projects, 3 active",
            hint: "Projects",
            tab_hint,
            span { class: "relative flex",
                PanelsTopLeftIcon {}
                span { class: ICON_COUNT, "3" }
            }
        }
        HintedTab {
            value: "packages",
            label: "Packages",
            hint: "Packages",
            tab_hint,
            BoxIcon {}
        }
    }
}
