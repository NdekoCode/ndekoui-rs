#![allow(dead_code, reason = "a project uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::progress::{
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

/// The classes of a part: its own, then the caller's.
fn classes_of(own: &str, class: Option<String>) -> String {
    let caller_classes = class.unwrap_or_default();
    cn(&[own, &caller_classes])
}

/// How much of the range is still ahead, from 0 to 100.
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

/// Moves a full-width fill instead of resizing it, so the fill travels on
/// the compositor.
fn fill_style_of(value: Option<f64>, min: f64, max: f64) -> Option<String> {
    let measured = value.filter(|number| number.is_finite())?;
    let remaining_share = remaining_share_of(measured, min, max);
    let remaining = percent_length(remaining_share);
    let style = format!("width:100%;--progress-remaining:{remaining}");
    Some(style)
}

/// A bar that shows how far a task went. The label and the value go in
/// `children`, above the track; a missing `value` makes the bar pulse
/// while the task's length is unknown. Other attributes reach the root
/// through `attributes`.
#[component]
pub fn Progress(
    #[props(into)] value: Option<f64>,
    #[props(into)] min: Option<f64>,
    #[props(into)] max: Option<f64>,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(ROOT, class);
    let lower = min.unwrap_or(DEFAULT_MIN);
    let upper = max.unwrap_or(DEFAULT_MAX);
    let fill_style = fill_style_of(value, lower, upper);
    rsx! {
        ProgressPrimitive {
            "data-slot": "progress",
            value,
            min,
            max,
            class: classes,
            attributes,
            {children}
            ProgressTrack { class: TRACK,
                ProgressIndicator { class: FILL, style: fill_style }
            }
        }
    }
}

/// The name of the task, which the bar announces.
#[component]
pub fn ProgressLabel(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(LABEL, class);
    rsx! {
        ProgressLabelPrimitive { "data-slot": "progress-label", class: classes, attributes, {children} }
    }
}

/// The value as a percentage, empty while the task's length is unknown.
#[component]
pub fn ProgressValue(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let classes = classes_of(VALUE, class);
    rsx! {
        ProgressValuePrimitive { "data-slot": "progress-value", class: classes, attributes }
    }
}
