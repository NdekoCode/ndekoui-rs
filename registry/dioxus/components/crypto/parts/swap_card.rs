use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowUpDownIcon, ChevronRightIcon, SlidersIcon};
use ndekoui_dioxus::use_id;

use crate::components::crypto::parts::panel::{
    DetailRow, Illustrative, Outcome, Panel, morph_state_of, use_work,
};
use crate::components::crypto::parts::swap_quote::{
    ImpactLevel, Quote, impact_level_of, quote_of, rate_words_of, slippage_segments,
    swap_problem_of,
};
use crate::components::crypto::parts::token_field::TokenField;
use crate::components::crypto::parts::wallet::{token_amount_of, token_of, usd_of};
use crate::components::ui::amount_input::{number_of, plain_amount_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;
use crate::components::ui::morph_button::{MorphButton, MorphLabels};
use crate::components::ui::popover::{Align, Popover, PopoverContent, PopoverTrigger};
use crate::components::ui::segments::Segments;
use crate::components::ui::status_orb::StatusOrbTone;
use crate::components::ui::token_mark::{TokenMark, TokenMarkSize};

const QUOTE_MS: u64 = 450;

const SWAP_MS: u64 = 1500;

const FLIP: &str = "border-card bg-card hover:bg-muted absolute start-1/2 top-1/2 z-10 -translate-x-1/2 -translate-y-1/2 rounded-md border-4";

const ROUTE: &str = "flex flex-wrap items-center justify-end gap-1.5";

#[derive(Clone, Copy, Debug, PartialEq)]
struct Pair {
    from: &'static str,
    to: &'static str,
}

fn pair_from(pair: Pair, picked: &'static str) -> Pair {
    let is_same = picked == pair.to;
    if is_same {
        return Pair {
            from: picked,
            to: pair.from,
        };
    }
    Pair {
        from: picked,
        to: pair.to,
    }
}

fn pair_to(pair: Pair, picked: &'static str) -> Pair {
    let is_same = picked == pair.from;
    if is_same {
        return Pair {
            from: pair.to,
            to: picked,
        };
    }
    Pair {
        from: pair.from,
        to: picked,
    }
}

fn quote_for(pair: Pair, amount: &str, slippage: &str) -> Quote {
    let from = token_of(pair.from);
    let to = token_of(pair.to);
    quote_of(from, to, number_of(amount), number_of(slippage))
}

fn problem_for(pair: Pair, amount: &str) -> Option<String> {
    let from = token_of(pair.from);
    let to = token_of(pair.to);
    swap_problem_of(from, to, number_of(amount))
}

fn received_text_of(quote: &Quote) -> String {
    if quote.received <= 0.0 {
        return String::new();
    }
    plain_amount_of(quote.received, 6)
}

fn idle_label_of(problem: Option<String>, pair: Pair) -> String {
    let ready = format!("Swap {} for {}", pair.from, pair.to);
    problem.unwrap_or(ready)
}

fn impact_words_of(impact: f64) -> String {
    let is_tiny = impact < 0.01;
    if is_tiny {
        return "Under 0.01%".to_string();
    }
    format!("{impact:.2}%")
}

fn done_words_of(pair: Pair, amount: &str, received: f64) -> String {
    let paid = token_amount_of(number_of(amount), pair.from);
    let got = token_amount_of(received, pair.to);
    format!("{paid} became {got}.")
}

#[component]
fn SlippageMenu(slippage: String, on_change: EventHandler<String>) -> Element {
    rsx! {
        Popover {
            PopoverTrigger {
                class: button_variants(ButtonVariant::Ghost, ButtonSize::Sm),
                aria_label: "Slippage, {slippage}%",
                SlidersIcon { class: "size-3.5" }
                span { class: "tabular-nums", "{slippage}%" }
            }
            PopoverContent { align: Align::End, class: "w-64 p-3",
                div { class: "flex flex-col gap-2",
                    p { class: "text-[13px] font-medium", "Slippage limit" }
                    p { class: "text-muted-foreground text-xs text-pretty",
                        "If the price moves against you by more than this, the swap is cancelled."
                    }
                    Segments {
                        value: slippage,
                        segments: slippage_segments(),
                        label: "Slippage limit",
                        on_value_change: on_change,
                    }
                }
            }
        }
    }
}

#[component]
pub fn SwapCard() -> Element {
    let mut pair = use_signal(|| Pair {
        from: "TRN",
        to: "VELD",
    });
    let mut amount = use_signal(|| "2.5".to_string());
    let mut slippage = use_signal(|| "0.5".to_string());
    let mut is_quoting = use_signal(|| false);
    let mut is_swapping = use_signal(|| false);
    let mut accepts_impact = use_signal(|| false);
    let mut done = use_signal(|| None::<String>);
    let check_id = use_id();

    let current = pair();
    let quote = quote_for(current, &amount(), &slippage());
    let problem = problem_for(current, &amount());
    let has_quote = problem.is_none();
    let level = impact_level_of(quote.impact);
    let is_severe = has_quote && level == ImpactLevel::Severe;
    let is_unconfirmed = is_severe && !accepts_impact();
    let is_blocked = !has_quote || is_unconfirmed || is_quoting();
    let idle_label = idle_label_of(problem, current);
    let labels = MorphLabels::new(idle_label, "Swapping", "Swapped");
    let from = token_of(current.from);
    let to = token_of(current.to);

    use_work(is_quoting, QUOTE_MS, move || {});
    use_work(is_swapping, SWAP_MS, move || {
        let quote = quote_for(pair(), &amount(), &slippage());
        let words = done_words_of(pair(), &amount(), quote.received);
        done.set(Some(words));
    });

    let mut change_pair = move |next: Pair| {
        pair.set(next);
        accepts_impact.set(false);
        is_quoting.set(true);
    };
    let flip = move |_| {
        let current = pair();
        change_pair(Pair {
            from: current.to,
            to: current.from,
        });
    };
    let restart = move |_| {
        done.set(None);
        amount.set(String::new());
        accepts_impact.set(false);
    };

    if let Some(words) = done() {
        return rsx! {
            Panel { title: "Swap",
                Outcome { tone: StatusOrbTone::Success, title: "Swap complete", text: words,
                    Button { variant: ButtonVariant::Outline, onclick: restart, "Make another swap" }
                }
            }
        };
    }

    rsx! {
        Panel {
            title: "Swap",
            hint: "Trade one token for another from your own wallet.",
            action: rsx! {
                SlippageMenu {
                    slippage: slippage(),
                    on_change: move |next: String| slippage.set(next),
                }
            },
            fieldset { disabled: is_swapping(), class: "flex min-w-0 flex-col gap-4",
                div { class: "relative flex flex-col gap-1.5",
                    TokenField {
                        label: "You pay",
                        symbol: current.from,
                        amount: amount(),
                        on_token_change: move |picked: &'static str| change_pair(pair_from(pair(), picked)),
                        on_amount_change: move |next: String| {
                            amount.set(next);
                            accepts_impact.set(false);
                            is_quoting.set(true);
                        },
                    }
                    Button {
                        variant: ButtonVariant::Secondary,
                        size: ButtonSize::Icon,
                        aria_label: "Swap the two tokens around",
                        class: FLIP,
                        onclick: flip,
                        ArrowUpDownIcon { class: "size-4" }
                    }
                    TokenField {
                        label: "You receive, estimated",
                        symbol: current.to,
                        amount: received_text_of(&quote),
                        on_token_change: move |picked: &'static str| change_pair(pair_to(pair(), picked)),
                    }
                }
                Fold { open: has_quote,
                    div { "aria-busy": "{is_quoting()}", class: "aria-busy:opacity-50 flex flex-col gap-2 transition-opacity duration-150",
                        DetailRow { label: "Rate", {rate_words_of(from, to, quote.rate)} }
                        DetailRow { label: "Route",
                            span { class: ROUTE,
                                for (index, symbol) in quote.route.iter().enumerate() {
                                    if index > 0 {
                                        ChevronRightIcon { class: "text-muted-foreground size-3" }
                                    }
                                    TokenMark { seed: *symbol, size: TokenMarkSize::Xs }
                                    "{symbol}"
                                }
                            }
                        }
                        DetailRow { label: "Price impact",
                            span { class: level.ink(), {impact_words_of(quote.impact)} }
                        }
                        DetailRow { label: "Swap fee, 0.3%", {usd_of(quote.fee_usd)} }
                        DetailRow { label: "Least you receive", {token_amount_of(quote.least, to.symbol)} }
                    }
                }
                Fold { open: is_severe,
                    div { class: "bg-destructive/10 flex items-start gap-2.5 rounded-lg p-3",
                        Checkbox {
                            id: "{check_id}",
                            checked: accepts_impact(),
                            on_checked_change: move |next: bool| accepts_impact.set(next),
                            class: "mt-0.5",
                        }
                        Label { r#for: "{check_id}", class: "text-destructive-ink leading-snug font-normal",
                            "This order is large for the pool. I accept to lose about {quote.impact:.1}% of its value."
                        }
                    }
                }
                MorphButton {
                    state: morph_state_of(is_swapping()),
                    labels,
                    size: ButtonSize::Lg,
                    disabled: is_blocked,
                    class: "w-full",
                    onclick: move |_| is_swapping.set(true),
                }
            }
            Illustrative { text: "Illustrative prices. A swap cannot be undone once it is confirmed." }
        }
    }
}
