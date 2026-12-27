use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronsLeftIcon, ChevronsRightIcon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::kanban_05::parts::board::{KanbanBoard, KanbanZone, LANE, LANES, Landing};
use crate::components::kanban_05::parts::lane_head::LaneHead;
use crate::components::kanban_05::parts::moves::{Zone, cards_in};
use crate::components::avatar::Avatar;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::page_moves::focus_on;

const FRAME: &str = "bg-background hairline-ring ring-border flex w-full min-w-0 max-w-5xl flex-col gap-3 rounded-2xl p-3";

const FOLDED_LANE: &str = "min-h-64 w-11 shrink-0 snap-start p-1";

const UNFOLD: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 flex min-h-62 w-full flex-1 cursor-pointer flex-col items-center gap-2 rounded-lg py-2 text-[13px] transition-colors duration-150 outline-none focus-visible:ring-[3px]";

#[derive(Clone, Copy, Debug, PartialEq)]
struct Person {
    id: &'static str,
    name: &'static str,
    detail: &'static str,
    since: &'static str,
}

const PEOPLE: [Person; 9] = [
    Person {
        id: "person-1",
        name: "Yara Conti",
        detail: "Ran a bakery for six years",
        since: "2 days",
    },
    Person {
        id: "person-2",
        name: "Bram Kessel",
        detail: "Night shifts are fine",
        since: "4 days",
    },
    Person {
        id: "person-3",
        name: "Adaeze Nwosu",
        detail: "Trial shift on Thursday",
        since: "1 day",
    },
    Person {
        id: "person-4",
        name: "Finn Aalto",
        detail: "Weekends only",
        since: "6 days",
    },
    Person {
        id: "person-5",
        name: "Rosa Iglesias",
        detail: "Offer sent, answers Friday",
        since: "3 days",
    },
    Person {
        id: "person-6",
        name: "Milo Petrov",
        detail: "Took another job",
        since: "2 weeks",
    },
    Person {
        id: "person-7",
        name: "Greta Holst",
        detail: "Starts on 1 June",
        since: "5 days",
    },
    Person {
        id: "person-8",
        name: "Sami Rahal",
        detail: "Ask again in autumn",
        since: "3 weeks",
    },
    Person {
        id: "person-9",
        name: "Wen Zhao",
        detail: "Second talk with the chef",
        since: "1 day",
    },
];

const STAGES: [(&str, &str, &str); 5] = [
    ("new", "New", "var(--series-3)"),
    ("talk", "Talking", "var(--series-1)"),
    ("offer", "Offer", "var(--series-4)"),
    ("hired", "Hired", "var(--series-2)"),
    ("later", "Not now", "var(--series-5)"),
];

fn first_zones() -> Vec<Zone> {
    vec![
        Zone::new("new", &["person-1", "person-4", "person-2"]),
        Zone::new("talk", &["person-3", "person-9"]),
        Zone::new("offer", &["person-5"]),
        Zone::new("hired", &["person-7"]),
        Zone::new("later", &["person-6", "person-8"]),
    ]
}

fn first_folded() -> Vec<String> {
    vec!["hired".to_string(), "later".to_string()]
}

fn person_of(id: &str) -> Person {
    let found = PEOPLE.into_iter().find(|person| person.id == id);
    found.unwrap_or(PEOPLE[0])
}

fn stage_label_of(id: &str) -> &'static str {
    let found = STAGES.into_iter().find(|stage| stage.0 == id);
    found.map(|stage| stage.1).unwrap_or_default()
}

fn holds(folded: &[String], id: &str) -> bool {
    folded.iter().any(|listed| listed == id)
}

fn lane_class_of(is_folded: bool) -> &'static str {
    if is_folded {
        return FOLDED_LANE;
    }
    LANE
}

