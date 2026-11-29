//! The headless progress bar: Base UI's `Progress`, for Leptos.
//!
//! ```ignore
//! use ndekoui_leptos::progress::{Progress, ProgressIndicator, ProgressLabel, ProgressTrack};
//!
//! view! {
//!     <Progress value=Some(40.0)>
//!         <ProgressLabel>"Uploading"</ProgressLabel>
//!         <ProgressTrack>
//!             <ProgressIndicator />
//!         </ProgressTrack>
//!     </Progress>
//! }
//! ```

use leptos::context::Provider;
use leptos::prelude::*;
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
    label_id: RwSignal<Option<String>>,
}

/// `""` while the bar is in `status`, so the part carries its data
/// attribute; nothing otherwise.
fn flag_of(
    state: Memo<ProgressState>,
    status: ProgressStatus,
) -> impl Fn() -> Option<&'static str> + Copy {
    move || {
        let current = state.with(|progress| progress.status);
        let matches = current == status;
        matches.then_some("")
    }
}

/// Base UI's `Progress.Root`: a `<div>` that screen readers announce as a
/// progress bar, with the range and the value in its `aria-value*`
/// attributes and the status in `data-progressing`, `data-complete` or
/// `data-indeterminate`. A missing value leaves the bar indeterminate.
/// Other attributes reach it through `attr:`.
#[component]
pub fn Progress(
    /// How far the task went, inside `min` and `max`; `None` while it is
    /// not known.
    #[prop(into, optional)]
    value: MaybeProp<f64>,
    /// The lower end of the range, 0 unless given.
    #[prop(into, optional)]
    min: MaybeProp<f64>,
    /// The upper end of the range, 100 unless given.
    #[prop(into, optional)]
    max: MaybeProp<f64>,
    /// How to write the value; the share as a percentage unless given.
    #[prop(optional)]
    format: Option<NumberFormat>,
    /// Writes `aria-valuetext` from the formatted value and the value.
    #[prop(into, optional)]
    get_aria_value_text: Option<Callback<(String, Option<f64>), String>>,
    /// The classes of the element.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let lower = move || min.get().unwrap_or(DEFAULT_MIN);
    let upper = move || max.get().unwrap_or(DEFAULT_MAX);
    let state = Memo::new(move |_| {
        let current = value.get();
        ProgressState::new(current, lower(), upper(), format.as_ref())
    });
    let label_id = RwSignal::new(None::<String>);
    let progress = ProgressContext { state, label_id };

    let value_text = move || {
        let progress = state.get();
        let Some(callback) = get_aria_value_text else {
            return progress.default_value_text();
        };
        let raw_value = value.get();
        callback.run((progress.formatted, raw_value))
    };
    let value_max = move || number_text(upper());
    let value_min = move || number_text(lower());
    let value_now = move || state.with(ProgressState::value_now_text);

    view! {
        <div
            role="progressbar"
            aria-labelledby=move || label_id.get()
            aria-valuemax=value_max
            aria-valuemin=value_min
            aria-valuenow=value_now
            aria-valuetext=value_text
            data-progressing=flag_of(state, ProgressStatus::Progressing)
            data-complete=flag_of(state, ProgressStatus::Complete)
            data-indeterminate=flag_of(state, ProgressStatus::Indeterminate)
            class=move || class.get()
        >
            <Provider value=progress>{children()}</Provider>
            <span role="presentation" style=VISUALLY_HIDDEN>
                "x"
            </span>
        </div>
    }
}

/// Base UI's `Progress.Track`: the `<div>` that holds the indicator.
#[component]
pub fn ProgressTrack(
    /// The classes of the element.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let progress = expect_context::<ProgressContext>();
    let state = progress.state;
    view! {
        <div
            data-progressing=flag_of(state, ProgressStatus::Progressing)
            data-complete=flag_of(state, ProgressStatus::Complete)
            data-indeterminate=flag_of(state, ProgressStatus::Indeterminate)
            class=move || class.get()
        >
            {children.map(|content| content())}
        </div>
    }
}

