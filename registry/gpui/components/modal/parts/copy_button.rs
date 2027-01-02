use gpui::Role;
use ndekoui_gpui::clipboard::write_text;
use ndekoui_gpui::drawing::Drawing;
use ndekoui_gpui::icons::{CheckIcon, CopyIcon, LinkIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::wait_ms;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::motion::SwapKind;
use super::swap::Swap;

const COPIED_RESET_MS: u64 = 1600;

fn stop(timer: CopyValue<Option<Task>>) {
    let running = std::mem::take(&mut *timer.write());
    if let Some(task) = running {
        task.cancel();
    }
}

async fn play_copy(text: String, is_copied: Signal<bool>, timer: CopyValue<Option<Task>>) {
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
        let timer = self.timer;
        stop(timer);
        let task = spawn(play_copy(text, self.is_copied, timer));
        timer.set(Some(task));
    }
}

#[track_caller]
pub fn use_copy(window: &mut Window, cx: &mut App) -> CopyAction {
    let is_copied = use_signal(window, cx, || false);
    let timer = use_hook(window, cx, || CopyValue::new(None::<Task>));
    use_drop(window, cx, {
        let timer = timer.clone();
        move || stop(timer)
    });
    CopyAction { is_copied, timer }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CopyGlyph {
    #[default]
    Copy,
    Link,
}

fn glyph_of(is_copied: bool, glyph: CopyGlyph) -> AnyElement {
    if is_copied {
        return CheckIcon::new()
            .look(Look::new().text_color(theme().success_foreground))
            .into_any_element();
    }
    if glyph == CopyGlyph::Link {
        return LinkIcon::new().into_any_element();
    }
    CopyIcon::new().into_any_element()
}

fn label_of(is_copied: bool, label: &'static str, copied_label: &'static str) -> &'static str {
    if is_copied {
        return copied_label;
    }
    label
}

pub struct CopyButton {
    key: Key,
    text: String,
    label: Option<&'static str>,
    aria_label: Option<String>,
    copied_label: &'static str,
    announcement: &'static str,
    glyph: CopyGlyph,
    variant: ButtonVariant,
    size: ButtonSize,
    disabled: bool,
    look: Option<Look>,
}

component!(CopyButton);
ndekoui_gpui::default_new!(CopyButton);

#[allow(dead_code)]
impl CopyButton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: String::new(),
            label: None,
            aria_label: None,
            copied_label: "Copied",
            announcement: "",
            glyph: Default::default(),
            variant: ButtonVariant::Outline,
            size: ButtonSize::Sm,
            disabled: false,
            look: None,
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = Some(label);
        self
    }

    pub fn aria_label(mut self, aria_label: impl Into<String>) -> Self {
        self.aria_label = Some(aria_label.into());
        self
    }

    pub fn copied_label(mut self, copied_label: &'static str) -> Self {
        self.copied_label = copied_label;
        self
    }

    pub fn announcement(mut self, announcement: &'static str) -> Self {
        self.announcement = announcement;
        self
    }

    pub fn glyph(mut self, glyph: CopyGlyph) -> Self {
        self.glyph = glyph;
        self
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for CopyButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            text,
            label,
            aria_label,
            copied_label,
            announcement,
            glyph,
            variant,
            size,
            disabled,
            look,
            ..
        } = self;

        let copying = use_copy(window, cx);
        let is_copied = copying.is_copied();
        let icon = Drawing::new({
            let is_copied = is_copied.clone();
            move || glyph_of(is_copied, glyph)
        });
        let icon_key = is_copied.to_string();
        let has_label = label.is_some();
        let resting_label = label.unwrap_or_default();
        let shown_label = label_of(is_copied, resting_label, copied_label);
        let caller_looks = look.unwrap_or_default();
        let copy = move |_| copying.copy(text.clone());
        div()
            .child(
                Button::new()
                    .look(caller_looks)
                    .variant(variant)
                    .size(size)
                    .disabled(disabled)
                    .on_click(copy)
                    .when_some(aria_label, |parent, text| parent.aria_label(text))
                    .child(Swap::new().swap_key(icon_key).content(move || icon.clone()))
                    .when(has_label, |parent| {
                        parent.child(
                            AnimatedSize::new()
                                .axis(SizeAxis::Width)
                                .r#as(AnimatedSizeAs::Span)
                                .child(
                                    Swap::new()
                                        .swap_key(shown_label)
                                        .kind(SwapKind::Label)
                                        .content(move || shown_label),
                                ),
                        )
                    }),
            )
            .child(
                div()
                    .look(Look::new().sr_only())
                    .role(Role::Status)
                    .when(is_copied, |parent| parent.child(announcement)),
            )
            .into_any_element()
    }
}
