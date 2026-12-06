//! The headless switch: Base UI's `Switch`, for Leptos.
//!
//! ```ignore
//! use ndekoui_leptos::switch::{Switch, SwitchThumb};
//!
//! view! {
//!     <label>
//!         <Switch default_checked=true>
//!             <SwitchThumb />
//!         </Switch>
//!         "Show weekends"
//!     </label>
//! }
//! ```

use leptos::context::Provider;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use ndekoui_core::checkable::{CheckableControl, CheckableState};

use crate::checkable::{
    changed_checked, click_on_control, hidden_input_style, key_down_on_control, key_up_on_control,
    name_by_label, show_state, tell_change,
};
use crate::id::use_id;
use crate::spread::SpreadProof;

const CONTROL: CheckableControl = CheckableControl::Switch;

/// What a switch tells its thumb.
#[derive(Clone, Copy)]
struct SwitchContext {
    state: Signal<CheckableState>,
}

/// Base UI's `Switch.Root`: a `<span role="switch">` that acts as a
/// button, beside a hidden `<input type="checkbox">` that holds the value
/// for a form and that a `<label>` names. Space and Enter turn it.
///
/// `checked` makes the switch show the caller's state, and
/// `default_checked` gives the state it starts with. Its `<label>`, around it
/// or pointing at `id`, names it through `aria-labelledby`. Other attributes
/// and events reach the `<span>` through `attr:` and `on:`.
#[component]
pub fn Switch(
    /// `id` of the hidden input, which a `<label for>` points at, in place
    /// of the one the part makes.
    #[prop(into, optional)]
    id: MaybeProp<String>,
    /// Whether the switch is on, held by the caller.
    #[prop(into, optional)]
    checked: MaybeProp<bool>,
    /// Whether the switch starts on, when the caller does not hold its
    /// state.
    #[prop(optional)]
    default_checked: bool,
    /// Whether the switch ignores the user.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    /// Whether the switch shows its state without letting the user change
    /// it.
    #[prop(into, optional)]
    read_only: Signal<bool>,
    /// Whether a form needs the switch on.
    #[prop(into, optional)]
    required: Signal<bool>,
    /// The name of the hidden input, for a form.
    #[prop(into, optional)]
    name: MaybeProp<String>,
    /// The value of the hidden input, for a form.
    #[prop(into, optional)]
    value: MaybeProp<String>,
    /// Runs with the new state each time the user turns the switch.
    #[prop(into, optional)]
    on_checked_change: Option<Callback<bool>>,
    /// The classes of the `<span>`.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The thumb, drawn inside the `<span>`.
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
        indeterminate: false,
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
    let context = SwitchContext { state };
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

/// Base UI's `Switch.Thumb`: the `<span>` that slides with the switch's
/// state, with the switch's state attributes for its styles. Children,
/// such as icons, are drawn inside it.
#[component]
pub fn SwitchThumb(
    /// The classes of the `<span>`.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let context = expect_context::<SwitchContext>();
    let state = context.state;
    let content = children.map(|children| children());

    view! {
        <span
            class=move || class.get()
            data-checked=move || state.get().data_checked()
            data-unchecked=move || state.get().data_unchecked()
            data-disabled=move || state.get().data_disabled()
            data-readonly=move || state.get().data_readonly()
            data-required=move || state.get().data_required()
        >
            {content}
        </span>
    }
}
