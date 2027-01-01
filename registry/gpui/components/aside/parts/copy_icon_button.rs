use gpui::Role;
use ndekoui_gpui::clipboard::write_text;
use ndekoui_gpui::drawing::Drawing;
use ndekoui_gpui::icons::{CheckIcon, CopyIcon, LinkIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::wait_ms;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::swap::Swap;

const COPIED_RESET_MS: u64 = 1600;

fn stop(timer: CopyValue<Option<Task>>) {
    let running = std::mem::take(&mut *timer.write());
    if let Some(task) = running {
        task.cancel();
    }
}

async fn play_copy(text: &'static str, is_copied: Signal<bool>, timer: CopyValue<Option<Task>>) {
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

#[derive(Clone, Copy, PartialEq)]
struct CopyAction {
    is_copied: Signal<bool>,
    timer: CopyValue<Option<Task>>,
}

impl CopyAction {
    fn copy(&self, text: &'static str) {
        let timer = self.timer;
        stop(timer);
        let task = spawn(play_copy(text, self.is_copied, timer));
        timer.set(Some(task));
    }
}

#[track_caller]
fn use_copy(window: &mut Window, cx: &mut App) -> CopyAction {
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

pub struct CopyIconButton {
    key: Key,
    text: &'static str,
    label: String,
    announcement: &'static str,
    glyph: CopyGlyph,
    look: Option<Look>,
}

component!(CopyIconButton);
ndekoui_gpui::default_new!(CopyIconButton);

#[allow(dead_code)]
impl CopyIconButton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: "",
            label: String::new(),
            announcement: "",
            glyph: Default::default(),
            look: None,
        }
    }

    pub fn text(mut self, text: &'static str) -> Self {
        self.text = text;
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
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

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for CopyIconButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            text,
            label,
            announcement,
            glyph,
            look,
            ..
        } = self;

        let copying = use_copy(window, cx);
        let is_copied = (copying.is_copied)();
        let icon = Drawing::new({
            let is_copied = is_copied.clone();
            move || glyph_of(is_copied, glyph)
        });
        let icon_key = is_copied.to_string();
        let caller_looks = look.unwrap_or_default();
        let looks = cn([
            Look::new().text_color(theme().muted_foreground),
            caller_looks,
        ]);
        let copy = move |_| copying.copy(text);
        div()
            .child(
                Button::new()
                    .look(looks)
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .on_click(copy)
                    .aria_label(label)
                    .child(Swap::new().swap_key(icon_key).content(move || icon.clone())),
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
