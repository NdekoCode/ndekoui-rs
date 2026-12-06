#![allow(dead_code, reason = "a project uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::menu::TooltipMenuTrigger as TooltipMenuTriggerPrimitive;
pub use ndekoui_dioxus::tooltip::{
    Align, Side, TooltipHandle, TooltipPayload, TooltipStore, TriggerRender,
};
use ndekoui_dioxus::tooltip::{
    OpenChangeReason, PROVIDER_TIMEOUT, TooltipArrow, TooltipPopup, TooltipPortal,
    TooltipPositioner, TooltipProvider as TooltipProviderPrimitive, TooltipRoot,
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
    #[props(default = TOOLTIP_DELAY_MS)] delay: u32,
    close_delay: Option<u32>,
    #[props(default = PROVIDER_TIMEOUT)] timeout: u32,
    children: Element,
) -> Element {
    rsx! {
        TooltipProviderPrimitive { delay, close_delay, timeout, {children} }
    }
}

/// A tooltip: its trigger and its content.
#[component]
pub fn Tooltip(
    open: Option<bool>,
    #[props(default)] default_open: bool,
    on_open_change: Option<Callback<(bool, OpenChangeReason)>>,
    #[props(default)] disabled: bool,
    #[props(default)] disable_hoverable_popup: bool,
    handle: Option<TooltipStore>,
    children: Element,
) -> Element {
    rsx! {
        TooltipRoot {
            open,
            default_open,
            on_open_change,
            disabled,
            disable_hoverable_popup,
            handle,
            {children}
        }
    }
}

/// The element the tooltip describes. Attributes the caller adds land on
/// its button. `button_disabled` and `focusable_when_disabled` are a render
/// `Button`'s `disabled` and `focusableWhenDisabled`; `plain` draws it as a
/// render `<button type="button">`, without a `tabindex`; `render` draws it
/// as another part's element, which takes its `data-slot` too.
#[component]
pub fn TooltipTrigger(
    #[props(into)] class: Option<String>,
    #[props(into)] id: Option<String>,
    handle: Option<TooltipStore>,
    payload: Option<TooltipPayload>,
    disabled: Option<bool>,
    #[props(default)] button_disabled: bool,
    #[props(default)] focusable_when_disabled: bool,
    #[props(default)] plain: bool,
    delay: Option<u32>,
    close_delay: Option<u32>,
    #[props(default = true)] close_on_click: bool,
    onclick: Option<EventHandler<MouseEvent>>,
    onpointerdown: Option<EventHandler<PointerEvent>>,
    render: Option<Callback<TriggerRender, Element>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut attributes = attributes;
    attributes.push(Attribute::new("data-slot", "tooltip-trigger", None, false));
    rsx! {
        TooltipTriggerPrimitive {
            class,
            id,
            handle,
            payload,
            disabled,
            button_disabled,
            focusable_when_disabled,
            plain,
            delay,
            close_delay,
            close_on_click,
            onclick,
            onpointerdown,
            render,
            attributes,
            {children}
        }
    }
}

/// The element the tooltip describes when it also opens the dropdown menu
/// it is drawn in, as a `TooltipTrigger` whose `render` is a
/// `DropdownMenuTrigger`.
#[component]
pub fn TooltipMenuTrigger(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut attributes = attributes;
    attributes.push(Attribute::new("data-slot", "tooltip-trigger", None, false));
    rsx! {
        TooltipMenuTriggerPrimitive { class, attributes, {children} }
    }
}

/// One handle per mounted component, so two copies of a demo never share an open state.
pub fn use_tooltip_handle<P: std::any::Any + Clone>() -> TooltipHandle<P> {
    ndekoui_dioxus::tooltip::use_tooltip_handle()
}

/// The label, eased to its size when the tooltip glides.
fn tooltip_body(glide: bool, children: Element) -> Element {
    if !glide {
        return children;
    }
    rsx! {
        AnimatedSize { axis: SizeAxis::Both, content_class: GLIDE_LABEL_MAX_WIDTH, {children} }
    }
}

/// The arrow, drawn again when the side changes.
fn arrow_of(side_name: &'static str, class: String) -> Element {
    rsx! {
        TooltipArrow { key: "{side_name}", class,
            svg {
                width: "12",
                height: "6",
                view_box: "0 0 12 6",
                "aria-hidden": "true",
                path { d: "M0 6 6 0l6 6Z", stroke: "none" }
                polyline {
                    points: "0,6 6,0.5 12,6",
                    fill: "none",
                    stroke_width: "1",
                }
            }
        }
    }
}

/// The tooltip's bubble, with its arrow. `glide` moves it to the next
/// trigger of a shared tooltip and eases it to the size of its label.
#[component]
pub fn TooltipContent(
    #[props(into)] class: Option<String>,
    #[props(default = Side::Top)] side: Side,
    #[props(default = 8.0)] side_offset: f64,
    #[props(default = Align::Center)] align: Align,
    #[props(default)] glide: bool,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let popup_classes = cn(&[BUBBLE, &caller_classes]);
    let positioner_class = positioner_class_of(glide);
    let arrow_class = arrow_class_of(glide);
    // The arrow remounts on a new side.
    let arrow_key = side.as_str();
    rsx! {
        TooltipPortal {
            TooltipPositioner {
                side,
                side_offset,
                align,
                class: positioner_class,
                TooltipPopup { class: popup_classes, "data-slot": "tooltip-content",
                    {tooltip_body(glide, children)}
                    {arrow_of(arrow_key, arrow_class)}
                }
            }
        }
    }
}
