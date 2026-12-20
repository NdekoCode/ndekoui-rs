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
use crate::motion::use_transition_status;
use crate::spread::SpreadProof;

const CONTROL: CheckableControl = CheckableControl::Checkbox;

#[derive(Clone, Copy)]
struct CheckboxContext {
    state: Signal<CheckableState>,
}

#[component]
pub fn Checkbox(
    #[prop(into, optional)] id: MaybeProp<String>,
    #[prop(into, optional)] checked: MaybeProp<bool>,
    #[prop(optional)] default_checked: bool,
    #[prop(into, optional)] indeterminate: Signal<bool>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] read_only: Signal<bool>,
    #[prop(into, optional)] required: Signal<bool>,
    #[prop(into, optional)] name: MaybeProp<String>,
    #[prop(into, optional)] value: MaybeProp<String>,
    #[prop(into, optional)] on_checked_change: Option<Callback<bool>>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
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

#[component]
pub fn CheckboxIndicator(
    #[prop(optional)] keep_mounted: bool,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<ChildrenFn>,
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
