use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::PlusIcon;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::spinner::Spinner;

use super::parts::controls::{CARD, RuleRow};
use super::parts::fields::{CUSTOMERS, Customer, Field, Rule};
use super::parts::query::{Query, ROOT};

const COUNT_MS: u64 = 500;

const SEGMENT_NAME: &str = "Autumn letter";

const DOT: &str = "bg-foreground/10 data-in:bg-primary block aspect-square rounded-full transition-colors duration-300 motion-reduce:transition-none";

#[derive(Clone, Copy, Debug, PartialEq)]
enum Letter {
    Draft,
    Sending,
    Sent(usize),
}

fn first_query() -> Query {
    Query::of(vec![
        Rule::with(Field::LastVisit, "is under", "30"),
        Rule::with(Field::Spent, "is over", "400"),
    ])
}

fn share_text_of(count: usize) -> String {
    let share = count * 100 / CUSTOMERS.len();
    format!("{share}% of all customers")
}

fn towns_in(customers: &[Customer]) -> Vec<(&'static str, usize)> {
    let mut towns: Vec<(&'static str, usize)> = Vec::new();
    for customer in customers {
        let known = towns.iter_mut().find(|(town, _)| *town == customer.town);
        match known {
            Some((_, count)) => *count += 1,
            None => towns.push((customer.town, 1)),
        }
    }
    towns.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    towns
}

fn town_text_of(town: &(&'static str, usize)) -> String {
    let (name, count) = town;
    format!("{name} {count}")
}

fn is_in(customers: &[Customer], index: usize) -> bool {
    let name = CUSTOMERS[index].name;
    customers.iter().any(|customer| customer.name == name)
}

fn present_if(is_present: bool) -> Option<&'static str> {
    is_present.then_some("")
}

fn send_label_of(count: usize) -> String {
    format!("Send to {}", count_of(count, "customer", None))
}

#[component]
pub fn QueryBuilder04() -> impl IntoView {
    let query = RwSignal::new(first_query());
    let first_matching = first_query().matching();
    let counted = RwSignal::new(first_matching);
    let is_counting = RwSignal::new(false);
    let letter = RwSignal::new(Letter::Draft);
    Effect::new(move |_| {
        let next = query.read().matching();
        if next == *counted.read_untracked() {
            is_counting.set(false);
            return;
        }
        is_counting.set(true);
        let finish = move || {
            counted.set(next);
            is_counting.set(false);
        };
        let timer = start_timeout(finish, COUNT_MS);
        on_cleanup(move || timer.clear());
    });
    Effect::new(move |_| {
        if *letter.read() != Letter::Sending {
            return;
        }
        let finish = move || {
            let count = counted.read_untracked().len();
            letter.set(Letter::Sent(count));
        };
        let timer = start_timeout(finish, COUNT_MS * 2);
        on_cleanup(move || timer.clear());
    });
    let cannot_send = move || {
        let is_busy = *is_counting.read() || *letter.read() == Letter::Sending;
        let is_wrong = !query.read().is_ready() || counted.read().is_empty();
        is_busy || is_wrong
    };
    let sent_text = move || match *letter.read() {
        Letter::Sent(count) => format!("The letter went to {}", count_of(count, "customer", None)),
        _ => String::new(),
    };
    view! {
        <section aria-label="Who gets the letter" class=cn(&[CARD, "max-w-3xl md:flex-row"])>
            <div class="flex min-w-0 flex-1 flex-col gap-3 p-4">
                <div class="flex flex-col">
                    <h3 class="text-sm font-medium">{SEGMENT_NAME}</h3>
                    <p class="text-muted-foreground text-xs">
                        "Everyone who meets every rule gets the letter."
                    </p>
                </div>
                <For each=move || query.read().children_of(ROOT) key=|id| *id let:id>
                    <RuleRow id=id query=query />
                </For>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    class="w-fit"
                    on_click=move |_: ev::MouseEvent| query.write().add_rule(ROOT, Rule::new(Field::Town))
                >
                    <PlusIcon />
                    "Rule"
                </Button>
            </div>
            <aside
                aria-label="Size of the group"
                class="hairline-t border-border flex flex-col gap-4 p-4 md:hairline-l md:w-64 md:shrink-0 md:border-t-0"
            >
                <div class="flex items-end justify-between gap-2">
                    <p class="text-4xl font-semibold tabular-nums" aria-live="polite">
                        {move || counted.read().len().to_string()}
                    </p>
                    <Show
                        when=move || *is_counting.read()
                        fallback=move || {
                            view! {
                                <p class="text-muted-foreground mb-1 text-xs tabular-nums">
                                    {move || share_text_of(counted.read().len())}
                                </p>
                            }
                        }
                    >
                        <Spinner class="mb-1.5 size-4" label="Counting" />
                    </Show>
                </div>
                <div aria-hidden="true" class="grid grid-cols-12 gap-1 md:grid-cols-6 md:gap-2">
                    <For each=move || 0..CUSTOMERS.len() key=|index| *index let:index>
                        <span data-in=move || present_if(is_in(&counted.read(), index)) class=DOT></span>
                    </For>
                </div>
                <ul aria-label="Towns" class="flex flex-wrap gap-1">
                    <For
                        each=move || towns_in(&counted.read())
                        key=town_text_of
                        let:town
                    >
                        <li
                            class="bg-foreground/[0.05] rounded-full px-2 py-0.5 text-xs tabular-nums"
                        >
                            {town_text_of(&town)}
                        </li>
                    </For>
                    <Show when=move || counted.read().is_empty()>
                        <li class="text-muted-foreground text-xs">
                            "Nobody meets every rule. Remove one to go on."
                        </li>
                    </Show>
                </ul>
                <div class="mt-auto flex flex-col gap-2">
                    <Button
                        class="w-full"
                        disabled=Signal::derive(cannot_send)
                        on_click=move |_: ev::MouseEvent| letter.set(Letter::Sending)
                    >
                        <Show when=move || *letter.read() == Letter::Sending>
                            <Spinner class="size-4" label="Sending" />
                        </Show>
                        {move || send_label_of(counted.read().len())}
                    </Button>
                    <p role="status" class="text-success-foreground min-h-4 text-xs">
                        {move || sent_text()}
                    </p>
                </div>
            </aside>
        </section>
    }
}
