use dioxus::prelude::*;
use ndekoui_dioxus::clipboard::write_text;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CheckIcon, CopyIcon};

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

fn glyph_of(is_copied: bool) -> Element {
    if is_copied {
        return rsx! {
            CheckIcon {}
        };
    }
    rsx! {
        CopyIcon {}
    }
}

#[component]
pub fn CopyLabelButton(
    #[props(into)] text: String,
    label: &'static str,
    #[props(default)] is_copied: bool,
    #[props(default)] is_pressed: bool,
    #[props(into)] class: Option<String>,
) -> Element {
    let mut own_copied = use_signal(|| false);
    let timeouts = use_timeouts();
    let is_own = own_copied();
    let shown_copied = is_own || is_copied;
    let shown_label = label_of(shown_copied, label);
    let glyph_key = shown_copied.to_string();
    let pressed = pressed_quiet_of(is_pressed);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[pressed, &caller_classes]);
    let copy = move |_: MouseEvent| {
        let copied_text = text.clone();
        spawn(async move {
            let is_written = write_text(copied_text).await;
            if !is_written {
                return;
            }
            own_copied.set(true);
            timeouts.schedule(move || own_copied.set(false), COPIED_FOR_MS);
        });
    };
    rsx! {
        Button {
            r#type: "button",
            variant: ButtonVariant::Outline,
            size: ButtonSize::Sm,
            onclick: copy,
            class: classes,
            Swap { swap_key: glyph_key, {glyph_of(shown_copied)} }
            Swap { swap_key: shown_label.clone(), "{shown_label}" }
        }
    }
}
