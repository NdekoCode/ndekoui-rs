use dioxus::prelude::*;
use ndekoui_core::number_format::NumberFormat;
pub use ndekoui_core::progress::{ProgressState, ProgressStatus, number_text, percent_length};

use crate::id::use_id;

const VISUALLY_HIDDEN: &str = "clip-path:inset(50%);overflow:hidden;white-space:nowrap;border:0;padding:0;width:1px;height:1px;margin:0;position:fixed;top:0;left:0";

const DEFAULT_MIN: f64 = 0.0;

const DEFAULT_MAX: f64 = 100.0;

#[derive(Clone, Copy)]
struct ProgressContext {
    state: Memo<ProgressState>,
    label_id: Signal<Option<String>>,
}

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

#[component]
pub fn Progress(
    #[props(into)] value: Option<f64>,
    #[props(into)] min: Option<f64>,
    #[props(into)] max: Option<f64>,
    format: Option<NumberFormat>,
    get_aria_value_text: Option<Callback<(String, Option<f64>), String>>,
    #[props(into)] class: Option<String>,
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

#[component]
pub fn ProgressTrack(
    #[props(into)] class: Option<String>,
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

#[component]
pub fn ProgressIndicator(
    #[props(into)] class: Option<String>,
    #[props(into)] style: Option<String>,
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

#[component]
pub fn ProgressLabel(
    #[props(into)] id: Option<String>,
    #[props(into)] class: Option<String>,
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

#[component]
pub fn ProgressValue(
    #[props(into)] class: Option<String>,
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
