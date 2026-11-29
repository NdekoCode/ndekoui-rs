// Adapted from prompt-kit (MIT, Copyright (c) 2025 Julien Thibeaut).
#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::collapsible::{Collapsible, CollapsiblePanel, CollapsibleTrigger};
use ndekoui_leptos::icons::ChevronDownIcon;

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

fn classes_of(base: &'static str, class: MaybeProp<String>) -> Signal<String> {
    Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[base, &caller_classes])
    })
}

/// The steps the assistant took, one under the other, joined by a line.
/// Attributes added with `attr:` land on the `<div>`.
#[component]
pub fn ChainOfThought(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = classes_of("flex flex-col", class);

    view! {
        <div data-slot="chain-of-thought" class=classes>
            {children()}
        </div>
    }
}

/// One step: a trigger that folds its details, and the line down to the
/// next step.
#[component]
pub fn ChainOfThoughtStep(
    #[prop(into, optional)] open: MaybeProp<bool>,
    #[prop(optional)] default_open: bool,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = classes_of("group/step", class);

    view! {
        <Collapsible
            open=open
            default_open=default_open
            nostrip:on_open_change=on_open_change
            disabled=disabled
            class=classes
            attr:data-slot="chain-of-thought-step"
        >
            {children()}
            <div aria-hidden="true" class=STEP_LINE></div>
        </Collapsible>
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
    #[prop(into, optional)] class: MaybeProp<String>,
    /// The step's icon, in place of the dot.
    #[prop(into, optional)]
    left_icon: Option<ViewFn>,
    /// Lets the chevron take the place of the icon while the pointer is
    /// over the row.
    #[prop(default = true)]
    swap_icon_on_hover: bool,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    children: Children,
) -> impl IntoView {
    let has_left_icon = left_icon.is_some();
    let has_no_left_icon = !has_left_icon;
    let is_swapping_icon = has_left_icon && swap_icon_on_hover;
    let classes = classes_of(TRIGGER, class);
    let icon_classes = icon_classes_of(is_swapping_icon);
    let swapped_chevron = cn(&[CHEVRON, SWAPPED_CHEVRON]);
    let icon = left_icon.map(|left_icon| {
        view! { <span class=icon_classes>{left_icon.run()}</span> }
    });

    view! {
        <CollapsibleTrigger
            disabled=disabled
            class=classes
            attr:data-slot="chain-of-thought-trigger"
        >
            <span class=ICON_SLOT>
                {icon}
                {is_swapping_icon.then(|| view! { <ChevronDownIcon class=swapped_chevron /> })}
                {has_no_left_icon.then(|| view! { <span class=DOT></span> })}
            </span>
            <span class="min-w-0">{children()}</span>
            {has_no_left_icon.then(|| view! { <ChevronDownIcon class=CHEVRON /> })}
        </CollapsibleTrigger>
    }
}

/// A step's details, beside the line down to the next step.
#[component]
pub fn ChainOfThoughtContent(
    #[prop(optional)] hidden_until_found: bool,
    #[prop(optional)] keep_mounted: bool,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let classes = classes_of(PANEL, class);

    view! {
        <CollapsiblePanel
            hidden_until_found=hidden_until_found
            keep_mounted=keep_mounted
            class=classes
            attr:data-slot="chain-of-thought-content"
        >
            {
                let children = children.clone();
                view! {
                    <div class="grid grid-cols-[min-content_minmax(0,1fr)] gap-x-3">
                        <div class=CONTENT_LINE></div>
                        <div class="mt-2 min-w-0 space-y-2">{children()}</div>
                    </div>
                }
            }
        </CollapsiblePanel>
    }
}

/// One line of a step's details. Attributes added with `attr:` land on
/// the `<div>`.
#[component]
pub fn ChainOfThoughtItem(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = classes_of(ITEM, class);

    view! {
        <div data-slot="chain-of-thought-item" class=classes>
            {children()}
        </div>
    }
}
