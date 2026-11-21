use dioxus::prelude::*;
use ndekoui_dioxus::Orientation;
use ndekoui_dioxus::accordion::{
    Accordion as AccordionPrimitive, AccordionHeader as AccordionHeaderPrimitive,
    AccordionItem as AccordionItemPrimitive, AccordionPanel as AccordionPanelPrimitive,
    AccordionTrigger as AccordionTriggerPrimitive,
};
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ChevronDownIcon;

const ROOT: &str = "flex w-full flex-col";
const ITEM: &str = "hairline-b border-border last:border-b-0";
const HEADER: &str = "flex";
const TRIGGER: &str = "group/accordion-trigger text-foreground flex flex-1 cursor-pointer items-center justify-between gap-4 rounded-md py-3 text-left text-[13px] font-medium transition-colors outline-none";
const TRIGGER_STATES: &str = "focus-visible:ring-ring/25 focus-visible:ring-[3px] data-disabled:pointer-events-none data-disabled:opacity-50";
const CHEVRON: &str = "text-muted-foreground size-4 shrink-0 transition-transform duration-200 ease-(--ease-out-strong) group-data-panel-open/accordion-trigger:rotate-180";
const CONTENT: &str = "text-muted-foreground h-(--accordion-panel-height) overflow-hidden text-[13px] transition-[height] duration-200 ease-(--ease-out-strong) data-ending-style:h-0 data-starting-style:h-0";
const CONTENT_INNER: &str = "pb-3";

/// A stack of sections that open and close one at a time, or several at
/// once with `multiple`. `value` holds the open items for the caller, and
/// `default_value` gives the first ones. Other attributes reach the `<div>`
/// through `attributes`.
#[component]
pub fn Accordion(
    value: Option<Vec<String>>,
    #[props(default)] default_value: Vec<String>,
    on_value_change: Option<EventHandler<Vec<String>>>,
    #[props(default)] multiple: bool,
    #[props(default)] disabled: bool,
    orientation: Option<Orientation>,
    #[props(default)] hidden_until_found: bool,
    #[props(default)] keep_mounted: bool,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[ROOT, &caller_classes]);

    rsx! {
        AccordionPrimitive {
            value,
            default_value,
            on_value_change,
            multiple,
            disabled,
            orientation,
            hidden_until_found,
            keep_mounted,
            class: classes,
            attributes,
            "data-slot": "accordion",
            {children}
        }
    }
}

/// One section of the accordion, open while the accordion's value holds
/// `value`. Other attributes reach the `<div>` through `attributes`.
#[component]
pub fn AccordionItem(
    #[props(into)] value: Option<String>,
    #[props(default)] disabled: bool,
    on_open_change: Option<EventHandler<bool>>,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[ITEM, &caller_classes]);

    rsx! {
        AccordionItemPrimitive {
            value,
            disabled,
            on_open_change,
            class: classes,
            attributes,
            "data-slot": "accordion-item",
            {children}
        }
    }
}

/// The section's heading: a button that opens and closes it, with a
/// chevron that turns while open. Other attributes reach the `<button>`
/// through `attributes`.
#[component]
pub fn AccordionTrigger(
    #[props(default)] disabled: bool,
    #[props(into)] id: Option<String>,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[TRIGGER, TRIGGER_STATES, &caller_classes]);

    rsx! {
        AccordionHeaderPrimitive { class: HEADER,
            AccordionTriggerPrimitive {
                disabled,
                id,
                class: classes,
                attributes,
                "data-slot": "accordion-trigger",
                {children}
                ChevronDownIcon { class: CHEVRON }
            }
        }
    }
}

/// The section's content, whose height moves as it opens and closes.
/// `class` goes to the inner `<div>` around the content; other attributes
/// reach the panel through `attributes`.
#[component]
pub fn AccordionContent(
    hidden_until_found: Option<bool>,
    keep_mounted: Option<bool>,
    #[props(into)] id: Option<String>,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[CONTENT_INNER, &caller_classes]);

    rsx! {
        AccordionPanelPrimitive {
            hidden_until_found,
            keep_mounted,
            id,
            class: CONTENT,
            attributes,
            "data-slot": "accordion-content",
            div { class: classes, {children} }
        }
    }
}

/// `AccordionContent`, by the other name ndekoui exports it under.
#[allow(unused_imports, reason = "an app uses one of the two names")]
pub use self::AccordionContent as AccordionPanel;
