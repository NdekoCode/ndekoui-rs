use dioxus::prelude::*;
use ndekoui_dioxus::clipboard::write_text;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CheckIcon, CopyIcon};

use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;

const COPIED_FOR_MS: u64 = 1600;

fn accessible_label_of(is_copied: bool, label: String) -> String {
    if is_copied {
        return "Copied".to_string();
    }
    label
}

fn glyph_of(is_copied: bool) -> Element {
    if is_copied {
        return rsx! {
            CheckIcon { class: "size-3.5" }
        };
    }
    rsx! {
        CopyIcon { class: "size-3.5" }
    }
}

/// A small ghost button that copies `text`: for a moment, its copy icon
/// gives way to a check and screen readers hear "Copied".
#[component]
pub fn CopyButton(
    /// The text the button copies.
    #[props(into)]
    text: String,
    /// What the button copies, as an action: "Copy the command".
    #[props(into)]
    label: String,
    #[props(into)] class: Option<String>,
) -> Element {
    let mut is_copied = use_signal(|| false);
    let timeouts = use_timeouts();
    let copied = is_copied();
    let accessible_label = accessible_label_of(copied, label);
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
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&["text-muted-foreground size-6", &caller_classes]);
    let glyph_key = copied.to_string();
    let glyph = glyph_of(copied);

    rsx! {
        Button {
            r#type: "button",
            variant: ButtonVariant::Ghost,
            size: ButtonSize::IconSm,
            aria_label: accessible_label,
            onclick: copy,
            class: classes,
            Swap { swap_key: glyph_key, {glyph} }
        }
    }
}
