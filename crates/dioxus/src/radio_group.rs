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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct GroupFlags {
    disabled: bool,
    read_only: bool,
    required: bool,
}

#[derive(Clone, Copy)]
struct RadioGroupContext {
    value: Memo<Option<String>>,
    flags: Memo<GroupFlags>,
    name: Memo<Option<String>>,
    moved_by_keyboard: CopyValue<bool>,
    pick: Callback<String>,
    composite: Composite,
}

#[derive(Clone, Copy)]
struct RadioContext {
    state: Memo<CheckableState>,
}

#[component]
pub fn RadioGroup(
    #[props(into)] value: Option<String>,
    #[props(into)] default_value: Option<String>,
    #[props(default)] disabled: bool,
    #[props(default)] read_only: bool,
    #[props(default)] required: bool,
    #[props(into)] name: Option<String>,
    on_value_change: Option<EventHandler<String>>,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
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

#[component]
pub fn Radio(
    #[props(into)] value: String,
    #[props(into)] id: Option<String>,
    #[props(default)] disabled: bool,
    #[props(default)] read_only: bool,
    #[props(default)] required: bool,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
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
    let change = move |_: FormEvent| {
        let locked = current.disabled || current.read_only;
        if locked {
            return;
        }
        pick_once(group, current, change_value.clone());
    };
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

#[component]
pub fn RadioIndicator(
    #[props(default)] keep_mounted: bool,
    #[props(into)] class: Option<String>,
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

fn pick_once(group: RadioGroupContext, state: CheckableState, value: String) {
    if state.checked {
        return;
    }
    group.pick.call(value);
}

fn true_when(flag: bool) -> Option<&'static str> {
    if flag {
        return Some("true");
    }
    None
}

fn modifiers_of(event: &KeyboardEvent) -> Modifiers {
    let held = event.modifiers();
    Modifiers {
        shift: held.shift(),
        control: held.ctrl(),
        alt: held.alt(),
        meta: held.meta(),
    }
}
