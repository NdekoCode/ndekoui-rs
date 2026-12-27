use dioxus::prelude::*;
use ndekoui_dioxus::icons::BankIcon;

use crate::components::ui::button::Button;
use crate::components::ui::sparkline::{Sparkline, SparklineTone};

use super::data::TAKINGS;
use super::model::Console;
use super::money::money_of;

#[component]
fn Side(label: &'static str, value: String, hint: &'static str) -> Element {
    rsx! {
        div { class: "min-w-0",
            p { class: "text-muted-foreground text-xs", "{label}" }
            p { class: "mt-0.5 text-[13px] font-medium tabular-nums", "{value}" }
            p { class: "text-muted-foreground hidden text-xs @4xl:block", "{hint}" }
        }
    }
}

#[component]
pub fn Balance(desk: Signal<Console>) -> Element {
    let mut desk = desk;
    let available = desk.read().available;
    let on_the_way = desk.read().on_the_way();
    let held = desk.read().held();
    rsx! {
        section { "aria-label": "Balance", class: "bg-card hairline-ring ring-border grid shrink-0 grid-cols-[1fr_auto] items-center gap-x-8 gap-y-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @3xl:grid-cols-[auto_1fr_auto]",
            div {
                p { class: "text-muted-foreground text-xs", "Available, illustrative" }
                p { class: "mt-0.5 text-2xl font-semibold tabular-nums", "{money_of(available)}" }
            }
            div { class: "order-last col-span-2 grid grid-cols-2 gap-6 @3xl:order-none @3xl:col-span-1 @3xl:grid-cols-[auto_auto_1fr] @3xl:items-center",
                Side { label: "On the way", value: money_of(on_the_way), hint: "To your bank" }
                Side { label: "Held", value: money_of(held), hint: "Until disputes close" }
                div { class: "hidden min-w-0 max-w-64 @4xl:block",
                    Sparkline {
                        values: TAKINGS.to_vec(),
                        label: "Takings of the last 14 days",
                        tone: SparklineTone::Brand,
                        is_area: true,
                        height: 40.0,
                    }
                }
            }
            Button {
                disabled: available == 0,
                onclick: move |_| desk.write().is_paying_out = true,
                BankIcon {}
                "Pay out"
            }
        }
    }
}
