use ndekoui_gpui::clipboard::write_text;
use ndekoui_gpui::icons::{CheckIcon, CopyIcon};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;

const COPIED_FOR_MS: u64 = 1600;

fn copy_button() -> Look {
    Look::new().size_6().text_color(theme().muted_foreground)
}

fn accessible_label_of(is_copied: bool, label: SharedString) -> SharedString {
    if is_copied {
        return "Copied".into();
    }
    label
}

fn glyph_of(is_copied: bool) -> AnyElement {
    let look = Look::new().size_3p5();
    if is_copied {
        return CheckIcon::new().look(look).into_any_element();
    }
    CopyIcon::new().look(look).into_any_element()
}

pub struct CopyButton {
    key: Key,
    text: SharedString,
    label: SharedString,
    look: Look,
}

component!(CopyButton);

impl CopyButton {
    #[track_caller]
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: SharedString::default(),
            label: SharedString::default(),
            look: Look::new(),
        }
    }

    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = text.into();
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    #[allow(dead_code, reason = "a project may keep the look as it is")]
    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for CopyButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_copied = use_signal(window, cx, || false);
        let timeouts = use_timeouts(window, cx);
        let copied = is_copied.get();
        let text = self.text.to_string();
        let copy = move |_| {
            let copied_text = text.clone();
            spawn(async move {
                let has_written = write_text(copied_text).await;
                if !has_written {
                    return;
                }
                is_copied.set(true);
                let reset = move || is_copied.set(false);
                timeouts.schedule(reset, COPIED_FOR_MS);
            });
        };
        let glyph = Swap::new()
            .swap_key(copied.to_string())
            .content(move || glyph_of(copied));
        Button::new()
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::IconSm)
            .aria_label(accessible_label_of(copied, self.label))
            .on_click(copy)
            .look(cn([copy_button(), self.look]))
            .child(glyph)
    }
}
