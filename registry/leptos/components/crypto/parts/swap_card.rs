use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ArrowUpDownIcon, ChevronRightIcon, SlidersIcon};
use ndekoui_leptos::use_id;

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
fn SlippageMenu(slippage: RwSignal<String>) -> impl IntoView {
    let trigger_label = move || format!("Slippage, {}%", slippage.get());
    let change = move |next: String| slippage.set(next);
    view! {
        <Popover>
            <PopoverTrigger
                class=button_variants(ButtonVariant::Ghost, ButtonSize::Sm)
                attr:aria-label=trigger_label
            >
                <SlidersIcon class="size-3.5" />
                <span class="tabular-nums">{move || slippage.get()} "%"</span>
            </PopoverTrigger>
            <PopoverContent align=Align::End class="w-64 p-3">
                <div class="flex flex-col gap-2">
                    <p class="text-[13px] font-medium">"Slippage limit"</p>
                    <p class="text-muted-foreground text-xs text-pretty">
                        "If the price moves against you by more than this, the swap is cancelled."
                    </p>
                    <Segments
                        value=slippage
                        segments=slippage_segments()
                        label="Slippage limit"
                        on_value_change=change
                    />
                </div>
            </PopoverContent>
        </Popover>
    }
}

fn route_view(route: Vec<&'static str>) -> impl IntoView {
    let stops = route.into_iter().enumerate().map(|(index, symbol)| {
        let is_after = index > 0;
        let chevron =
            is_after.then(|| view! { <ChevronRightIcon class="text-muted-foreground size-3" /> });
        view! {
            {chevron}
            <TokenMark seed=symbol size=TokenMarkSize::Xs />
            {symbol}
        }
    });
    stops.collect_view()
}

