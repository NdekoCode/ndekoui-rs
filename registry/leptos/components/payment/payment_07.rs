use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{MinusIcon, PlusIcon};
use ndekoui_leptos::use_id;

use crate::components::payment::parts::confirm::Confirm;
use crate::components::payment::parts::money::money_of_cents;
use crate::components::payment::parts::panel::{Outcome, Panel, morph_state_of, use_work};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;
use crate::components::ui::morph_button::{MorphButton, MorphLabels};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::status_orb::StatusOrbTone;

const REFUND_MS: u64 = 1300;

const SHIPPING_CENTS: i64 = 650;

#[derive(Debug, PartialEq)]
struct Item {
    name: &'static str,
    cents: i64,
    bought: i64,
}

static ITEMS: [Item; 3] = [
    Item {
        name: "Linen notebook",
        cents: 1_800,
        bought: 3,
    },
    Item {
        name: "Brass ruler",
        cents: 2_450,
        bought: 1,
    },
    Item {
        name: "Pencil set",
        cents: 990,
        bought: 2,
    },
];

const REASONS: [(&str, &str); 4] = [
    ("damaged", "Arrived damaged"),
    ("wrong", "Wrong item sent"),
    ("late", "Arrived too late"),
    ("changed", "Changed their mind"),
];

type Counts = [i64; 3];

fn refund_of(counts: Counts, has_shipping: bool) -> i64 {
    let items: i64 = ITEMS
        .iter()
        .zip(counts)
        .map(|(item, count)| item.cents * count)
        .sum();
    if has_shipping {
        return items + SHIPPING_CENTS;
    }
    items
}

fn paid() -> i64 {
    let everything = ITEMS.each_ref().map(|item| item.bought);
    refund_of(everything, true)
}

fn with_count(counts: Counts, index: usize, step: i64) -> Counts {
    let mut next = counts;
    let changed = next[index] + step;
    next[index] = changed.clamp(0, ITEMS[index].bought);
    next
}

fn reason_items() -> Vec<ItemLabel> {
    REASONS
        .iter()
        .map(|(value, label)| ItemLabel::new(*value, *label))
        .collect()
}

fn action_of(amount: i64, reason: Option<String>) -> String {
    if amount == 0 {
        return "Choose what to refund".to_string();
    }
    if reason.is_none() {
        return "Choose a reason".to_string();
    }
    format!("Refund {}", money_of_cents(amount))
}

fn confirm_words_of(amount: i64) -> String {
    let amount = money_of_cents(amount);
    format!("{amount} goes back to the card ending in 4242. A refund cannot be cancelled.")
}

fn unit_words_of(item: &Item) -> String {
    let price = money_of_cents(item.cents);
    format!("{} bought, {price} each", item.bought)
}

fn item_row(
    index: usize,
    item: &'static Item,
    counts: RwSignal<Counts>,
    is_refunding: RwSignal<bool>,
) -> impl IntoView {
    let count = move || counts.get()[index];
    let has_none = Signal::derive(move || is_refunding.get() || count() == 0);
    let has_all = Signal::derive(move || is_refunding.get() || count() == item.bought);
    let step = move |step: i64| {
        Callback::new(move |_: ev::MouseEvent| {
            let next = with_count(counts.get_untracked(), index, step);
            counts.set(next);
        })
    };
    view! {
        <li class="flex items-center gap-3">
            <div class="flex min-w-0 flex-1 flex-col">
                <span class="truncate text-[13px] font-medium">{item.name}</span>
                <span class="text-muted-foreground text-xs tabular-nums">
                    {unit_words_of(item)}
                </span>
            </div>
            <div class="flex items-center gap-2">
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::IconSm
                    class="rounded-md"
                    attr:aria-label=format!("One {} less", item.name)
                    disabled=has_none
                    on_click=step(-1)
                >
                    <MinusIcon class="size-3.5" />
                </Button>
                <span aria-live="polite" class="w-4 text-center text-[13px] tabular-nums">
                    {count}
                </span>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::IconSm
                    class="rounded-md"
                    attr:aria-label=format!("One {} more", item.name)
                    disabled=has_all
                    on_click=step(1)
                >
                    <PlusIcon class="size-3.5" />
                </Button>
            </div>
        </li>
    }
}

