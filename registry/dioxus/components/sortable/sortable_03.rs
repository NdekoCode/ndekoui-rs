use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::sortable::Sortable;

const CARD: &str = "bg-card hairline-ring ring-border flex w-full min-w-0 max-w-md flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const ITEM: &str = "bg-background shadow-none";

const SAVE_MS: u64 = 900;

const COVERED: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SaveState {
    Idle,
    Saving,
    Saved,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Responder {
    name: &'static str,
    detail: &'static str,
}

const RESPONDERS: [Responder; 4] = [
    Responder {
        name: "Halima Doru",
        detail: "Answers within 5 minutes",
    },
    Responder {
        name: "Bram Ostrow",
        detail: "Answers within 15 minutes",
    },
    Responder {
        name: "Yuna Castell",
        detail: "Off on Thursday",
    },
    Responder {
        name: "Pieter Lomax",
        detail: "Manager, last resort",
    },
];

fn rank_of(order: &[Responder], name: &str) -> usize {
    let place = order.iter().position(|responder| responder.name == name);
    place.unwrap_or_default()
}

fn role_of(rank: usize) -> &'static str {
    match rank {
        0 => "Called first",
        1 => "After 10 min",
        2 => "After 20 min",
        _ => "After 30 min",
    }
}

fn role_tone_of(rank: usize) -> BadgeVariant {
    if rank < COVERED {
        return BadgeVariant::Info;
    }
    BadgeVariant::Secondary
}

fn status_of(state: SaveState, is_changed: bool) -> &'static str {
    match state {
        SaveState::Saving => "Saving the new order",
        SaveState::Saved if !is_changed => "Saved, it applies to the next call.",
        _ if is_changed => "The new order is not saved yet.",
        _ => "This order applies to tonight.",
    }
}

fn save_label_of(state: SaveState) -> &'static str {
    match state {
        SaveState::Saving => "Saving",
        _ => "Save the order",
    }
}

#[component]
pub fn Sortable03() -> Element {
    let mut order = use_signal(|| RESPONDERS.to_vec());
    let mut saved = use_signal(|| RESPONDERS.to_vec());
    let mut state = use_signal(|| SaveState::Idle);
    use_cleanup_effect(move || {
        if state() != SaveState::Saving {
            return;
        }
        let timer = start_timeout(
            move || {
                saved.set(order.peek().clone());
                state.set(SaveState::Saved);
            },
            SAVE_MS,
        );
        on_cleanup(move || timer.clear());
    });
    let is_changed = *order.read() != *saved.read();
    let is_saving = state() == SaveState::Saving;
    let is_still = !is_changed || is_saving;
    rsx! {
        section { aria_label: "Night calls", class: CARD,
            div {
                h3 { class: "text-sm font-medium", "Who is called at night" }
                p { class: "text-muted-foreground text-xs", "From the first person to the last, until somebody answers." }
            }
            Sortable {
                items: order(),
                aria_label: "People to call, in order",
                item_class: ITEM,
                on_reorder: move |next: Vec<Responder>| order.set(next),
                get_key: move |responder: Responder| responder.name.to_string(),
                get_label: move |responder: Responder| responder.name.to_string(),
                render_item: move |responder: Responder| {
                    let rank = rank_of(&order.read(), responder.name);
                    rsx! {
                        div { class: "flex items-center gap-3 p-2.5",
                            span { class: "text-muted-foreground w-4 text-center text-xs tabular-nums", "{rank + 1}" }
                            Avatar { seed: responder.name, class: "size-8 shrink-0" }
                            div { class: "min-w-0 flex-1",
                                p { class: "truncate text-[13px] font-medium", "{responder.name}" }
                                p { class: "text-muted-foreground truncate text-xs", "{responder.detail}" }
                            }
                            Badge { variant: role_tone_of(rank), "{role_of(rank)}" }
                        }
                    }
                },
            }
            div { class: "flex flex-wrap items-center gap-2",
                p { "aria-live": "polite", class: "text-muted-foreground min-w-40 flex-1 text-xs",
                    "{status_of(state(), is_changed)}"
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    disabled: is_still,
                    onclick: move |_| order.set(saved.cloned()),
                    "Discard"
                }
                Button {
                    disabled: is_still,
                    onclick: move |_| state.set(SaveState::Saving),
                    "{save_label_of(state())}"
                }
            }
        }
    }
}
