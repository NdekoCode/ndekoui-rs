use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{
    ArrowLeftRightIcon, CircleCheckIcon, CircleDashedIcon, LoaderCircleIcon,
};

use crate::components::crypto_11::parts::confirm::Confirm;
use crate::components::crypto_11::parts::panel::{DetailRow, Illustrative, Outcome, Panel};
use crate::components::crypto_11::parts::wallet::{
    NETWORKS, Token, minutes_of, network_of, token_amount_of, token_of, usd_of,
};
use crate::components::amount_input::{AmountInput, number_of};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::status_orb::StatusOrbTone;
use crate::components::token_mark::{TokenMark, TokenMarkSize};

const LEG_MS: u64 = 1300;

const LEGS: [&str; 3] = [
    "Lock on the first network",
    "Checked by the bridge",
    "Release on the second",
];

const BRIDGE_SHARE: f64 = 0.0015;

const LEG: &str = "flex items-center gap-2.5 text-[13px] [&>svg]:size-4 [&>svg]:shrink-0";

fn items() -> Vec<ItemLabel> {
    NETWORKS
        .iter()
        .map(|network| ItemLabel::new(network.id, network.name))
        .collect()
}

fn token() -> &'static Token {
    token_of("OXD")
}

fn fee_of(from: &str, to: &str, amount: f64) -> f64 {
    let network_fees = network_of(from).fee_usd + network_of(to).fee_usd;
    network_fees + amount * BRIDGE_SHARE
}

fn arriving_of(from: &str, to: &str, amount: f64) -> f64 {
    let left = amount - fee_of(from, to, amount);
    left.max(0.0)
}

fn wait_of(from: &str, to: &str) -> String {
    let minutes = network_of(from).minutes + network_of(to).minutes + 1;
    minutes_of(minutes)
}

fn problem_of(from: &str, to: &str, amount: f64) -> Option<&'static str> {
    if from == to {
        return Some("Pick two different networks");
    }
    if amount <= 0.0 {
        return Some("Enter an amount");
    }
    if amount > token().balance {
        return Some("Not enough OXD");
    }
    let is_eaten = arriving_of(from, to, amount) <= 0.0;
    is_eaten.then_some("The fees are higher than the amount")
}

fn action_of(problem: Option<&'static str>, to: &str) -> String {
    if let Some(problem) = problem {
        return problem.to_string();
    }
    format!("Bridge to {}", network_of(to).name)
}

fn confirm_words_of(from: &str, to: &str, amount: f64) -> String {
    let sent = token_amount_of(amount, "OXD");
    let source = network_of(from).name;
    let target = network_of(to).name;
    format!(
        "{sent} will be locked on {source} until it is released on {target}. You cannot stop it halfway."
    )
}

fn done_words_of(to: &str, amount: f64) -> String {
    let got = token_amount_of(amount, "OXD");
    format!("{got} is ready on {}.", network_of(to).name)
}

