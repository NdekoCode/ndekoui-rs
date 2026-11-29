// Adapted from prompt-kit (MIT, Copyright (c) 2025 Julien Thibeaut).
#![allow(dead_code, reason = "a project uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::collapsible::{Collapsible, CollapsiblePanel, CollapsibleTrigger};
use ndekoui_dioxus::icons::ChevronDownIcon;

const CHEVRON: &str = "ease-(--ease-out-strong) size-3.5 transition-[rotate,opacity] duration-200 group-data-panel-open/trigger:rotate-180";
const SWAPPED_CHEVRON: &str = "absolute opacity-0 group-hover/trigger:opacity-100";
const TRIGGER: &str = "group/trigger text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 flex cursor-pointer items-center gap-2 rounded-md text-start text-[13px] transition-colors outline-none focus-visible:ring-[3px]";
const ICON_SLOT: &str =
    "relative inline-flex size-4 shrink-0 items-center justify-center [&_svg]:size-4";
const ICON: &str = "inline-flex transition-opacity duration-150";
const ICON_SWAPPING: &str = "group-hover/trigger:opacity-0";
const STEP_LINE: &str = "bg-border ms-[7.5px] h-4 w-px group-last/step:hidden";
/// The panel classes of the `collapsible` item, whose wrapper keeps its own
/// `data-slot`.
const PANEL: &str = "h-(--collapsible-panel-height) overflow-hidden transition-[height] duration-200 ease-(--ease-out-strong) data-ending-style:h-0 data-starting-style:h-0";
const CONTENT_LINE: &str = "bg-border ms-[7.5px] h-full w-px group-last/step:bg-transparent";
const DOT: &str = "bg-muted-foreground/60 size-1.5 rounded-full";
const ITEM: &str = "text-muted-foreground text-[13px] leading-relaxed";

fn classes_of(base: &str, class: Option<String>) -> String {
    let caller_classes = class.unwrap_or_default();
    cn(&[base, &caller_classes])
}

/// The steps the assistant took, one under the other, joined by a line.
/// Its other attributes land on the `<div>`.
#[component]
pub fn ChainOfThought(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of("flex flex-col", class);

    rsx! {
        div { "data-slot": "chain-of-thought", class: classes, ..attributes, {children} }
    }
}

/// One step: a trigger that folds its details, and the line down to the
/// next step.
#[component]
pub fn ChainOfThoughtStep(
    open: Option<bool>,
    #[props(default)] default_open: bool,
    on_open_change: Option<EventHandler<bool>>,
    #[props(default)] disabled: bool,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let classes = classes_of("group/step", class);

    rsx! {
        Collapsible {
            open,
            default_open,
            on_open_change,
            disabled,
            class: classes,
            "data-slot": "chain-of-thought-step",
            {children}
            div { "aria-hidden": "true", class: STEP_LINE }
        }
    }
}

fn icon_classes_of(is_swapping_icon: bool) -> String {
    let mut parts = vec![ICON];
    if is_swapping_icon {
        parts.push(ICON_SWAPPING);
    }
    cn(&parts)
}

/// The row that folds a step: its icon, or a dot, and its label.
#[component]
pub fn ChainOfThoughtTrigger(
    #[props(into)] class: Option<String>,
    /// The step's icon, in place of the dot.
    left_icon: Option<Element>,
    /// Lets the chevron take the place of the icon while the pointer is
    /// over the row.
    #[props(default = true)]
    swap_icon_on_hover: bool,
    disabled: Option<bool>,
    children: Element,
) -> Element {
    let has_left_icon = left_icon.is_some();
    let has_no_left_icon = !has_left_icon;
    let is_swapping_icon = has_left_icon && swap_icon_on_hover;
    let classes = classes_of(TRIGGER, class);
    let icon_classes = icon_classes_of(is_swapping_icon);
    let swapped_chevron = cn(&[CHEVRON, SWAPPED_CHEVRON]);

    rsx! {
        CollapsibleTrigger {
            disabled,
            class: classes,
            "data-slot": "chain-of-thought-trigger",
            span { class: ICON_SLOT,
                if let Some(left_icon) = left_icon {
                    span { class: icon_classes, {left_icon} }
                }
                if is_swapping_icon {
                    ChevronDownIcon { class: swapped_chevron }
                }
                if has_no_left_icon {
                    span { class: DOT }
                }
            }
            span { class: "min-w-0", {children} }
            if has_no_left_icon {
                ChevronDownIcon { class: CHEVRON }
            }
        }
    }
}

/// A step's details, beside the line down to the next step.
#[component]
pub fn ChainOfThoughtContent(
    #[props(default)] hidden_until_found: bool,
    #[props(default)] keep_mounted: bool,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let classes = classes_of(PANEL, class);

    rsx! {
        CollapsiblePanel {
            hidden_until_found,
            keep_mounted,
            class: classes,
            "data-slot": "chain-of-thought-content",
            div { class: "grid grid-cols-[min-content_minmax(0,1fr)] gap-x-3",
                div { class: CONTENT_LINE }
                div { class: "mt-2 min-w-0 space-y-2", {children} }
            }
        }
    }
}

/// One line of a step's details. Its other attributes land on the
/// `<div>`.
#[component]
pub fn ChainOfThoughtItem(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(ITEM, class);

    rsx! {
        div { "data-slot": "chain-of-thought-item", class: classes, ..attributes, {children} }
    }
}