fn news_of(landing: Option<&Landing>) -> String {
    let Some(landing) = landing else {
        return "A folded column opens when a card is dragged over it.".to_string();
    };
    let name = person_of(&landing.card).name;
    let stage = stage_label_of(&landing.to);
    format!("{name} is now in {stage}.")
}

fn person_face(id: String) -> Element {
    let person = person_of(&id);
    rsx! {
        div { class: "flex items-center gap-2",
            Avatar { seed: person.name, class: "size-7 shrink-0" }
            div { class: "min-w-0 flex-1",
                p { class: "flex items-baseline justify-between gap-2",
                    span { class: "truncate font-medium", "{person.name}" }
                    span { class: "text-muted-foreground shrink-0 text-xs tabular-nums", "{person.since}" }
                }
                p { class: "text-muted-foreground truncate text-xs", "{person.detail}" }
            }
        }
    }
}

fn fold_id_of(base: &str, id: &str) -> String {
    format!("{base}-{id}")
}

#[component]
fn FoldingHead(
    id: String,
    title: &'static str,
    color: &'static str,
    count: usize,
    is_folded: bool,
    on_fold: EventHandler<bool>,
) -> Element {
    if is_folded {
        return rsx! {
            button {
                id,
                r#type: "button",
                aria_expanded: "false",
                aria_label: "Open {title}, {count} inside",
                class: UNFOLD,
                onclick: move |_| on_fold.call(false),
                ChevronsRightIcon { class: "size-4 shrink-0" }
                span { "aria-hidden": "true", class: "text-xs tabular-nums", "{count}" }
                span { "aria-hidden": "true", class: "font-medium [writing-mode:vertical-rl]", "{title}" }
            }
        };
    }
    rsx! {
        LaneHead { title, color, count,
            Button {
                id,
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_expanded: "true",
                aria_label: "Fold {title}",
                onclick: move |_| on_fold.call(true),
                ChevronsLeftIcon {}
            }
        }
    }
}

#[component]
pub fn Kanban05() -> Element {
    let id = use_id();
    let base = use_signal(|| id);
    let zones = use_signal(first_zones);
    let mut folded = use_signal(first_folded);
    let mut last = use_signal(|| None::<Landing>);
    let label_of = use_callback(|id: String| person_of(&id).name.to_string());
    let zone_label_of = use_callback(|id: String| stage_label_of(&id).to_string());
    let face = use_callback(person_face);
    let on_target = use_callback(move |id: String| {
        if holds(&folded.peek(), &id) {
            folded.write().retain(|listed| *listed != id);
        }
    });
    let on_drop = use_callback(move |landing: Landing| last.set(Some(landing)));
    let mut fold = move |id: &'static str, wants_fold: bool| {
        focus_on(&fold_id_of(&base.peek(), id));
        if wants_fold {
            folded.write().push(id.to_string());
            return;
        }
        folded.write().retain(|listed| listed != id);
    };
    let news = news_of(last.read().as_ref());
    rsx! {
        section { aria_label: "Hiring board", class: FRAME,
            div { class: "px-1",
                h3 { class: "text-sm font-medium", "Kitchen porter, two places" }
                p { "aria-live": "polite", class: "text-muted-foreground text-xs text-pretty", "{news}" }
            }
            KanbanBoard { zones, label_of, zone_label_of, face, on_target, on_drop,
                div { class: cn(&[LANES, "items-stretch"]),
                    for (id , title , color) in STAGES {
                        KanbanZone {
                            key: "{id}",
                            id,
                            empty: "Nobody here",
                            is_folded: holds(&folded.read(), id),
                            class: lane_class_of(holds(&folded.read(), id)),
                            header: rsx! {
                                FoldingHead {
                                    id: fold_id_of(&base.peek(), id),
                                    title,
                                    color,
                                    count: cards_in(&zones.read(), id).len(),
                                    is_folded: holds(&folded.read(), id),
                                    on_fold: move |wants_fold: bool| fold(id, wants_fold),
                                }
                            },
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
