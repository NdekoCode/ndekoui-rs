use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{
    ArrowLeftRightIcon, CircleCheckIcon, CircleDashedIcon, LoaderCircleIcon,
};

use crate::components::crypto::parts::confirm::Confirm;
use crate::components::crypto::parts::panel::{DetailRow, Illustrative, Outcome, Panel};
use crate::components::crypto::parts::wallet::{
    NETWORKS, Token, minutes_of, network_of, token_amount_of, token_of, usd_of,
};
use crate::components::ui::amount_input::{AmountInput, number_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::status_orb::StatusOrbTone;
use crate::components::ui::token_mark::{TokenMark, TokenMarkSize};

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
    #[prop(into)] label: String,
    value: RwSignal<String>,
    #[prop(into)] disabled: Signal<bool>,
) -> impl IntoView {
    let picked = Signal::derive(move || Some(value.get()));
    let change = move |next: Option<String>| {
        let Some(next) = next else {
            return;
        };
        value.set(next);
    };
    let options = move || {
        let items = NETWORKS.iter().map(|network| {
            view! {
                <SelectItem value=network.id label=network.name>
                    <TokenMark seed=network.id size=TokenMarkSize::Xs />
                    {network.name}
                </SelectItem>
            }
        });
        items.collect_view()
    };
    let trigger_label = label.clone();
    view! {
        <div class="flex min-w-0 flex-1 flex-col gap-1.5">
            <span class="text-muted-foreground text-xs">{label}</span>
            <Select items=items() value=picked disabled=disabled on_value_change=change>
                <SelectTrigger
                    attr:aria-label=trigger_label
                    class="w-full max-sm:gap-1.5 max-sm:px-2 max-sm:text-[13px]"
                >
                    <TokenMark seed=value size=TokenMarkSize::Xs />
                    <SelectValue />
                </SelectTrigger>
                <SelectContent>{options}</SelectContent>
            </Select>
        </div>
    }
}

fn leg_row(name: &'static str, index: usize, leg: usize) -> impl IntoView {
    let is_done = index < leg;
    let is_current = index == leg;
    let name_class = is_current.then_some("font-medium");
    let icon = match (is_done, is_current) {
        (true, _) => view! { <CircleCheckIcon class="text-success-foreground" /> }.into_any(),
        (_, true) => {
            view! { <LoaderCircleIcon class="text-primary-ink animate-spin" /> }.into_any()
        }
        _ => view! { <CircleDashedIcon class="text-muted-foreground" /> }.into_any(),
    };
    view! {
        <li class=LEG>
            {icon} <span class=name_class>{name}</span>
        </li>
    }
}

#[component]
pub fn Crypto11() -> impl IntoView {
    let from = RwSignal::new("tarnway".to_string());
    let to = RwSignal::new("veldra".to_string());
    let amount = RwSignal::new("250".to_string());
    let leg = RwSignal::new(None::<usize>);
    let is_asking = RwSignal::new(false);
    let count = move || number_of(&amount.get());
    let problem = move || problem_of(&from.get(), &to.get(), count());
    let arriving = move || arriving_of(&from.get(), &to.get(), count());
    let is_moving = Signal::derive(move || leg.get().is_some());
    let is_done = Memo::new(move |_| leg.get() == Some(LEGS.len()));
    let is_blocked = Signal::derive(move || problem().is_some() || is_moving.get());

    Effect::new(move |_| {
        let Some(current) = leg.get() else {
            return;
        };
        if current >= LEGS.len() {
            return;
        }
        let timer = start_timeout(move || leg.set(Some(current + 1)), LEG_MS);
        on_cleanup(move || timer.clear());
    });

    let flip = Callback::new(move |_: ev::MouseEvent| {
        let source = from.get_untracked();
        from.set(to.get_untracked());
        to.set(source);
    });
    let ask = Callback::new(move |_: ev::MouseEvent| is_asking.set(true));
    let restart = Callback::new(move |_: ev::MouseEvent| leg.set(None));
    let action = move || {
        if is_moving.get() {
            return "Bridge in progress".to_string();
        }
        action_of(problem(), &to.get())
    };
    let middle = move || match leg.get() {
        Some(leg) => {
            let rows = LEGS
                .into_iter()
                .enumerate()
                .map(move |(index, name)| leg_row(name, index, leg));
            view! {
                <ol
                    aria-live="polite"
                    class="bg-foreground/[0.03] flex flex-col gap-3 rounded-lg p-3"
                >
                    {rows.collect_view()}
                </ol>
            }
            .into_any()
        }
        None => view! {
            <AmountInput
                class="py-3"
                label="Amount to bridge"
                value=amount
                on_value_change=move |next: String| amount.set(next)
                symbol="OXD"
                price=token().price
                balance=token().balance
                decimals=2
            />
        }
        .into_any(),
    };
    let form = move || {
        view! {
            <div class="flex items-end gap-2">
                <NetworkSelect label="From" value=from disabled=is_moving />
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Icon
                    attr:aria-label="Reverse the direction"
                    disabled=is_moving
                    on_click=flip
                >
                    <ArrowLeftRightIcon class="size-4" />
                </Button>
                <NetworkSelect label="To" value=to disabled=is_moving />
            </div>
            {middle}
            <div class="flex flex-col gap-2">
                <DetailRow label="Fees">
                    {move || usd_of(fee_of(&from.get(), &to.get(), count()))}
                </DetailRow>
                <DetailRow label="Expected time">
                    {move || wait_of(&from.get(), &to.get())}
                </DetailRow>
                <DetailRow label="Arrives">
                    {move || token_amount_of(arriving(), "OXD")}
                </DetailRow>
            </div>
            <Button size=ButtonSize::Lg class="w-full" disabled=is_blocked on_click=ask>
                {action}
            </Button>
            <Illustrative text="Illustrative fees and times" />
        }
    };
    let body = move || {
        if !is_done.get() {
            return form().into_any();
        }
        let words = untrack(move || done_words_of(&to.get(), arriving()));
        view! {
            <Outcome tone=StatusOrbTone::Success title="The bridge is complete" text=words>
                <Button variant=ButtonVariant::Outline on_click=restart>
                    "Bridge again"
                </Button>
            </Outcome>
        }
        .into_any()
    };
    let confirm_words = Signal::derive(move || confirm_words_of(&from.get(), &to.get(), count()));

    view! {
        <Panel title="Bridge OXD" hint="Move the same token to another network.">
            {body}
            <Confirm
                is_open=is_asking
                title="Start the bridge?"
                text=confirm_words
                action="Lock and bridge"
                on_close=move |_: ()| is_asking.set(false)
                on_confirm=move |_: ()| leg.set(Some(0))
            />
        </Panel>
    }
}
