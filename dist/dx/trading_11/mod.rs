use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{PauseIcon, PlayIcon};

use self::parts::live::{Quote, flash_class_of, use_live_board};
use self::parts::panel::SIMULATED;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::company_mark::CompanyMark;
use crate::components::sparkline::{Trend, TrendText, figure_of, signed_money_of};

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
    quote: Quote,
    fresh: Option<Trend>,
    is_picked: bool,
    #[props(default)] is_copy: bool,
    on_pick: EventHandler<&'static str>,
) -> Element {
    let symbol = quote.listing.symbol;
    let mut tab_stop = "0";
    if is_copy {
        tab_stop = "-1";
    }
    rsx! {
        button {
            r#type: "button",
            tabindex: tab_stop,
            "aria-pressed": "{is_picked}",
            class: ITEM,
            onclick: move |_| on_pick.call(symbol),
            CompanyMark { seed: quote.listing.name }
            span { class: "font-medium", "{symbol}" }
            span { class: cn(&["px-1", flash_class_of(fresh)]), {figure_of(quote.price, 2)} }
            TrendText { value: quote.change(), class: "text-xs" }
        }
    }
}

#[component]
pub fn Trading11() -> Element {
    let mut is_held = use_signal(|| false);
    let is_running = use_signal(|| true);
    let board = use_live_board(is_running);
    let mut picked = use_signal(|| None::<&'static str>);
    let live = board();
    let shown = picked().map(|symbol| live.quote(symbol));
    let pick = move |symbol: &'static str| {
        let is_same = picked() == Some(symbol);
        if is_same {
            picked.set(None);
            return;
        }
        picked.set(Some(symbol));
    };
    rsx! {
        section { "aria-label": "Ticker tape", class: "flex w-full max-w-4xl min-w-0 flex-col gap-3",
            div { class: STRIP,
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    class: "ms-2 shrink-0",
                    aria_label: pause_label_of(is_held()),
                    onclick: move |_| is_held.toggle(),
                    if is_held() {
                        PlayIcon {}
                    } else {
                        PauseIcon {}
                    }
                }
                div { class: WINDOW, "data-held": "{is_held}",
                    div { class: TRACK,
                        div { class: "flex py-1",
                            for quote in live.quotes.iter().copied() {
                                TapeItem {
                                    key: "{quote.listing.symbol}",
                                    quote,
                                    fresh: live.fresh_trend(quote.listing.symbol),
                                    is_picked: picked() == Some(quote.listing.symbol),
                                    on_pick: pick,
                                }
                            }
                        }
                        div { class: "flex py-1 motion-reduce:hidden", "aria-hidden": "true",
                            for quote in live.quotes.iter().copied() {
                                TapeItem {
                                    key: "{quote.listing.symbol}",
                                    quote,
                                    fresh: live.fresh_trend(quote.listing.symbol),
                                    is_picked: picked() == Some(quote.listing.symbol),
                                    is_copy: true,
                                    on_pick: pick,
                                }
                            }
                        }
                    }
                }
                Badge { variant: BadgeVariant::Secondary, class: "me-3 hidden shrink-0 sm:inline-flex", {SIMULATED} }
            }
            div { class: DETAIL,
                if let Some(quote) = shown {
                    span { class: "text-foreground font-medium", "{quote.listing.name}" }
                    span { "{quote.listing.sector}" }
                    span { "Previous close {figure_of(quote.listing.previous, 2)}" }
                    span { "Moved {signed_money_of(quote.moved())}" }
                } else {
                    span { "Pick a symbol on the tape to read more. It waits while you point at it." }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
