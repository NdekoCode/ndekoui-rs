use dioxus::prelude::*;
use ndekoui_dioxus::icons::{MinusIcon, PlusIcon};

use crate::components::kanban_03::parts::board::{KanbanBoard, KanbanZone, LANE, LANES, Landing};
use crate::components::kanban_03::parts::lane_head::LaneHead;
use crate::components::kanban_03::parts::moves::{Zone, cards_in};
use crate::components::button::{Button, ButtonSize, ButtonVariant};

const FRAME: &str = "bg-background hairline-ring ring-border flex w-full min-w-0 max-w-5xl flex-col gap-3 rounded-2xl p-3";

const HIGHEST_LIMIT: usize = 6;

const CALM_LINE: &str = "A machine only takes as many jobs as its limit.";

#[derive(Clone, Copy, Debug, PartialEq)]
struct Job {
    id: &'static str,
    name: &'static str,
    sheets: &'static str,
    paper: &'static str,
}

const JOBS: [Job; 8] = [
    Job {
        id: "print-1",
        name: "Museum floor plan",
        sheets: "2,000 sheets",
        paper: "Matt, 135 g",
    },
    Job {
        id: "print-2",
        name: "Seed catalogue",
        sheets: "850 sheets",
        paper: "Uncoated, 90 g",
    },
    Job {
        id: "print-3",
        name: "Theatre poster",
        sheets: "300 sheets",
        paper: "Gloss, 170 g",
    },
    Job {
        id: "print-4",
        name: "Ferry timetable",
        sheets: "4,200 sheets",
        paper: "Recycled, 80 g",
    },
    Job {
        id: "print-5",
        name: "Wine labels",
        sheets: "1,100 sheets",
        paper: "Adhesive, laid",
    },
    Job {
        id: "print-6",
        name: "Postcards, set of six",
        sheets: "600 sheets",
        paper: "Board, 300 g",
    },
    Job {
        id: "print-7",
        name: "School yearbook",
        sheets: "1,400 sheets",
        paper: "Silk, 115 g",
    },
    Job {
        id: "print-8",
        name: "Menu cards",
        sheets: "120 sheets",
        paper: "Cotton, 250 g",
    },
];

const STAGES: [(&str, &str, &str); 4] = [
    ("queue", "Queue", "var(--series-3)"),
    ("press", "Press", "var(--series-1)"),
    ("cutting", "Cutting", "var(--series-4)"),
    ("packed", "Packed", "var(--series-2)"),
];

type Limits = [Option<usize>; 4];

const FIRST_LIMITS: Limits = [None, Some(2), Some(2), None];

fn first_zones() -> Vec<Zone> {
    vec![
        Zone::new("queue", &["print-3", "print-4", "print-8"]),
        Zone::new("press", &["print-1", "print-7"]),
        Zone::new("cutting", &["print-5"]),
        Zone::new("packed", &["print-2", "print-6"]),
    ]
}

fn job_of(id: &str) -> Job {
    let found = JOBS.into_iter().find(|job| job.id == id);
    found.unwrap_or(JOBS[0])
}

fn stage_index_of(id: &str) -> usize {
    let index = STAGES.iter().position(|stage| stage.0 == id);
    index.unwrap_or_default()
}

fn has_room(zones: &[Zone], limits: Limits, id: &str) -> bool {
    let Some(limit) = limits[stage_index_of(id)] else {
        return true;
    };
    cards_in(zones, id).len() < limit
}

fn refusal_of(limits: Limits, card: &str, id: &str) -> String {
    let index = stage_index_of(id);
    let title = STAGES[index].1;
    let limit = limits[index].unwrap_or_default();
    let name = job_of(card).name;
    format!(
        "{name} stays where it was. {title} is full at {limit}: finish a job there or raise its limit."
    )
}

fn changed_limits(limits: Limits, index: usize, is_raised: bool) -> Limits {
    let mut next = limits;
    let Some(limit) = limits[index] else {
        return next;
    };
    let mut wanted = limit.saturating_sub(1);
    if is_raised {
        wanted = limit + 1;
    }
    next[index] = Some(wanted.clamp(1, HIGHEST_LIMIT));
    next
}

fn news_tone_of(is_refusal: bool) -> &'static str {
    if is_refusal {
        return "text-destructive-ink min-h-8 px-1 text-xs text-pretty";
    }
    "text-muted-foreground min-h-8 px-1 text-xs text-pretty"
}

fn job_face(id: String) -> Element {
    let job = job_of(&id);
    rsx! {
        p { class: "truncate font-medium", "{job.name}" }
        p { class: "text-muted-foreground truncate text-xs tabular-nums", "{job.sheets}" }
        p { class: "text-muted-foreground truncate text-xs", "{job.paper}" }
    }
}

#[component]
fn LimitButtons(title: &'static str, limit: usize, on_change: EventHandler<bool>) -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            size: ButtonSize::IconSm,
            aria_label: "Lower the limit of {title}",
            disabled: limit == 1,
            focusable_when_disabled: true,
            onclick: move |_| on_change.call(false),
            MinusIcon {}
        }
        Button {
            variant: ButtonVariant::Ghost,
            size: ButtonSize::IconSm,
            aria_label: "Raise the limit of {title}",
            disabled: limit == HIGHEST_LIMIT,
            focusable_when_disabled: true,
            onclick: move |_| on_change.call(true),
            PlusIcon {}
        }
    }
}

#[component]
pub fn Kanban03() -> Element {
    let zones = use_signal(first_zones);
    let mut limits = use_signal(|| FIRST_LIMITS);
    let mut refusal = use_signal(|| None::<String>);
    let label_of = use_callback(|id: String| job_of(&id).name.to_string());
    let zone_label_of = use_callback(|id: String| STAGES[stage_index_of(&id)].1.to_string());
    let face = use_callback(job_face);
    let accepts =
        use_callback(move |(_, id): (String, String)| has_room(&zones.peek(), *limits.peek(), &id));
    let on_refuse = use_callback(move |(card, id): (String, String)| {
        let text = refusal_of(*limits.peek(), &card, &id);
        refusal.set(Some(text));
    });
    let on_drop = use_callback(move |_: Landing| refusal.set(None));
    let news = refusal().unwrap_or_else(|| CALM_LINE.to_string());
    let is_refusal = refusal.read().is_some();
    rsx! {
        section { aria_label: "Print shop board", class: FRAME,
            h3 { class: "px-1 text-sm font-medium", "Print room, week 19" }
            KanbanBoard { zones, label_of, zone_label_of, face, accepts, on_refuse, on_drop,
                div { class: LANES,
                    for (index , (id , title , color)) in STAGES.into_iter().enumerate() {
                        KanbanZone {
                            key: "{id}",
                            id,
                            empty: "No job here",
                            class: LANE,
                            header: rsx! {
                                LaneHead {
                                    title,
                                    color,
                                    count: cards_in(&zones.read(), id).len(),
                                    limit: limits()[index],
                                    if let Some(limit) = limits()[index] {
                                        LimitButtons {
                                            title,
                                            limit,
                                            on_change: move |is_raised: bool| {
                                                let next = changed_limits(limits(), index, is_raised);
                                                limits.set(next);
                                                refusal.set(None);
                                            },
                                        }
                                    }
                                }
                            },
                        }
                    }
                }
            }
            p { "aria-live": "polite", class: news_tone_of(is_refusal), "{news}" }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
