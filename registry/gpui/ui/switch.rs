use std::rc::Rc;

use gpui::Role;
use gpui_base::A11yDisabledExt;
use ndekoui_gpui::checkable::CheckableState;
use ndekoui_gpui::control;
use ndekoui_gpui::control::{
    Act, Pressable, is_in_label, mark_checkable, name_from_label, use_focus_handle, use_held,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::label::use_labelled;

const GROUP: &str = "switch";

fn filled(look: Look) -> Look {
    look.using(|look, vars| look.bg(vars.color_or("primary", theme().primary)))
}

fn switch() -> Look {
    let theme = theme();
    let ink = theme.foreground;
    Look::new()
        .group(GROUP)
        .peer("peer")
        .flex()
        .h_5()
        .w_8()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .rounded_full()
        .bg(ink.opacity(0.15))
        .p_0p5()
        .transition(Moves::COLORS, 200, Curve::Default)
        .focus_visible(move |look| look.ring(px(3.0), theme.ring.opacity(0.25)))
        .when_data("checked", filled)
        .disabled(|look| look.cursor_not_allowed().opacity(0.5))
        .dark(move |look| look.bg(ink.opacity(0.2)).when_data("checked", filled))
}

fn thumb() -> Look {
    let shade = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.2)).blur_radius(px(2.0));
    let line = BoxShadow::new(px(0.0), px(0.0), black().opacity(0.04));
    let line = line.spread_radius(theme().hairline);
    Look::new()
        .h_4()
        .w_4()
        .flex_shrink_0()
        .rounded_full()
        .bg(white())
        .shadow_css(&[shade, line])
        .transition(Moves::MOVE | Moves::SIZE, 200, Curve::OutStrong)
        .when_data("checked", |look| look.translate_x(px(12.0)))
        .group_active(GROUP, |look| {
            look.w_5()
                .when_data("checked", |look| look.translate_x(px(8.0)))
        })
}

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
        let element = attributes.draw(cn([switch(), self.look]));
        let element = mark_checkable(element, state);
        let thumb = div()
            .id("switch-thumb")
            .look(thumb())
            .data("slot=switch-thumb", true)
            .data("checked", state.checked);
        pressable
            .press(element, window, move |_, window, cx| {
                if is_in_label {
                    cx.stop_propagation();
                }
                toggle(window, cx);
            })
            .child(thumb)
            .a11y_disabled(self.disabled)
    }
}
