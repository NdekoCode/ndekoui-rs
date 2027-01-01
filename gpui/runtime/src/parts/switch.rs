//! A switch without a style.

use std::rc::Rc;

use gpui::Role;
use gpui_base::A11yDisabledExt;
use ndekoui_core::checkable::CheckableState;

use crate::control;
use crate::control::{
    Act, Pressable, is_in_label, mark_checkable, name_from_label, use_focus_handle, use_held,
};
use crate::labels::use_labelled;
use crate::prelude::*;

/// Provided by the switch to its thumb.
#[derive(Clone, Copy)]
pub struct SwitchScope(pub CheckableState);

control! {
    Switch as "switch" {
        props {
            default_checked: bool = false,
            disabled: bool = false,
            read_only: bool = false,
            required: bool = false,
        }
        options { checked: bool }
        texts { name, value }
        events { on_checked_change(bool) }
    }
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let default_checked = self.default_checked;
        let checked = use_held(
            window,
            cx,
            self.checked,
            || default_checked,
            self.on_checked_change,
        );
        let state = CheckableState {
            checked: checked.get(),
            indeterminate: false,
            disabled: self.disabled,
            read_only: self.read_only,
            required: self.required,
        };
        let is_locked = state.ignores_clicks();
        let toggle: Act = Rc::new(move |_, _| {
            if !is_locked {
                checked.change(!checked.peek());
            }
        });
        let mut attributes = self.attributes;
        if let Some(id) = attributes.name() {
            let toggle = toggle.clone();
            use_labelled(window, cx, id, move |window, cx| toggle(window, cx));
        }
        let is_in_label = is_in_label(window, cx);
        let label = name_from_label(window, cx, toggle.clone());
        attributes.set_default_label(label);
        attributes.set_default_role(Role::Switch);
        let held_focus = use_focus_handle(window, cx);
        let focus = attributes.focus_of(window, cx, &held_focus, !self.disabled);
        let pressable = Pressable {
            focus,
            is_disabled: self.disabled,
            is_focusable_when_disabled: false,
        };
        let element = attributes.draw(self.look);
        let element = mark_checkable(element, state);
        let track = pressable
            .press(element, window, move |_, window, cx| {
                if is_in_label {
                    cx.stop_propagation();
                }
                toggle(window, cx);
            })
            .children(self.children)
            .a11y_disabled(self.disabled);
        provide(SwitchScope(state), track)
    }
}

control! { SwitchThumb as "switch-thumb" {} }

impl RenderOnce for SwitchThumb {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let SwitchScope(state) = use_context::<SwitchScope>(window, cx);
        let thumb = self.attributes.draw(self.look);
        mark_checkable(thumb, state).children(self.children)
    }
}
