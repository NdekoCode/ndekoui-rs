use gpui::{ClickEvent, FocusHandle, KeyDownEvent, Role};
use gpui_base::A11yDisabledExt;
use ndekoui_gpui::control;
use ndekoui_gpui::control::{
    FocusEvents, PressEvents, Pressable, use_focus_events, use_focus_handle, use_held,
};
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::prelude::*;

fn toggle_base() -> Look {
    let theme = theme();
    let ink = theme.foreground;
    Look::new()
        .flex()
        .flex_shrink_0()
        .cursor_pointer()
        .select_none()
        .items_center()
        .justify_center()
        .gap_2()
        .whitespace_nowrap()
        .rounded(theme.radius_md)
        .text_size(px(13.0))
        .line_height(relative(1.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme.muted_foreground)
        .transition(
            Moves::COLORS | Moves::SHADOW | Moves::MOVE,
            150,
            Curve::OutStrong,
        )
        .hover(move |look| look.bg(ink.opacity(0.05)).text_color(ink))
        .active(|look| look.unless_data("aria-haspopup", |look| look.scale(0.97)))
        .when_data("pressed", move |look| {
            look.bg(ink.opacity(0.07)).text_color(ink)
        })
        .focus_visible(move |look| look.ring(px(3.0), theme.ring.opacity(0.25)))
        .disabled(|look| look.pointer_events_none().opacity(0.5))
        .svg_look(|look| look.flex_shrink_0())
        .svg_default(|look| look.size_4())
}

fn outline() -> Look {
    let theme = theme();
    let ink = theme.foreground;
    let shade = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05)).blur_radius(px(2.0));
    Look::new()
        .bg(theme.card)
        .shadow_css(&[shade])
        .ring(theme.hairline, ink.opacity(0.12))
        .when_data("pressed", move |look| look.bg(ink.opacity(0.05)))
        .dark(move |look| {
            look.bg(ink.opacity(0.04))
                .ring_color(ink.opacity(0.15))
                .when_data("pressed", move |look| look.bg(ink.opacity(0.09)))
        })
}

#[allow(dead_code, reason = "an app uses only some of the variants")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToggleVariant {
    #[default]
    Default,
    Outline,
}

impl ToggleVariant {
    pub fn look(self) -> Look {
        match self {
            Self::Default => Look::new(),
            Self::Outline => outline(),
        }
    }
}

#[allow(dead_code, reason = "an app uses only some of the sizes")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToggleSize {
    Sm,
    #[default]
    Default,
    Lg,
}

impl ToggleSize {
    pub fn look(self) -> Look {
        match self {
            Self::Sm => Look::new().h_7().min_w_7().px_2(),
            Self::Default => Look::new().h_8().min_w_8().px_2p5(),
            Self::Lg => Look::new().h_9().min_w_9().px_3(),
        }
    }
}

pub fn toggle_variants(variant: ToggleVariant, size: ToggleSize) -> Look {
    cn([toggle_base(), variant.look(), size.look()])
}

control! {
    Toggle as "toggle" {
        props {
            variant: ToggleVariant = ToggleVariant::default(),
            size: ToggleSize = ToggleSize::default(),
            default_pressed: bool = false,
            disabled: bool = false,
        }
        options { pressed: bool }
        events {
            on_pressed_change(bool),
            on_click(ClickEvent),
            on_mouse_down(ClickEvent),
            on_pointer_down(PointerEvent),
            on_key_down(KeyDownEvent),
            on_key_up(KeyDownEvent),
            on_focus(()),
            on_blur(()),
            on_mounted(FocusHandle),
        }
    }
}

impl RenderOnce for Toggle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let default_pressed = self.default_pressed;
        let pressed = use_held(
            window,
            cx,
            self.pressed,
            || default_pressed,
            self.on_pressed_change,
        );
        let is_pressed = pressed.get();
        let held_focus = use_focus_handle(window, cx);
        let focus = self
            .attributes
            .focus_of(window, cx, &held_focus, !self.disabled);
        let focus_events = FocusEvents {
            on_focus: self.on_focus,
            on_blur: self.on_blur,
            on_mounted: self.on_mounted,
        };
        use_focus_events(window, cx, &focus, focus_events);
        let events = PressEvents {
            on_mouse_down: self.on_mouse_down,
            on_pointer_down: self.on_pointer_down,
            on_key_down: self.on_key_down,
            on_key_up: self.on_key_up,
            ..PressEvents::default()
        };
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::Button);
        let look = cn([toggle_variants(self.variant, self.size), self.look]);
        let element = attributes
            .draw(look)
            .aria_toggled(is_pressed.into())
            .data("pressed", is_pressed);
        let element = events.unless(self.disabled).hear(element);
        let pressable = Pressable {
            focus,
            is_disabled: self.disabled,
            is_focusable_when_disabled: false,
        };
        let on_click = self.on_click;
        pressable
            .press(element, window, move |event, window, cx| {
                control::handle(window, cx, || {
                    if let Some(on_click) = &on_click {
                        on_click.call(event.clone());
                    }
                    pressed.change(!pressed.peek());
                });
            })
            .children(self.children)
            .a11y_disabled(self.disabled)
    }
}