#[component]
pub fn Payment07() -> impl IntoView {
    let counts = RwSignal::new([0_i64; 3]);
    let has_shipping = RwSignal::new(false);
    let reason = RwSignal::new(None::<String>);
    let is_asking = RwSignal::new(false);
    let is_refunding = RwSignal::new(false);
    let is_done = RwSignal::new(false);
    let check_id = StoredValue::new(use_id());
    let amount = Memo::new(move |_| refund_of(counts.get(), has_shipping.get()));
    let is_blocked = Signal::derive(move || amount.get() == 0 || reason.get().is_none());
    let picked = Signal::derive(move || Some(reason.get()));
    let state = Signal::derive(move || morph_state_of(is_refunding.get()));
    let labels = Signal::derive(move || {
        MorphLabels::new(
            action_of(amount.get(), reason.get()),
            "Refunding",
            "Refunded",
        )
    });
    let confirm_words = Signal::derive(move || confirm_words_of(amount.get()));

    use_work(is_refunding, REFUND_MS, move || is_done.set(true));

    let ask = Callback::new(move |_: ev::MouseEvent| is_asking.set(true));
    let restart = Callback::new(move |_: ev::MouseEvent| {
        counts.set([0; 3]);
        has_shipping.set(false);
        reason.set(None);
        is_done.set(false);
    });
    let options = move || {
        let items = REASONS.into_iter().map(|(value, label)| {
            view! {
                <SelectItem value=value label=label>
                    {label}
                </SelectItem>
            }
        });
        items.collect_view()
    };
    let form = move || {
        let rows = ITEMS
            .iter()
            .enumerate()
            .map(move |(index, item)| item_row(index, item, counts, is_refunding));
        view! {
            <ul class="flex flex-col gap-3">{rows.collect_view()}</ul>
            <div class="flex items-center gap-2.5">
                <Checkbox
                    id=check_id.get_value()
                    checked=has_shipping
                    disabled=is_refunding
                    on_checked_change=move |next: bool| has_shipping.set(next)
                />
                <Label attr:r#for=check_id.get_value() class="flex-1 font-normal">
                    "Refund the shipping too"
                </Label>
                <span class="text-[13px] tabular-nums">{money_of_cents(SHIPPING_CENTS)}</span>
            </div>
            <Select
                items=reason_items()
                value=picked
                disabled=is_refunding
                on_value_change={move |next: Option<String>| reason.set(next)}
            >
                <SelectTrigger attr:aria-label="Reason" class="w-full">
                    <SelectValue placeholder="Reason for the refund" />
                </SelectTrigger>
                <SelectContent>{options}</SelectContent>
            </Select>
            <MorphButton
                state=state
                labels=labels
                size=ButtonSize::Lg
                class="w-full"
                disabled=is_blocked
                on_click=ask
            />
        }
    };
    let body = move || {
        if !is_done.get() {
            return form().into_any();
        }
        let title = format!("{} refunded", money_of_cents(amount.get_untracked()));
        view! {
            <Outcome
                tone=StatusOrbTone::Success
                title=title
                text="It reaches the customer in 3 to 5 days. They got a message about it."
            >
                <Button variant=ButtonVariant::Outline on_click=restart>
                    "Refund something else"
                </Button>
            </Outcome>
        }
        .into_any()
    };
    let hint = Signal::derive(move || {
        let is_open = !is_done.get();
        is_open.then(|| format!("{} paid by Mara Oduya", money_of_cents(paid())))
    });

    view! {
        <Panel title="Refund order 3318" hint=hint>
            {body}
            <Confirm
                is_open=is_asking
                title="Send this refund?"
                text=confirm_words
                action="Send the refund"
                on_close=move |_: ()| is_asking.set(false)
                on_confirm=move |_: ()| is_refunding.set(true)
            />
        </Panel>
    }
}
