use dioxus::prelude::*;

use crate::components::ui::segments::Segments;
use crate::components::ui::switch::Switch;

use super::format::money_of;
use super::model::Wallet;
use super::parts::PageCard;
use super::send::speed_segments;

#[component]
fn SettingRow(
    title: &'static str,
    line: &'static str,
    is_on: bool,
    on_change: EventHandler<bool>,
) -> Element {
    rsx! {
        div { class: "flex items-center justify-between gap-4",
            div { class: "flex min-w-0 flex-col",
                span { class: "text-[13px] font-medium", "{title}" }
                span { class: "text-muted-foreground text-xs text-pretty", "{line}" }
            }
            Switch {
                checked: is_on,
                on_checked_change: move |next: bool| on_change.call(next),
                aria_label: title,
            }
        }
    }
}

#[component]
pub fn SettingsPage(wallet: Signal<Wallet>) -> Element {
    let mut wallet = wallet;
    let is_hidden = wallet.read().is_hidden;
    let asks_first = wallet.read().asks_first;
    let speed = wallet.read().speed;
    rsx! {
        PageCard { title: "Settings", line: "These apply to every token of this wallet.",
            SettingRow {
                title: "Hide amounts",
                line: "Covers balances on every page until you show them again.",
                is_on: is_hidden,
                on_change: move |next: bool| wallet.write().is_hidden = next,
            }
            SettingRow {
                title: "Review before sending",
                line: "Shows the address and the fee once more.",
                is_on: asks_first,
                on_change: move |next: bool| wallet.write().asks_first = next,
            }
            div { class: "flex flex-col gap-2",
                div { class: "flex flex-col",
                    span { class: "text-[13px] font-medium", "Usual speed" }
                    span { class: "text-muted-foreground text-xs tabular-nums",
                        "Fee "
                        {money_of(speed.fee())}
                        ", arrives in {speed.wait()}"
                    }
                }
                Segments {
                    label: "Usual speed",
                    value: speed.id(),
                    segments: speed_segments(),
                    on_value_change: move |id: String| wallet.write().change_speed(&id),
                    class: "w-full",
                    item_class: "flex-1",
                }
            }
        }
    }
}
