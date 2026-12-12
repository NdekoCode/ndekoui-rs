use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_dioxus::clipboard::write_text;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CheckIcon, CopyIcon, LinkIcon};
use ndekoui_dioxus::time::wait_ms;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::swap::Swap;

const COPIED_RESET_MS: u64 = 1600;

fn stop(mut timer: CopyValue<Option<Task>>) {
    let running = timer.take();
    if let Some(task) = running {
        task.cancel();
    }
}

/// Puts `text` on the clipboard, then says it is copied for
/// `COPIED_RESET_MS`.
async fn play_copy(
    text: &'static str,
    mut is_copied: Signal<bool>,
    mut timer: CopyValue<Option<Task>>,
) {
    let is_written = write_text(text.to_string()).await;
    is_copied.set(is_written);
    if !is_written {
        timer.set(None);
        return;
    }
    wait_ms(COPIED_RESET_MS).await;
    timer.set(None);
    is_copied.set(false);
}

/// Copies a text and says so for a moment.
#[derive(Clone, Copy, PartialEq)]
struct CopyAction {
    is_copied: Signal<bool>,
    timer: CopyValue<Option<Task>>,
}

impl CopyAction {
    fn copy(&self, text: &'static str) {
        let mut timer = self.timer;
        stop(timer);
        let task = spawn(play_copy(text, self.is_copied, timer));
        timer.set(Some(task));
    }
}

fn use_copy() -> CopyAction {
    let is_copied = use_signal(|| false);
    let timer = use_hook(|| CopyValue::new(None::<Task>));
    use_drop(move || stop(timer));
    CopyAction { is_copied, timer }
}

/// The glyph a copy button shows at rest.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CopyGlyph {
    #[default]
    Copy,
    Link,
}

fn glyph_of(is_copied: bool, glyph: CopyGlyph) -> Element {
    if is_copied {
        return rsx! {
            CheckIcon { class: "text-success-foreground" }
        };
    }
    if glyph == CopyGlyph::Link {
        return rsx! {
            LinkIcon {}
        };
    }
    rsx! {
        CopyIcon {}
    }
}

/// An icon button that copies a text; its icon becomes a check for a
/// moment, and screen readers hear `announcement`.
#[component]
pub fn CopyIconButton(
    text: &'static str,
    #[props(into)] label: String,
    /// Announced once the text is on the clipboard.
    announcement: &'static str,
    #[props(default)] glyph: CopyGlyph,
    #[props(into)] class: Option<String>,
) -> Element {
    let copying = use_copy();
    let is_copied = (copying.is_copied)();
    let icon = glyph_of(is_copied, glyph);
    let icon_key = is_copied.to_string();
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&["text-muted-foreground", &caller_classes]);
    let copy = move |_| copying.copy(text);
    rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            size: ButtonSize::IconSm,
            class: classes,
            onclick: copy,
            aria_label: label,
            Swap { swap_key: icon_key, {icon} }
        }
        span { class: "sr-only", role: "status",
            if is_copied {
                "{announcement}"
            }
        }
    }
}
