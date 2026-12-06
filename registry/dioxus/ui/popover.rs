#![allow(dead_code, reason = "a project uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
pub use ndekoui_dioxus::focus_trap::InitialFocusTarget;
pub use ndekoui_dioxus::popover::{Align, InteractionType, OpenChangeReason, Side};
use ndekoui_dioxus::popover::{
    PopoverClose as PopoverClosePrimitive, PopoverDescription as PopoverDescriptionPrimitive,
    PopoverPopup, PopoverPortal, PopoverPositioner, PopoverRoot,
    PopoverTitle as PopoverTitlePrimitive, PopoverTrigger as PopoverTriggerPrimitive,
};

use crate::components::lib::recipes::POPUP_TRANSITION;

/// The first open does not glide: Base UI positions the popup while it still holds transitions off.
/// `trigger-change` marks a popover resting after a move between triggers, so scroll and resize
/// tracking stay instant; a keyboard open (`click`) still glides.
pub const POPOVER_GLIDE: &str = "transition-[top,left,right,bottom,transform] duration-250 ease-(--ease-out-strong) data-closed:transition-none data-[instant=trigger-change]:transition-none";

fn positioner_class_of(glide: bool) -> String {
    if glide {
        return cn(&["z-50", POPOVER_GLIDE]);
    }
    cn(&["z-50"])
}

/// A popover: its trigger and its content.
#[component]
pub fn Popover(
    open: Option<bool>,
    #[props(default)] default_open: bool,
    on_open_change: Option<Callback<(bool, OpenChangeReason)>>,
    /// Runs once the popover has finished opening or closing, with whether
    /// it is open.
    on_open_change_complete: Option<Callback<bool>>,
    children: Element,
) -> Element {
    rsx! {
        PopoverRoot {
            open,
            default_open,
            on_open_change,
            on_open_change_complete,
            {children}
        }
    }
}

/// The button that opens the popover. Other attributes land on it.
#[component]
pub fn PopoverTrigger(
    #[props(into)] class: Option<String>,
    #[props(default)] disabled: bool,
    /// The button's id, else a generated one.
    #[props(into)]
    id: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        PopoverTriggerPrimitive {
            class,
            disabled,
            id,
            "data-slot": "popover-trigger",
            attributes,
            {children}
        }
    }
}

/// The popover's panel, placed against its trigger. `glide` moves it to
/// the next anchor of a popover shared by several triggers.
#[component]
pub fn PopoverContent(
    #[props(into)] class: Option<String>,
    #[props(default = Side::Bottom)] side: Side,
    #[props(default = 6.0)] side_offset: f64,
    #[props(default = Align::Center)] align: Align,
    #[props(default)] align_offset: f64,
    #[props(default)] glide: bool,
    /// Chooses where the focus goes as the panel opens, from what opened
    /// it; else the popover's default.
    initial_focus: Option<Callback<Option<InteractionType>, InitialFocusTarget>>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let popup_classes = cn(&[
        "surface-raised w-72 rounded-xl p-4 text-[13px] outline-none",
        POPUP_TRANSITION,
        &caller_classes,
    ]);
    let positioner_class = positioner_class_of(glide);
    rsx! {
        PopoverPortal {
            PopoverPositioner {
                side,
                side_offset,
                align,
                align_offset,
                class: positioner_class,
                PopoverPopup {
                    class: popup_classes,
                    initial_focus,
                    "data-slot": "popover-content",
                    {children}
                }
            }
        }
    }
}

/// The popover's heading.
#[component]
pub fn PopoverTitle(#[props(into)] class: Option<String>, children: Element) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&["text-sm leading-none font-medium", &caller_classes]);
    rsx! {
        PopoverTitlePrimitive { class: classes, "data-slot": "popover-title", {children} }
    }
}

/// The popover's description.
#[component]
pub fn PopoverDescription(#[props(into)] class: Option<String>, children: Element) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&["text-muted-foreground text-[13px]", &caller_classes]);
    rsx! {
        PopoverDescriptionPrimitive { class: classes, "data-slot": "popover-description", {children} }
    }
}

/// A button that closes the popover.
#[component]
pub fn PopoverClose(#[props(into)] class: Option<String>, children: Element) -> Element {
    rsx! {
        PopoverClosePrimitive { class, "data-slot": "popover-close", {children} }
    }
}
