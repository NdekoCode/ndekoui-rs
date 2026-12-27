use leptos::ev;
use leptos::prelude::*;

use crate::components::kanban::parts::board::{KanbanBoard, KanbanZone, LANE, LANES, Landing};
use crate::components::kanban::parts::lane_head::LaneHead;
use crate::components::kanban::parts::moves::{Zone, cards_in, sent_to};
use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::mesh_tile::MeshTile;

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

fn parcel_face(id: String) -> AnyView {
    let parcel = parcel_of(&id);
    view! {
        <div class="flex items-center gap-2.5 pe-6">
            <MeshTile seed=parcel.item class="size-8 shrink-0 rounded-md" />
            <div class="min-w-0">
                <p class="truncate font-medium">{parcel.item}</p>
                <p class="text-muted-foreground truncate text-xs">{parcel.reason}</p>
            </div>
        </div>
    }
    .into_any()
}

#[component]
pub fn Kanban07() -> impl IntoView {
    let zones = RwSignal::new(first_zones());
    let picked = RwSignal::new(first_picked());
    let news = RwSignal::new(String::new());
    let tools = move |id: String| {
        let label = format!("Tick {}", parcel_of(&id).item);
        let own_id = StoredValue::new(id);
        let is_picked =
            Signal::derive(move || own_id.with_value(|id| picked.with(|picked| holds(picked, id))));
        let toggle = move |_: bool| {
            own_id.with_value(|id| picked.update(|picked| *picked = toggled(picked, id)));
        };
        view! {
            <div class="absolute end-2.5 top-2.5 flex">
                <Checkbox
                    checked=is_picked
                    attr:aria-label=label
                    on_checked_change=toggle
                />
            </div>
        }
        .into_any()
    };
    let stack_of = move |id: String| {
        picked.with(|picked| {
            if holds(picked, &id) {
                return picked.len();
            }
            1
        })
    };
    let settle = move |next: Vec<Zone>, id: &str| {
        let count = count_of(picked.with_untracked(Vec::len), "parcel", None);
        let stage = stage_label_of(id);
        zones.set(next);
        news.set(format!("{count} moved to {stage}"));
        picked.set(Vec::new());
    };
    let on_drop = move |landing: Landing| {
        let ticked = picked.get_untracked();
        let is_group = holds(&ticked, &landing.card);
        if !is_group {
            return;
        }
        let next = zones.with_untracked(|zones| gathered(zones, &ticked, &landing));
        settle(next, &landing.to);
    };
    let send = move |id: &'static str| {
        let ticked = picked.get_untracked();
        let next = zones.with_untracked(|zones| all_sent_to(zones, &ticked, id));
        settle(next, id);
    };
    let is_idle = Signal::derive(move || picked.with(Vec::is_empty));
    let lanes = move || {
        let lanes = STAGES.into_iter().map(move |(id, title, color)| {
            let count = Signal::derive(move || zones.with(|zones| cards_in(zones, id).len()));
            view! {
                <KanbanZone
                    id=id
                    empty="No parcel here"
                    class=LANE
                    header=move || view! { <LaneHead title=title color=color count=count /> }
                />
            }
        });
        lanes.collect_view()
    };
    let targets = STAGES.into_iter().map(move |(id, title, _)| {
        view! {
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                disabled=is_idle
                on_click=move |_: ev::MouseEvent| send(id)
            >
                {format!("To {title}")}
            </Button>
        }
    });
    view! {
        <section aria-label="Returns board" class=FRAME>
            <div class="flex items-baseline justify-between gap-3 px-1">
                <h3 class="truncate text-sm font-medium">"Returns, this morning"</h3>
                <p aria-live="polite" class="text-muted-foreground shrink-0 text-xs">
                    {move || news.get()}
                </p>
            </div>
            <KanbanBoard
                zones=zones
                label_of=|id: String| parcel_of(&id).item.to_string()
                zone_label_of=|id: String| stage_label_of(&id).to_string()
                face=parcel_face
                tools=tools
                stack_of=stack_of
                on_drop=on_drop
            >
                <div class=LANES>{lanes()}</div>
            </KanbanBoard>
            <div role="group" aria-label="Ticked parcels" class=BAR>
                <p class="text-[13px] tabular-nums">
                    {move || picked_text_of(picked.with(Vec::len))}
                </p>
                <div class="ms-auto flex flex-wrap items-center gap-1">
                    {targets.collect_view()}
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        disabled=is_idle
                        on_click=move |_: ev::MouseEvent| picked.set(Vec::new())
                    >
                        "Untick all"
                    </Button>
                </div>
            </div>
        </section>
    }
}
