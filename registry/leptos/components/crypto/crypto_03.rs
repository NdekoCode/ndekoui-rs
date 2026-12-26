use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{CoinsIcon, RefreshCwIcon, SearchIcon};
use ndekoui_leptos::{cn, use_id};

use crate::components::crypto::parts::panel::{EmptyNote, Illustrative, Panel, use_work};
use crate::components::crypto::parts::wallet::{
    TOKENS, Token, change_ink_of, network_of, percent_of, token_amount_of, usd_of, value_of,
};
use crate::components::lib::words::{count_of, noun_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::skeleton::Skeleton;
use crate::components::ui::switch::Switch;
use crate::components::ui::token_mark::TokenMark;

const LOAD_MS: u64 = 900;

const SMALL_BALANCE_USD: f64 = 5.0;

const SKELETON_ROWS: [&str; 4] = ["first", "second", "third", "fourth"];

fn matches_search(token: &Token, search: &str) -> bool {
    let wanted = search.trim().to_lowercase();
    let name = token.name.to_lowercase();
    let symbol = token.symbol.to_lowercase();
    name.contains(&wanted) || symbol.contains(&wanted)
}

fn shown_tokens(search: &str, hides_small: bool) -> Vec<&'static Token> {
    let mut shown: Vec<&'static Token> = TOKENS
        .iter()
        .filter(|token| matches_search(token, search))
        .filter(|token| !hides_small || value_of(token) >= SMALL_BALANCE_USD)
        .collect();
    shown.sort_by(|first, second| value_of(second).total_cmp(&value_of(first)));
    shown
}

fn small_count() -> usize {
    TOKENS
        .iter()
        .filter(|token| value_of(token) < SMALL_BALANCE_USD)
        .count()
}

fn small_hint() -> String {
    let count = small_count();
    let noun = noun_of(count, "token", None);
    format!("{count} {noun} under $5")
}

fn summary_of(shown: &[&'static Token]) -> String {
    let total = shown
        .iter()
        .fold(0.0, |total, token| total + value_of(token));
    let tokens = count_of(shown.len(), "token", None);
    let worth = usd_of(total);
    format!("{tokens}, {worth}")
}

fn token_row(token: &'static Token) -> impl IntoView {
    let network = network_of(token.network);
    let worth = usd_of(value_of(token));
    let amount = token_amount_of(token.balance, token.symbol);
    let change_class = cn(&[
        "w-14 text-end text-xs tabular-nums max-sm:hidden",
        change_ink_of(token.change),
    ]);
    view! {
        <li class="flex items-center gap-3 px-1 py-2 transition-opacity duration-200 starting:opacity-0">
            <TokenMark seed=token.symbol badge=network.id />
            <div class="flex min-w-0 flex-1 flex-col">
                <span class="truncate text-[13px] font-medium">{token.name}</span>
                <span class="text-muted-foreground truncate text-xs">{network.name}</span>
            </div>
            <div class="flex flex-col items-end tabular-nums">
                <span class="text-[13px] font-medium">{worth}</span>
                <span class="text-muted-foreground text-xs">{amount}</span>
            </div>
            <span class=change_class>{percent_of(token.change)}</span>
        </li>
    }
}

fn loading_row() -> impl IntoView {
    view! {
        <li class="flex items-center gap-3 px-1 py-2">
            <Skeleton class="size-8 rounded-full" />
            <div class="flex flex-1 flex-col gap-1.5">
                <Skeleton class="h-3 w-24" />
                <Skeleton class="h-2.5 w-16" />
            </div>
            <Skeleton class="h-3 w-14" />
        </li>
    }
}

#[component]
pub fn Crypto03() -> impl IntoView {
    let search = RwSignal::new(String::new());
    let hides_small = RwSignal::new(true);
    let is_loading = RwSignal::new(false);
    let switch_id = use_id();
    let label_for = switch_id.clone();
    let shown = Memo::new(move |_| shown_tokens(&search.get(), hides_small.get()));
    let summary = Signal::derive(move || summary_of(&shown.get()));

    use_work(is_loading, LOAD_MS, move || {});

    let clear = Callback::new(move |_: ev::MouseEvent| {
        search.set(String::new());
        hides_small.set(false);
    });
    let refresh = Callback::new(move |_: ev::MouseEvent| is_loading.set(true));
    let action = move || {
        view! {
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Refresh the balances"
                disabled=is_loading
                class="text-muted-foreground"
                on_click=refresh
            >
                <RefreshCwIcon class="size-4" />
            </Button>
        }
    };
    let list = move || {
        if is_loading.get() {
            let rows = SKELETON_ROWS.iter().map(|_| loading_row());
            return view! {
                <ul aria-busy="true" aria-label="Loading the balances" class="flex flex-col">
                    {rows.collect_view()}
                </ul>
            }
            .into_any();
        }
        let has_none = shown.with(Vec::is_empty);
        if has_none {
            return view! {
                <EmptyNote
                    icon=|| view! { <CoinsIcon /> }
                    title="No token matches"
                    hint="Check the spelling, or show the small balances too."
                >
                    <Button variant=ButtonVariant::Outline on_click=clear>
                        "Show every token"
                    </Button>
                </EmptyNote>
            }
            .into_any();
        }
        view! {
            <ul class="flex flex-col">
                <For each=move || shown.get() key=|token| token.symbol children=token_row />
            </ul>
        }
        .into_any()
    };

    view! {
        <Panel title="Tokens" hint=summary action=action>
            <div class="relative">
                <SearchIcon class="text-muted-foreground pointer-events-none absolute start-2.5 top-1/2 size-4 -translate-y-1/2" />
                <Input
                    attr:r#type="search"
                    attr:aria-label="Search a token"
                    attr:placeholder="Search a token"
                    class="ps-8"
                    value=search
                    on_value_change=move |value: String| search.set(value)
                />
            </div>
            <div class="flex items-center justify-between gap-3">
                <Label attr:r#for=label_for class="font-normal">
                    "Hide small balances"
                </Label>
                <div class="flex items-center gap-2">
                    <span class="text-muted-foreground text-xs">{small_hint()}</span>
                    <Switch
                        id=switch_id
                        checked=hides_small
                        on_checked_change=move |next: bool| hides_small.set(next)
                    />
                </div>
            </div>
            {list}
            <Illustrative text="Illustrative prices and 24 hour changes" />
            <LiveRegion message=summary />
        </Panel>
    }
}
