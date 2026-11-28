//! The headless radio group: Base UI's `RadioGroup`, `Radio.Root` and
//! `Radio.Indicator`, for Dioxus.
//!
//! ```ignore
//! use ndekoui_dioxus::radio_group::{Radio, RadioGroup, RadioIndicator};
//!
//! rsx! {
//!     RadioGroup { default_value: "weekly", "aria-label": "Digest frequency",
//!         label {
//!             Radio { value: "daily", RadioIndicator {} }
//!             "Daily digest"
//!         }
//!         label {
//!             Radio { value: "weekly", RadioIndicator {} }
//!             "Weekly digest"
//!         }
//!     }
//! }
//! ```

use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_core::checkable::{CheckableControl, CheckableState};
use ndekoui_core::composite::Modifiers;
use ndekoui_core::radio_group::{
    FocusReading, arrows_blocked_by, group_options, is_picked, marks_keyboard_move, picks_on_focus,
};

use crate::button::presence;
use crate::checkable::{
    hidden_input_style, key_down_on_control, key_up_on_control, use_input_attributes,
    use_labelled_by,
};
use crate::composite::{Composite, use_composite, use_composite_item};
use crate::id::use_id;
use crate::motion::use_transition_status;

const CONTROL: CheckableControl = CheckableControl::Radio;
const TAB: &str = "Tab";

/// The flags a group gives each of its radios.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct GroupFlags {
    disabled: bool,
    read_only: bool,
    required: bool,
}

/// What a radio group tells its radios.
#[derive(Clone, Copy)]
struct RadioGroupContext {
    value: Memo<Option<String>>,
    flags: Memo<GroupFlags>,
    name: Memo<Option<String>>,
    /// Whether an arrow key moved the focus in the group, so the radio that
    /// takes the focus next is picked: Base UI's `touched`.
    moved_by_keyboard: CopyValue<bool>,
    pick: Callback<String>,
    composite: Composite,
}

/// What a radio tells its indicator.
#[derive(Clone, Copy)]
struct RadioContext {
    state: Memo<CheckableState>,
}

/// Base UI's `RadioGroup`: a `<div role="radiogroup">` whose radios share
/// one value and one tab stop. The arrow keys move the focus from radio to
/// radio and pick the radio they reach; Tab leaves the group from the
/// picked radio.
///
/// `value` makes the group show the caller's value, and `default_value`
/// gives the value it starts with. Other attributes reach the `<div>`
/// through `attributes`.
#[component]
pub fn RadioGroup(
    /// The picked radio's value, held by the caller.
    #[props(into)]
    value: Option<String>,
    /// The value the group starts with, when the caller does not hold it.
    #[props(into)]
    default_value: Option<String>,
    /// Whether every radio of the group ignores the user.
    #[props(default)]
    disabled: bool,
    /// Whether the radios show the value without letting the user change it.
    #[props(default)]
    read_only: bool,
    /// Whether a form needs a radio picked.
    #[props(default)]
    required: bool,
    /// The name of the radios' hidden inputs, for a form.
    #[props(into)]
    name: Option<String>,
    /// Runs with the new value each time the user picks a radio.
    on_value_change: Option<EventHandler<String>>,
    /// The classes of the `<div>`.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    /// The radios, each inside its label.
    children: Element,
) -> Element {
    let mut held = use_signal(|| default_value.clone());
    let picked = use_memo(use_reactive((&value,), move |(value,)| {
        let own = held();
        value.or(own)
    }));
    let current_flags = GroupFlags {
        disabled,
        read_only,
        required,
    };
    let flags = use_memo(use_reactive((&current_flags,), |(flags,)| flags));
    let name_memo = use_memo(use_reactive((&name,), |(name,)| name));
    let pick = use_callback(move |next: String| {
        if let Some(handler) = on_value_change {
            handler.call(next.clone());
        }
        held.set(Some(next));
    });
    let composite = use_composite(group_options(false));
    let mut moved_by_keyboard = use_hook(|| CopyValue::new(false));
    use_context_provider(|| RadioGroupContext {
        value: picked,
        flags,
        name: name_memo,
        moved_by_keyboard,
        pick,
        composite,
    });

    let key_down = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        let marks_move = marks_keyboard_move(&key);
        if marks_move {
            moved_by_keyboard.set(true);
        }
        // The focus leaves the group with Tab: no radio takes it from an
        // arrow any more, as Base UI's blur out of the group clears it.
        let leaves = key == TAB;
        if leaves {
            moved_by_keyboard.set(false);
        }
        let modifiers = modifiers_of(&event);
        let blocked = arrows_blocked_by(modifiers);
        if blocked {
            return;
        }
        composite.key_down(event);
    };

    rsx! {
        div {
            role: "radiogroup",
            "aria-required": true_when(required),
            "aria-disabled": true_when(disabled),
            "aria-readonly": true_when(read_only),
            "data-disabled": presence(disabled),
            "data-readonly": presence(read_only),
            "data-required": presence(required),
            class,
            onkeydown: key_down,
            ..attributes,
            {children}
        }
    }
}