#[component]
fn NetworkSelect(
    #[props(into)] label: String,
    value: String,
    disabled: bool,
    on_change: EventHandler<String>,
) -> Element {
    let change = move |next: Option<String>| {
        let Some(next) = next else {
            return;
        };
        on_change.call(next);
    };
    rsx! {
        div { class: "flex min-w-0 flex-1 flex-col gap-1.5",
            span { class: "text-muted-foreground text-xs", "{label}" }
            Select {
                items: items(),
                value: Some(value.clone()),
                disabled,
                on_value_change: change,
                SelectTrigger {
                    aria_label: label.clone(),
                    class: "w-full max-sm:gap-1.5 max-sm:px-2 max-sm:text-[13px]",
                    TokenMark { seed: value.clone(), size: TokenMarkSize::Xs }
                    SelectValue {}
                }
                SelectContent {
                    for network in NETWORKS.iter() {
                        SelectItem { key: "{network.id}", value: network.id, label: network.name,
                            TokenMark { seed: network.id, size: TokenMarkSize::Xs }
                            "{network.name}"
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn LegRow(name: &'static str, index: usize, leg: usize) -> Element {
    let is_done = index < leg;
    let is_current = index == leg;
    rsx! {
        li { class: LEG,
            if is_done {
                CircleCheckIcon { class: "text-success-foreground" }
            } else if is_current {
                LoaderCircleIcon { class: "text-primary-ink animate-spin" }
            } else {
                CircleDashedIcon { class: "text-muted-foreground" }
            }
            span { class: if is_current { "font-medium" }, "{name}" }
        }
    }
}

#[component]
pub fn Crypto11() -> Element {
    let mut from = use_signal(|| "tarnway".to_string());
    let mut to = use_signal(|| "veldra".to_string());
    let mut amount = use_signal(|| "250".to_string());
    let mut leg = use_signal(|| None::<usize>);
    let mut is_asking = use_signal(|| false);
    let count = number_of(&amount());
    let problem = problem_of(&from(), &to(), count);
    let arriving = arriving_of(&from(), &to(), count);
    let is_moving = leg().is_some();
    let is_done = leg() == Some(LEGS.len());

    use_cleanup_effect(move || {
        let Some(current) = leg() else {
            return;
        };
        if current >= LEGS.len() {
            return;
        }
        let timer = start_timeout(move || leg.set(Some(current + 1)), LEG_MS);
        on_cleanup(move || timer.clear());
    });

    let flip = move |_| {
        let source = from();
        from.set(to());
        to.set(source);
    };

    rsx! {
        Panel { title: "Bridge OXD", hint: "Move the same token to another network.",
            if is_done {
                Outcome {
                    tone: StatusOrbTone::Success,
                    title: "The bridge is complete",
                    text: done_words_of(&to(), arriving),
                    Button { variant: ButtonVariant::Outline, onclick: move |_| leg.set(None), "Bridge again" }
                }
            } else {
                div { class: "flex items-end gap-2",
                    NetworkSelect {
                        label: "From",
                        value: from(),
                        disabled: is_moving,
                        on_change: move |next: String| from.set(next),
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Icon,
                        aria_label: "Reverse the direction",
                        disabled: is_moving,
                        onclick: flip,
                        ArrowLeftRightIcon { class: "size-4" }
                    }
                    NetworkSelect {
                        label: "To",
                        value: to(),
                        disabled: is_moving,
                        on_change: move |next: String| to.set(next),
                    }
                }
                if let Some(leg) = leg() {
                    ol { "aria-live": "polite", class: "bg-foreground/[0.03] flex flex-col gap-3 rounded-lg p-3",
                        for (index, name) in LEGS.into_iter().enumerate() {
                            LegRow { key: "{name}", name, index, leg }
                        }
                    }
                } else {
                    AmountInput {
                        class: "py-3",
                        label: "Amount to bridge",
                        value: amount(),
                        on_value_change: move |next: String| amount.set(next),
                        symbol: "OXD",
                        price: token().price,
                        balance: token().balance,
                        decimals: 2,
                    }
                }
                div { class: "flex flex-col gap-2",
                    DetailRow { label: "Fees", {usd_of(fee_of(&from(), &to(), count))} }
                    DetailRow { label: "Expected time", {wait_of(&from(), &to())} }
                    DetailRow { label: "Arrives", {token_amount_of(arriving, "OXD")} }
                }
                Button {
                    size: ButtonSize::Lg,
                    class: "w-full",
                    disabled: problem.is_some() || is_moving,
                    onclick: move |_| is_asking.set(true),
                    if is_moving {
                        "Bridge in progress"
                    } else {
                        {action_of(problem, &to())}
                    }
                }
                Illustrative { text: "Illustrative fees and times" }
            }
            Confirm {
                is_open: is_asking(),
                title: "Start the bridge?",
                text: confirm_words_of(&from(), &to(), count),
                action: "Lock and bridge",
                on_close: move |_| is_asking.set(false),
                on_confirm: move |_| leg.set(Some(0)),
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
