use gpui::ClickEvent;
use ndekoui_gpui::clipboard::write_text;
use ndekoui_gpui::icons::{CheckIcon, CopyIcon};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;

const COPIED_FOR_MS: u64 = 1500;

fn label_of(is_copied: bool, label: &str) -> String {
    if is_copied {
        return "Copied".to_string();
    }
    label.to_string()
}

fn glyph_of(is_copied: bool) -> AnyElement {
    if is_copied {
        return CheckIcon::new().into_any_element();
    }
    CopyIcon::new().into_any_element()
}

pub struct CopyLabelButton {
    key: Key,
    text: String,
    label: &'static str,
    is_copied: bool,
    is_pressed: bool,
    look: Option<Look>,
}

component!(CopyLabelButton);
ndekoui_gpui::default_new!(CopyLabelButton);

#[allow(dead_code)]
impl CopyLabelButton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: String::new(),
            label: "",
            is_copied: false,
            is_pressed: false,
            look: None,
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn is_copied(mut self, is_copied: bool) -> Self {
        self.is_copied = is_copied;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for CopyLabelButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            text,
            label,
            is_copied,
            is_pressed,
            look,
            ..
        } = self;

        let own_copied = use_signal(window, cx, || false);
        let timeouts = use_timeouts(window, cx);
        let is_own = own_copied();
        let shown_copied = is_own || is_copied;
        let shown_label = label_of(shown_copied, label);
        let glyph_key = shown_copied.to_string();
        let pressed = pressed_quiet_of(is_pressed);
        let caller_looks = look.unwrap_or_default();
        let looks = cn([pressed, caller_looks]);
        let copy = move |_: ClickEvent| {
            let copied_text = text.clone();
            spawn({
                let own_copied = own_copied.clone();
                let timeouts = timeouts.clone();
                async move {
                    let is_written = write_text(copied_text).await;
                    if !is_written {
                        return;
                    }
                    own_copied.set(true);
                    timeouts.schedule(move || own_copied.set(false), COPIED_FOR_MS);
                }
            });
        };
        Button::new()
            .look(looks)
            .r#type("button")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Sm)
            .on_click(copy)
            .child(
                Swap::new()
                    .swap_key(glyph_key)
                    .content(move || glyph_of(shown_copied)),
            )
            .child(
                Swap::new()
                    .swap_key(shown_label.clone())
                    .content(move || shown_label.clone()),
            )
    }
}
