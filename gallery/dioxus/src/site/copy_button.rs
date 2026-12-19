//! A button that copies a text and says so, as `app/_site/copy-button.tsx`
//! draws it: for a moment, the copy icon gives way to a check.

use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_dioxus::clipboard::write_text;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CheckIcon, CopyIcon};
use ndekoui_dioxus::time::wait_ms;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const COPIED_MS: u64 = 1600;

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

#[component]
pub fn CopyButton(
    /// The text the button copies.
    value: String,
    /// What the button is called for screen readers.
    #[props(into)]
    label: String,
) -> Element {
    let mut has_copied = use_signal(|| false);
    let mut resetting = use_hook(|| CopyValue::new(None::<Task>));
    let copy = move |_| {
        let text = value.clone();
        spawn(async move {
            let has_written = write_text(text).await;
            if !has_written {
                return;
            }
            has_copied.set(true);
            let previous = resetting.take();
            if let Some(previous) = previous {
                previous.cancel();
            }
            let reset = async move {
                wait_ms(COPIED_MS).await;
                has_copied.set(false);
            };
            let task = spawn(reset);
            resetting.set(Some(task));
        });
    };
    let copied = has_copied();
    let is_copy_shown = !copied;
    let copy_icon_class = icon_class_of(is_copy_shown);
    let check_icon_class = icon_class_of(copied);
    let announcement = announcement_of(copied);
    rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            size: ButtonSize::IconSm,
            aria_label: label,
            onclick: copy,
            span { class: "grid",
                span { class: "{copy_icon_class}", CopyIcon {} }
                span { class: "{check_icon_class}", CheckIcon {} }
            }
            span { class: "sr-only", "aria-live": "polite", "{announcement}" }
        }
    }
}
