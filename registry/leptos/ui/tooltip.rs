#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::menu::TooltipMenuTrigger as TooltipMenuTriggerPrimitive;
pub use ndekoui_leptos::tooltip::{Align, Side, TooltipHandle, TooltipPayload, TriggerRender};
use ndekoui_leptos::tooltip::{
    OpenChangeReason, PROVIDER_TIMEOUT, TooltipArrow, TooltipPopup, TooltipPortal,
    TooltipPositioner, TooltipProvider as TooltipProviderPrimitive, TooltipRoot, TooltipStore,
    TooltipTrigger as TooltipTriggerPrimitive,
};

use crate::components::ui::animated_size::{AnimatedSize, SizeAxis};

const TOOLTIP_DELAY_MS: u32 = 400;

/// Long enough for the pointer to cross the gap between two triggers of one gliding tooltip.
pub const TOOLTIP_GLIDE_CLOSE_DELAY: u32 = 120;

const BUBBLE: &str = "relative max-w-64 rounded-lg px-2 py-1 text-xs font-medium leading-snug text-balance text-popover-foreground [--tooltip-top:var(--popover)] [--tooltip-bottom:color-mix(in_oklab,var(--popover),var(--primary)_9%)] bg-linear-to-b from-(--tooltip-top) to-(--tooltip-bottom) hairline-ring ring-border shadow-md shadow-black/6 origin-(--transform-origin) transition-[opacity,scale] duration-[125ms] ease-(--ease-out-strong) data-starting-style:scale-[0.97] data-starting-style:opacity-0 data-ending-style:scale-[0.97] data-ending-style:opacity-0 data-ending-style:duration-100 data-instant:transition-none";

const ARROW: &str = "flex fill-(--tooltip-bottom) stroke-border data-[side=bottom]:-top-[6px] data-[side=bottom]:fill-(--tooltip-top) data-[side=top]:-bottom-[6px] data-[side=top]:rotate-180 data-[side=left]:-right-[9px] data-[side=left]:rotate-90 data-[side=right]:-left-[9px] data-[side=right]:-rotate-90";

/// The first open does not glide: the positioner places the popup while it
/// still holds transitions off. `data-instant` covers the provider's
/// instant phase and cursor tracking.
pub const TOOLTIP_GLIDE: &str = "transition-[top,left,right,bottom,transform] duration-200 ease-(--ease-out-strong) data-closed:transition-none data-instant:transition-none";

/// The arrow remounts when the side changes, so it fades in on its new edge instead of jumping round a corner.
const ARROW_GLIDE: &str = "transition-[left,top,opacity] duration-[200ms,200ms,125ms] ease-(--ease-out-strong) starting:opacity-0 data-instant:transition-none";

/// The bubble's `max-w-64` minus its padding, so a long label still wraps inside the resizing box.
const GLIDE_LABEL_MAX_WIDTH: &str = "max-w-62";

fn positioner_class_of(glide: bool) -> String {
    if glide {
        return cn(&["z-50", TOOLTIP_GLIDE]);
    }
    cn(&["z-50"])
}

fn arrow_class_of(glide: bool) -> String {
    if glide {
        return cn(&[ARROW, ARROW_GLIDE]);
    }
    cn(&[ARROW])
}

/// Groups the tooltips inside it: once one is open, the next opens at once.
#[component]
pub fn TooltipProvider(
    #[prop(default = TOOLTIP_DELAY_MS)] delay: u32,
    #[prop(optional, into)] close_delay: Option<u32>,
    #[prop(default = PROVIDER_TIMEOUT)] timeout: u32,
    children: Children,
) -> impl IntoView {
    view! {
        <TooltipProviderPrimitive delay=delay nostrip:close_delay=close_delay timeout=timeout>
            {children()}
        </TooltipProviderPrimitive>
    }
}

/// A tooltip: its trigger and its content.
#[component]
pub fn Tooltip(
    #[prop(optional, into)] open: MaybeProp<bool>,
    #[prop(optional)] default_open: bool,
    #[prop(optional, into)] on_open_change: Option<Callback<(bool, OpenChangeReason)>>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional)] disable_hoverable_popup: bool,
    #[prop(optional, into)] handle: Option<TooltipStore>,
    children: Children,
) -> impl IntoView {
    view! {
        <TooltipRoot
            open=open
            default_open=default_open
            nostrip:on_open_change=on_open_change
            disabled=disabled
            disable_hoverable_popup=disable_hoverable_popup
            nostrip:handle=handle
        >
            {children()}
        </TooltipRoot>
    }
}

