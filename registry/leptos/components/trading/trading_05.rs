use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{TimerIcon, TriangleAlertIcon};

use super::parts::hold_button::HoldButton;
use super::parts::market::listing_of;
use super::parts::panel::{FigureRow, SIMULATED};
use super::parts::ticket::{Order, OrderKind, Side};
use crate::components::ui::auth_card::StepSwap;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::sparkline::{figure_of, money_of};
use crate::components::ui::spinner::Spinner;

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

fn order_facts(order: RwSignal<Order>) -> impl IntoView {
    view! {
        <dl class="flex flex-col">
            <FigureRow label="Order type">{move || order.get().kind.word()}</FigureRow>
            <FigureRow label="Shares">{move || order.get().quantity}</FigureRow>
            <FigureRow label="Price">{move || figure_of(order.get().price, 2)}</FigureRow>
            <FigureRow label="Fee">{move || money_of(order.get().fee())}</FigureRow>
            <FigureRow label="Total" class="text-sm font-semibold">
                {move || money_of(order.get().total())}
            </FigureRow>
        </dl>
    }
}

#[component]
pub fn Trading05() -> impl IntoView {
    let listing = listing_of(SYMBOL);
    let order = RwSignal::new(first_order());
    let stage = RwSignal::new(Stage::Review);
    let seconds = RwSignal::new(QUOTE_SECONDS);

    Effect::new(move |_| {
        if stage.get() != Stage::Review {
            return;
        }
        let left = seconds.get();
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
    Effect::new(move |_| {
        if stage.get() != Stage::Sending {
            return;
        }
        let timer = start_timeout(move || stage.set(Stage::Placed), SEND_MS);
        on_cleanup(move || timer.clear());
    });

    let refresh = move |_: ev::MouseEvent| {
        order.update(|order| *order = requoted(*order));
        seconds.set(QUOTE_SECONDS);
        stage.set(Stage::Review);
    };
    let start_over = move |_: ev::MouseEvent| {
        order.set(first_order());
        seconds.set(QUOTE_SECONDS);
        stage.set(Stage::Review);
    };
    let send = move |()| stage.set(Stage::Sending);
    let words = move || order.with(Order::words);
    let content = move || {
        match stage.get_untracked() {
        Stage::Review => view! {
            {order_facts(order)}
            <div class="flex flex-col gap-1.5">
                <p class="text-muted-foreground flex items-center gap-1.5 text-xs tabular-nums">
                    <TimerIcon class="size-3.5" />
                    "Price held for "
                    {move || seconds_words_of(seconds.get())}
                </p>
                <span aria-hidden="true" class=CLOCK_TRACK>
                    <span class=CLOCK_FILL style=move || clock_style_of(seconds.get())></span>
                </span>
            </div>
            <HoldButton label="Hold to place the order" on_complete=send />
        }
        .into_any(),
        Stage::Expired => view! {
            {order_facts(order)}
            <p class="bg-warning/10 text-warning-foreground flex items-center gap-2 rounded-md px-3 py-2 text-[13px]">
                <TriangleAlertIcon class="size-4 shrink-0" />
                "This price has expired. Nothing was sent."
            </p>
            <Button size=ButtonSize::Lg class="w-full" on_click=refresh>
                "Get a new price"
            </Button>
        }
        .into_any(),
        Stage::Sending => view! {
            <div class="flex h-52 flex-col items-center justify-center gap-3">
                <Spinner class="size-5" label="Sending the order" />
                <p class="text-muted-foreground text-[13px]">"Sending to the simulated market"</p>
            </div>
        }
        .into_any(),
        Stage::Placed => view! {
            <div class="flex h-52 flex-col items-center justify-center gap-3 text-center">
                <DrawnCheck tone=DrawnCheckTone::Success label="Done" />
                <p class="text-sm font-medium">{words}</p>
                <p class="text-muted-foreground text-[13px] text-balance tabular-nums">
                    {move || {
                        let order = order.get();
                        let price = figure_of(order.price, 2);
                        let total = money_of(order.total());
                        format!("Resting at {price}. {total} is set aside until it fills.")
                    }}
                </p>
            </div>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Lg
                class="w-full"
                on_click=start_over
            >
                "Review it again"
            </Button>
        }
        .into_any(),
    }
    };
    let step = Signal::derive(move || key_of(stage.get()));
    let spoken = Signal::derive(move || spoken_of(stage.get()).to_string());

    view! {
        <section aria-label="Confirm the order" class=SHELL>
            <div class=CARD>
                <div class="mb-4 flex items-center gap-3">
                    <CompanyMark seed=listing.name size=CompanyMarkSize::Lg />
                    <div class="min-w-0 flex-1">
                        <h3 class="text-sm font-medium tabular-nums">{words}</h3>
                        <p class="text-muted-foreground truncate text-xs">{listing.name}</p>
                    </div>
                    <Badge variant=BadgeVariant::Secondary>{SIMULATED}</Badge>
                </div>
                <StepSwap step_key=step>
                    <div class="flex flex-col gap-4">{content()}</div>
                </StepSwap>
            </div>
            <p class="text-muted-foreground px-5 py-3 text-center text-xs text-pretty">
                "Letting go before the bar is full keeps the order unsent."
            </p>
            <LiveRegion message=spoken />
        </section>
    }
}
