use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;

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
pub fn Sortable03() -> impl IntoView {
    let order = RwSignal::new(RESPONDERS.to_vec());
    let saved = RwSignal::new(RESPONDERS.to_vec());
    let state = RwSignal::new(SaveState::Idle);
    Effect::new(move |_| {
        if state.get() != SaveState::Saving {
            return;
        }
        let timer = start_timeout(
            move || {
                saved.set(order.get_untracked());
                state.set(SaveState::Saved);
            },
            SAVE_MS,
        );
        on_cleanup(move || timer.clear());
    });
    let is_changed = Memo::new(move |_| order.get() != saved.get());
    let is_still = Signal::derive(move || {
        let is_saving = state.get() == SaveState::Saving;
        !is_changed.get() || is_saving
    });
    let render_item = move |responder: Responder| {
        let rank = move || order.with(|order| rank_of(order, responder.name));
        let tone = Signal::derive(move || role_tone_of(rank()));
        view! {
            <div class="flex items-center gap-3 p-2.5">
                <span class="text-muted-foreground w-4 text-center text-xs tabular-nums">
                    {move || rank() + 1}
                </span>
                <Avatar seed=responder.name class="size-8 shrink-0" />
                <div class="min-w-0 flex-1">
                    <p class="truncate text-[13px] font-medium">{responder.name}</p>
                    <p class="text-muted-foreground truncate text-xs">{responder.detail}</p>
                </div>
                <Badge variant=tone>{move || role_of(rank())}</Badge>
            </div>
        }
        .into_any()
    };
    view! {
        <section aria-label="Night calls" class=CARD>
            <div>
                <h3 class="text-sm font-medium">"Who is called at night"</h3>
                <p class="text-muted-foreground text-xs">
                    "From the first person to the last, until somebody answers."
                </p>
            </div>
            <Sortable
                items=order
                aria_label="People to call, in order"
                item_class=ITEM
                on_reorder={move |next: Vec<Responder>| order.set(next)}
                get_key=move |responder: Responder| responder.name.to_string()
                get_label=move |responder: Responder| responder.name.to_string()
                render_item=render_item
            />
            <div class="flex flex-wrap items-center gap-2">
                <p aria-live="polite" class="text-muted-foreground min-w-40 flex-1 text-xs">
                    {move || status_of(state.get(), is_changed.get())}
                </p>
                <Button
                    variant=ButtonVariant::Ghost
                    disabled=is_still
                    on_click=move |_: ev::MouseEvent| order.set(saved.get_untracked())
                >
                    "Discard"
                </Button>
                <Button
                    disabled=is_still
                    on_click=move |_: ev::MouseEvent| state.set(SaveState::Saving)
                >
                    {move || save_label_of(state.get())}
                </Button>
            </div>
        </section>
    }
}