/// The element the tooltip describes. Attributes added with `attr:` land
/// on its button. `button_disabled` and `focusable_when_disabled` are a
/// render `Button`'s `disabled` and `focusableWhenDisabled`; `plain` draws
/// it as a render `<button type="button">`, without a `tabindex`; `render`
/// draws it as another part's element, which takes its `data-slot` too.
#[component]
pub fn TooltipTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional, into)] id: Option<String>,
    #[prop(optional, into)] handle: Option<TooltipStore>,
    #[prop(optional, into)] payload: Option<TooltipPayload>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(into, optional)] button_disabled: Signal<bool>,
    #[prop(into, optional)] focusable_when_disabled: Signal<bool>,
    #[prop(optional)] plain: bool,
    #[prop(optional, into)] delay: Option<u32>,
    #[prop(optional, into)] close_delay: Option<u32>,
    #[prop(default = true)] close_on_click: bool,
    #[prop(optional, into)] on_click: Option<Callback<leptos::ev::MouseEvent>>,
    #[prop(optional, into)] on_pointer_down: Option<Callback<leptos::ev::PointerEvent>>,
    #[prop(optional, into)] render: Option<Callback<TriggerRender, AnyView>>,
    children: Children,
) -> impl IntoView {
    view! {
        <TooltipTriggerPrimitive
            class=class
            nostrip:id=id
            nostrip:handle=handle
            nostrip:payload=payload
            disabled=disabled
            button_disabled=button_disabled
            focusable_when_disabled=focusable_when_disabled
            plain=plain
            nostrip:delay=delay
            nostrip:close_delay=close_delay
            close_on_click=close_on_click
            nostrip:on_click=on_click
            nostrip:on_pointer_down=on_pointer_down
            nostrip:render=render
            attr:data-slot="tooltip-trigger"
        >
            {children()}
        </TooltipTriggerPrimitive>
    }
}

/// The element the tooltip describes when it also opens the dropdown menu
/// it is drawn in, as a `TooltipTrigger` whose `render` is a
/// `DropdownMenuTrigger`. Attributes added with `attr:` land on its button.
#[component]
pub fn TooltipMenuTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    view! {
        <TooltipMenuTriggerPrimitive class=class attr:data-slot="tooltip-trigger">
            {children()}
        </TooltipMenuTriggerPrimitive>
    }
}

/// One handle per mounted component, so two copies of a demo never share an open state.
pub fn use_tooltip_handle<P: std::any::Any + Clone>() -> TooltipHandle<P> {
    TooltipHandle::new()
}

/// The label, eased to its size when the tooltip glides.
fn tooltip_body(glide: bool, children: ChildrenFn) -> AnyView {
    if !glide {
        return children().into_any();
    }
    view! {
        <AnimatedSize axis=SizeAxis::Both content_class=GLIDE_LABEL_MAX_WIDTH>
            {children()}
        </AnimatedSize>
    }
    .into_any()
}

/// The tooltip's bubble, with its arrow. `glide` moves it to the next
/// trigger of a shared tooltip and eases it to the size of its label.
#[component]
pub fn TooltipContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = Signal::stored(Side::Top))] side: Signal<Side>,
    #[prop(into, default = Signal::stored(8.0))] side_offset: Signal<f64>,
    #[prop(into, default = Signal::stored(Align::Center))] align: Signal<Align>,
    #[prop(optional)] glide: bool,
    children: ChildrenFn,
) -> impl IntoView {
    let popup_classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[BUBBLE, &caller_classes])
    });
    let positioner_class = positioner_class_of(glide);
    let arrow_class = arrow_class_of(glide);
    let arrow = move || {
        // The arrow remounts on a new side.
        side.track();
        let arrow_class = arrow_class.clone();
        view! {
            <TooltipArrow class=arrow_class>
                <svg width="12" height="6" viewBox="0 0 12 6" aria-hidden="true">
                    <path d="M0 6 6 0l6 6Z" stroke="none"></path>
                    <polyline points="0,6 6,0.5 12,6" fill="none" stroke-width="1"></polyline>
                </svg>
            </TooltipArrow>
        }
    };
    view! {
        <TooltipPortal>
            {
                let children = children.clone();
                let positioner_class = positioner_class.clone();
                let arrow = arrow.clone();
                view! {
                    <TooltipPositioner
                        side=side
                        side_offset=side_offset
                        align=align
                        class=positioner_class
                    >
                        <TooltipPopup class=popup_classes attr:data-slot="tooltip-content">
                            {tooltip_body(glide, children)}
                            {arrow}
                        </TooltipPopup>
                    </TooltipPositioner>
                }
            }
        </TooltipPortal>
    }
}
