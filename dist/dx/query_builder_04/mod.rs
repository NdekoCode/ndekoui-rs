use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::PlusIcon;

use crate::components::words::count_of;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::spinner::Spinner;

use self::parts::controls::{CARD, RuleRow};
use self::parts::fields::{CUSTOMERS, Customer, Field, Rule};
use self::parts::query::{Query, ROOT};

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
pub fn QueryBuilder04() -> Element {
    let mut query = use_signal(first_query);
    let first_matching = first_query().matching();
    let mut counted = use_signal(|| first_matching);
    let mut is_counting = use_signal(|| false);
    let mut letter = use_signal(|| Letter::Draft);
    use_cleanup_effect(move || {
        let next = query.read().matching();
        if next == *counted.peek() {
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
    use_cleanup_effect(move || {
        if *letter.read() != Letter::Sending {
            return;
        }
        let finish = move || {
            let count = counted.peek().len();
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
    rsx! {
        section { aria_label: "Who gets the letter", class: cn(&[CARD, "max-w-3xl md:flex-row"]),
            div { class: "flex min-w-0 flex-1 flex-col gap-3 p-4",
                div { class: "flex flex-col",
                    h3 { class: "text-sm font-medium", {SEGMENT_NAME} }
                    p { class: "text-muted-foreground text-xs",
                        "Everyone who meets every rule gets the letter."
                    }
                }
                for id in query.read().children_of(ROOT) {
                    RuleRow { key: "{id}", id, query }
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    class: "w-fit",
                    onclick: move |_| query.write().add_rule(ROOT, Rule::new(Field::Town)),
                    PlusIcon {}
                    "Rule"
                }
            }
            aside {
                aria_label: "Size of the group",
                class: "hairline-t border-border flex flex-col gap-4 p-4 md:hairline-l md:w-64 md:shrink-0 md:border-t-0",
                div { class: "flex items-end justify-between gap-2",
                    p { class: "text-4xl font-semibold tabular-nums", aria_live: "polite",
                        {counted.read().len().to_string()}
                    }
                    if *is_counting.read() {
                        Spinner { class: "mb-1.5 size-4", label: "Counting" }
                    } else {
                        p { class: "text-muted-foreground mb-1 text-xs tabular-nums",
                            {share_text_of(counted.read().len())}
                        }
                    }
                }
                div { aria_hidden: "true", class: "grid grid-cols-12 gap-1 md:grid-cols-6 md:gap-2",
                    for index in 0..CUSTOMERS.len() {
                        span {
                            key: "{index}",
                            "data-in": present_if(is_in(&counted.read(), index)),
                            class: DOT,
                        }
                    }
                }
                ul { aria_label: "Towns", class: "flex flex-wrap gap-1",
                    for town in towns_in(&counted.read()) {
                        li {
                            key: "{town_text_of(&town)}",
                            class: "bg-foreground/[0.05] rounded-full px-2 py-0.5 text-xs tabular-nums",
                            {town_text_of(&town)}
                        }
                    }
                    if counted.read().is_empty() {
                        li { class: "text-muted-foreground text-xs",
                            "Nobody meets every rule. Remove one to go on."
                        }
                    }
                }
                div { class: "mt-auto flex flex-col gap-2",
                    Button {
                        class: "w-full",
                        disabled: cannot_send(),
                        onclick: move |_| letter.set(Letter::Sending),
                        if *letter.read() == Letter::Sending {
                            Spinner { class: "size-4", label: "Sending" }
                        }
                        {send_label_of(counted.read().len())}
                    }
                    p { role: "status", class: "text-success-foreground min-h-4 text-xs",
                        {sent_text()}
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