/// Base UI's `Radio.Root` inside a `RadioGroup`: a `<span role="radio">`
/// that acts as a button, beside a hidden `<input type="radio">` that holds
/// the value for a form and that a `<label>` names. A click or Space picks
/// it; Enter does nothing.
///
/// Other attributes reach the `<span>` through `attributes`.
#[component]
pub fn Radio(
    /// The value the radio gives its group when picked.
    #[props(into)]
    value: String,
    /// `id` of the hidden input, which a `<label for>` points at, in place
    /// of the one the part makes.
    #[props(into)]
    id: Option<String>,
    /// Whether the radio ignores the user.
    #[props(default)]
    disabled: bool,
    /// Whether the radio shows its state without letting the user change it.
    #[props(default)]
    read_only: bool,
    /// Whether a form needs the radio picked.
    #[props(default)]
    required: bool,
    /// The classes of the `<span>`.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    /// The indicator, drawn inside the `<span>`.
    children: Element,
) -> Element {
    let group = use_context::<RadioGroupContext>();
    let root_id = use_id();
    let made_input_id = use_id();
    let input_id = id.unwrap_or(made_input_id);
    let picked = group.value.read().clone();
    let group_flags = (group.flags)();
    let is_checked = is_picked(picked.as_deref(), &value);
    let current = CheckableState {
        checked: is_checked,
        indeterminate: false,
        disabled: group_flags.disabled || disabled,
        read_only: group_flags.read_only || read_only,
        required: group_flags.required || required,
    };
    let state = use_memo(use_reactive((&current,), |(current,)| current));
    use_context_provider(|| RadioContext { state });
    let item = use_composite_item(Some(group.composite), current.disabled, is_checked);
    let mut span_mounted = use_signal(|| None::<Rc<MountedData>>);
    let labelled_by = use_labelled_by(input_id.clone(), &attributes);
    use_input_attributes(input_id.clone(), is_checked, current.disabled);
    let name = (group.name)();
    let mut moved_by_keyboard = group.moved_by_keyboard;

    let input_style = hidden_input_style(name.is_some());
    let click_value = value.clone();
    let click = move |event: MouseEvent| {
        event.prevent_default();
        let ignores_click = current.ignores_clicks();
        if ignores_click {
            return;
        }
        pick_once(group, current, click_value.clone());
    };
    let key_input_id = input_id.clone();
    let key_down = move |event: KeyboardEvent| {
        key_down_on_control(CONTROL, current, &event, &key_input_id);
    };
    let key_up = move |event: KeyboardEvent| key_up_on_control(current, &event);
    let focus_value = value.clone();
    let focus = move |_: FocusEvent| {
        if let Some(item) = item {
            item.take_tab_stop();
        }
        let reading = FocusReading {
            moved_by_keyboard: moved_by_keyboard(),
            disabled: current.disabled,
            read_only: current.read_only,
        };
        let picks = picks_on_focus(reading);
        if !picks {
            return;
        }
        pick_once(group, current, focus_value.clone());
        moved_by_keyboard.set(false);
    };
    let change_value = value.clone();
    // A radio's `change` fires only when the browser picks it, so the
    // input needs no reading.
    let change = move |_: FormEvent| {
        let locked = current.disabled || current.read_only;
        if locked {
            return;
        }
        pick_once(group, current, change_value.clone());
    };
    // A click on the input comes from its label: it picks the input on its
    // own, unless the radio ignores clicks, and stops there, so the page
    // sees the label's click only.
    let input_click = move |event: MouseEvent| {
        event.stop_propagation();
        let ignores_click = current.ignores_clicks();
        if ignores_click {
            event.prevent_default();
        }
    };
    let focus_control = move |_: FocusEvent| {
        let mounted = span_mounted();
        let Some(mounted) = mounted else {
            return;
        };
        spawn(async move {
            let _ = mounted.set_focus(true).await;
        });
    };
    let mounted = move |event: MountedEvent| {
        span_mounted.set(Some(event.data()));
        if let Some(item) = item {
            item.on_mounted(event);
        }
    };
    let tab_index = item.map(|item| item.tab_index());
    let mark = item.and_then(|item| item.mark());

    rsx! {
        span {
            id: root_id,
            role: CONTROL.role(),
            tabindex: tab_index,
            "aria-checked": current.aria_checked(),
            "aria-readonly": current.aria_readonly(),
            "aria-required": current.aria_required(),
            "aria-disabled": current.aria_disabled(),
            "aria-labelledby": labelled_by(),
            "data-composite-item-active": presence(is_checked),
            "data-checked": current.data_checked(),
            "data-unchecked": current.data_unchecked(),
            "data-disabled": current.data_disabled(),
            "data-readonly": current.data_readonly(),
            "data-required": current.data_required(),
            "data-ndekoui-composite": mark,
            class,
            onclick: click,
            onkeydown: key_down,
            onkeyup: key_up,
            onfocus: focus,
            onmounted: mounted,
            ..attributes,
            {children}
        }
        input {
            r#type: "radio",
            id: input_id,
            tabindex: "-1",
            "aria-hidden": "true",
            style: input_style,
            value,
            checked: is_checked,
            disabled: current.disabled,
            required: current.required,
            name,
            onchange: change,
            onclick: input_click,
            onfocus: focus_control,
        }
    }
}

