use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::radio_group::{
    Radio as RadioPrimitive, RadioGroup as RadioGroupPrimitive, RadioIndicator,
};

const RADIO_GROUP: &str = "grid gap-3";

const CHECKED_FILL: &str = "data-checked:bg-primary data-checked:ring-(--ring-color) dark:data-checked:bg-primary dark:data-checked:ring-(--ring-color) dark:focus-visible:ring-ring/25 [--ring-color:color-mix(in_oklab,black_15%,var(--primary))] dark:[--ring-color:color-mix(in_oklab,white_15%,var(--primary))]";

const ITEM: &str = "peer bg-card hairline-ring ring-foreground/20 inline-flex size-4 shrink-0 cursor-pointer items-center justify-center rounded-full shadow-[0_1px_2px_rgb(0_0_0/0.05)] transition-[background-color,box-shadow] duration-150 outline-none";

const ITEM_STATES: &str = "focus-visible:ring-ring/25 dark:bg-foreground/[0.04] dark:ring-foreground/25 focus-visible:ring-[3px] data-disabled:cursor-not-allowed data-disabled:opacity-50";

const INDICATOR: &str = "size-1.5 rounded-full bg-white transition-[scale,opacity] duration-150 ease-(--ease-out-strong) data-ending-style:scale-60 data-ending-style:opacity-0 data-ending-style:duration-100 data-starting-style:scale-60 data-starting-style:opacity-0";

/// A column of radios that share one value. The arrow keys move between
/// them and pick the one they reach. Its other attributes reach the
/// `<div>` through `attributes`.
#[component]
pub fn RadioGroup(
    #[props(into)] class: Option<String>,
    #[props(into)] value: Option<String>,
    #[props(into)] default_value: Option<String>,
    #[props(default)] disabled: bool,
    #[props(default)] read_only: bool,
    #[props(default)] required: bool,
    #[props(into)] name: Option<String>,
    on_value_change: Option<EventHandler<String>>,
    /// Runs when the pointer leaves the group.
    onmouseleave: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[RADIO_GROUP, &caller_classes]);
    let mut attributes = attributes;
    if let Some(onmouseleave) = onmouseleave {
        let listener = dioxus_elements::events::onmouseleave(move |event| onmouseleave.call(event));
        attributes.push(listener);
    }

    rsx! {
        RadioGroupPrimitive {
            class: classes,
            value,
            default_value,
            disabled,
            read_only,
            required,
            name,
            on_value_change,
            attributes,
            "data-slot": "radio-group",
            {children}
        }
    }
}

/// One radio of a `RadioGroup`: a small ring that fills with the primary
/// colour, around a white dot that scales in, once picked. Its other
/// attributes reach the `<span>` through `attributes`.
#[component]
pub fn RadioGroupItem(
    #[props(into)] value: String,
    #[props(into)] class: Option<String>,
    #[props(into)] id: Option<String>,
    #[props(default)] disabled: bool,
    #[props(default)] read_only: bool,
    #[props(default)] required: bool,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[ITEM, ITEM_STATES, CHECKED_FILL, &caller_classes]);

    rsx! {
        RadioPrimitive {
            class: classes,
            value,
            id,
            disabled,
            read_only,
            required,
            attributes,
            "data-slot": "radio-group-item",
            RadioIndicator { class: INDICATOR, "data-slot": "radio-group-indicator" }
        }
    }
}
