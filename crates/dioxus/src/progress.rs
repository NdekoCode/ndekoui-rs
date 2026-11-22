//! The headless progress bar: Base UI's `Progress`, for Dioxus.
//!
//! ```ignore
//! use ndekoui_dioxus::progress::{Progress, ProgressIndicator, ProgressLabel, ProgressTrack};
//!
//! rsx! {
//!     Progress { value: 40.0,
//!         ProgressLabel { "Uploading" }
//!         ProgressTrack { ProgressIndicator {} }
//!     }
//! }
//! ```

use dioxus::prelude::*;
use ndekoui_core::number_format::NumberFormat;
pub use ndekoui_core::progress::{ProgressState, ProgressStatus, number_text, percent_length};

use crate::id::use_id;

/// Base UI's `visuallyHidden`: the text stays out of sight in a corner of
/// the viewport.
const VISUALLY_HIDDEN: &str = "clip-path:inset(50%);overflow:hidden;white-space:nowrap;border:0;padding:0;width:1px;height:1px;margin:0;position:fixed;top:0;left:0";

/// The lower end of the range when the caller gives none.
const DEFAULT_MIN: f64 = 0.0;

/// The upper end of the range when the caller gives none.
const DEFAULT_MAX: f64 = 100.0;

/// What the parts of one progress bar share.
#[derive(Clone, Copy)]
struct ProgressContext {
    state: Memo<ProgressState>,
    label_id: Signal<Option<String>>,
}

/// The status data attributes of a part: `""` on the one that matches the
/// bar's status, nothing on the others.
struct StatusFlags {
    progressing: Option<&'static str>,
    complete: Option<&'static str>,
    indeterminate: Option<&'static str>,
}

fn flag_of(current: ProgressStatus, status: ProgressStatus) -> Option<&'static str> {
    let matches = current == status;
    matches.then_some("")
}

fn flags_of(state: Memo<ProgressState>) -> StatusFlags {
    let current = state.read().status;
    StatusFlags {
        progressing: flag_of(current, ProgressStatus::Progressing),
        complete: flag_of(current, ProgressStatus::Complete),
        indeterminate: flag_of(current, ProgressStatus::Indeterminate),
    }
}

/// `aria-valuetext`: what the caller's callback writes, or else the
/// formatted value.
fn value_text_of(
    progress: &ProgressState,
    get_aria_value_text: Option<Callback<(String, Option<f64>), String>>,
    value: Option<f64>,
) -> String {
    let Some(callback) = get_aria_value_text else {
        return progress.default_value_text();
    };
    let formatted = progress.formatted.clone();
    callback.call((formatted, value))
}

/// Base UI's `Progress.Root`: a `<div>` that screen readers announce as a
/// progress bar, with the range and the value in its `aria-value*`
/// attributes and the status in `data-progressing`, `data-complete` or
/// `data-indeterminate`. A missing value leaves the bar indeterminate.
/// Other attributes reach it through `attributes`.
#[component]
pub fn Progress(
    /// How far the task went, inside `min` and `max`; `None` while it is
    /// not known.
    #[props(into)]
    value: Option<f64>,
    /// The lower end of the range, 0 unless given.
    #[props(into)]
    min: Option<f64>,
    /// The upper end of the range, 100 unless given.
    #[props(into)]
    max: Option<f64>,
    /// How to write the value; the share as a percentage unless given.
    format: Option<NumberFormat>,
    /// Writes `aria-valuetext` from the formatted value and the value.
    get_aria_value_text: Option<Callback<(String, Option<f64>), String>>,
    /// The classes of the element.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let lower = min.unwrap_or(DEFAULT_MIN);
    let upper = max.unwrap_or(DEFAULT_MAX);
    let state = use_memo(use_reactive(
        (&value, &lower, &upper, &format),
        |(current, low, high, chosen_format)| {
            ProgressState::new(current, low, high, chosen_format.as_ref())
        },
    ));
    let label_id = use_signal(|| None::<String>);
    use_context_provider(|| ProgressContext { state, label_id });

    let progress = state.read();
    let value_text = value_text_of(&progress, get_aria_value_text, value);
    let value_now = progress.value_now_text();
    drop(progress);
    let flags = flags_of(state);

    rsx! {
        div {
            role: "progressbar",
            "aria-labelledby": label_id(),
            "aria-valuemax": number_text(upper),
            "aria-valuemin": number_text(lower),
            "aria-valuenow": value_now,
            "aria-valuetext": value_text,
            "data-progressing": flags.progressing,
            "data-complete": flags.complete,
            "data-indeterminate": flags.indeterminate,
            class,
            ..attributes,
            {children}
            span { role: "presentation", style: VISUALLY_HIDDEN, "x" }
        }
    }
}

