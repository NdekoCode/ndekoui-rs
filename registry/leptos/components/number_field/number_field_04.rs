use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::ArrowRightIcon;
use ndekoui_leptos::toast::{self, ToastAction, ToastOptions};

use crate::components::ui::button::Button;
use crate::components::ui::number_field::NumberField;

const CARD: &str = "bg-card hairline-ring ring-border flex w-full min-w-0 max-w-md flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const SIDE: &str = "bg-foreground/[0.03] min-w-0 flex-1 rounded-lg p-3";

const FILL: &str = "bg-primary block h-full w-full origin-left rounded-full transition-transform duration-200 ease-(--ease-out-strong) motion-reduce:transition-none";

const FIRST_STOCK: Stock = Stock {
    depot: 140,
    shop: 22,
};

const SHOP_LIMIT: u32 = 80;

const PACK: u32 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Stock {
    depot: u32,
    shop: u32,
}

impl Stock {
    fn after(self, count: u32) -> Self {
        Self {
            depot: self.depot.saturating_sub(count),
            shop: self.shop + count,
        }
    }
}

fn problem_of(stock: Stock, count: u32) -> Option<String> {
    let room = SHOP_LIMIT.saturating_sub(stock.shop);
    if count > stock.depot {
        return Some(format!("The depot only has {} jars.", stock.depot));
    }
    if count > room {
        return Some(format!("The shop shelf has room for {room} more."));
    }
    None
}

fn packs_text_of(count: u32) -> String {
    let packs = count / PACK;
    match packs {
        0 => "Sent in packs of 6.".to_string(),
        1 => "1 pack of 6.".to_string(),
        _ => format!("{packs} packs of 6."),
    }
}

fn next_stock_of(stock: Stock, count: u32) -> Stock {
    let is_impossible = problem_of(stock, count).is_some();
    if is_impossible {
        return stock;
    }
    stock.after(count)
}

fn jars_text_of(count: u32) -> String {
    format!("{count} jars")
}

fn fill_style_of(count: u32, limit: u32) -> String {
    let share = f64::from(count) / f64::from(limit);
    let share = share.min(1.0);
    format!("transform:scaleX({share})")
}

#[component]
fn StockSide(
    name: &'static str,
    #[prop(into)] now: Signal<u32>,
    #[prop(into)] next: Signal<u32>,
    limit: u32,
) -> impl IntoView {
    view! {
        <div class=SIDE>
            <p class="text-muted-foreground truncate text-xs">{name}</p>
            <p class="text-lg font-semibold tabular-nums">{move || next.get()}</p>
            <div class="bg-foreground/[0.08] my-1.5 h-1 overflow-hidden rounded-full">
                <span class=FILL style=move || fill_style_of(next.get(), limit)></span>
            </div>
            <p class="text-muted-foreground text-xs tabular-nums">
                {move || format!("Now {} of {limit}", now.get())}
            </p>
        </div>
    }
}

#[component]
pub fn NumberField04() -> impl IntoView {
    let stock = RwSignal::new(FIRST_STOCK);
    let wanted = RwSignal::new(Some(24.0_f64));
    let count = Memo::new(move |_| wanted.get().unwrap_or_default() as u32);
    let problem = Memo::new(move |_| problem_of(stock.get(), count.get()));
    let is_blocked = Signal::derive(move || {
        let has_problem = problem.with(Option::is_some);
        has_problem || count.get() == 0
    });
    let next = move || next_stock_of(stock.get(), count.get());
    let send = move |_: ev::MouseEvent| {
        let before = stock.get_untracked();
        let moved = count.get_untracked();
        stock.set(before.after(moved));
        wanted.set(Some(0.0));
        let undo = ToastAction::new("Bring them back", move |_| stock.set(before));
        let options = ToastOptions::new().action(undo);
        toast::success(
            format!("{} on the way to the shop", jars_text_of(moved)),
            options,
        );
    };
    view! {
        <section aria-label="Move stock" class=CARD>
            <h3 class="text-sm font-medium">"Move plum jam to the shop"</h3>
            <div class="flex items-center gap-2">
                <StockSide
                    name="Depot"
                    now=Signal::derive(move || stock.get().depot)
                    next=Signal::derive(move || next().depot)
                    limit=FIRST_STOCK.depot
                />
                <ArrowRightIcon class="text-muted-foreground size-4 shrink-0" />
                <StockSide
                    name="Shop on Quay 2"
                    now=Signal::derive(move || stock.get().shop)
                    next=Signal::derive(move || next().shop)
                    limit=SHOP_LIMIT
                />
            </div>
            <NumberField
                label="Jars to move"
                description=MaybeProp::derive(move || Some(packs_text_of(count.get())))
                error=MaybeProp::derive(move || problem.get())
                value=MaybeProp::derive(move || Some(wanted.get().unwrap_or_default()))
                min=0.0
                step=f64::from(PACK)
                on_value_change={move |next: Option<f64>| wanted.set(next)}
            />
            <Button disabled=is_blocked on_click=send>
                {move || format!("Move {}", jars_text_of(count.get()))}
            </Button>
        </section>
    }
}