/// Base UI's `Progress.Indicator`: the `<div>` that shows how far the task
/// went, as wide as the share of the range unless `style` says otherwise.
#[component]
pub fn ProgressIndicator(
    /// The classes of the element.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Style declarations laid over the indicator's own.
    #[prop(into, optional)]
    style: MaybeProp<String>,
) -> impl IntoView {
    let progress = expect_context::<ProgressContext>();
    let state = progress.state;
    let merged_style = move || {
        let caller_style = style.get();
        state.with(|current| current.indicator_style(caller_style.as_deref()))
    };
    view! {
        <div
            data-progressing=flag_of(state, ProgressStatus::Progressing)
            data-complete=flag_of(state, ProgressStatus::Complete)
            data-indeterminate=flag_of(state, ProgressStatus::Indeterminate)
            class=move || class.get()
            style=merged_style
        ></div>
    }
}

/// Base UI's `Progress.Label`: a `<span>` that names the bar. Once it
/// mounts, the bar points at it through `aria-labelledby`.
#[component]
pub fn ProgressLabel(
    /// `id`, in place of the one the part makes.
    #[prop(into, optional)]
    id: MaybeProp<String>,
    /// The classes of the element.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let progress = expect_context::<ProgressContext>();
    let state = progress.state;
    let label_id = progress.label_id;
    let fallback_id = use_id();
    let given_id = id.get_untracked();
    let own_id = given_id.unwrap_or(fallback_id);
    let registered = own_id.clone();
    Effect::new(move |_| label_id.set(Some(registered.clone())));
    let forgotten = own_id.clone();
    on_cleanup(move || {
        let still_ours =
            label_id.with_untracked(|current| current.as_deref() == Some(forgotten.as_str()));
        if still_ours {
            label_id.set(None);
        }
    });
    view! {
        <span
            id=own_id
            role="presentation"
            data-progressing=flag_of(state, ProgressStatus::Progressing)
            data-complete=flag_of(state, ProgressStatus::Complete)
            data-indeterminate=flag_of(state, ProgressStatus::Indeterminate)
            class=move || class.get()
        >
            {children()}
        </span>
    }
}

/// Base UI's `Progress.Value`: a `<span>` that shows the formatted value,
/// hidden from screen readers since the bar announces it. It stays empty
/// while the bar is indeterminate.
#[component]
pub fn ProgressValue(
    /// The classes of the element.
    #[prop(into, optional)]
    class: MaybeProp<String>,
) -> impl IntoView {
    let progress = expect_context::<ProgressContext>();
    let state = progress.state;
    let display = move || state.with(ProgressState::value_display);
    view! {
        <span
            aria-hidden="true"
            data-progressing=flag_of(state, ProgressStatus::Progressing)
            data-complete=flag_of(state, ProgressStatus::Complete)
            data-indeterminate=flag_of(state, ProgressStatus::Indeterminate)
            class=move || class.get()
        >
            {display}
        </span>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::owner_probe::{OwnerProbe, start_owner};

    /// The value of the progress `probe` sees.
    fn value_seen(probe: OwnerProbe) -> Option<RwSignal<Option<String>>> {
        let seen = probe.read::<ProgressContext>();
        seen.map(|progress| progress.label_id)
    }

    #[test]
    fn sibling_roots_keep_their_own_context() {
        let _owner = start_owner();
        let first = OwnerProbe::new();
        let second = OwnerProbe::new();
        let after = OwnerProbe::new();
        let _view = view! {

                <Progress value=10.0>{first.keep()}</Progress>
                <Progress value=20.0>{second.keep()}</Progress>
                {after.keep()}

        };
        let first_seen = value_seen(first);
        let second_seen = value_seen(second);
        assert!(first_seen.is_some());
        assert!(second_seen.is_some());
        assert_ne!(first_seen, second_seen);
        assert_eq!(value_seen(after), None);
    }
}
