use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::CoinsIcon;

use super::activity::MoveSummary;
use super::data::{found_tokens, recent_days};
use super::panel::{EmptyNote, SURFACE};
use super::wallet::{
    Token, change_ink_of, network_of, percent_of, token_amount_of, usd_of, value_of,
};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::token_mark::TokenMark;

const LIST: &str = "flex flex-col gap-4 p-5";

const HIDDEN: &str = "••••";

fn shown_or_hidden(is_hidden: bool, text: String) -> String {
    if is_hidden {
        return HIDDEN.to_string();
    }
    text
}

#[component]
fn TokenRow(token: &'static Token, is_hidden: bool) -> Element {
    let network = network_of(token.network);
    let worth = shown_or_hidden(is_hidden, usd_of(value_of(token)));
    let amount = shown_or_hidden(is_hidden, token_amount_of(token.balance, token.symbol));
    rsx! {
        li { class: "flex items-center gap-3",
            TokenMark { seed: token.symbol, badge: network.id }
            div { class: "flex min-w-0 flex-1 flex-col",
                span { class: "truncate text-[13px] font-medium", "{token.name}" }
                span { class: "text-xs tabular-nums",
                    span { class: "text-muted-foreground", {usd_of(token.price)} }
                    span { class: cn(&["ms-1.5", change_ink_of(token.change)]), {percent_of(token.change)} }
                }
            }
            div { class: "flex flex-col items-end tabular-nums",
                span { class: "text-[13px] font-medium", "{worth}" }
                span { class: "text-muted-foreground text-xs", "{amount}" }
            }
        }
    }
}

#[component]
pub fn TokenList(is_hidden: bool) -> Element {
    let mut search = use_signal(String::new);
    let found = found_tokens(&search());
    let has_none = found.is_empty();
    rsx! {
        section { aria_label: "Tokens", class: cn(&[SURFACE, LIST]),
            div { class: "flex items-center justify-between gap-3",
                h2 { class: "text-sm font-medium", "Tokens" }
                Input {
                    r#type: "search",
                    aria_label: "Search a token",
                    placeholder: "Search a token",
                    class: "w-40",
                    value: search(),
                    on_value_change: move |next: String| search.set(next),
                }
            }
            if has_none {
                EmptyNote {
                    icon: rsx! {
                        CoinsIcon {}
                    },
                    title: "No token matches",
                    hint: "Try its name or its symbol.",
                    Button {
                        variant: ButtonVariant::Outline,
                        onclick: move |_| search.set(String::new()),
                        "Show every token"
                    }
                }
            } else {
                ul { class: "flex flex-col gap-4",
                    for token in found {
                        TokenRow { key: "{token.symbol}", token, is_hidden }
                    }
                }
            }
        }
    }
}

#[component]
pub fn RecentActivity(is_hidden: bool) -> Element {
    rsx! {
        section { aria_label: "Recent activity", class: cn(&[SURFACE, LIST]),
            h2 { class: "text-sm font-medium", "Recent activity" }
            for day in recent_days() {
                div { key: "{day.name}", class: "flex flex-col gap-3",
                    h3 { class: "text-muted-foreground text-xs", "{day.name}" }
                    ul { class: "flex flex-col gap-3",
                        for activity in day.moves {
                            li { key: "{activity.id}", class: "flex min-w-0 items-center gap-3",
                                MoveSummary { activity, is_hidden }
                            }
                        }
                    }
                }
            }
        }
    }
}
