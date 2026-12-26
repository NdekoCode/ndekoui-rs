use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CoffeeIcon, MinusIcon, PlusIcon, ShoppingBagIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::drawer::{
    Drawer, DrawerBody, DrawerClose, DrawerContent, DrawerDescription, DrawerFooter, DrawerHeader,
    DrawerTitle, DrawerTrigger,
};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::segments::{Segment, Segments};

const CARD: &str = "bg-card hairline-ring ring-border flex w-full min-w-0 max-w-sm items-center gap-3 rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const TILE: &str = "bg-foreground/[0.06] text-muted-foreground flex size-10 shrink-0 items-center justify-center rounded-lg";

const LINE: &str = "flex justify-between gap-3 text-[13px] tabular-nums";

#[derive(Clone, Copy, Debug, PartialEq)]
struct Line {
    name: &'static str,
    detail: &'static str,
    cents: u32,
    count: u32,
}

const FIRST_LINES: [Line; 3] = [
    Line {
        name: "Flat white",
        detail: "Oat milk",
        cents: 420,
        count: 2,
    },
    Line {
        name: "Cardamom bun",
        detail: "Warm",
        cents: 380,
        count: 1,
    },
    Line {
        name: "Sparkling water",
        detail: "33 cl",
        cents: 250,
        count: 1,
    },
];

const TIPS: [(&str, &str); 4] = [("0", "No tip"), ("5", "5%"), ("10", "10%"), ("15", "15%")];

fn tip_segments() -> Vec<Segment> {
    let segments = TIPS
        .into_iter()
        .map(|(value, label)| Segment::new(value, label));
    segments.collect()
}

fn price_of(cents: u32) -> String {
    let whole = cents / 100;
    let rest = cents % 100;
    format!("${whole}.{rest:02}")
}

fn subtotal_of(lines: &[Line]) -> u32 {
    lines.iter().map(|line| line.cents * line.count).sum()
}

fn tip_of(subtotal: u32, tip: &str) -> u32 {
    let percent: u32 = tip.parse().unwrap_or_default();
    (subtotal * percent + 50) / 100
}

fn count_text_of(lines: &[Line]) -> String {
    let count: u32 = lines.iter().map(|line| line.count).sum();
    count_of(count as usize, "item", None)
}

fn with_one_more(lines: &mut [Line], index: usize) {
    lines[index].count += 1;
}

fn with_one_less(lines: &mut Vec<Line>, index: usize) {
    if lines[index].count > 1 {
        lines[index].count -= 1;
        return;
    }
    lines.remove(index);
}

