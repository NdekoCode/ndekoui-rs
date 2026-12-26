use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowUpRightIcon, EyeIcon, EyeOffIcon, QrCodeIcon};
use ndekoui_dioxus::toast::ToastOptions;
use ndekoui_dioxus::{cn, toast};

use super::chart::TrendChart;
use super::data::{change_words, history, total_value};
use super::panel::{Illustrative, SURFACE};
use super::wallet::usd_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;

const MASK: &str = "••••••";

fn hide_label_of(is_hidden: bool) -> &'static str {
    if is_hidden {
        return "Show amounts";
    }
    "Hide amounts"
}

#[component]
pub fn Balance(is_hidden: Signal<bool>, on_receive: EventHandler<()>) -> Element {
    let mut is_hidden = is_hidden;
    let hidden = is_hidden();
    rsx! {
        section { aria_label: "Balance", class: cn(&[SURFACE, "flex flex-col gap-4 p-5"]),
            div { class: "flex items-start justify-between gap-3",
                div { class: "flex min-w-0 flex-col gap-1",
                    span { class: "text-muted-foreground text-[13px]", "Total balance" }
                    Swap {
                        swap_key: hidden.to_string(),
                        class: "text-3xl font-semibold tabular-nums sm:text-4xl",
                        if hidden {
                            span { "aria-label": "Amount hidden", "{MASK}" }
                        } else {
                            {usd_of(total_value())}
                        }
                    }
                    if !hidden {
                        span { class: "text-success-foreground text-xs tabular-nums", {change_words()} }
                    }
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: hide_label_of(hidden),
                    aria_pressed: "{hidden}",
                    class: "text-muted-foreground",
                    onclick: move |_| is_hidden.toggle(),
                    if hidden {
                        EyeOffIcon {}
                    } else {
                        EyeIcon {}
                    }
                }
            }
            TrendChart {
                values: history(),
                label: "Balance over two weeks, rising",
                class: "h-28",
            }
            div { class: "grid grid-cols-2 gap-2 sm:flex",
                Button {
                    size: ButtonSize::Lg,
                    onclick: move |_| {
                        toast::message("The send screen would open here", ToastOptions::new());
                    },
                    ArrowUpRightIcon {}
                    "Send"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Lg,
                    onclick: move |_| on_receive.call(()),
                    QrCodeIcon {}
                    "Receive"
                }
            }
            Illustrative {}
        }
    }
}
