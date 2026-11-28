//! The headless radio group: Base UI's `RadioGroup`, `Radio.Root` and
//! `Radio.Indicator`, for Leptos.
//!
//! ```ignore
//! use ndekoui_leptos::radio_group::{Radio, RadioGroup, RadioIndicator};
//!
//! view! {
//!     <RadioGroup default_value="weekly" attr:aria-label="Digest frequency">
//!         <label>
//!             <Radio value="daily"><RadioIndicator /></Radio>
//!             "Daily digest"
//!         </label>
//!         <label>
//!             <Radio value="weekly"><RadioIndicator /></Radio>
//!             "Weekly digest"
//!         </label>
//!     </RadioGroup>
//! }
//! ```

use leptos::context::Provider;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use ndekoui_core::checkable::{CheckableControl, CheckableState};
use ndekoui_core::composite::Modifiers;
use ndekoui_core::radio_group::{
    FocusReading, arrows_blocked_by, group_options, is_picked, marks_keyboard_move, picks_on_focus,
};
use web_sys::{FocusEvent, KeyboardEvent, Node};

use crate::checkable::{
    changed_checked, click_on_control, hidden_input_style, key_down_on_control, key_up_on_control,
    name_by_label, show_state,
};
use crate::composite::{Composite, use_composite, use_composite_item};
use crate::id::use_id;
use crate::motion::use_transition_status;
use crate::spread::SpreadProof;

const CONTROL: CheckableControl = CheckableControl::Radio;
const PRESENT: &str = "";

/// What a radio group tells its radios.
#[derive(Clone, Copy)]
struct RadioGroupContext {
    value: Signal<Option<String>>,
    disabled: Signal<bool>,
    read_only: Signal<bool>,
    required: Signal<bool>,
    name: Signal<Option<String>>,
    /// Whether an arrow key moved the focus in the group, so the radio that
    /// takes the focus next is picked: Base UI's `touched`.
    moved_by_keyboard: StoredValue<bool>,
    pick: Callback<String>,
    composite: Composite,
}

/// What a radio tells its indicator.
#[derive(Clone, Copy)]
struct RadioContext {
    state: Signal<CheckableState>,
}

/// Base UI's `RadioGroup`: a `<div role="radiogroup">` whose radios share
/// one value and one tab stop. The arrow keys move the focus from radio to
/// radio and pick the radio they reach; Tab leaves the group from the
/// picked radio.
///
/// `value` makes the group show the caller's value, and `default_value`
/// gives the value it starts with. Other attributes and events reach the
/// `<div>` through `attr:` and `on:`.
#[component]
pub fn RadioGroup(
    /// The picked radio's value, held by the caller.
    #[prop(into, optional)]
    value: MaybeProp<String>,
    /// The value the group starts with, when the caller does not hold it.
    #[prop(into, optional)]
    default_value: MaybeProp<String>,
    /// Whether every radio of the group ignores the user.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    /// Whether the radios show the value without letting the user change it.
    #[prop(into, optional)]
    read_only: Signal<bool>,
    /// Whether a form needs a radio picked.
    #[prop(into, optional)]
    required: Signal<bool>,
    /// The name of the radios' hidden inputs, for a form.
    #[prop(into, optional)]
    name: MaybeProp<String>,
    /// Runs with the new value each time the user picks a radio.
    #[prop(into, optional)]
    on_value_change: Option<Callback<String>>,
    /// The classes of the `<div>`.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The radios, each inside its label.
    children: Children,
) -> impl IntoView {
    let starting_value = default_value.get_untracked();
    let held = RwSignal::new(starting_value);
    let picked = Signal::derive(move || {
        let caller = value.get();
        caller.or_else(|| held.get())
    });
    let pick = Callback::new(move |next: String| {
        if let Some(handler) = on_value_change {
            handler.run(next.clone());
        }
        held.set(Some(next));
    });
    let options = Signal::stored(group_options(false));
    let composite = use_composite(options);
    let moved_by_keyboard = StoredValue::new(false);
    let name_signal = Signal::derive(move || name.get());
    let context = RadioGroupContext {
        value: picked,
        disabled,
        read_only,
        required,
        name: name_signal,
        moved_by_keyboard,
        pick,
        composite,
    };
    let group_node = NodeRef::<html::Div>::new();

    let key_down = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let marks_move = marks_keyboard_move(&key);
        if marks_move {
            moved_by_keyboard.set_value(true);
        }
        let modifiers = modifiers_of(&event);
        let blocked = arrows_blocked_by(modifiers);
        if blocked {
            return;
        }
        composite.key_down(&event);
    };
    // Leptos disposes the group's values before its nodes leave the page,
    // and Chromium blurs a focused radio as it leaves: this focus can move
    // out after the group is gone.
    let focus_out = move |event: ev::FocusEvent| {
        let group = group_node.try_get_untracked();
        let Some(Some(group)) = group else {
            return;
        };
        let stays_inside = focus_stays_inside(&group, &event);
        if stays_inside {
            return;
        }
        moved_by_keyboard.set_value(false);
    };

    view! {
        <div
            node_ref=group_node
            role="radiogroup"
            aria-required=move || present_when(required.get())
            aria-disabled=move || present_as_true(disabled.get())
            aria-readonly=move || present_as_true(read_only.get())
            data-disabled=move || present_when(disabled.get())
            data-readonly=move || present_when(read_only.get())
            data-required=move || present_when(required.get())
            class=move || class.get()
            on:keydown=key_down
            on:focusout=focus_out
        >
            <Provider value=context>{children()}</Provider>
        </div>
    }
}

