use dioxus::prelude::*;
use ndekoui_dioxus::icons::ArrowUpDownIcon;

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

use super::choice_menu::ChoiceMenu;
use super::data::TOKENS;
use super::model::Wallet;
use super::parts::{DetailRow, PageCard, token_choices};

#[component]
pub fn SwapPage(wallet: Signal<Wallet>) -> Element {
    let mut wallet = wallet;
    let from = wallet.read().swap_from;
    let to = wallet.read().swap_to;
    let amount = wallet.read().swap_amount.clone();
    let error = wallet.read().swap_error.clone();
    let quote = wallet.read().swap_quote();
    let from_holding = wallet.read().holding_label(from);
    let to_holding = wallet.read().holding_label(to);
    let submit = move |event: FormEvent| {
        event.prevent_default();
        wallet.write().swap();
    };
    rsx! {
        PageCard { title: "Swap", line: "Trade one token for another at the shown rate.",
            form { novalidate: true, onsubmit: submit, class: "flex flex-col gap-4",
                div { class: "flex flex-col items-center gap-1",
                    div { class: "bg-foreground/[0.03] w-full rounded-lg p-3",
                        Field { invalid: error.is_some(), class: "gap-0",
                            FieldLabel { class: "mb-1.5", "You pay" }
                            div { class: "flex gap-2",
                                Input {
                                    value: amount,
                                    placeholder: "0",
                                    inputmode: "decimal",
                                    autocomplete: "off",
                                    class: "tabular-nums",
                                    on_value_change: move |text: String| wallet.write().change_swap_amount(text),
                                }
                                ChoiceMenu {
                                    label: "Token you pay with",
                                    value: TOKENS[from].symbol,
                                    choices: token_choices(),
                                    on_change: move |symbol: String| wallet.write().pick_from(&symbol),
                                    class: "w-28 shrink-0",
                                }
                            }
                            ErrorPresence { error }
                        }
                        p { class: "text-muted-foreground mt-1.5 text-xs tabular-nums", "You hold {from_holding}" }
                    }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::IconSm,
                        aria_label: "Swap the two tokens",
                        onclick: move |_| wallet.write().flip(),
                        class: "z-10 -my-3",
                        ArrowUpDownIcon {}
                    }
                    div { class: "bg-foreground/[0.03] w-full rounded-lg p-3",
                        p { class: "mb-1.5 text-[13px] font-medium", "You get" }
                        div { class: "flex items-center gap-2",
                            output { class: "min-w-0 flex-1 truncate text-lg font-semibold tabular-nums",
                                "{quote.gets_text}"
                            }
                            ChoiceMenu {
                                label: "Token you get",
                                value: TOKENS[to].symbol,
                                choices: token_choices(),
                                on_change: move |symbol: String| wallet.write().pick_to(&symbol),
                                class: "w-28 shrink-0",
                            }
                        }
                        p { class: "text-muted-foreground mt-1.5 text-xs tabular-nums", "You hold {to_holding}" }
                    }
                }
                dl { class: "flex flex-col gap-1.5",
                    DetailRow { label: "Rate", value: quote.rate }
                    DetailRow { label: "Fees, included", value: quote.fee }
                }
                Button { r#type: "submit", class: "w-full", "Swap" }
            }
        }
    }
}
