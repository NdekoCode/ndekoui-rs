use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_dioxus::clipboard::write_text;
use ndekoui_dioxus::icons::{CheckIcon, CopyIcon, LinkIcon};
use ndekoui_dioxus::time::wait_ms;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::motion::SwapKind;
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
async fn play_copy(text: String, mut is_copied: Signal<bool>, mut timer: CopyValue<Option<Task>>) {
    let is_written = write_text(text).await;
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
pub struct CopyAction {
    is_copied: Signal<bool>,
    timer: CopyValue<Option<Task>>,
}

impl CopyAction {
    pub fn is_copied(&self) -> bool {
        (self.is_copied)()
    }

    pub fn copy(&self, text: String) {
        let mut timer = self.timer;
        stop(timer);
        let task = spawn(play_copy(text, self.is_copied, timer));
        timer.set(Some(task));
    }
}

pub fn use_copy() -> CopyAction {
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

fn label_of(is_copied: bool, label: &'static str, copied_label: &'static str) -> &'static str {
    if is_copied {
        return copied_label;
    }
    label
}

/// A copy action whose icon becomes a check and whose label becomes Copied,
/// then returns.
#[component]
pub fn CopyButton(
    #[props(into)] text: String,
    /// Visible label. Leave it out for an icon button, and give
    /// `aria_label` instead.
    label: Option<&'static str>,
    #[props(into)] aria_label: Option<String>,
    #[props(default = "Copied")] copied_label: &'static str,
    /// Announced once the text is on the clipboard.
    announcement: &'static str,
    #[props(default)] glyph: CopyGlyph,
    #[props(default = ButtonVariant::Outline)] variant: ButtonVariant,
    #[props(default = ButtonSize::Sm)] size: ButtonSize,
    #[props(default)] disabled: bool,
    #[props(into)] class: Option<String>,
) -> Element {
    let copying = use_copy();
    let is_copied = copying.is_copied();
    let icon = glyph_of(is_copied, glyph);
    let icon_key = is_copied.to_string();
    let has_label = label.is_some();
    let resting_label = label.unwrap_or_default();
    let shown_label = label_of(is_copied, resting_label, copied_label);
    let caller_classes = class.unwrap_or_default();
    let copy = move |_| copying.copy(text.clone());
    rsx! {
        Button {
            variant,
            size,
            disabled,
            class: caller_classes,
            onclick: copy,
            aria_label,
            Swap { swap_key: icon_key, {icon} }
            if has_label {
                AnimatedSize { axis: SizeAxis::Width, r#as: AnimatedSizeAs::Span,
                    Swap { swap_key: shown_label, kind: SwapKind::Label, "{shown_label}" }
                }
            }
        }
        span { class: "sr-only", role: "status",
            if is_copied {
                "{announcement}"
            }
        }
    }
}
