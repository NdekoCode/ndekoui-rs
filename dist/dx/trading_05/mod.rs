use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{TimerIcon, TriangleAlertIcon};

use self::parts::hold_button::HoldButton;
use self::parts::market::listing_of;
use self::parts::panel::{FigureRow, SIMULATED};
use self::parts::ticket::{Order, OrderKind, Side};
use crate::components::auth_card::StepSwap;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::drawn_check::{DrawnCheck, DrawnCheckTone};
use crate::components::live_region::LiveRegion;
use crate::components::sparkline::{figure_of, money_of};
use crate::components::spinner::Spinner;

const SYMBOL: &str = "LMRA";

const QUOTE_SECONDS: u32 = 20;

const SECOND_MS: u64 = 1000;

const SEND_MS: u64 = 900;

const SHELL: &str =
    "bg-foreground/[0.035] hairline-ring ring-border w-full min-w-0 max-w-sm rounded-2xl p-1";

const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const CLOCK_TRACK: &str =
    "bg-foreground/[0.06] relative block h-1 w-full overflow-hidden rounded-full";

const CLOCK_FILL: &str = "bg-foreground/30 absolute inset-0 origin-left rounded-full transition-transform duration-1000 ease-linear motion-reduce:transition-none";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Review,
    Expired,
    Sending,
    Placed,
}

fn key_of(stage: Stage) -> &'static str {
    match stage {
        Stage::Review => "review",
        Stage::Expired => "expired",
        Stage::Sending => "sending",
        Stage::Placed => "placed",
    }
}

fn spoken_of(stage: Stage) -> &'static str {
    match stage {
        Stage::Review => "",
        Stage::Expired => "The quote expired. Refresh it to go on.",
        Stage::Sending => "Sending the order",
        Stage::Placed => "Order placed",
    }
}

fn first_order() -> Order {
    Order {
        symbol: SYMBOL,
        side: Side::Buy,
        kind: OrderKind::Limit,
        quantity: 15,
        price: listing_of(SYMBOL).price,
    }
}

fn requoted(order: Order) -> Order {
    let price = ((order.price + 0.18) * 100.0).round() / 100.0;
    Order { price, ..order }
}

fn seconds_words_of(seconds: u32) -> String {
    if seconds == 1 {
        return "1 second".to_string();
    }
    format!("{seconds} seconds")
}

fn clock_style_of(seconds: u32) -> String {
    let share = f64::from(seconds) / f64::from(QUOTE_SECONDS);
    format!("transform:scaleX({share:.3})")
}

#[component]
fn OrderFacts(order: Order) -> Element {
    rsx! {
        dl { class: "flex flex-col",
            FigureRow { label: "Order type", "{order.kind.word()}" }
            FigureRow { label: "Shares", "{order.quantity}" }
            FigureRow { label: "Price", {figure_of(order.price, 2)} }
            FigureRow { label: "Fee", {money_of(order.fee())} }
            FigureRow { label: "Total", class: "text-sm font-semibold", {money_of(order.total())} }
        }
    }
}

#[component]
pub fn Trading05() -> Element {
    let listing = listing_of(SYMBOL);
    let mut order = use_signal(first_order);
    let mut stage = use_signal(|| Stage::Review);
    let mut seconds = use_signal(|| QUOTE_SECONDS);
    let current = order();
    let shown_stage = stage();

    use_cleanup_effect(move || {
        if stage() != Stage::Review {
            return;
        }
        let left = seconds();
        let tick = move || {
            if left <= 1 {
                stage.set(Stage::Expired);
                return;
            }
            seconds.set(left - 1);
        };
        let timer = start_timeout(tick, SECOND_MS);
        on_cleanup(move || timer.clear());
    });
    use_cleanup_effect(move || {
        if stage() != Stage::Sending {
            return;
        }
        let timer = start_timeout(move || stage.set(Stage::Placed), SEND_MS);
        on_cleanup(move || timer.clear());
    });

    let refresh = move |_: MouseEvent| {
        let next = requoted(order());
        order.set(next);
        seconds.set(QUOTE_SECONDS);
        stage.set(Stage::Review);
    };
    let start_over = move |_: MouseEvent| {
        order.set(first_order());
        seconds.set(QUOTE_SECONDS);
        stage.set(Stage::Review);
    };
    let content = match shown_stage {
        Stage::Review => rsx! {
            OrderFacts { order: current }
            div { class: "flex flex-col gap-1.5",
                p { class: "text-muted-foreground flex items-center gap-1.5 text-xs tabular-nums",
                    TimerIcon { class: "size-3.5" }
                    "Price held for {seconds_words_of(seconds())}"
                }
                span { "aria-hidden": "true", class: CLOCK_TRACK,
                    span { class: CLOCK_FILL, style: clock_style_of(seconds()) }
                }
            }
            HoldButton {
                label: "Hold to place the order",
                on_complete: move |_| stage.set(Stage::Sending),
            }
        },
        Stage::Expired => rsx! {
            OrderFacts { order: current }
            p { class: "bg-warning/10 text-warning-foreground flex items-center gap-2 rounded-md px-3 py-2 text-[13px]",
                TriangleAlertIcon { class: "size-4 shrink-0" }
                "This price has expired. Nothing was sent."
            }
            Button { size: ButtonSize::Lg, class: "w-full", onclick: refresh, "Get a new price" }
        },
        Stage::Sending => rsx! {
            div { class: "flex h-52 flex-col items-center justify-center gap-3",
                Spinner { class: "size-5", label: "Sending the order" }
                p { class: "text-muted-foreground text-[13px]", "Sending to the simulated market" }
            }
        },
        Stage::Placed => rsx! {
            div { class: "flex h-52 flex-col items-center justify-center gap-3 text-center",
                DrawnCheck { tone: DrawnCheckTone::Success, label: "Done" }
                p { class: "text-sm font-medium", "{current.words()}" }
                p { class: "text-muted-foreground text-[13px] text-balance tabular-nums",
                    "Resting at {figure_of(current.price, 2)}. {money_of(current.total())} is set aside until it fills."
                }
            }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Lg,
                class: "w-full",
                onclick: start_over,
                "Review it again"
            }
        },
    };

    rsx! {
        section { "aria-label": "Confirm the order", class: SHELL,
            div { class: CARD,
                div { class: "mb-4 flex items-center gap-3",
                    CompanyMark { seed: listing.name, size: CompanyMarkSize::Lg }
                    div { class: "min-w-0 flex-1",
                        h3 { class: "text-sm font-medium tabular-nums", "{current.words()}" }
                        p { class: "text-muted-foreground truncate text-xs", "{listing.name}" }
                    }
                    Badge { variant: BadgeVariant::Secondary, {SIMULATED} }
                }
                StepSwap { step_key: key_of(shown_stage),
                    div { class: "flex flex-col gap-4", {content} }
                }
            }
            p { class: "text-muted-foreground px-5 py-3 text-center text-xs text-pretty",
                "Letting go before the bar is full keeps the order unsent."
            }
            LiveRegion { message: spoken_of(shown_stage) }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
