//! The headless checkbox: Base UI's `Checkbox`, for Leptos.
//!
//! ```ignore
//! use ndekoui_leptos::checkbox::{Checkbox, CheckboxIndicator};
//!
//! view! {
//!     <label>
//!         <Checkbox default_checked=true>
//!             <CheckboxIndicator>"✓"</CheckboxIndicator>
//!         </Checkbox>
//!         "Notify the team"
//!     </label>
//! }
//! ```

use leptos::context::Provider;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use ndekoui_core::checkable::{CheckableControl, CheckableState};
use web_sys::HtmlInputElement;

use crate::checkable::{
    changed_checked, click_on_control, hidden_input_style, key_down_on_control, key_up_on_control,
};
use crate::id::use_id;
use crate::labelable::label_by_input_label;
use crate::motion::use_transition_status;
use crate::spread::SpreadProof;

const CONTROL: CheckableControl = CheckableControl::Checkbox;

/// What a checkbox tells its indicator.
#[derive(Clone, Copy)]
struct CheckboxContext {
    state: Signal<CheckableState>,
}

/// Base UI's `Checkbox.Root`: a `<span role="checkbox">` that acts as a
/// button, beside a hidden `<input type="checkbox">` that holds the value
/// for a form and that a `<label>` names.
///
/// `checked` makes the checkbox show the caller's state, and
/// `default_checked` gives the state it starts with. Its `<label>`, around it
/// or pointing at `id`, names it through `aria-labelledby`. Other attributes
/// and events reach the `<span>` through `attr:` and `on:`.
#[component]
pub fn Checkbox(
    /// `id` of the hidden input, which a `<label for>` points at, in place
    /// of the one the part makes.
    #[prop(into, optional)]
    id: MaybeProp<String>,
    /// Whether the checkbox is ticked, held by the caller.
    #[prop(into, optional)]
    checked: MaybeProp<bool>,
    /// Whether the checkbox starts ticked, when the caller does not hold
    /// its state.
    #[prop(optional)]
    default_checked: bool,
    /// Whether the checkbox is neither ticked nor clear.
    #[prop(into, optional)]
    indeterminate: Signal<bool>,
    /// Whether the checkbox ignores the user.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    /// Whether the checkbox shows its state without letting the user change
    /// it.
    #[prop(into, optional)]
    read_only: Signal<bool>,
    /// Whether a form needs the checkbox ticked.
    #[prop(into, optional)]
    required: Signal<bool>,
    /// The name of the hidden input, for a form.
    #[prop(into, optional)]
    name: MaybeProp<String>,
    /// The value of the hidden input, for a form.
    #[prop(into, optional)]
    value: MaybeProp<String>,
    /// Runs with the new state each time the user ticks or clears the
    /// checkbox.
    #[prop(into, optional)]
    on_checked_change: Option<Callback<bool>>,
    /// The classes of the `<span>`.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The indicator, drawn inside the `<span>`.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let root_id = use_id();
    let made_input_id = use_id();
    let input_id = move || {
        let given = id.get();
        given.unwrap_or_else(|| made_input_id.clone())
    };
    let held = RwSignal::new(default_checked);
    let is_checked = Signal::derive(move || {
        let caller = checked.get();
        caller.unwrap_or_else(|| held.get())
    });
    let state_memo = Memo::new(move |_| CheckableState {
        checked: is_checked.get(),
        indeterminate: indeterminate.get(),
        disabled: disabled.get(),
        read_only: read_only.get(),
        required: required.get(),
    });
    let state = Signal::from(state_memo);
    let starting_checked = is_checked.get_untracked();
    let span_node = NodeRef::<html::Span>::new();
    let input_node = NodeRef::<html::Input>::new();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| name_by_label(span_node, input_node));

    let input_style = move || {
        let given = name.get();
        hidden_input_style(given.is_some())
    };
    let click = move |event: ev::MouseEvent| {
        let current = state.get_untracked();
        let input = input_node.get_untracked();
        click_on_control(current, &event, input.as_ref());
    };
    let key_down = move |event: ev::KeyboardEvent| {
        let Some(span) = span_node.get_untracked() else {
            return;
        };
        let current = state.get_untracked();
        let input = input_node.get_untracked();
        key_down_on_control(CONTROL, current, &event, &span, input);
    };
    let key_up = move |event: ev::KeyboardEvent| {
        let Some(span) = span_node.get_untracked() else {
            return;
        };
        let current = state.get_untracked();
        key_up_on_control(current, &event, &span);
    };
    let change = move |event: ev::Event| {
        let Some(input) = input_node.get_untracked() else {
            return;
        };
        let current = state.get_untracked();
        let changed = changed_checked(&event, current, &input);
        if let Some(next) = changed {
            tell_change(on_checked_change, next);
            held.set(next);
        }
        show_state(&input, is_checked);
    };
    let focus_control = move |_: ev::FocusEvent| {
        let Some(span) = span_node.get_untracked() else {
            return;
        };
        let _ = span.focus();
    };
    let stop_click = move |event: ev::MouseEvent| event.stop_propagation();
    let context = CheckboxContext { state };
    let content =
        children.map(|children| view! { <Provider value=context>{children()}</Provider> });

    view! {
        <span
            node_ref=span_node
            id=root_id
            role=CONTROL.role()
            tabindex=move || state.get().tab_index()
            aria-checked=move || state.get().aria_checked()
            aria-readonly=move || state.get().aria_readonly()
            aria-required=move || state.get().aria_required()
            aria-disabled=move || state.get().aria_disabled()
            data-checked=move || state.get().data_checked()
            data-unchecked=move || state.get().data_unchecked()
            data-indeterminate=move || state.get().data_indeterminate()
            data-disabled=move || state.get().data_disabled()
            data-readonly=move || state.get().data_readonly()
            data-required=move || state.get().data_required()
            class=move || class.get()
            on:click=click
            on:keydown=key_down
            on:keyup=key_up
        >
            {content}
        </span>
        {SpreadProof(
            view! {
                <input
                    node_ref=input_node
                    type="checkbox"
                    id=input_id
                    tabindex="-1"
                    aria-hidden="true"
                    style=input_style
                    checked=starting_checked
                    prop:checked=move || is_checked.get()
                    disabled=move || disabled.get()
                    required=move || required.get()
                    name=move || name.get()
                    value=move || value.get()
                    on:change=change
                    on:click=stop_click
                    on:focus=focus_control
                />
            },
        )}
    }
}