/// Base UI's `Radio.Root` inside a `RadioGroup`: a `<span role="radio">`
/// that acts as a button, beside a hidden `<input type="radio">` that holds
/// the value for a form and that a `<label>` names. A click or Space picks
/// it; Enter does nothing.
///
/// Other attributes and events reach the `<span>` through `attr:` and `on:`.
#[component]
pub fn Radio(
    /// The value the radio gives its group when picked.
    #[prop(into)]
    value: String,
    /// `id` of the hidden input, which a `<label for>` points at, in place
    /// of the one the part makes.
    #[prop(into, optional)]
    id: MaybeProp<String>,
    /// Whether the radio ignores the user.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    /// Whether the radio shows its state without letting the user change it.
    #[prop(into, optional)]
    read_only: Signal<bool>,
    /// Whether a form needs the radio picked.
    #[prop(into, optional)]
    required: Signal<bool>,
    /// The classes of the `<span>`.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The indicator, drawn inside the `<span>`.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let group = expect_context::<RadioGroupContext>();
    let root_id = use_id();
    let made_input_id = use_id();
    let input_id = move || {
        let given = id.get();
        given.unwrap_or_else(|| made_input_id.clone())
    };
    let own_value = StoredValue::new(value);
    let is_checked = Signal::derive(move || {
        let picked = group.value.get();
        own_value.with_value(|value| is_picked(picked.as_deref(), value))
    });
    let is_disabled = Signal::derive(move || {
        let group_disabled = group.disabled.get();
        group_disabled || disabled.get()
    });
    let state_memo = Memo::new(move |_| {
        let group_read_only = group.read_only.get();
        let group_required = group.required.get();
        CheckableState {
            checked: is_checked.get(),
            indeterminate: false,
            disabled: is_disabled.get(),
            read_only: group_read_only || read_only.get(),
            required: group_required || required.get(),
        }
    });
    let state = Signal::from(state_memo);
    let starting_checked = is_checked.get_untracked();
    let span_node = NodeRef::<html::Span>::new();
    let input_node = NodeRef::<html::Input>::new();
    let item = use_composite_item(group.composite, span_node, is_disabled, is_checked);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| name_by_label(span_node, input_node));

    let input_style = move || {
        let given = group.name.get();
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
    let focus = move |event: ev::FocusEvent| {
        item.take_tab_stop();
        let current = state.get_untracked();
        let reading = FocusReading {
            moved_by_keyboard: group.moved_by_keyboard.get_value(),
            disabled: current.disabled,
            read_only: current.read_only,
        };
        let picks = picks_on_focus(reading);
        let prevented = event.default_prevented();
        if prevented || !picks {
            return;
        }
        if let Some(input) = input_node.get_untracked() {
            input.click();
        }
        group.moved_by_keyboard.set_value(false);
    };
    let change = move |event: ev::Event| {
        let Some(input) = input_node.get_untracked() else {
            return;
        };
        let current = state.get_untracked();
        let changed = changed_checked(&event, current, &input);
        let locked = current.disabled || current.read_only;
        let picks = changed == Some(true);
        if picks && !locked {
            let picked = own_value.get_value();
            group.pick.run(picked);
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
    let input_value = own_value.get_value();
    let context = RadioContext { state };
    let content =
        children.map(|children| view! { <Provider value=context>{children()}</Provider> });

    view! {
        <span
            node_ref=span_node
            id=root_id
            role=CONTROL.role()
            tabindex=move || item.tab_index()
            aria-checked=move || state.get().aria_checked()
            aria-readonly=move || state.get().aria_readonly()
            aria-required=move || state.get().aria_required()
            aria-disabled=move || state.get().aria_disabled()
            data-composite-item-active=move || present_when(is_checked.get())
            data-checked=move || state.get().data_checked()
            data-unchecked=move || state.get().data_unchecked()
            data-disabled=move || state.get().data_disabled()
            data-readonly=move || state.get().data_readonly()
            data-required=move || state.get().data_required()
            class=move || class.get()
            on:click=click
            on:keydown=key_down
            on:keyup=key_up
            on:focus=focus
        >
            {content}
        </span>
        {SpreadProof(
            view! {
                <input
                    node_ref=input_node
                    type="radio"
                    id=input_id
                    tabindex="-1"
                    aria-hidden="true"
                    style=input_style
                    value=input_value
                    checked=starting_checked
                    prop:checked=move || is_checked.get()
                    disabled=move || is_disabled.get()
                    required=move || state.get().required
                    name=move || group.name.get()
                    on:change=change
                    on:click=stop_click
                    on:focus=focus_control
                />
            },
        )}
    }
}

/// Base UI's `Radio.Indicator`: a `<span>` drawn while its radio is picked.
/// It enters with `data-starting-style` and leaves with `data-ending-style`,
/// so its CSS transitions play, and carries the radio's state attributes
/// for its styles.
#[component]
pub fn RadioIndicator(
    /// Whether the indicator stays in the page while the radio is not
    /// picked.
    #[prop(optional)]
    keep_mounted: bool,
    /// The classes of the `<span>`.
    #[prop(into, optional)]
    class: MaybeProp<String>,
) -> impl IntoView {
    let context = expect_context::<RadioContext>();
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
                data-disabled=move || state.get().data_disabled()
                data-readonly=move || state.get().data_readonly()
                data-required=move || state.get().data_required()
                data-starting-style=move || transition.starting_style()
                data-ending-style=move || transition.ending_style()
            ></span>
        </Show>
    }
}

/// An empty attribute while `flag` holds, as Base UI writes `data-*`
/// flags.
fn present_when(flag: bool) -> Option<&'static str> {
    if flag {
        return Some(PRESENT);
    }
    None
}

/// `"true"` while `flag` holds, as Base UI writes `aria-*` flags.
fn present_as_true(flag: bool) -> Option<&'static str> {
    if flag {
        return Some("true");
    }
    None
}

/// The modifier keys of a key event, for the group's arrows.
fn modifiers_of(event: &KeyboardEvent) -> Modifiers {
    Modifiers {
        shift: event.get_modifier_state("Shift"),
        control: event.get_modifier_state("Control"),
        alt: event.get_modifier_state("Alt"),
        meta: event.get_modifier_state("Meta"),
    }
}

/// Whether the focus that leaves an element of the group lands inside it.
fn focus_stays_inside(group: &web_sys::HtmlDivElement, event: &FocusEvent) -> bool {
    let Some(next) = event.related_target() else {
        return false;
    };
    let Ok(next) = next.dyn_into::<Node>() else {
        return false;
    };
    group.contains(Some(&next))
}
