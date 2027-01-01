use std::rc::Rc;

use gpui::Role;
use gpui_base::A11yDisabledExt;
use ndekoui_gpui::checkable::CheckableState;
use ndekoui_gpui::control;
use ndekoui_gpui::control::{
    Act, Arrows, Held, Pressable, Roving, entering, is_enter_press, is_in_label, mark_checkable,
    name_from_label, use_focus_handle, use_held, use_roving,
};
use ndekoui_gpui::motion::use_transition_status;
use ndekoui_gpui::prelude::*;

use crate::components::ui::label::use_labelled;

const LEAVE_MS: f64 = 100.0;

fn radio_group() -> Look {
    Look::new().grid().gap_3()
}

fn edge_of_checked() -> Hsla {
    let theme = theme();
    if theme.is_dark {
        return mix(white(), theme.primary, 0.15);
    }
    mix(black(), theme.primary, 0.15)
}

fn filled(look: Look) -> Look {
    look.bg(theme().primary).ring_color(edge_of_checked())
}

fn item() -> Look {
    let theme = theme();
    let ink = theme.foreground;
    let shade = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05)).blur_radius(px(2.0));
    let halo = theme.ring.opacity(0.25);
    Look::new()
        .peer("peer")
        .flex()
        .size_4()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(theme.card)
        .shadow_css(&[shade])
        .ring(theme.hairline, ink.opacity(0.2))
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
        .focus_visible(move |look| look.ring(px(3.0), halo))
        .disabled(|look| look.cursor_not_allowed().opacity(0.5))
        .when_data("checked", filled)
        .dark(move |look| {
            look.bg(ink.opacity(0.04))
                .ring_color(ink.opacity(0.25))
                .focus_visible(move |look| look.ring_color(halo))
                .when_data("checked", filled)
        })
}

fn faded(look: Look) -> Look {
    look.scale(0.6).opacity(0.0)
}

fn indicator() -> Look {
    Look::new()
        .size_1p5()
        .rounded_full()
        .bg(white())
        .transition(Moves::MOVE | Moves::OPACITY, 150, Curve::OutStrong)
        .ending(|look| faded(look).transition_duration(100))
}

#[derive(Clone, Copy)]
struct RadioGroupScope {
    picked: Held<Option<SharedString>>,
    roving: Roving,
    disabled: bool,
    read_only: bool,
    required: bool,
}

impl RadioGroupScope {
    fn pick(self, value: &SharedString) {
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
            .draw(cn([radio_group(), self.look]))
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
    RadioGroupItem as "radio-group-item" {
        props {
            disabled: bool = false,
            read_only: bool = false,
            required: bool = false,
        }
        texts { value }
    }
}

fn draw_dot(window: &mut Window, cx: &mut App, is_checked: bool) -> Option<Boxed> {
    let presence = use_transition_status(window, cx, is_checked, LEAVE_MS);
    if !presence.is_mounted() {
        return None;
    }
    let look = entering(presence, indicator(), faded);
    let dot = div()
        .id("radio-group-indicator")
        .look(look)
        .data("ending-style", presence.ending_style());
    Some(dot)
}

impl RenderOnce for RadioGroupItem {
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
        let focus = attributes.focus_of(&held_focus, is_stop);
        let pressable = Pressable {
            focus,
            is_disabled: state.disabled,
            is_focusable_when_disabled: false,
        };
        let element = attributes.draw(cn([item(), self.look]));
        let element = mark_checkable(element, state);
        let dot = draw_dot(window, cx, state.checked);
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
            .children(dot)
            .a11y_disabled(state.disabled)
    }
}
