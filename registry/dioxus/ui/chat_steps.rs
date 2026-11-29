// Adapted from prompt-kit (MIT, Copyright (c) 2025 Julien Thibeaut).
#![allow(dead_code, reason = "a project uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::collapsible::{Collapsible, CollapsiblePanel, CollapsibleTrigger};
use ndekoui_dioxus::icons::ChevronDownIcon;

const CHEVRON: &str = "ease-(--ease-out-strong) size-3.5 transition-[rotate,opacity] duration-200 group-data-panel-open/steps:rotate-180";
const SWAPPED_CHEVRON: &str = "absolute opacity-0 group-hover/steps:opacity-100";
const TRIGGER: &str = "group/steps text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 flex w-full cursor-pointer items-center gap-2 rounded-md text-start text-[13px] transition-colors outline-none focus-visible:ring-[3px]";
const ICON_SLOT: &str =
    "relative inline-flex size-4 shrink-0 items-center justify-center [&_svg]:size-4";
const ICON: &str = "inline-flex transition-opacity duration-150";
const ICON_SWAPPING: &str = "group-hover/steps:opacity-0";
const BAR: &str = "bg-border ms-[7.5px] h-full w-px";
/// The panel classes of the `collapsible` item, whose wrapper keeps its own
/// `data-slot`.
const PANEL: &str = "h-(--collapsible-panel-height) overflow-hidden transition-[height] duration-200 ease-(--ease-out-strong) data-ending-style:h-0 data-starting-style:h-0";
const CONTENT_GRID: &str =
    "mt-2.5 grid max-w-full min-w-0 grid-cols-[min-content_minmax(0,1fr)] items-start gap-x-3";
const ITEM: &str = "text-muted-foreground text-[13px] leading-relaxed";

fn classes_of(base: &str, class: Option<String>) -> String {
    let caller_classes = class.unwrap_or_default();
    cn(&[base, &caller_classes])
}

/// A group of steps the assistant took, folded under one trigger. It
/// starts open. Its other attributes land on the `<div>`.
#[component]
pub fn Steps(
    open: Option<bool>,
    #[props(default = true)] default_open: bool,
    on_open_change: Option<EventHandler<bool>>,
    #[props(default)] disabled: bool,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let slot = Attribute::new("data-slot", "steps", None, false);
    let mut root_attributes = vec![slot];
    root_attributes.extend(attributes);

    rsx! {
        Collapsible {
            open,
            default_open,
            on_open_change,
            disabled,
            class,
            attributes: root_attributes,
            {children}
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

/// The row that folds the steps: an optional icon, the label, and a
/// chevron.
#[component]
pub fn StepsTrigger(
    #[props(into)] class: Option<String>,
    /// Shown before the label; it gives way to the chevron while the
    /// pointer is over the row.
    left_icon: Option<Element>,
    #[props(default = true)] swap_icon_on_hover: bool,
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
        CollapsibleTrigger { disabled, class: classes, "data-slot": "steps-trigger",
            if let Some(left_icon) = left_icon {
                span { class: ICON_SLOT,
                    span { class: icon_classes, {left_icon} }
                    if is_swapping_icon {
                        ChevronDownIcon { class: swapped_chevron }
                    }
                }
            }
            span { class: "min-w-0", {children} }
            if has_no_left_icon {
                ChevronDownIcon { class: CHEVRON }
            }
        }
    }
}

/// The line drawn beside the steps. Its other attributes land on the
/// `<div>`.
#[component]
pub fn StepsBar(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let classes = classes_of(BAR, class);

    rsx! {
        div {
            "data-slot": "steps-bar",
            "aria-hidden": "true",
            class: classes,
            ..attributes,
        }
    }
}

/// The folding steps, beside their line.
#[component]
pub fn StepsContent(
    #[props(default)] hidden_until_found: bool,
    #[props(default)] keep_mounted: bool,
    #[props(into)] class: Option<String>,
    /// Replaces the line drawn beside the steps.
    bar: Option<Element>,
    children: Element,
) -> Element {
    let classes = classes_of(PANEL, class);

    rsx! {
        CollapsiblePanel {
            hidden_until_found,
            keep_mounted,
            class: classes,
            "data-slot": "steps-content",
            div { class: CONTENT_GRID,
                div { class: "min-w-0 self-stretch",
                    if let Some(bar) = bar {
                        {bar}
                    } else {
                        StepsBar {}
                    }
                }
                div { class: "min-w-0 space-y-2", {children} }
            }
        }
    }
}

/// One step. Its other attributes land on the `<div>`.
#[component]
pub fn StepsItem(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(ITEM, class);

    rsx! {
        div { "data-slot": "steps-item", class: classes, ..attributes, {children} }
    }
}
