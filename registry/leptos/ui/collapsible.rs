use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::collapsible::{
    Collapsible as CollapsiblePrimitive, CollapsiblePanel as CollapsiblePanelPrimitive,
    CollapsibleTrigger as CollapsibleTriggerPrimitive,
};
use ndekoui_leptos::default_slot::DefaultSlot;

const CONTENT: &str = "h-(--collapsible-panel-height) overflow-hidden transition-[height] duration-200 ease-(--ease-out-strong) data-ending-style:h-0 data-starting-style:h-0";

/// A section that opens and closes its content. `open` holds the state for
/// the caller, and `default_open` gives the first one. Other attributes
/// reach the `<div>` through `attr:`.
#[component]
pub fn Collapsible(
    #[prop(into, optional)] open: MaybeProp<bool>,
    #[prop(optional)] default_open: bool,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let slot = DefaultSlot::new("collapsible");
    slot.wrap(view! {
        <CollapsiblePrimitive
            open=open
            default_open=default_open
            nostrip:on_open_change=on_open_change
            disabled=disabled
            class=class
            attr:data-slot=slot.value()
        >
            {children()}
        </CollapsiblePrimitive>
    })
}

/// The button that opens and closes the content. Drawn as a `Button`, it
/// takes the button's classes: `class=button_variants(variant, size)`.
/// Other attributes reach the `<button>` through `attr:`.
#[component]
pub fn CollapsibleTrigger(
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let slot = DefaultSlot::new("collapsible-trigger");
    slot.wrap(view! {
        <CollapsibleTriggerPrimitive
            disabled=disabled
            class=class
            attr:data-slot=slot.value()
        >
            {children()}
        </CollapsibleTriggerPrimitive>
    })
}

/// The content, whose height moves as it opens and closes. Other
/// attributes reach the `<div>` through `attr:`.
#[component]
pub fn CollapsibleContent(
    #[prop(optional)] hidden_until_found: bool,
    #[prop(optional)] keep_mounted: bool,
    #[prop(into, optional)] id: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[CONTENT, &caller_classes])
    });

    let slot = DefaultSlot::new("collapsible-content");
    slot.wrap(view! {
        <CollapsiblePanelPrimitive
            hidden_until_found=hidden_until_found
            keep_mounted=keep_mounted
            id=id
            class=classes
            attr:data-slot=slot.value()
        >
            {children()}
        </CollapsiblePanelPrimitive>
    })
}

/// `CollapsibleContent`, by the other name ndekoui exports it under.
#[allow(unused_imports, reason = "an app uses one of the two names")]
pub use self::CollapsibleContent as CollapsiblePanel;
