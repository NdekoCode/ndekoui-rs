use dioxus::prelude::*;

use crate::components::kanban_07::parts::board::{KanbanBoard, KanbanZone, LANE, LANES, Landing};
use crate::components::kanban_07::parts::lane_head::LaneHead;
use crate::components::kanban_07::parts::moves::{Zone, cards_in, sent_to};
use crate::components::words::count_of;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::checkbox::Checkbox;
use crate::components::mesh_tile::MeshTile;

const FRAME: &str = "bg-background hairline-ring ring-border flex w-full min-w-0 max-w-4xl flex-col gap-3 rounded-2xl p-3";

const BAR: &str = "bg-card hairline-ring ring-border flex min-h-11 flex-wrap items-center gap-2 rounded-xl px-3 py-1.5";

#[derive(Clone, Copy, Debug, PartialEq)]
struct Parcel {
    id: &'static str,
    item: &'static str,
    reason: &'static str,
}

const PARCELS: [Parcel; 8] = [
    Parcel {
        id: "return-1",
        item: "Pocket watch",
        reason: "Colour is darker than shown",
    },
    Parcel {
        id: "return-2",
        item: "Typewriter",
        reason: "Arrived with a bent key",
    },
    Parcel {
        id: "return-3",
        item: "Printed scarf",
        reason: "Too short",
    },
    Parcel {
        id: "return-4",
        item: "Enamel mug",
        reason: "The rim is chipped",
    },
    Parcel {
        id: "return-5",
        item: "Rain jacket, L",
        reason: "Too large",
    },
    Parcel {
        id: "return-6",
        item: "E-reader",
        reason: "Ordered twice",
    },
    Parcel {
        id: "return-7",
        item: "Wall clock",
        reason: "Does not start",
    },
    Parcel {
        id: "return-8",
        item: "Canvas backpack",
        reason: "Changed their mind",
    },
];

const STAGES: [(&str, &str, &str); 3] = [
    ("arrived", "Arrived", "var(--series-3)"),
    ("checked", "Checked", "var(--series-1)"),
    ("refunded", "Refunded", "var(--series-2)"),
];

fn first_zones() -> Vec<Zone> {
    vec![
        Zone::new(
            "arrived",
            &["return-1", "return-2", "return-3", "return-5", "return-8"],
        ),
        Zone::new("checked", &["return-4", "return-6"]),
        Zone::new("refunded", &["return-7"]),
    ]
}

fn first_picked() -> Vec<String> {
    vec!["return-3".to_string(), "return-5".to_string()]
}

fn parcel_of(id: &str) -> Parcel {
    let found = PARCELS.into_iter().find(|parcel| parcel.id == id);
    found.unwrap_or(PARCELS[0])
}

fn stage_label_of(id: &str) -> &'static str {
    let found = STAGES.into_iter().find(|stage| stage.0 == id);
    found.map(|stage| stage.1).unwrap_or_default()
}

fn holds(picked: &[String], id: &str) -> bool {
    picked.iter().any(|listed| listed == id)
}

fn toggled(picked: &[String], id: &str) -> Vec<String> {
    let mut next = picked.to_vec();
    if holds(picked, id) {
        next.retain(|listed| listed != id);
        return next;
    }
    next.push(id.to_string());
    next
}

fn in_board_order(zones: &[Zone], picked: &[String]) -> Vec<String> {
    let cards = zones.iter().flat_map(|zone| zone.cards.clone());
    cards.filter(|card| holds(picked, card)).collect()
}

fn all_sent_to(zones: &[Zone], picked: &[String], id: &str) -> Vec<Zone> {
    let mut next = zones.to_vec();
    for card in in_board_order(zones, picked) {
        next = sent_to(&next, &card, id);
    }
    next
}

fn gathered(zones: &[Zone], picked: &[String], landing: &Landing) -> Vec<Zone> {
    let mut followers = in_board_order(&landing.before, picked);
    followers.retain(|card| *card != landing.card);
    let mut next = zones.to_vec();
    for zone in &mut next {
        zone.cards.retain(|card| !followers.contains(card));
    }
    let Some(zone) = next.iter_mut().find(|zone| zone.id == landing.to) else {
        return next;
    };
    let lead = zone.cards.iter().position(|card| *card == landing.card);
    let after = lead.map(|lead| lead + 1).unwrap_or_default();
    let rest = zone.cards.split_off(after);
    zone.cards.extend(followers);
    zone.cards.extend(rest);
    next
}

