use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::collapsible::{
    Collapsible as CollapsiblePrimitive, CollapsiblePanel as CollapsiblePanelPrimitive,
    CollapsibleTrigger as CollapsibleTriggerPrimitive,
};
use ndekoui_dioxus::default_slot::with_default_slot;

const CONTENT: &str = "h-(--collapsible-panel-height) overflow-hidden transition-[height] duration-200 ease-(--ease-out-strong) data-ending-style:h-0 data-starting-style:h-0";

#[component]
pub fn Collapsible(
    open: Option<bool>,
    #[props(default)] default_open: bool,
    on_open_change: Option<EventHandler<bool>>,
    #[props(default)] disabled: bool,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        CollapsiblePrimitive {
            open,
            default_open,
            on_open_change,
            disabled,
            class,
            attributes: with_default_slot(attributes, "collapsible"),
            {children}
        }
    }
}

#[component]
pub fn CollapsibleTrigger(
    disabled: Option<bool>,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        CollapsibleTriggerPrimitive {
            disabled,
            class,
            attributes: with_default_slot(attributes, "collapsible-trigger"),
            {children}
        }
    }
}

#[component]
pub fn CollapsibleContent(
    #[props(default)] hidden_until_found: bool,
    #[props(default)] keep_mounted: bool,
    #[props(into)] id: Option<String>,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[CONTENT, &caller_classes]);

    rsx! {
        CollapsiblePanelPrimitive {
            hidden_until_found,
            keep_mounted,
            id,
            class: classes,
            attributes: with_default_slot(attributes, "collapsible-content"),
            {children}
        }
    }
}

#[allow(unused_imports, reason = "an app uses one of the two names")]
pub use self::CollapsibleContent as CollapsiblePanel;
