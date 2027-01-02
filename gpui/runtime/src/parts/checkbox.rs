//! A checkbox without a style.

use std::rc::Rc;

use gpui::Role;
use gpui_base::A11yDisabledExt;
use ndekoui_core::checkable::CheckableState;

use crate::control;
use crate::control::{
    Act, Form, Pressable, is_enter_press, is_in_label, mark_checkable, name_from_label, nothing,
    use_focus_handle, use_held,
};
use crate::labels::use_labelled;
use crate::motion::use_transition_status;
use crate::prelude::*;
use crate::table::tell_cell_of_checkbox;

const LEAVE_MS: f64 = 100.0;

/// Provided by the checkbox to its mark.
#[derive(Clone, Copy)]
pub struct CheckboxScope(pub CheckableState);

control! {
    Checkbox as "checkbox" {
        props {
            default_checked: bool = false,
            indeterminate: bool = false,
            disabled: bool = false,
            read_only: bool = false,
            required: bool = false,
        }
        options { checked: bool }
        texts { name, value }
        events { on_checked_change(bool) }
    }
}

impl RenderOnce for Checkbox {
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
            indeterminate: self.indeterminate,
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
        tell_cell_of_checkbox(window, cx);
        let is_in_label = is_in_label(window, cx);
        let label = name_from_label(window, cx, toggle.clone());
        attributes.set_default_label(label);
        attributes.set_default_role(Role::CheckBox);
        let form = try_use_context::<Form>(window, cx);
        let held_focus = use_focus_handle(window, cx);
        let focus = attributes.focus_of(window, cx, &held_focus, !self.disabled);
        let pressable = Pressable {
            focus,
            is_disabled: self.disabled,
            is_focusable_when_disabled: false,
        };
        let element = attributes.draw(self.look);
        let element = mark_checkable(element, state);
        let checkbox = pressable
            .press(element, window, move |event, window, cx| {
                if is_in_label {
                    cx.stop_propagation();
                }
                if !is_enter_press(event) {
                    toggle(window, cx);
                    return;
                }
                if let Some(form) = &form {
                    form.submit();
                }
            })
            .children(self.children)
            .a11y_disabled(self.disabled);
        provide(CheckboxScope(state), checkbox)
    }
}

control! {
    CheckboxIndicator as "checkbox-indicator" {
        props { keep_mounted: bool = false }
    }
}

impl RenderOnce for CheckboxIndicator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let CheckboxScope(state) = use_context::<CheckboxScope>(window, cx);
        let presence = use_transition_status(window, cx, state.shows_indicator(), LEAVE_MS);
        let is_drawn = presence.is_mounted() || self.keep_mounted;
        if !is_drawn {
            return nothing();
        }
        let mark = self.attributes.draw(self.look);
        mark_checkable(mark, state)
            .data("starting-style", presence.starting_style())
            .data("ending-style", presence.ending_style())
            .children(self.children)
            .into_any_element()
    }
}
