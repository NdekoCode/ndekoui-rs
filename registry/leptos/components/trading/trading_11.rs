use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{PauseIcon, PlayIcon};

use super::parts::live::{Quote, flash_class_of, use_live_board};
use super::parts::panel::SIMULATED;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::sparkline::{Trend, TrendText, figure_of, signed_money_of};

const STRIP: &str = "bg-card hairline-ring ring-border flex w-full min-w-0 items-center rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const WINDOW: &str = "group/tape relative min-w-0 flex-1 overflow-hidden [mask-image:linear-gradient(to_right,transparent,black_2rem,black_calc(100%-2rem),transparent)] motion-reduce:overflow-x-auto motion-reduce:[mask-image:none]";

const TRACK: &str = "motion-safe:animate-marquee flex w-max [--marquee-duration:48s] group-focus-within/tape:[animation-play-state:paused] group-hover/tape:[animation-play-state:paused] group-data-[held=true]/tape:[animation-play-state:paused]!";

const ITEM: &str = "hover:bg-foreground/[0.04] focus-visible:ring-ring/25 aria-pressed:bg-foreground/[0.06] mx-0.5 inline-flex h-9 cursor-pointer items-center gap-2 rounded-md px-2.5 text-[13px] whitespace-nowrap tabular-nums outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-inset";

const DETAIL: &str = "text-muted-foreground flex min-h-5 flex-wrap items-center justify-center gap-x-4 gap-y-1 text-xs tabular-nums";

fn pause_label_of(is_held: bool) -> &'static str {
    if is_held {
        return "Start the ticker tape";
    }
    "Pause the ticker tape"
}

#[component]
fn TapeItem(
    #[prop(into)] quote: Signal<Quote>,
    #[prop(into)] fresh: Signal<Option<Trend>>,
    #[prop(into)] is_picked: Signal<bool>,
    #[prop(optional)] is_copy: bool,
    on_pick: Callback<&'static str>,
) -> impl IntoView {
    let listing = quote.get_untracked().listing;
    let symbol = listing.symbol;
    let mut tab_stop = "0";
    if is_copy {
        tab_stop = "-1";
    }
    let pick = move |_: ev::MouseEvent| on_pick.run(symbol);
    let change = Signal::derive(move || quote.get().change());
    let price_class = move || cn(&["px-1", flash_class_of(fresh.get())]);
    view! {
        <button
            type="button"
            tabindex=tab_stop
            aria-pressed=move || is_picked.get().to_string()
            class=ITEM
            on:click=pick
        >
            <CompanyMark seed=listing.name />
            <span class="font-medium">{symbol}</span>
            <span class=price_class>{move || figure_of(quote.get().price, 2)}</span>
            <TrendText value=change class="text-xs" />
        </button>
    }
}

#[component]
pub fn Trading11() -> impl IntoView {
    let is_held = RwSignal::new(false);
    let is_running = RwSignal::new(true);
    let board = use_live_board(is_running);
    let picked = RwSignal::new(None::<&'static str>);
    let shown = Memo::new(move |_| {
        let symbol = picked.get()?;
        Some(board.with(|live| live.quote(symbol)))
    });
    let pick = Callback::new(move |symbol: &'static str| {
        let is_same = picked.get_untracked() == Some(symbol);
        if is_same {
            picked.set(None);
            return;
        }
        picked.set(Some(symbol));
    });
    let items = move |is_copy: bool| {
        let quotes = board.with_untracked(|live| live.quotes.clone());
        quotes
            .into_iter()
            .map(|quote| {
                let symbol = quote.listing.symbol;
                let quote = Signal::derive(move || board.with(|live| live.quote(symbol)));
                let fresh = Signal::derive(move || board.with(|live| live.fresh_trend(symbol)));
                let is_picked = Signal::derive(move || picked.get() == Some(symbol));
                view! {
                    <TapeItem
                        quote=quote
                        fresh=fresh
                        is_picked=is_picked
                        is_copy=is_copy
                        on_pick=pick
                    />
                }
            })
            .collect_view()
    };
    let toggle = move |_: ev::MouseEvent| is_held.update(|is_held| *is_held = !*is_held);
    let pause_label = move || pause_label_of(is_held.get());
    let detail = move || {
        let Some(quote) = shown.get() else {
            return view! {
                <span>"Pick a symbol on the tape to read more. It waits while you point at it."</span>
            }
            .into_any();
        };
        let previous = figure_of(quote.listing.previous, 2);
        let moved = signed_money_of(quote.moved());
        view! {
            <span class="text-foreground font-medium">{quote.listing.name}</span>
            <span>{quote.listing.sector}</span>
            <span>{format!("Previous close {previous}")}</span>
            <span>{format!("Moved {moved}")}</span>
        }
        .into_any()
    };
    view! {
        <section
            aria-label="Ticker tape"
            class="flex w-full max-w-4xl min-w-0 flex-col gap-3"
        >
            <div class=STRIP>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    class="ms-2 shrink-0"
                    on_click=toggle
                    attr:aria-label=pause_label
                >
                    <Show when=move || is_held.get() fallback=|| view! { <PauseIcon /> }>
                        <PlayIcon />
                    </Show>
                </Button>
                <div class=WINDOW data-held=move || is_held.get().to_string()>
                    <div class=TRACK>
                        <div class="flex py-1">{items(false)}</div>
                        <div class="flex py-1 motion-reduce:hidden" aria-hidden="true">
                            {items(true)}
                        </div>
                    </div>
                </div>
                <Badge
                    variant=BadgeVariant::Secondary
                    class="me-3 hidden shrink-0 sm:inline-flex"
                >
                    {SIMULATED}
                </Badge>
            </div>
            <div class=DETAIL>{detail}</div>
        </section>
    }
}
