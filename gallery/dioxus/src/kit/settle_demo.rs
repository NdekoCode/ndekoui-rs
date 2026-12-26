use dioxus::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::settle::{Settle, SettleItem};

#[component]
pub fn SettleDemo() -> Element {
    let mut round = use_signal(|| 0_u32);

    rsx! {
        div { class: "flex flex-col items-start gap-3 text-[13px]",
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

pub fn render() -> Element {
    rsx! {
        SettleDemo {}
    }
}
