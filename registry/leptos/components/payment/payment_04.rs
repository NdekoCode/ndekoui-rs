use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::lib::words::count_of;
use crate::components::payment::parts::money::{
    cents_of, money_of_cents, money_text_of, number_from,
};
use crate::components::payment::parts::panel::{Outcome, Panel, morph_state_of, use_work};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::input::Input;
use crate::components::ui::morph_button::{MorphButton, MorphLabels};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::status_orb::StatusOrbTone;

const SEND_MS: u64 = 1100;

const TOTAL_CENTS: i64 = 18_640;

const PEOPLE: [&str; 4] = ["You", "Ines Varga", "Tomas Lindqvist", "Mara Oduya"];

const ROW: &str = "flex items-center gap-3 py-1.5";

type Joined = [bool; 4];

type Custom = [String; 4];

fn joined_count(joined: Joined) -> usize {
    joined.into_iter().filter(|is_in| *is_in).count()
}

fn equal_share_of(joined: Joined, index: usize) -> i64 {
    if !joined[index] {
        return 0;
    }
    let count = joined_count(joined) as i64;
    let base = TOTAL_CENTS / count;
    let left_over = TOTAL_CENTS % count;
    let place = joined[..index].iter().filter(|is_in| **is_in).count() as i64;
    let extra = i64::from(place < left_over);
    base + extra
}

fn share_of(is_custom: bool, joined: Joined, custom: &Custom, index: usize) -> i64 {
    if !joined[index] {
        return 0;
    }
    if is_custom {
        return cents_of(number_from(&custom[index]));
    }
    equal_share_of(joined, index)
}

fn left_of(is_custom: bool, joined: Joined, custom: &Custom) -> i64 {
    let shared: i64 = (0..PEOPLE.len())
        .map(|index| share_of(is_custom, joined, custom, index))
        .sum();
    TOTAL_CENTS - shared
}

fn equal_texts(joined: Joined) -> Custom {
    std::array::from_fn(|index| {
        let share = equal_share_of(joined, index);
        let value = share as f64 / 100.0;
        format!("{value:.2}")
    })
}

fn left_words_of(left: i64) -> String {
    if left == 0 {
        return "Everything is covered.".to_string();
    }
    let amount = money_of_cents(left.abs());
    if left > 0 {
        return format!("{amount} is still not covered.");
    }
    format!("That is {amount} too much.")
}

fn left_ink_of(left: i64) -> &'static str {
    if left == 0 {
        return "text-success-foreground";
    }
    "text-warning-foreground"
}

fn asked_count(joined: Joined) -> usize {
    let mine = usize::from(joined[0]);
    joined_count(joined) - mine
}

fn ask_label_of(joined: Joined) -> String {
    let count = asked_count(joined);
    if count == 0 {
        return "Choose who pays with you".to_string();
    }
    let people = count_of(count, "person", Some("people"));
    format!("Ask {people}")
}

fn with_joined(joined: Joined, index: usize, is_in: bool) -> Joined {
    let mut next = joined;
    next[index] = is_in;
    if joined_count(next) == 0 {
        return joined;
    }
    next
}

fn segments() -> Vec<Segment> {
    vec![
        Segment::new("equal", "Equal parts"),
        Segment::new("custom", "Own amounts"),
    ]
}

fn person_row(
    index: usize,
    name: &'static str,
    is_custom: Signal<bool>,
    joined: RwSignal<Joined>,
    custom: RwSignal<Custom>,
) -> impl IntoView {
    let is_in = Signal::derive(move || joined.get()[index]);
    let has_field = Memo::new(move |_| is_custom.get() && is_in.get());
    let text = Signal::derive(move || custom.get()[index].clone());
    let share = move || share_of(is_custom.get(), joined.get(), &custom.get(), index);
    let change = move |next: bool| {
        let changed = with_joined(joined.get_untracked(), index, next);
        joined.set(changed);
        custom.set(equal_texts(changed));
    };
    let change_text = move |typed: String| {
        let text = money_text_of(&typed);
        custom.update(|custom| custom[index] = text);
    };
    let amount = move || {
        if !has_field.get() {
            return view! {
                <span class="text-[13px] tabular-nums">{move || money_of_cents(share())}</span>
            }
            .into_any();
        }
        view! {
            <Input
                attr:inputmode="decimal"
                attr:aria-label=format!("Amount for {name}")
                class="w-24 text-end tabular-nums"
                value=text
                on_value_change=change_text
            />
        }
        .into_any()
    };
    view! {
        <li class=ROW>
            <Checkbox
                attr:aria-label=format!("Include {name}")
                checked=is_in
                on_checked_change=change
            />
            <Avatar seed=name class="size-7" />
            <span class="min-w-0 flex-1 truncate text-[13px] font-medium">{name}</span>
            {amount}
        </li>
    }
}

#[component]
pub fn Payment04() -> impl IntoView {
    let mode = RwSignal::new("equal".to_string());
    let joined = RwSignal::new([true, true, true, false]);
    let custom = RwSignal::new(Custom::default());
    let is_sending = RwSignal::new(false);
    let is_sent = RwSignal::new(false);
    let is_custom = Signal::derive(move || mode.get() == "custom");
    let left = move || left_of(is_custom.get(), joined.get(), &custom.get());
    let is_blocked = Signal::derive(move || {
        let is_ready = left() == 0 && asked_count(joined.get()) > 0;
        !is_ready
    });
    let state = Signal::derive(move || morph_state_of(is_sending.get()));
    let labels = Signal::derive(move || {
        MorphLabels::new(ask_label_of(joined.get()), "Sending the requests", "Sent")
    });

    use_work(is_sending, SEND_MS, move || is_sent.set(true));

    let send = Callback::new(move |_: ev::MouseEvent| is_sending.set(true));
    let reopen = Callback::new(move |_: ev::MouseEvent| is_sent.set(false));
    let change_mode = move |next: String| {
        custom.set(equal_texts(joined.get_untracked()));
        mode.set(next);
    };
    let form = move || {
        let rows = PEOPLE
            .into_iter()
            .enumerate()
            .map(move |(index, name)| person_row(index, name, is_custom, joined, custom));
        let left_class = move || cn(&["text-xs tabular-nums", left_ink_of(left())]);
        view! {
            <div class="flex flex-wrap items-end justify-between gap-3">
                <span class="text-3xl font-semibold tabular-nums">
                    {money_of_cents(TOTAL_CENTS)}
                </span>
                <Segments
                    value=mode
                    segments=segments()
                    label="How to split"
                    on_value_change=change_mode
                />
            </div>
            <ul class="flex flex-col">{rows.collect_view()}</ul>
            <p aria-live="polite" class=left_class>
                {move || left_words_of(left())}
            </p>
            <MorphButton
                state=state
                labels=labels
                size=ButtonSize::Lg
                class="w-full"
                disabled=is_blocked
                on_click=send
            />
        }
    };
    let body = move || {
        if !is_sent.get() {
            return form().into_any();
        }
        view! {
            <Outcome
                tone=StatusOrbTone::Success
                title="Requests sent"
                text="You will see each payment here as soon as it lands."
            >
                <Button variant=ButtonVariant::Outline on_click=reopen>
                    "Change the split"
                </Button>
            </Outcome>
        }
        .into_any()
    };

    let hint = Signal::derive(move || {
        let is_open = !is_sent.get();
        is_open.then(|| "Dinner at The Copper Pot".to_string())
    });

    view! {
        <Panel title="Split the bill" hint=hint>
            {body}
        </Panel>
    }
}