fn picked_text_of(count: usize) -> String {
    match count {
        0 => "Tick parcels to move several at once".to_string(),
        _ => format!("{} ticked", count_of(count, "parcel", None)),
    }
}

#[component]
fn ParcelFace(parcel: Parcel) -> Element {
    rsx! {
        div { class: "flex items-center gap-2.5 pe-6",
            MeshTile { seed: parcel.item, class: "size-8 shrink-0 rounded-md" }
            div { class: "min-w-0",
                p { class: "truncate font-medium", "{parcel.item}" }
                p { class: "text-muted-foreground truncate text-xs", "{parcel.reason}" }
            }
        }
    }
}

#[component]
pub fn Kanban07() -> Element {
    let mut zones = use_signal(first_zones);
    let mut picked = use_signal(first_picked);
    let mut news = use_signal(String::new);
    let label_of = use_callback(|id: String| parcel_of(&id).item.to_string());
    let zone_label_of = use_callback(|id: String| stage_label_of(&id).to_string());
    let face = use_callback(|id: String| {
        rsx! {
            ParcelFace { parcel: parcel_of(&id) }
        }
    });
    let tools = use_callback(move |id: String| {
        let label = format!("Tick {}", parcel_of(&id).item);
        let is_picked = holds(&picked.read(), &id);
        rsx! {
            div { class: "absolute end-2.5 top-2.5 flex",
                Checkbox {
                    checked: is_picked,
                    aria_label: label,
                    on_checked_change: move |_: bool| {
                        let next = toggled(&picked.peek(), &id);
                        picked.set(next);
                    },
                }
            }
        }
    });
    let stack_of = use_callback(move |id: String| {
        let picked = picked.read();
        if holds(&picked, &id) {
            return picked.len();
        }
        1
    });
    let on_drop = use_callback(move |landing: Landing| {
        let is_group = holds(&picked.peek(), &landing.card);
        if !is_group {
            return;
        }
        let next = gathered(&zones.peek(), &picked.peek(), &landing);
        let count = count_of(picked.peek().len(), "parcel", None);
        let stage = stage_label_of(&landing.to);
        zones.set(next);
        news.set(format!("{count} moved to {stage}"));
        picked.set(Vec::new());
    });
    let mut send = move |id: &'static str| {
        let next = all_sent_to(&zones.peek(), &picked.peek(), id);
        let count = count_of(picked.peek().len(), "parcel", None);
        let stage = stage_label_of(id);
        zones.set(next);
        news.set(format!("{count} moved to {stage}"));
        picked.set(Vec::new());
    };
    let count = picked.read().len();
    let is_idle = count == 0;
    rsx! {
        section { aria_label: "Returns board", class: FRAME,
            div { class: "flex items-baseline justify-between gap-3 px-1",
                h3 { class: "truncate text-sm font-medium", "Returns, this morning" }
                p { "aria-live": "polite", class: "text-muted-foreground shrink-0 text-xs", "{news}" }
            }
            KanbanBoard { zones, label_of, zone_label_of, face, tools, stack_of, on_drop,
                div { class: LANES,
                    for (id , title , color) in STAGES {
                        KanbanZone {
                            key: "{id}",
                            id,
                            empty: "No parcel here",
                            class: LANE,
                            header: rsx! {
                                LaneHead { title, color, count: cards_in(&zones.read(), id).len() }
                            },
                        }
                    }
                }
            }
            div { role: "group", aria_label: "Ticked parcels", class: BAR,
                p { class: "text-[13px] tabular-nums", "{picked_text_of(count)}" }
                div { class: "ms-auto flex flex-wrap items-center gap-1",
                    for (id , title , _) in STAGES {
                        Button {
                            key: "{id}",
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            disabled: is_idle,
                            onclick: move |_| send(id),
                            "To {title}"
                        }
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        disabled: is_idle,
                        onclick: move |_| picked.set(Vec::new()),
                        "Untick all"
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
