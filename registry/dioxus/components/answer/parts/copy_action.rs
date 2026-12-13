use dioxus::prelude::*;
use ndekoui_dioxus::clipboard::write_text;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CheckIcon, CopyIcon};

use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

const COPIED_FOR_MS: u64 = 1500;

fn accessible_label_of(is_copied: bool, label: &str) -> String {
    if is_copied {
        return "Copied".to_string();
    }
    label.to_string()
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

/// A copy icon button with its own tooltip, for a message's row of
/// actions: the button is the tooltip's trigger, as React's
/// `MessageAction` renders its child.
#[component]
pub fn CopyAction(
    #[props(into)] text: String,
    /// What the button copies, as an action: "Copy the answer".
    label: &'static str,
    /// What the tooltip says.
    tooltip: &'static str,
    on_copied: Option<EventHandler<()>>,
    #[props(into)] class: Option<String>,
) -> Element {
    let mut is_copied = use_signal(|| false);
    let timeouts = use_timeouts();
    let copied = is_copied();
    let accessible_label = accessible_label_of(copied, label);
    let glyph_key = copied.to_string();
    let caller_classes = class.unwrap_or_default();
    let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let classes = cn(&[&look, "text-muted-foreground", &caller_classes]);
    let copy = move |_: MouseEvent| {
        let copied_text = text.clone();
        spawn(async move {
            let is_written = write_text(copied_text).await;
            if !is_written {
                return;
            }
            is_copied.set(true);
            if let Some(on_copied) = on_copied {
                on_copied.call(());
            }
            timeouts.schedule(move || is_copied.set(false), COPIED_FOR_MS);
        });
    };
    rsx! {
        Tooltip {
            TooltipTrigger { class: classes, onclick: copy, aria_label: accessible_label,
                Swap { swap_key: glyph_key, {glyph_of(copied)} }
            }
            TooltipContent { "{tooltip}" }
        }
    }
}
