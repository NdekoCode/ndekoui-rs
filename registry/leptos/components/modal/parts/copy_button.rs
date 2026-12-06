use std::time::Duration;

use leptos::prelude::*;
use leptos::task::spawn_local;
use ndekoui_leptos::clipboard::write_text;
use ndekoui_leptos::icons::{CheckIcon, CopyIcon, LinkIcon};

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::motion::SwapKind;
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
pub struct CopyAction {
    is_copied: RwSignal<bool>,
    timer: StoredValue<Option<TimeoutHandle>>,
}

impl CopyAction {
    pub fn is_copied(&self) -> Signal<bool> {
        self.is_copied.into()
    }

    /// Puts `text` on the clipboard, then says it is copied for
    /// `COPIED_RESET_MS`.
    pub fn copy(&self, text: String) {
        let is_copied = self.is_copied;
        let timer = self.timer;
        spawn_local(async move {
            let is_written = write_text(&text).await;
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

pub fn use_copy() -> CopyAction {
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
    /// The text to copy; it may change, as a link that is reset.
    #[prop(into)]
    text: Signal<String>,
    /// Visible label. Leave it out for an icon button, and give
    /// `aria_label` instead.
    #[prop(optional)]
    label: Option<&'static str>,
    #[prop(into, optional)] aria_label: MaybeProp<String>,
    #[prop(default = "Copied")] copied_label: &'static str,
    /// Announced once the text is on the clipboard.
    announcement: &'static str,
    #[prop(optional)] glyph: CopyGlyph,
    #[prop(default = ButtonVariant::Outline)] variant: ButtonVariant,
    #[prop(default = ButtonSize::Sm)] size: ButtonSize,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let copying = use_copy();
    let is_copied = copying.is_copied();
    let icon_key = Signal::derive(move || is_copied.get().to_string());
    let draw_icon = move || glyph_of(is_copied.get(), glyph);
    let has_label = label.is_some();
    let resting_label = label.unwrap_or_default();
    let shown_label =
        Signal::derive(move || label_of(is_copied.get(), resting_label, copied_label));
    let label_key = Signal::derive(move || shown_label.get().to_string());
    let announced = move || is_copied.get().then_some(announcement);
    let copy = move |_| copying.copy(text.get_untracked());
    view! {
        <Button
            variant=variant
            size=size
            disabled=disabled
            class=class
            on_click=copy
            attr:aria-label=move || aria_label.get()
        >
            <Swap swap_key=icon_key>{draw_icon}</Swap>
            <Show when=move || has_label>
                <AnimatedSize axis=SizeAxis::Width r#as=AnimatedSizeAs::Span>
                    <Swap swap_key=label_key kind=SwapKind::Label>
                        {move || shown_label.get()}
                    </Swap>
                </AnimatedSize>
            </Show>
        </Button>
        <span class="sr-only" role="status">
            {announced}
        </span>
    }
}