/// Base UI's `Checkbox.Indicator`: a `<span>` drawn while the checkbox is
/// ticked or indeterminate. It enters with `data-starting-style` and leaves
/// with `data-ending-style`, so its CSS transitions play, and carries the
/// checkbox's state attributes for its children's styles.
#[component]
pub fn CheckboxIndicator(
    /// Whether the indicator stays in the page while the checkbox is clear.
    #[prop(optional)]
    keep_mounted: bool,
    /// The classes of the `<span>`.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// What the indicator draws, such as a check and a dash.
    #[prop(optional)]
    children: Option<ChildrenFn>,
) -> impl IntoView {
    let context = expect_context::<CheckboxContext>();
    let state = context.state;
    let is_shown = Signal::derive(move || state.get().shows_indicator());
    let transition = use_transition_status(is_shown);
    let is_drawn = move || {
        let is_mounted = transition.is_mounted();
        keep_mounted || is_mounted
    };

    view! {
        <Show when=is_drawn>
            <span
                node_ref=transition.node()
                class=move || class.get()
                data-checked=move || state.get().data_checked()
                data-unchecked=move || state.get().data_unchecked()
                data-indeterminate=move || state.get().data_indeterminate()
                data-disabled=move || state.get().data_disabled()
                data-readonly=move || state.get().data_readonly()
                data-required=move || state.get().data_required()
                data-starting-style=move || transition.starting_style()
                data-ending-style=move || transition.ending_style()
            >
                {children.as_ref().map(|children| children())}
            </span>
        </Show>
    }
}

/// Names the checkbox by its label once both elements are in the page.
fn name_by_label(span: NodeRef<html::Span>, input: NodeRef<html::Input>) {
    let Some(control) = span.get() else {
        return;
    };
    let Some(hidden) = input.get() else {
        return;
    };
    label_by_input_label(&control, &hidden);
}

fn tell_change(handler: Option<Callback<bool>>, next: bool) {
    let Some(handler) = handler else {
        return;
    };
    handler.run(next);
}

/// Shows the checkbox's state on the hidden input, which the browser ticked
/// or cleared on its own, as React does for a controlled input: a caller
/// that holds the state and keeps it puts the input back.
fn show_state(input: &HtmlInputElement, is_checked: Signal<bool>) {
    let shown = is_checked.get_untracked();
    input.set_checked(shown);
}