/// Base UI's `Progress.Track`: the `<div>` that holds the indicator.
#[component]
pub fn ProgressTrack(
    /// The classes of the element.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let progress = use_context::<ProgressContext>();
    let flags = flags_of(progress.state);
    rsx! {
        div {
            "data-progressing": flags.progressing,
            "data-complete": flags.complete,
            "data-indeterminate": flags.indeterminate,
            class,
            ..attributes,
            {children}
        }
    }
}

/// Base UI's `Progress.Indicator`: the `<div>` that shows how far the task
/// went, as wide as the share of the range unless `style` says otherwise.
#[component]
pub fn ProgressIndicator(
    /// The classes of the element.
    #[props(into)]
    class: Option<String>,
    /// Style declarations laid over the indicator's own.
    #[props(into)]
    style: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let progress = use_context::<ProgressContext>();
    let flags = flags_of(progress.state);
    let merged_style = progress.state.read().indicator_style(style.as_deref());
    rsx! {
        div {
            "data-progressing": flags.progressing,
            "data-complete": flags.complete,
            "data-indeterminate": flags.indeterminate,
            class,
            style: merged_style,
            ..attributes,
        }
    }
}

/// Base UI's `Progress.Label`: a `<span>` that names the bar. Once it
/// mounts, the bar points at it through `aria-labelledby`.
#[component]
pub fn ProgressLabel(
    /// `id`, in place of the one the part makes.
    #[props(into)]
    id: Option<String>,
    /// The classes of the element.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let progress = use_context::<ProgressContext>();
    let fallback_id = use_id();
    let own_id = use_hook(|| id.clone().unwrap_or(fallback_id));
    let registered = own_id.clone();
    use_effect(move || {
        let mut label_id = progress.label_id;
        label_id.set(Some(registered.clone()));
    });
    let forgotten = own_id.clone();
    use_drop(move || {
        let mut label_id = progress.label_id;
        let Ok(mut current) = label_id.try_write() else {
            return;
        };
        let still_ours = current.as_deref() == Some(forgotten.as_str());
        if still_ours {
            *current = None;
        }
    });
    let flags = flags_of(progress.state);
    rsx! {
        span {
            id: own_id,
            role: "presentation",
            "data-progressing": flags.progressing,
            "data-complete": flags.complete,
            "data-indeterminate": flags.indeterminate,
            class,
            ..attributes,
            {children}
        }
    }
}

/// Base UI's `Progress.Value`: a `<span>` that shows the formatted value,
/// hidden from screen readers since the bar announces it. It stays empty
/// while the bar is indeterminate.
#[component]
pub fn ProgressValue(
    /// The classes of the element.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let progress = use_context::<ProgressContext>();
    let flags = flags_of(progress.state);
    let display = progress.state.read().value_display();
    rsx! {
        span {
            "aria-hidden": "true",
            "data-progressing": flags.progressing,
            "data-complete": flags.complete,
            "data-indeterminate": flags.indeterminate,
            class,
            ..attributes,
            {display}
        }
    }
}
