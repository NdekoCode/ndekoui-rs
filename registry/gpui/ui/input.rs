use gpui::prelude::*;
use gpui::{App, Entity, Focusable, IntoElement, Pixels, RenderOnce, Window, black, px};
use gpui_base::input::{Input as InputPrimitive, InputState};

use ndekoui_gpui::theme::{Theme, drop, ring};

const HAIRLINE: Pixels = px(1.0);
const FOCUS_REACH: Pixels = px(3.0);
const RADIUS: Pixels = px(8.0);
const DISABLED_OPACITY: f32 = 0.5;

#[derive(IntoElement)]
pub struct Input {
    state: Entity<InputState>,
    invalid: bool,
    disabled: bool,
}

impl Input {
    pub fn new(state: &Entity<InputState>) -> Self {
        Self {
            state: state.clone(),
            invalid: false,
            disabled: false,
        }
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for Input {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let ink = theme.foreground;
        let is_focused = self.state.focus_handle(cx).is_focused(window);
        let fill = if theme.is_dark {
            theme.background.blend(ink.opacity(0.04))
        } else {
            theme.card
        };
        let edge = if self.invalid {
            theme.destructive.opacity(0.6)
        } else if is_focused {
            ink.opacity(0.3)
        } else {
            ink.opacity(0.12)
        };
        let halo = if self.invalid {
            theme.destructive.opacity(0.2)
        } else {
            theme.ring.opacity(0.25)
        };
        let has_halo = is_focused || self.invalid;
        let mut shadows = vec![ring(edge, HAIRLINE)];
        if has_halo {
            shadows.insert(0, ring(halo, FOCUS_REACH));
        } else {
            shadows.push(drop(black().opacity(0.05), px(1.0), px(2.0)));
        }

        gpui::div()
            .flex()
            .items_center()
            .w_full()
            .h(px(32.0))
            .px(px(10.0))
            .rounded(RADIUS)
            .bg(fill)
            .shadow(shadows)
            .text_color(ink)
            .text_size(px(13.0))
            .when(self.disabled, |field| field.opacity(DISABLED_OPACITY))
            .child(InputPrimitive::new(&self.state))
    }
}
