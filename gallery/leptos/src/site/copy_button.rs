//! A button that copies a text and says so, as `app/_site/copy-button.tsx`
//! draws it: for a moment, the copy icon gives way to a check.

use std::time::Duration;

use leptos::prelude::*;
use leptos::task::spawn_local;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, CopyIcon};
use wasm_bindgen_futures::JsFuture;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const COPIED_DURATION: Duration = Duration::from_millis(1600);

/// The two icons share one place. The one that leaves shrinks and blurs as
/// the other grows in; with reduced motion they only fade.
const ICON: &str = "col-start-1 row-start-1 flex transition-[opacity,scale,filter] duration-150 ease-[cubic-bezier(0.2,0,0,1)] motion-reduce:transition-opacity";

const ICON_HIDDEN: &str = "opacity-0 motion-safe:scale-60 motion-safe:blur-[2px]";

const ICON_SHOWN: &str = "opacity-100";

fn icon_class_of(is_shown: bool) -> String {
    let mut state = ICON_HIDDEN;
    if is_shown {
        state = ICON_SHOWN;
    }
    cn(&[ICON, state])
}

fn announcement_of(has_copied: bool) -> &'static str {
    if has_copied {
        return "Copied";
    }
    ""
}

/// Writes `text` to the clipboard, and says whether the browser accepted.
async fn write_to_clipboard(text: &str) -> bool {
    let clipboard = window().navigator().clipboard();
    let promise = clipboard.write_text(text);
    let written = JsFuture::from(promise).await;
    written.is_ok()
}

fn clear_timer(reset_timer: StoredValue<Option<TimeoutHandle>>) {
    let timer = reset_timer.try_get_value().flatten();
    let Some(timer) = timer else {
        return;
    };
    timer.clear();
}

#[component]
pub fn CopyButton(
    /// The text the button copies.
    value: String,
    /// What the button is called for screen readers.
    label: &'static str,
) -> impl IntoView {
    let has_copied = RwSignal::new(false);
    let reset_timer = StoredValue::new(None::<TimeoutHandle>);
    on_cleanup(move || clear_timer(reset_timer));
    let value = StoredValue::new(value);
    let copy = move |_| {
        let text = value.get_value();
        spawn_local(async move {
            let has_written = write_to_clipboard(&text).await;
            if !has_written {
                return;
            }
            has_copied.set(true);
            clear_timer(reset_timer);
            let reset = move || has_copied.set(false);
            let timer = set_timeout_with_handle(reset, COPIED_DURATION).ok();
            reset_timer.set_value(timer);
        });
    };
    let copy_icon_class = move || {
        let is_copy_shown = !has_copied.get();
        icon_class_of(is_copy_shown)
    };
    let check_icon_class = move || icon_class_of(has_copied.get());
    let announcement = move || announcement_of(has_copied.get());
    view! {
        <Button
            variant=ButtonVariant::Ghost
            size=ButtonSize::IconSm
            attr:aria-label=label
            on_click=copy
        >
            <span class="grid">
                <span class=copy_icon_class>
                    <CopyIcon />
                </span>
                <span class=check_icon_class>
                    <CheckIcon />
                </span>
            </span>
            <span class="sr-only" aria-live="polite">
                {announcement}
            </span>
        </Button>
    }
}