#[component]
pub fn Drawer01() -> impl IntoView {
    let lines = RwSignal::new(FIRST_LINES.to_vec());
    let tip = RwSignal::new("10".to_string());
    let is_paid = RwSignal::new(false);
    let subtotal = Memo::new(move |_| lines.with(|lines| subtotal_of(lines)));
    let tip_amount = move || tip_of(subtotal.get(), &tip.get());
    let total = move || subtotal.get() + tip_amount();
    let count = move || lines.with(|lines| count_text_of(lines));
    let is_empty = Memo::new(move |_| lines.with(Vec::is_empty));
    let trigger = button_variants(ButtonVariant::Default, ButtonSize::Default);
    let restart = move |_: ev::MouseEvent| {
        lines.set(FIRST_LINES.to_vec());
        is_paid.set(false);
    };
    let row = move |first: Line| {
        let name = first.name;
        let place =
            move || lines.with_untracked(|lines| lines.iter().position(|line| line.name == name));
        let current = move || {
            let listed = lines.get();
            let found = listed.into_iter().find(|line| line.name == name);
            found.unwrap_or(first)
        };
        let less = move |_: ev::MouseEvent| {
            if let Some(index) = place() {
                lines.update(|lines| with_one_less(lines, index));
            }
        };
        let more = move |_: ev::MouseEvent| {
            if let Some(index) = place() {
                lines.update(|lines| with_one_more(lines, index));
            }
        };
        let price = move || {
            let line = current();
            price_of(line.cents * line.count)
        };
        view! {
            <li class="flex items-center gap-3">
                <div class="min-w-0 flex-1">
                    <p class="truncate text-[13px] font-medium">{name}</p>
                    <p class="text-muted-foreground truncate text-xs">{first.detail}</p>
                </div>
                <div class="flex items-center gap-1">
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::IconSm
                        attr:aria-label=format!("One less {name}")
                        on_click=less
                    >
                        <MinusIcon />
                    </Button>
                    <span class="w-6 text-center text-[13px] tabular-nums">
                        {move || current().count}
                    </span>
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::IconSm
                        attr:aria-label=format!("One more {name}")
                        on_click=more
                    >
                        <PlusIcon />
                    </Button>
                </div>
                <span class="w-14 text-right text-[13px] tabular-nums">{price}</span>
            </li>
        }
    };
    let paid = move || {
        view! {
            <div class="flex flex-col items-center gap-3 px-5 pt-4 pb-6 text-center">
                <DrawnCheck tone=DrawnCheckTone::Success class="size-10" />
                <DrawerTitle>{move || format!("Paid {}", price_of(total()))}</DrawerTitle>
                <DrawerDescription>
                    "The counter has your order. It comes to table 7 in about eight minutes."
                </DrawerDescription>
                <Button variant=ButtonVariant::Outline on_click=restart>
                    "Order again"
                </Button>
            </div>
        }
        .into_any()
    };
    let empty = move || {
        view! {
            <div class="px-5 pb-6">
                <DrawerTitle class="sr-only">"Your order"</DrawerTitle>
                <EmptyState
                    title="Nothing left to pay"
                    description="Every item was taken out of this order."
                    icon=|| view! { <ShoppingBagIcon /> }
                >
                    <Button variant=ButtonVariant::Outline on_click=restart>
                        "Bring the items back"
                    </Button>
                </EmptyState>
            </div>
        }
        .into_any()
    };
    let review = move || {
        view! {
            <DrawerHeader>
                <DrawerTitle>"Your order"</DrawerTitle>
                <DrawerDescription>
                    "Change it here, then pay for the whole table."
                </DrawerDescription>
            </DrawerHeader>
            <DrawerBody class="flex flex-col gap-4">
                <ul class="flex flex-col gap-3">
                    <For each=move || lines.get() key=|line| line.name children=row />
                </ul>
                <Segments
                    label="Tip"
                    value=tip
                    segments=tip_segments()
                    on_value_change=move |next: String| tip.set(next)
                />
                <div class="flex flex-col gap-1.5">
                    <p class=cn(&[LINE, "text-muted-foreground"])>
                        <span>"Items"</span>
                        <span>{move || price_of(subtotal.get())}</span>
                    </p>
                    <p class=cn(&[LINE, "text-muted-foreground"])>
                        <span>"Tip"</span>
                        <span>{move || price_of(tip_amount())}</span>
                    </p>
                    <p class=cn(&[LINE, "font-medium"])>
                        <span>"Total"</span>
                        <span aria-live="polite">{move || price_of(total())}</span>
                    </p>
                </div>
            </DrawerBody>
            <DrawerFooter>
                <Button
                    size=ButtonSize::Lg
                    class="w-full"
                    on_click=move |_: ev::MouseEvent| is_paid.set(true)
                >
                    {move || format!("Pay {}", price_of(total()))}
                </Button>
                <DrawerClose class=button_variants(
                    ButtonVariant::Ghost,
                    ButtonSize::Lg,
                )>"Keep ordering"</DrawerClose>
            </DrawerFooter>
        }
        .into_any()
    };
    let content = move || {
        if is_paid.get() {
            return paid();
        }
        if is_empty.get() {
            return empty();
        }
        review()
    };
    view! {
        <div class=CARD>
            <span class=TILE>
                <CoffeeIcon class="size-5" />
            </span>
            <div class="min-w-0 flex-1">
                <p class="truncate text-sm font-medium">"Order at table 7"</p>
                <p class="text-muted-foreground text-xs tabular-nums">
                    {move || format!("{}, {}", count(), price_of(total()))}
                </p>
            </div>
            <Drawer>
                <DrawerTrigger class=trigger>"Review order"</DrawerTrigger>
                <DrawerContent class="max-w-md">
                    <AnimatedSize>{content}</AnimatedSize>
                </DrawerContent>
            </Drawer>
        </div>
    }
}
