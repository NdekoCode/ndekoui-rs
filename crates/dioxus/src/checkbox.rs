use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_core::checkable::{CheckableControl, CheckableState};

use crate::checkable::{
    hidden_input_style, key_down_on_control, key_up_on_control, tell_change, use_input_attributes,
    use_labelled_by,
};
use crate::id::use_id;
use crate::motion::use_transition_status;

const CONTROL: CheckableControl = CheckableControl::Checkbox;

#[derive(Clone, Copy)]
struct CheckboxContext {
    state: Memo<CheckableState>,
}

#[component]
pub fn Checkbox(
    #[props(into)] id: Option<String>,
    checked: Option<bool>,
    #[props(default)] default_checked: bool,
    #[props(default)] indeterminate: bool,
    #[props(default)] disabled: bool,
    #[props(default)] read_only: bool,
    #[props(default)] required: bool,
    #[props(into)] name: Option<String>,
    #[props(into)] value: Option<String>,
    on_checked_change: Option<EventHandler<bool>>,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let root_id = use_id();
    let made_input_id = use_id();
    let input_id = id.unwrap_or(made_input_id);
    let mut held = use_signal(|| default_checked);
    let held_checked = held();
    let is_checked = checked.unwrap_or(held_checked);
    let current = CheckableState {
        checked: is_checked,
        indeterminate,
        disabled,
        read_only,
        required,
    };
    let state = use_memo(use_reactive((&current,), |(current,)| current));
    use_context_provider(|| CheckboxContext { state });
    let mut span_mounted = use_signal(|| None::<Rc<MountedData>>);
    let labelled_by = use_labelled_by(input_id.clone(), &attributes);
    use_input_attributes(input_id.clone(), is_checked, disabled);

    let input_style = hidden_input_style(name.is_some());
    let click = move |event: MouseEvent| {
        event.prevent_default();
        let ignores_click = current.ignores_clicks();
        if ignores_click {
            return;
        }
        let next = !current.checked;
        tell_change(on_checked_change, next);
        held.set(next);
    };
    let key_input_id = input_id.clone();
    let key_down = move |event: KeyboardEvent| {
        key_down_on_control(CONTROL, current, &event, &key_input_id);
    };
    let key_up = move |event: KeyboardEvent| key_up_on_control(current, &event);
    let change = move |event: FormEvent| {
        let next = event.checked();
        tell_change(on_checked_change, next);
        held.set(next);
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

    rsx! {
        span {
            id: root_id,
            role: CONTROL.role(),
            tabindex: current.tab_index(),
            "aria-checked": current.aria_checked(),
            "aria-readonly": current.aria_readonly(),
            "aria-required": current.aria_required(),
            "aria-disabled": current.aria_disabled(),
            "aria-labelledby": labelled_by(),
            "data-checked": current.data_checked(),
            "data-unchecked": current.data_unchecked(),
            "data-indeterminate": current.data_indeterminate(),
            "data-disabled": current.data_disabled(),
            "data-readonly": current.data_readonly(),
            "data-required": current.data_required(),
            class,
            onclick: click,
            onkeydown: key_down,
            onkeyup: key_up,
            onmounted: move |event: MountedEvent| span_mounted.set(Some(event.data())),
            ..attributes,
            {children}
        }
        input {
            r#type: "checkbox",
            id: input_id,
            tabindex: "-1",
            "aria-hidden": "true",
            style: input_style,
            checked: is_checked,
            disabled,
            required,
            name,
            value,
            onchange: change,
            onclick: input_click,
            onfocus: focus_control,
        }
    }
}

#[component]
pub fn CheckboxIndicator(
    #[props(default)] keep_mounted: bool,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_context::<CheckboxContext>();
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
                "data-indeterminate": state.data_indeterminate(),
                "data-disabled": state.data_disabled(),
                "data-readonly": state.data_readonly(),
                "data-required": state.data_required(),
                "data-starting-style": transition.starting_style(),
                "data-ending-style": transition.ending_style(),
                "data-ndekoui-transition": transition.mark(),
                onmounted: move |_| transition.on_mounted(),
                ..attributes,
                {children}
            }
        }
    }
}
