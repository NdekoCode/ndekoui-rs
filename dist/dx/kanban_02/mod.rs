use dioxus::prelude::*;

use crate::components::kanban_02::parts::board::{KanbanBoard, KanbanZone, Landing};
use crate::components::kanban_02::parts::moves::{Zone, cards_in};
use crate::components::avatar::Avatar;

const FRAME: &str = "bg-background hairline-ring ring-border flex w-full min-w-0 max-w-4xl flex-col gap-3 rounded-2xl p-3";

const GRID: &str =
    "grid min-w-[42rem] grid-cols-[8.5rem_repeat(3,minmax(0,1fr))] items-stretch gap-2 p-1";

const COOKS: [(&str, &str); 3] = [
    ("mira", "Mira Oduya"),
    ("idris", "Idris Vale"),
    ("sana", "Sana Koch"),
];

const STAGES: [(&str, &str); 3] = [
    ("prepare", "To prepare"),
    ("cook", "On the stove"),
    ("plate", "Plated"),
];

const EVENING_MINUTES: u32 = 90;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Dish {
    id: &'static str,
    name: &'static str,
    guests: u32,
    minutes: u32,
}

const DISHES: [Dish; 7] = [
    Dish {
        id: "dish-1",
        name: "Beetroot tartare",
        guests: 80,
        minutes: 40,
    },
    Dish {
        id: "dish-2",
        name: "Smoked trout",
        guests: 64,
        minutes: 35,
    },
    Dish {
        id: "dish-3",
        name: "Barley risotto",
        guests: 80,
        minutes: 55,
    },
    Dish {
        id: "dish-4",
        name: "Roast carrots",
        guests: 80,
        minutes: 30,
    },
    Dish {
        id: "dish-5",
        name: "Children's pasta",
        guests: 11,
        minutes: 15,
    },
    Dish {
        id: "dish-6",
        name: "Almond cake",
        guests: 80,
        minutes: 45,
    },
    Dish {
        id: "dish-7",
        name: "Poached pears",
        guests: 24,
        minutes: 25,
    },
];

fn first_zones() -> Vec<Zone> {
    vec![
        Zone::new("mira:prepare", &["dish-4"]),
        Zone::new("mira:cook", &["dish-3"]),
        Zone::new("mira:plate", &["dish-1"]),
        Zone::new("idris:prepare", &["dish-5"]),
        Zone::new("idris:cook", &["dish-2"]),
        Zone::new("idris:plate", &[]),
        Zone::new("sana:prepare", &["dish-7"]),
        Zone::new("sana:cook", &["dish-6"]),
        Zone::new("sana:plate", &[]),
    ]
}

fn dish_of(id: &str) -> Dish {
    let found = DISHES.into_iter().find(|dish| dish.id == id);
    found.unwrap_or(DISHES[0])
}

fn cell_of(cook: &str, stage: &str) -> String {
    format!("{cook}:{stage}")
}

fn parts_of(cell: &str) -> (&'static str, &'static str) {
    let (cook, stage) = cell.split_once(':').unwrap_or_default();
    let cook = COOKS.into_iter().find(|listed| listed.0 == cook);
    let stage = STAGES.into_iter().find(|listed| listed.0 == stage);
    let cook = cook.map(|cook| cook.1).unwrap_or_default();
    let stage = stage.map(|stage| stage.1).unwrap_or_default();
    (cook, stage)
}

fn cell_label_of(cell: &str) -> String {
    let (cook, stage) = parts_of(cell);
    format!("{cook}, {stage}")
}

fn minutes_left_of(zones: &[Zone], cook: &str) -> u32 {
    let open = ["prepare", "cook"].map(|stage| cards_in(zones, &cell_of(cook, stage)));
    let dishes = open.concat();
    dishes.iter().map(|id| dish_of(id).minutes).sum()
}

fn load_text_of(minutes: u32) -> String {
    match minutes {
        0 => "Free now".to_string(),
        _ => format!("{minutes} min left"),
    }
}

fn load_tone_of(minutes: u32) -> &'static str {
    let is_late = minutes > EVENING_MINUTES;
    if is_late {
        return "text-warning-foreground text-xs tabular-nums transition-colors duration-150";
    }
    "text-muted-foreground text-xs tabular-nums transition-colors duration-150"
}

fn news_of(landing: Option<&Landing>) -> String {
    let Some(landing) = landing else {
        return "Move a dish down to hand it to another cook.".to_string();
    };
    let dish = dish_of(&landing.card).name;
    let (cook, stage) = parts_of(&landing.to);
    format!("{dish}: {cook}, {stage}")
}

fn dish_face(id: String) -> Element {
    let dish = dish_of(&id);
    rsx! {
        p { class: "truncate font-medium", "{dish.name}" }
        p { class: "text-muted-foreground flex justify-between gap-2 text-xs tabular-nums",
            span { "{dish.guests} plates" }
            span { "{dish.minutes} min" }
        }
    }
}

#[component]
pub fn Kanban02() -> Element {
    let zones = use_signal(first_zones);
    let mut last = use_signal(|| None::<Landing>);
    let label_of = use_callback(|id: String| dish_of(&id).name.to_string());
    let zone_label_of = use_callback(|id: String| cell_label_of(&id));
    let face = use_callback(dish_face);
    let on_drop = use_callback(move |landing: Landing| last.set(Some(landing)));
    let news = news_of(last.read().as_ref());
    rsx! {
        section { aria_label: "Kitchen board", class: FRAME,
            div { class: "px-1",
                h3 { class: "text-sm font-medium", "Saturday wedding, kitchen" }
                p { "aria-live": "polite", class: "text-muted-foreground truncate text-xs", "{news}" }
            }
            KanbanBoard { zones, label_of, zone_label_of, face, on_drop,
                div { class: "overflow-x-auto overscroll-x-contain",
                    div { class: GRID,
                        span {}
                        for (id , title) in STAGES {
                            h4 { key: "{id}", class: "text-muted-foreground px-2 text-xs font-medium", "{title}" }
                        }
                        for (cook , name) in COOKS {
                            div { key: "{cook}", class: "contents",
                                div { class: "flex min-w-0 flex-col gap-1.5 px-1 py-2",
                                    Avatar { seed: name, class: "size-7" }
                                    p { class: "truncate text-[13px] font-medium", "{name}" }
                                    p { class: load_tone_of(minutes_left_of(&zones.read(), cook)),
                                        "{load_text_of(minutes_left_of(&zones.read(), cook))}"
                                    }
                                }
                                for (stage , title) in STAGES {
                                    KanbanZone {
                                        key: "{stage}",
                                        id: cell_of(cook, stage),
                                        empty: "Nothing {title.to_lowercase()}",
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
