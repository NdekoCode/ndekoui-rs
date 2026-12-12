use std::time::Duration;

use leptos::prelude::*;
use leptos::task::spawn_local;
use ndekoui_leptos::clipboard::write_text;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, CopyIcon, LinkIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::swap::Swap;

const COPIED_RESET_MS: u64 = 1600;

fn clear_timer(timer: StoredValue<Option<TimeoutHandle>>) {
    let running = timer.try_update_value(Option::take).flatten();
    if let Some(handle) = running {
        handle.clear();
    }
}

/// Copies a text and says so for a moment.
#[derive(Clone, Copy)]
struct CopyAction {
    is_copied: RwSignal<bool>,
    timer: StoredValue<Option<TimeoutHandle>>,
}

impl CopyAction {
    /// Puts `text` on the clipboard, then says it is copied for
    /// `COPIED_RESET_MS`.
    fn copy(&self, text: &'static str) {
        let is_copied = self.is_copied;
        let timer = self.timer;
        spawn_local(async move {
            let is_written = write_text(text).await;
            clear_timer(timer);
            is_copied.try_set(is_written);
            if !is_written {
                return;
            }
            let reset = move || {
                timer.try_set_value(None);
                is_copied.try_set(false);
            };
            let delay = Duration::from_millis(COPIED_RESET_MS);
            let started = set_timeout_with_handle(reset, delay).ok();
            timer.try_set_value(started);
        });
    }
}

fn use_copy() -> CopyAction {
    let is_copied = RwSignal::new(false);
    let timer = StoredValue::new(None::<TimeoutHandle>);
    on_cleanup(move || clear_timer(timer));
    CopyAction { is_copied, timer }
}

/// The glyph a copy button shows at rest.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CopyGlyph {
    #[default]
    Copy,
    Link,
}

fn glyph_of(is_copied: bool, glyph: CopyGlyph) -> AnyView {
    if is_copied {
        return view! { <CheckIcon class="text-success-foreground" /> }.into_any();
    }
    if glyph == CopyGlyph::Link {
        return view! { <LinkIcon /> }.into_any();
    }
    view! { <CopyIcon /> }.into_any()
}

/// An icon button that copies a text; its icon becomes a check for a
/// moment, and screen readers hear `announcement`.
#[component]
pub fn CopyIconButton(
    text: &'static str,
    #[prop(into)] label: String,
    /// Announced once the text is on the clipboard.
    announcement: &'static str,
    #[prop(optional)] glyph: CopyGlyph,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let copying = use_copy();
    let is_copied = copying.is_copied;
    let icon_key = Signal::derive(move || is_copied.get().to_string());
    let draw_icon = move || glyph_of(is_copied.get(), glyph);
    let announced = move || is_copied.get().then_some(announcement);
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&["text-muted-foreground", &caller_classes])
    });
    let copy = move |_| copying.copy(text);
    view! {
        <Button
            variant=ButtonVariant::Ghost
            size=ButtonSize::IconSm
            class=classes
            on_click=copy
            attr:aria-label=label
        >
            <Swap swap_key=icon_key>{draw_icon}</Swap>
        </Button>
        <span class="sr-only" role="status">
            {announced}
        </span>
    }
}
