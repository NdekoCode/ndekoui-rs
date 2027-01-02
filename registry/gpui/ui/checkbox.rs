use std::rc::Rc;

use gpui::{Pixels, Role};
use gpui_base::A11yDisabledExt;
use ndekoui_gpui::checkable::CheckableState;
use ndekoui_gpui::control;
use ndekoui_gpui::control::{
    Act, Form, Pressable, entering, is_enter_press, is_in_label, mark_checkable, name_from_label,
    use_focus_handle, use_held,
};
use ndekoui_gpui::icons::{CheckIcon, MinusIcon};
use ndekoui_gpui::motion::use_transition_status;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::table::tell_cell_of_checkbox;

use crate::components::ui::label::use_labelled;

const GLYPH_STROKE: f32 = 2.5;

const LEAVE_MS: f64 = 100.0;

const RADIUS: Pixels = px(4.0);

fn edge_of_checked(fill: Hsla) -> Hsla {
    if theme().is_dark {
        return mix(white(), fill, 0.15);
    }
    mix(black(), fill, 0.15)
}

fn filled(look: Look) -> Look {
    let theme = theme();
    look.text_color(theme.primary_foreground)
        .using(move |look, vars| {
            let fill = vars.color_or("primary", theme.primary);
            look.bg(fill).ring_color(edge_of_checked(fill))
        })
}

fn checkbox() -> Look {
    let theme = theme();
    let ink = theme.foreground;
    let destructive = theme.destructive;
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
        .rounded(RADIUS)
        .bg(theme.card)
        .shadow_css(&[shade])
        .ring(theme.hairline, ink.opacity(0.2))
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
        .focus_visible(move |look| look.ring(px(3.0), halo))
        .when_data("invalid", move |look| {
            look.ring_color(destructive.opacity(0.5))
        })
        .disabled(|look| look.cursor_not_allowed().opacity(0.5))
        .when_data("checked", filled)
        .when_data("indeterminate", filled)
        .dark(move |look| {
            look.bg(ink.opacity(0.04))
                .ring_color(ink.opacity(0.25))
                .focus_visible(move |look| look.ring_color(halo))
                .when_data("checked", filled)
                .when_data("indeterminate", filled)
        })
}

fn faded(look: Look) -> Look {
    look.scale(0.6).opacity(0.0)
}

fn mark() -> Look {
    Look::new()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .transition(Moves::MOVE | Moves::OPACITY, 150, Curve::OutStrong)
        .ending(|look| faded(look).transition_duration(100))
}

fn glyph() -> Look {
    Look::new()
        .size_3()
        .transition(Moves::MOVE | Moves::OPACITY, 150, Curve::OutStrong)
}

fn check_glyph() -> Look {
    glyph().in_data("indeterminate", faded)
}

fn minus_glyph() -> Look {
    faded(glyph().absolute()).in_data("indeterminate", |look| look.scale(1.0).opacity(1.0))
}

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

fn draw_mark(window: &mut Window, cx: &mut App, state: CheckableState) -> Option<Boxed> {
    let presence = use_transition_status(window, cx, state.shows_indicator(), LEAVE_MS);
    if !presence.is_mounted() {
        return None;
    }
    let look = entering(presence, mark(), faded);
    let check = CheckIcon::new()
        .stroke_width(GLYPH_STROKE)
        .look(check_glyph());
    let minus = MinusIcon::new()
        .stroke_width(GLYPH_STROKE)
        .look(minus_glyph());
    let drawn = div()
        .id("checkbox-indicator")
        .look(look)
        .data("ending-style", presence.ending_style())
        .child(check)
        .child(minus);
    Some(drawn)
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
        let element = attributes.draw(cn([checkbox(), self.look]));
        let element = mark_checkable(element, state);
        let mark = draw_mark(window, cx, state);
        pressable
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
            .children(mark)
            .a11y_disabled(self.disabled)
    }
}
