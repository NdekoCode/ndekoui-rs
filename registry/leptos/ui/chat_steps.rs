// Adapted from prompt-kit (MIT, Copyright (c) 2025 Julien Thibeaut).
#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::collapsible::{Collapsible, CollapsiblePanel, CollapsibleTrigger};
use ndekoui_leptos::icons::ChevronDownIcon;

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

fn classes_of(base: &'static str, class: MaybeProp<String>) -> Signal<String> {
    Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[base, &caller_classes])
    })
}

/// A group of steps the assistant took, folded under one trigger. It
/// starts open. Attributes added with `attr:` land on the `<div>`.
#[component]
pub fn Steps(
    #[prop(into, optional)] open: MaybeProp<bool>,
    #[prop(default = true)] default_open: bool,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <Collapsible
            open=open
            default_open=default_open
            nostrip:on_open_change=on_open_change
            disabled=disabled
            class=class
            attr:data-slot="steps"
        >
            {children()}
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

/// The row that folds the steps: an optional icon, the label, and a
/// chevron.
#[component]
pub fn StepsTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Shown before the label; it gives way to the chevron while the
    /// pointer is over the row.
    #[prop(into, optional)]
    left_icon: Option<ViewFn>,
    #[prop(default = true)] swap_icon_on_hover: bool,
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
        view! {
            <span class=ICON_SLOT>
                <span class=icon_classes>{left_icon.run()}</span>
                {is_swapping_icon.then(|| view! { <ChevronDownIcon class=swapped_chevron /> })}
            </span>
        }
    });

    view! {
        <CollapsibleTrigger disabled=disabled class=classes attr:data-slot="steps-trigger">
            {icon}
            <span class="min-w-0">{children()}</span>
            {has_no_left_icon.then(|| view! { <ChevronDownIcon class=CHEVRON /> })}
        </CollapsibleTrigger>
    }
}

/// The line drawn beside the steps. Attributes added with `attr:` land on
/// the `<div>`.
#[component]
pub fn StepsBar(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let classes = classes_of(BAR, class);

    view! { <div data-slot="steps-bar" aria-hidden="true" class=classes></div> }
}

/// The folding steps, beside their line.
#[component]
pub fn StepsContent(
    #[prop(optional)] hidden_until_found: bool,
    #[prop(optional)] keep_mounted: bool,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Replaces the line drawn beside the steps.
    #[prop(into, optional)]
    bar: Option<ViewFn>,
    children: ChildrenFn,
) -> impl IntoView {
    let classes = classes_of(PANEL, class);

    view! {
        <CollapsiblePanel
            hidden_until_found=hidden_until_found
            keep_mounted=keep_mounted
            class=classes
            attr:data-slot="steps-content"
        >
            {
                let children = children.clone();
                let bar = bar.clone();
                let side_bar = match bar {
                    Some(bar) => bar.run(),
                    None => view! { <StepsBar /> }.into_any(),
                };
                view! {
                    <div class=CONTENT_GRID>
                        <div class="min-w-0 self-stretch">{side_bar}</div>
                        <div class="min-w-0 space-y-2">{children()}</div>
                    </div>
                }
            }
        </CollapsiblePanel>
    }
}

/// One step. Attributes added with `attr:` land on the `<div>`.
#[component]
pub fn StepsItem(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = classes_of(ITEM, class);

    view! {
        <div data-slot="steps-item" class=classes>
            {children()}
        </div>
    }
}
