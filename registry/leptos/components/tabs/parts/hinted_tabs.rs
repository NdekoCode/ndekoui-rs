//! Icon tabs that name themselves in one tooltip gliding between them.

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{BoxIcon, HouseIcon, PanelsTopLeftIcon};
use ndekoui_leptos::tabs::TabsTab as TabsTabPrimitive;

use crate::components::ui::tabs::TAB;
use crate::components::ui::tooltip::{
    TOOLTIP_GLIDE_CLOSE_DELAY, TooltipHandle, TooltipPayload, TooltipTrigger, TriggerRender,
};

const ICON_COUNT: &str = "keycap-3d absolute -top-1.5 left-full inline-flex h-4 min-w-4 -translate-x-2 items-center justify-center rounded-[4px] px-0.5 text-[10px] font-medium tabular-nums text-muted-foreground";

const HINT_DELAY: u32 = 0;

/// The tab a hint trigger draws: the trigger's id becomes the tab's.
fn tab_of(value: &'static str, label: &'static str, trigger: TriggerRender) -> AnyView {
    let TriggerRender {
        id,
        on_click,
        on_pointer_down,
        trigger_attribute,
        disabled_attribute,
        popup_open,
        children,
    } = trigger;
    let click = move |event: ev::MouseEvent| on_click.run(event);
    let pointer_down = move |event: ev::PointerEvent| on_pointer_down.run(event);
    view! {
        <TabsTabPrimitive
            value=value
            id=id
            class=TAB
            on:click=click
            on:pointerdown=pointer_down
            attr:aria-label=label
            attr:data-base-ui-tooltip-trigger=trigger_attribute
            attr:data-trigger-disabled=disabled_attribute
            attr:data-popup-open=popup_open
        >
            {children()}
        </TabsTabPrimitive>
    }
    .into_any()
}

/// A tab that hands its name to the shared hint tooltip.
#[component]
fn HintedTab(
    value: &'static str,
    label: &'static str,
    hint: &'static str,
    tab_hint: TooltipHandle<&'static str>,
    children: Children,
) -> impl IntoView {
    let render = Callback::new(move |trigger: TriggerRender| tab_of(value, label, trigger));
    view! {
        <TooltipTrigger
            handle=tab_hint
            payload=TooltipPayload::new(hint)
            delay=HINT_DELAY
            close_delay=TOOLTIP_GLIDE_CLOSE_DELAY
            render=render
        >
            {children()}
        </TooltipTrigger>
    }
}

/// The overview, projects and packages tabs, drawn as icons that name
/// themselves in `tab_hint`.
#[component]
pub fn HintedTabs(tab_hint: TooltipHandle<&'static str>) -> impl IntoView {
    view! {
        <HintedTab value="overview" label="Overview" hint="Overview" tab_hint=tab_hint>
            <HouseIcon />
        </HintedTab>
        <HintedTab value="projects" label="Projects, 3 active" hint="Projects" tab_hint=tab_hint>
            <span class="relative flex">
                <PanelsTopLeftIcon />
                <span class=ICON_COUNT>"3"</span>
            </span>
        </HintedTab>
        <HintedTab value="packages" label="Packages" hint="Packages" tab_hint=tab_hint>
            <BoxIcon />
        </HintedTab>
    }
}