#[component]
pub fn SwapCard() -> impl IntoView {
    let pair = RwSignal::new(Pair {
        from: "TRN",
        to: "VELD",
    });
    let amount = RwSignal::new("2.5".to_string());
    let slippage = RwSignal::new("0.5".to_string());
    let is_quoting = RwSignal::new(false);
    let is_swapping = RwSignal::new(false);
    let accepts_impact = RwSignal::new(false);
    let done = RwSignal::new(None::<String>);
    let check_id = StoredValue::new(use_id());

    let quote = Memo::new(move |_| quote_for(pair.get(), &amount.get(), &slippage.get()));
    let problem = Memo::new(move |_| problem_for(pair.get(), &amount.get()));
    let has_quote = Signal::derive(move || problem.get().is_none());
    let level = move || impact_level_of(quote.get().impact);
    let is_severe = Signal::derive(move || has_quote.get() && level() == ImpactLevel::Severe);
    let is_blocked = Signal::derive(move || {
        let is_unconfirmed = is_severe.get() && !accepts_impact.get();
        !has_quote.get() || is_unconfirmed || is_quoting.get()
    });
    let labels = Signal::derive(move || {
        let idle_label = idle_label_of(problem.get(), pair.get());
        MorphLabels::new(idle_label, "Swapping", "Swapped")
    });
    let state = Signal::derive(move || morph_state_of(is_swapping.get()));

    use_work(is_quoting, QUOTE_MS, move || {});
    use_work(is_swapping, SWAP_MS, move || {
        let received = quote.get_untracked().received;
        let words = done_words_of(pair.get_untracked(), &amount.get_untracked(), received);
        done.set(Some(words));
    });

    let change_pair = move |next: Pair| {
        pair.set(next);
        accepts_impact.set(false);
        is_quoting.set(true);
    };
    let flip = Callback::new(move |_: ev::MouseEvent| {
        let current = pair.get_untracked();
        change_pair(Pair {
            from: current.to,
            to: current.from,
        });
    });
    let change_from =
        move |picked: &'static str| change_pair(pair_from(pair.get_untracked(), picked));
    let change_to = move |picked: &'static str| change_pair(pair_to(pair.get_untracked(), picked));
    let change_amount = move |next: String| {
        amount.set(next);
        accepts_impact.set(false);
        is_quoting.set(true);
    };
    let restart = Callback::new(move |_: ev::MouseEvent| {
        done.set(None);
        amount.set(String::new());
        accepts_impact.set(false);
    });
    let swap = Callback::new(move |_: ev::MouseEvent| is_swapping.set(true));

    let from_symbol = Signal::derive(move || pair.get().from);
    let to_symbol = Signal::derive(move || pair.get().to);
    let received = Signal::derive(move || received_text_of(&quote.get()));
    let rate = move || {
        let current = pair.get();
        rate_words_of(
            token_of(current.from),
            token_of(current.to),
            quote.get().rate,
        )
    };
    let least = move || token_amount_of(quote.get().least, pair.get().to);
    let impact_ink = move || level().ink();
    let loss = move || format!("{:.1}", quote.get().impact);

    let form = move || {
        view! {
            <fieldset
                disabled=move || is_swapping.get()
                class="flex min-w-0 flex-col gap-4"
            >
                <div class="relative flex flex-col gap-1.5">
                    <TokenField
                        label="You pay"
                        symbol=from_symbol
                        amount=amount
                        on_token_change=change_from
                        on_amount_change=change_amount
                    />
                    <Button
                        variant=ButtonVariant::Secondary
                        size=ButtonSize::Icon
                        attr:aria-label="Swap the two tokens around"
                        class=FLIP
                        on_click=flip
                    >
                        <ArrowUpDownIcon class="size-4" />
                    </Button>
                    <TokenField
                        label="You receive, estimated"
                        symbol=to_symbol
                        amount=received
                        on_token_change=change_to
                    />
                </div>
                <Fold open=has_quote>
                    <div
                        aria-busy=move || is_quoting.get().to_string()
                        class="aria-busy:opacity-50 flex flex-col gap-2 transition-opacity duration-150"
                    >
                        <DetailRow label="Rate">{rate}</DetailRow>
                        <DetailRow label="Route">
                            <span class=ROUTE>{move || route_view(quote.get().route)}</span>
                        </DetailRow>
                        <DetailRow label="Price impact">
                            <span class=impact_ink>
                                {move || impact_words_of(quote.get().impact)}
                            </span>
                        </DetailRow>
                        <DetailRow label="Swap fee, 0.3%">
                            {move || usd_of(quote.get().fee_usd)}
                        </DetailRow>
                        <DetailRow label="Least you receive">{least}</DetailRow>
                    </div>
                </Fold>
                <Fold open=is_severe>
                    <div class="bg-destructive/10 flex items-start gap-2.5 rounded-lg p-3">
                        <Checkbox
                            id=check_id.get_value()
                            checked=accepts_impact
                            on_checked_change=move |next: bool| accepts_impact.set(next)
                            class="mt-0.5"
                        />
                        <Label
                            attr:r#for=check_id.get_value()
                            class="text-destructive-ink leading-snug font-normal"
                        >
                            "This order is large for the pool. I accept to lose about "
                            {loss} "% of its value."
                        </Label>
                    </div>
                </Fold>
                <MorphButton
                    state=state
                    labels=labels
                    size=ButtonSize::Lg
                    disabled=is_blocked
                    class="w-full"
                    on_click=swap
                />
            </fieldset>
            <Illustrative text="Illustrative prices. A swap cannot be undone once it is confirmed." />
        }
    };
    let body = move || match done.get() {
        Some(words) => view! {
            <Outcome tone=StatusOrbTone::Success title="Swap complete" text=words>
                <Button variant=ButtonVariant::Outline on_click=restart>
                    "Make another swap"
                </Button>
            </Outcome>
        }
        .into_any(),
        None => form().into_any(),
    };
    let hint = Signal::derive(move || {
        let is_open = done.get().is_none();
        is_open.then(|| "Trade one token for another from your own wallet.".to_string())
    });

    let action = move || {
        view! {
            <Show when=move || done.get().is_none()>
                <SlippageMenu slippage=slippage />
            </Show>
        }
    };

    view! {
        <Panel title="Swap" hint=hint action=action>
            {body}
        </Panel>
    }
}
