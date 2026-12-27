use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::CheckIcon;

use crate::components::button::Button;
use crate::components::sortable::Sortable;

use self::parts::looks::CARD;

const WISHES: [&str; 5] = [
    "Open on Mondays",
    "Smaller loaves",
    "A coffee counter",
    "Order from your phone",
    "Bread for the dog",
];

const KEPT: usize = 3;

const PLACES: [&str; 5] = ["First", "Second", "Third", "", ""];

fn first_wishes() -> Vec<&'static str> {
    WISHES.to_vec()
}

fn place_in(wishes: &[&'static str], wish: &str) -> usize {
    let mut places = wishes.iter();
    let found = places.position(|kept| *kept == wish);
    found.unwrap_or_default()
}

fn place_class_of(place: usize) -> &'static str {
    if place < KEPT {
        return "bg-primary text-primary-foreground";
    }
    "bg-foreground/[0.06] text-muted-foreground"
}

fn text_class_of(place: usize) -> &'static str {
    if place < KEPT {
        return "font-medium";
    }
    "text-muted-foreground"
}

fn number_of(place: usize) -> String {
    (place + 1).to_string()
}

fn summary_of(wishes: &[&'static str]) -> String {
    let top = &wishes[..KEPT];
    format!("Your top three: {}.", top.join(", "))
}

const NUMBER: &str = "flex size-6 shrink-0 items-center justify-center rounded-full text-xs font-semibold tabular-nums transition-colors duration-200";

fn wish_row(wish: &'static str, wishes: Signal<Vec<&'static str>>) -> Element {
    rsx! {
        div { class: "flex h-11 min-w-0 flex-1 items-center gap-3 pe-3",
            span { class: cn(&[NUMBER, place_class_of(place_in(&wishes.read(), wish))]),
                {number_of(place_in(&wishes.read(), wish))}
            }
            span {
                class: cn(&["min-w-0 flex-1 truncate text-[13px]", text_class_of(place_in(&wishes.read(), wish))]),
                {wish}
            }
            span { class: "text-muted-foreground text-xs",
                {PLACES[place_in(&wishes.read(), wish)]}
            }
        }
    }
}

#[component]
pub fn Questionnaire04() -> Element {
    let mut wishes = use_signal(first_wishes);
    let mut is_sent = use_signal(|| false);
    let mut reorder = move |next: Vec<&'static str>| {
        wishes.set(next);
        is_sent.set(false);
    };
    rsx! {
        section { aria_label: "Put the wishes in order", class: cn(&[CARD, "max-w-md gap-4 p-5"]),
            div { class: "flex flex-col gap-1",
                h3 { class: "text-base font-semibold text-balance", "What should we do first?" }
                p { class: "text-muted-foreground text-[13px] text-pretty",
                    "Drag the lines, or focus a handle and use the arrow keys. Only the first three count."
                }
            }
            Sortable {
                items: wishes(),
                aria_label: "Wishes in order",
                has_handle: true,
                on_reorder: move |next: Vec<&'static str>| reorder(next),
                get_key: move |wish: &'static str| wish.to_string(),
                get_label: move |wish: &'static str| wish.to_string(),
                render_item: move |wish: &'static str| wish_row(wish, wishes),
            }
            div { class: "flex items-center gap-2",
                p {
                    role: "status",
                    class: "text-muted-foreground min-w-0 flex-1 text-xs text-pretty",
                    {summary_of(&wishes.read())}
                }
                if *is_sent.read() {
                    p { class: "text-success-foreground flex h-9 items-center gap-1.5 text-[13px]",
                        CheckIcon { class: "size-4" }
                        "Sent"
                    }
                } else {
                    Button { onclick: move |_| is_sent.set(true), "Send my order" }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