/// Base UI's `Radio.Indicator`: a `<span>` drawn while its radio is picked.
/// It enters with `data-starting-style` and leaves with `data-ending-style`,
/// so its CSS transitions play, and carries the radio's state attributes
/// for its styles. Other attributes reach the `<span>` through
/// `attributes`.
#[component]
pub fn RadioIndicator(
    /// Whether the indicator stays in the page while the radio is not
    /// picked.
    #[props(default)]
    keep_mounted: bool,
    /// The classes of the `<span>`.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let context = use_context::<RadioContext>();
    let state = (context.state)();
    let transition = use_transition_status(state.shows_indicator());
    let is_mounted = transition.is_mounted();
    let is_drawn = keep_mounted || is_mounted;

    rsx! {
        if is_drawn {
            span {
                class,
                "data-checked": state.data_checked(),
                "data-unchecked": state.data_unchecked(),
                "data-disabled": state.data_disabled(),
                "data-readonly": state.data_readonly(),
                "data-required": state.data_required(),
                "data-starting-style": transition.starting_style(),
                "data-ending-style": transition.ending_style(),
                "data-ndekoui-transition": transition.mark(),
                onmounted: move |_| transition.on_mounted(),
                ..attributes,
            }
        }
    }
}

/// Picks the radio's value, unless the radio is picked already.
fn pick_once(group: RadioGroupContext, state: CheckableState, value: String) {
    if state.checked {
        return;
    }
    group.pick.call(value);
}

/// `"true"` while `flag` holds, as Base UI writes `aria-*` flags.
fn true_when(flag: bool) -> Option<&'static str> {
    if flag {
        return Some("true");
    }
    None
}

/// The modifier keys of a key event, for the group's arrows.
fn modifiers_of(event: &KeyboardEvent) -> Modifiers {
    let held = event.modifiers();
    Modifiers {
        shift: held.shift(),
        control: held.ctrl(),
        alt: held.alt(),
        meta: held.meta(),
    }
}
