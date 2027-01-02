use ndekoui_gpui::control;
use ndekoui_gpui::control::entering;
use ndekoui_gpui::motion::use_transition_status;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::radio_group::{Radio, RadioGroup as RadioGroupPrimitive, RadioGroupScope};

const LEAVE_MS: f64 = 100.0;

fn radio_group() -> Look {
    Look::new().grid().gap_3()
}

fn edge_of_checked(fill: Hsla) -> Hsla {
    if theme().is_dark {
        return mix(white(), fill, 0.15);
    }
    mix(black(), fill, 0.15)
}

fn filled(look: Look) -> Look {
    look.using(|look, vars| {
        let fill = vars.color_or("primary", theme().primary);
        look.bg(fill).ring_color(edge_of_checked(fill))
    })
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
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        RadioGroupPrimitive::new()
            .attributes(self.attributes)
            .look(cn([radio_group(), self.look]))
            .disabled(self.disabled)
            .read_only(self.read_only)
            .required(self.required)
            .when_some(self.value, RadioGroupPrimitive::value)
            .when_some(self.default_value, RadioGroupPrimitive::default_value)
            .when_some(self.name, RadioGroupPrimitive::name)
            .when_some(self.on_value_change, |group, on_value_change| {
                group.on_value_change(move |value| on_value_change.call(value))
            })
            .when_some(self.on_mouse_leave, |group, on_mouse_leave| {
                group.on_mouse_leave(move |()| on_mouse_leave.call(()))
            })
            .children(self.children)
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
        .data("slot=radio-group-indicator", true)
        .data("ending-style", presence.ending_style());
    Some(dot)
}

impl RenderOnce for RadioGroupItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let group = use_context::<RadioGroupScope>(window, cx);
        let value = self.value.unwrap_or_default();
        let is_checked = group.picked.get().as_ref() == Some(&value);
        let dot = draw_dot(window, cx, is_checked);
        Radio::new()
            .attributes(self.attributes)
            .look(cn([item(), self.look]))
            .disabled(self.disabled)
            .read_only(self.read_only)
            .required(self.required)
            .value(value)
            .children(dot)
    }
}
