#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::prelude::*;
use ndekoui_leptos::cn;
pub use ndekoui_leptos::focus_trap::InitialFocusTarget;
pub use ndekoui_leptos::popover::{Align, InteractionType, OpenChangeReason, Side};
use ndekoui_leptos::popover::{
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
    #[prop(optional, into)] open: MaybeProp<bool>,
    #[prop(optional)] default_open: bool,
    #[prop(optional, into)] on_open_change: Option<Callback<(bool, OpenChangeReason)>>,
    /// Runs once the popover has finished opening or closing, with whether
    /// it is open.
    #[prop(optional, into)]
    on_open_change_complete: Option<Callback<bool>>,
    children: Children,
) -> impl IntoView {
    view! {
        <PopoverRoot
            open=open
            default_open=default_open
            nostrip:on_open_change=on_open_change
            nostrip:on_open_change_complete=on_open_change_complete
        >
            {children()}
        </PopoverRoot>
    }
}

/// The button that opens the popover. Attributes added with `attr:` land
/// on it.
#[component]
pub fn PopoverTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    /// The button's id, else a generated one.
    #[prop(into, optional)]
    id: Option<String>,
    children: ChildrenFn,
) -> impl IntoView {
    view! {
        <PopoverTriggerPrimitive
            class=class
            disabled=disabled
            nostrip:id=id
            attr:data-slot="popover-trigger"
        >
            {children()}
        </PopoverTriggerPrimitive>
    }
}

/// The popover's panel, placed against its trigger. `glide` moves it to
/// the next anchor of a popover shared by several triggers.
#[component]
pub fn PopoverContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = Signal::stored(Side::Bottom))] side: Signal<Side>,
    #[prop(into, default = Signal::stored(6.0))] side_offset: Signal<f64>,
    #[prop(into, default = Signal::stored(Align::Center))] align: Signal<Align>,
    #[prop(into, optional)] align_offset: Signal<f64>,
    #[prop(optional)] glide: bool,
    /// Chooses where the focus goes as the panel opens, from what opened
    /// it; else the popover's default.
    #[prop(into, optional)]
    initial_focus: Option<Callback<Option<InteractionType>, InitialFocusTarget>>,
    children: ChildrenFn,
) -> impl IntoView {
    let popup_classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[
            "surface-raised w-72 rounded-xl p-4 text-[13px] outline-none",
            POPUP_TRANSITION,
            &caller_classes,
        ])
    });
    let positioner_class = positioner_class_of(glide);
    view! {
        <PopoverPortal>
            {
                let children = children.clone();
                let positioner_class = positioner_class.clone();
                view! {
                    <PopoverPositioner
                        side=side
                        side_offset=side_offset
                        align=align
                        align_offset=align_offset
                        class=positioner_class
                    >
                        <PopoverPopup
                            class=popup_classes
                            nostrip:initial_focus=initial_focus
                            attr:data-slot="popover-content"
                        >
                            {children()}
                        </PopoverPopup>
                    </PopoverPositioner>
                }
            }
        </PopoverPortal>
    }
}

/// The popover's heading.
#[component]
pub fn PopoverTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&["text-sm leading-none font-medium", &caller_classes])
    });
    view! {
        <PopoverTitlePrimitive class=classes attr:data-slot="popover-title">
            {children()}
        </PopoverTitlePrimitive>
    }
}

/// The popover's description.
#[component]
pub fn PopoverDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&["text-muted-foreground text-[13px]", &caller_classes])
    });
    view! {
        <PopoverDescriptionPrimitive class=classes attr:data-slot="popover-description">
            {children()}
        </PopoverDescriptionPrimitive>
    }
}

/// A button that closes the popover.
#[component]
pub fn PopoverClose(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <PopoverClosePrimitive class=class attr:data-slot="popover-close">
            {children()}
        </PopoverClosePrimitive>
    }
}
