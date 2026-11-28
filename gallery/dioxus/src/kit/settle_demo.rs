//! The settle's demo, as `app/kit/_demos/ai-live.tsx` draws it in ndekoui.

use dioxus::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::settle::{Settle, SettleItem};

/// Three lines that settle in, and a button that plays them again.
#[component]
pub fn SettleDemo() -> Element {
    let mut round = use_signal(|| 0_u32);

    rsx! {
        div { class: "flex flex-col items-start gap-3 text-[13px]",
            // A new key per round mounts the lines again, as React's `key`.
            for current in std::iter::once(round()) {
                Settle {
                    key: "{current}",
                    is_shown: true,
                    class: "flex flex-col gap-1.5",
                    SettleItem { class: "font-medium", "Quarterly vendor review" }
                    SettleItem { class: "text-muted-foreground", "Six lines above the list price" }
                    SettleItem { class: "text-muted-foreground", "A credit request waits for you" }
                }
            }
            Button {
                r#type: "button",
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                onclick: move |_| round += 1,
                "Play again"
            }
        }
    }
}

/// The demo, for its tile on the kit page.
pub fn render() -> Element {
    rsx! {
        SettleDemo {}
    }
}
