use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::CoinsIcon;

use super::activity::{Day, MoveSummary};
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

fn token_row(token: &'static Token, is_hidden: Signal<bool>) -> impl IntoView {
    let network = network_of(token.network);
    let worth = move || shown_or_hidden(is_hidden.get(), usd_of(value_of(token)));
    let amount = move || {
        let amount = token_amount_of(token.balance, token.symbol);
        shown_or_hidden(is_hidden.get(), amount)
    };
    view! {
        <li class="flex items-center gap-3">
            <TokenMark seed=token.symbol badge=network.id />
            <div class="flex min-w-0 flex-1 flex-col">
                <span class="truncate text-[13px] font-medium">{token.name}</span>
                <span class="text-xs tabular-nums">
                    <span class="text-muted-foreground">{usd_of(token.price)}</span>
                    <span class=cn(&["ms-1.5", change_ink_of(token.change)])>
                        {percent_of(token.change)}
                    </span>
                </span>
            </div>
            <div class="flex flex-col items-end tabular-nums">
                <span class="text-[13px] font-medium">{worth}</span>
                <span class="text-muted-foreground text-xs">{amount}</span>
            </div>
        </li>
    }
}

#[component]
pub fn TokenList(#[prop(into)] is_hidden: Signal<bool>) -> impl IntoView {
    let search = RwSignal::new(String::new());
    let found = Memo::new(move |_| found_tokens(&search.get()));
    let has_none = Memo::new(move |_| found.get().is_empty());
    let clear = Callback::new(move |_: ev::MouseEvent| search.set(String::new()));
    let list = move || {
        if has_none.get() {
            return view! {
                <EmptyNote
                    icon=|| view! { <CoinsIcon /> }
                    title="No token matches"
                    hint="Try its name or its symbol."
                >
                    <Button variant=ButtonVariant::Outline on_click=clear>
                        "Show every token"
                    </Button>
                </EmptyNote>
            }
            .into_any();
        }
        view! {
            <ul class="flex flex-col gap-4">
                <For each=move || found.get() key=|token| token.symbol let:token>
                    {token_row(token, is_hidden)}
                </For>
            </ul>
        }
        .into_any()
    };
    view! {
        <section aria-label="Tokens" class=cn(&[SURFACE, LIST])>
            <div class="flex items-center justify-between gap-3">
                <h2 class="text-sm font-medium">"Tokens"</h2>
                <Input
                    attr:r#type="search"
                    attr:aria-label="Search a token"
                    attr:placeholder="Search a token"
                    class="w-40"
                    value=search
                    on_value_change=move |next: String| search.set(next)
                />
            </div>
            {list}
        </section>
    }
}

fn day_view(day: Day, is_hidden: Signal<bool>) -> impl IntoView {
    let rows = day.moves.into_iter().map(|activity| {
        view! {
            <li class="flex min-w-0 items-center gap-3">
                <MoveSummary activity=activity is_hidden=is_hidden />
            </li>
        }
    });
    view! {
        <div class="flex flex-col gap-3">
            <h3 class="text-muted-foreground text-xs">{day.name}</h3>
            <ul class="flex flex-col gap-3">{rows.collect_view()}</ul>
        </div>
    }
}

#[component]
pub fn RecentActivity(#[prop(into)] is_hidden: Signal<bool>) -> impl IntoView {
    let days = recent_days()
        .into_iter()
        .map(move |day| day_view(day, is_hidden));
    view! {
        <section aria-label="Recent activity" class=cn(&[SURFACE, LIST])>
            <h2 class="text-sm font-medium">"Recent activity"</h2>
            {days.collect_view()}
        </section>
    }
}
