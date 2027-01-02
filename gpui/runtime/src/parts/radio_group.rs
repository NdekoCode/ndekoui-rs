//! Radios without a style.

use std::rc::Rc;

use gpui::Role;
use gpui_base::A11yDisabledExt;
use ndekoui_core::checkable::CheckableState;

use crate::control;
use crate::control::{
    Act, Arrows, Held, Pressable, Roving, is_enter_press, is_in_label, mark_checkable,
    name_from_label, use_focus_handle, use_held, use_roving,
};
use crate::labels::use_labelled;
use crate::prelude::*;

/// Provided by the group to its radios.
#[derive(Clone, Copy)]
pub struct RadioGroupScope {
    pub picked: Held<Option<SharedString>>,
    pub roving: Roving,
    pub disabled: bool,
    pub read_only: bool,
    pub required: bool,
}

impl RadioGroupScope {
    pub fn pick(self, value: &SharedString) {
        let is_same = self.picked.peek().as_ref() == Some(value);
        if !is_same {
            self.picked.change(Some(value.clone()));
        }
    }
}

control! {
    RadioGroup as "radio-group" {
        props {
            disabled: bool = false,
            read_only: bool = false,
            required: bool = false,
        }
        texts { value, default_value, name }
        events { on_value_change(String), on_mouse_leave(()) }
    }
}

impl RenderOnce for RadioGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let on_value_change = self.on_value_change;
        let on_change = Callback::new(move |next: Option<SharedString>| {
            let next = next.unwrap_or_default();
            if let Some(on_value_change) = &on_value_change {
                on_value_change.call(next.to_string());
            }
        });
        let default_value = self.default_value;
        let given = self.value.map(Some);
        let scope = RadioGroupScope {
            picked: use_held(window, cx, given, || default_value, Some(on_change)),
            roving: use_roving(window, cx, Arrows::Both, true),
            disabled: self.disabled,
            read_only: self.read_only,
            required: self.required,
        };
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::RadioGroup);
        let group = attributes
            .draw(self.look)
            .data("disabled", self.disabled)
            .data("readonly", self.read_only)
            .data("required", self.required)
            .when_some(self.on_mouse_leave, |group, on_mouse_leave| {
                group.on_hover(move |is_over, window, cx| {
                    let has_left = !*is_over;
                    if has_left {
                        control::handle(window, cx, || on_mouse_leave.call(()));
                    }
                })
            })
            .children(self.children);
        provide(scope, group)
    }
}

control! {
    Radio as "radio" {
        props {
            disabled: bool = false,
            read_only: bool = false,
            required: bool = false,
        }
        texts { value }
    }
}

impl RenderOnce for Radio {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let group = use_context::<RadioGroupScope>(window, cx);
        let value = self.value.unwrap_or_default();
        let picked = group.picked.get();
        let state = CheckableState {
            checked: picked.as_ref() == Some(&value),
            indeterminate: false,
            disabled: group.disabled || self.disabled,
            read_only: group.read_only || self.read_only,
            required: group.required || self.required,
        };
        let is_locked = state.ignores_clicks();
        let own_value = value.clone();
        let pick: Act = Rc::new(move |_, _| {
            if !is_locked {
                group.pick(&own_value);
            }
        });
        let mut attributes = self.attributes;
        if let Some(id) = attributes.name() {
            let pick = pick.clone();
            use_labelled(window, cx, id, move |window, cx| pick(window, cx));
        }
        let is_in_label = is_in_label(window, cx);
        let label = name_from_label(window, cx, pick.clone());
        attributes.set_default_label(label);
        attributes.set_default_role(Role::RadioButton);
        let held_focus = use_focus_handle(window, cx);
        let is_stop =
            group
                .roving
                .join(window, &value, &held_focus, state.disabled, picked.as_ref());
        let focus = attributes.focus_of(window, cx, &held_focus, is_stop);
        let pressable = Pressable {
            focus,
            is_disabled: state.disabled,
            is_focusable_when_disabled: false,
        };
        let element = attributes.draw(self.look);
        let element = mark_checkable(element, state);
        pressable
            .press(element, window, move |event, window, cx| {
                if is_in_label {
                    cx.stop_propagation();
                }
                if !is_enter_press(event) {
                    pick(window, cx);
                }
            })
            .on_key_down(move |event, window, cx| {
                let next = group.roving.press(event, &value, window, cx);
                let picked = next.filter(|_| !group.read_only);
                if let Some(next) = picked {
                    group.pick(&next.value);
                }
            })
            .children(self.children)
            .a11y_disabled(state.disabled)
    }
}
