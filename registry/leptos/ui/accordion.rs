use leptos::prelude::*;
use ndekoui_leptos::Orientation;
use ndekoui_leptos::accordion::{
    Accordion as AccordionPrimitive, AccordionHeader as AccordionHeaderPrimitive,
    AccordionItem as AccordionItemPrimitive, AccordionPanel as AccordionPanelPrimitive,
    AccordionTrigger as AccordionTriggerPrimitive,
};
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ChevronDownIcon;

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
/// through `attr:`.
#[component]
pub fn Accordion(
    #[prop(into, optional)] value: MaybeProp<Vec<String>>,
    #[prop(optional)] default_value: Vec<String>,
    #[prop(into, optional)] on_value_change: Option<Callback<Vec<String>>>,
    #[prop(optional)] multiple: bool,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] orientation: MaybeProp<Orientation>,
    #[prop(optional)] hidden_until_found: bool,
    #[prop(optional)] keep_mounted: bool,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[ROOT, &caller_classes])
    });

    view! {
        <AccordionPrimitive
            value=value
            default_value=default_value
            nostrip:on_value_change=on_value_change
            multiple=multiple
            disabled=disabled
            orientation=orientation
            hidden_until_found=hidden_until_found
            keep_mounted=keep_mounted
            class=classes
            attr:data-slot="accordion"
        >
            {children()}
        </AccordionPrimitive>
    }
}

/// One section of the accordion, open while the accordion's value holds
/// `value`. Other attributes reach the `<div>` through `attr:`.
#[component]
pub fn AccordionItem(
    #[prop(into, optional)] value: Option<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[ITEM, &caller_classes])
    });

    view! {
        <AccordionItemPrimitive
            nostrip:value=value
            disabled=disabled
            nostrip:on_open_change=on_open_change
            class=classes
            attr:data-slot="accordion-item"
        >
            {children()}
        </AccordionItemPrimitive>
    }
}

/// The section's heading: a button that opens and closes it, with a
/// chevron that turns while open. Other attributes reach the `<button>`
/// through `attr:`.
#[component]
pub fn AccordionTrigger(
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] id: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[TRIGGER, TRIGGER_STATES, &caller_classes])
    });

    view! {
        <AccordionHeaderPrimitive class=HEADER>
            <AccordionTriggerPrimitive
                disabled=disabled
                id=id
                class=classes
                attr:data-slot="accordion-trigger"
            >
                {children()}
                <ChevronDownIcon class=CHEVRON />
            </AccordionTriggerPrimitive>
        </AccordionHeaderPrimitive>
    }
}

/// The section's content, whose height moves as it opens and closes.
/// `class` goes to the inner `<div>` around the content; other attributes
/// reach the panel through `attr:`.
#[component]
pub fn AccordionContent(
    #[prop(optional)] hidden_until_found: Option<bool>,
    #[prop(optional)] keep_mounted: Option<bool>,
    #[prop(into, optional)] id: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[CONTENT_INNER, &caller_classes])
    });
    let children = StoredValue::new(children);

    view! {
        <AccordionPanelPrimitive
            nostrip:hidden_until_found=hidden_until_found
            nostrip:keep_mounted=keep_mounted
            id=id
            class=CONTENT
            attr:data-slot="accordion-content"
        >
            <div class=classes>{children.with_value(|children| children())}</div>
        </AccordionPanelPrimitive>
    }
}

/// `AccordionContent`, by the other name ndekoui exports it under.
#[allow(unused_imports, reason = "an app uses one of the two names")]
pub use self::AccordionContent as AccordionPanel;
