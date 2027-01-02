//! A line of text written from top to bottom, or from bottom to top.

use gpui::{IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div};

use crate::component;
use crate::component::Key;
use crate::look::{Look, Looked};

/// Takes the font, the size and the colour of the text around it.
pub struct Sideways {
    key: Key,
    text: SharedString,
    degrees: f32,
}

component!(Sideways);

/// Reads from top to bottom, as `writing-mode: vertical-rl` does.
#[track_caller]
pub fn downward(text: impl Into<SharedString>) -> Sideways {
    Sideways {
        key: Key::here(),
        text: text.into(),
        degrees: 90.0,
    }
}

/// Reads from bottom to top.
#[track_caller]
pub fn upward(text: impl Into<SharedString>) -> Sideways {
    Sideways {
        degrees: -90.0,
        ..downward(text)
    }
}

impl RenderOnce for Sideways {
    fn render(self, window: &mut Window, _: &mut gpui::App) -> impl IntoElement {
        let style = window.text_style();
        let font_size = style.font_size.to_pixels(window.rem_size());
        let run = style.to_run(self.text.len());
        let text_system = window.text_system();
        let line = text_system.shape_line(self.text.clone(), font_size, &[run], None);
        let length = line.width().ceil();
        let turned = Look::new()
            .flex_none()
            .whitespace_nowrap()
            .rotate(self.degrees);
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .w(window.line_height())
            .h(length)
            .child(div().look(turned).child(self.text))
    }
}
