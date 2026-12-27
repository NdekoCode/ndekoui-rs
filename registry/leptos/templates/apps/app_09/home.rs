use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{EyeIcon, EyeOffIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};

use super::format::money_of;
use super::model::{PERIODS, Page, TokenRow, Wallet};
use super::parts::{CARD, TokenMark};

fn period_segments() -> Vec<Segment> {
    let periods = PERIODS.iter();
    let segments = periods.map(|period| Segment::new(period.0, period.0));
    segments.collect()
}

fn change_look_of(is_up: bool) -> &'static str {
    if is_up {
        return "text-success-foreground text-xs";
    }
    "text-destructive-ink text-xs"
}

fn eye_label_of(is_hidden: bool) -> &'static str {
    if is_hidden {
        return "Show amounts";
    }
    "Hide amounts"
}

fn shown_total_of(wallet: &Wallet) -> String {
    let total = money_of(wallet.total());
    wallet.masked(total)
}

#[component]
fn TokenButton(row: TokenRow, on_pick: Callback<usize>) -> impl IntoView {
    let index = row.index;
    let label = format!("Send {}", row.token.name);
    view! {
        <li>
            <button
                type="button"
                title=label
                on:click=move |_| on_pick.run(index)
                class="hover:bg-foreground/[0.03] focus-visible:ring-ring/25 flex w-full cursor-pointer items-center gap-3 rounded-lg px-3 py-2.5 text-start text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px]"
            >
                <TokenMark token=row.token />
                <span class="flex min-w-0 flex-1 flex-col">
                    <span class="truncate font-medium">{row.token.name}</span>
                    <span class="text-muted-foreground truncate text-xs tabular-nums">
                        {row.amount}
                    </span>
                </span>
                <span class="flex flex-col text-end tabular-nums">
                    <span class="font-medium">{row.worth}</span>
                    <span class=change_look_of(row.is_up)>{row.change}</span>
                </span>
            </button>
        </li>
    }
}

#[component]
pub fn HomePage(wallet: RwSignal<Wallet>) -> impl IntoView {
    let shown_total = Memo::new(move |_| wallet.with(shown_total_of));
    let change = Memo::new(move |_| wallet.with(Wallet::period_text));
    let is_up = Memo::new(move |_| wallet.with(|wallet| wallet.period_change() >= 0));
    let is_hidden = Memo::new(move |_| wallet.with(|wallet| wallet.is_hidden));
    let curve = Memo::new(move |_| wallet.with(Wallet::curve));
    let period = Signal::derive(move || wallet.with(Wallet::period_label));
    let segments = Signal::derive(period_segments);
    let rows = Memo::new(move |_| wallet.with(Wallet::token_rows));
    let change_days = Callback::new(move |label: String| {
        wallet.update(|wallet| wallet.change_days(&label));
    });
    let pick = Callback::new(move |index: usize| {
        wallet.update(|wallet| wallet.send_token(index));
    });
    let eye = move || {
        if is_hidden.get() {
            return view! { <EyeOffIcon /> }.into_any();
        }
        view! { <EyeIcon /> }.into_any()
    };
    let items = move || {
        let shown = rows.get();
        shown
            .into_iter()
            .map(|row| view! { <TokenButton row=row on_pick=pick /> })
            .collect_view()
    };
    view! {
        <section aria-label="Balance" class=cn(&[CARD, "overflow-hidden"])>
            <div class="flex items-start justify-between gap-3 px-4 pt-4">
                <div class="flex min-w-0 flex-col gap-1">
                    <h1 class="text-muted-foreground text-xs">"Total balance"</h1>
                    <p class="text-3xl font-semibold tabular-nums">{move || shown_total.get()}</p>
                    <p class=move || {
                        cn(&["tabular-nums", change_look_of(is_up.get())])
                    }>{move || change.get()}</p>
                </div>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Icon
                    attr:aria-label=move || eye_label_of(is_hidden.get())
                    on_click=move |_| wallet.update(Wallet::toggle_hidden)
                >
                    {eye}
                </Button>
            </div>
            <svg
                viewBox="0 0 100 40"
                preserveAspectRatio="none"
                aria-hidden="true"
                class="mt-4 block h-32 w-full"
            >
                <path d=move || curve.get().area class="fill-primary/10" />
                <path
                    d=move || curve.get().line
                    vector-effect="non-scaling-stroke"
                    class="stroke-primary fill-none stroke-[1.5px]"
                />
            </svg>
            <div class="flex justify-center p-3">
                <Segments
                    label="Period"
                    value=period
                    segments=segments
                    on_value_change=change_days
                />
            </div>
        </section>
        <div class="grid grid-cols-3 gap-2">
            <Button on_click=move |_| wallet.update(|wallet| wallet.go_to(Page::Send))>
                "Send"
            </Button>
            <Button
                variant=ButtonVariant::Secondary
                on_click=move |_| wallet.update(|wallet| wallet.go_to(Page::Receive))
            >
                "Receive"
            </Button>
            <Button
                variant=ButtonVariant::Secondary
                on_click=move |_| wallet.update(|wallet| wallet.go_to(Page::Swap))
            >
                "Swap"
            </Button>
        </div>
        <section aria-label="Tokens" class=cn(&[CARD, "p-1"])>
            <ul>{items}</ul>
        </section>
    }
}
