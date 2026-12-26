#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::progress::{
    Progress as ProgressPrimitive, ProgressIndicator, ProgressLabel as ProgressLabelPrimitive,
    ProgressTrack, ProgressValue as ProgressValuePrimitive, percent_length,
};

const DEFAULT_MIN: f64 = 0.0;
const DEFAULT_MAX: f64 = 100.0;

const ROOT: &str = "flex w-full flex-col gap-2";

const TRACK: &str = "bg-foreground/10 h-1.5 w-full overflow-hidden rounded-full";

const FILL: &str = "bg-primary h-full rounded-full -translate-x-(--progress-remaining) rtl:translate-x-(--progress-remaining) transition-[translate] duration-500 ease-(--ease-out-strong) data-indeterminate:w-1/3 data-indeterminate:translate-x-0 data-indeterminate:animate-pulse";

const LABEL: &str = "text-[13px] font-medium";

const VALUE: &str = "text-muted-foreground text-xs tabular-nums";

fn classes_of(own: &'static str, class: MaybeProp<String>) -> Signal<String> {
    Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[own, &caller_classes])
    })
}

fn remaining_share_of(value: f64, min: f64, max: f64) -> f64 {
    let span = max - min;
    let has_range = span > 0.0;
    if !has_range {
        return 0.0;
    }
    let share = ((value - min) * 100.0) / span;
    let floored_share = share.max(0.0);
    let bounded_share = floored_share.min(100.0);
    100.0 - bounded_share
}

fn fill_style_of(value: Option<f64>, min: f64, max: f64) -> Option<String> {
    let measured = value.filter(|number| number.is_finite())?;
    let remaining_share = remaining_share_of(measured, min, max);
    let remaining = percent_length(remaining_share);
    let style = format!("width:100%;--progress-remaining:{remaining}");
    Some(style)
}

#[component]
pub fn Progress(
    #[prop(into, optional)] value: MaybeProp<f64>,
    #[prop(into, optional)] min: MaybeProp<f64>,
    #[prop(into, optional)] max: MaybeProp<f64>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let classes = classes_of(ROOT, class);
    let fill_style = Signal::derive(move || {
        let lower = min.get().unwrap_or(DEFAULT_MIN);
        let upper = max.get().unwrap_or(DEFAULT_MAX);
        fill_style_of(value.get(), lower, upper)
    });
    view! {
        <ProgressPrimitive value=value min=min max=max class=classes attr:data-slot="progress">
            {children.map(|children| children())}
            <ProgressTrack class=TRACK>
                <ProgressIndicator class=FILL style=fill_style />
            </ProgressTrack>
        </ProgressPrimitive>
    }
}

#[component]
pub fn ProgressLabel(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = classes_of(LABEL, class);
    view! {
        <ProgressLabelPrimitive class=classes attr:data-slot="progress-label">
            {children()}
        </ProgressLabelPrimitive>
    }
}

#[component]
pub fn ProgressValue(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let classes = classes_of(VALUE, class);
    view! { <ProgressValuePrimitive class=classes attr:data-slot="progress-value" /> }
}
