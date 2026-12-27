use dioxus::prelude::*;
use ndekoui_dioxus::icons::ClockIcon;

use crate::components::kanban_01::parts::board::{KanbanBoard, KanbanZone, LANE, LANES, Landing};
use crate::components::kanban_01::parts::lane_head::LaneHead;
use crate::components::kanban_01::parts::moves::{Zone, cards_in};
use crate::components::words::count_of;
use crate::components::avatar::Avatar;
use crate::components::button::{Button, ButtonSize, ButtonVariant};

const FRAME: &str = "bg-background hairline-ring ring-border flex w-full min-w-0 max-w-4xl flex-col gap-3 rounded-2xl p-3";

#[derive(Clone, Copy, Debug, PartialEq)]
struct Job {
    id: &'static str,
    bike: &'static str,
    work: &'static str,
    owner: &'static str,
    promised: &'static str,
}

const JOBS: [Job; 7] = [
    Job {
        id: "job-1",
        bike: "Green city bike",
        work: "Brake pads and a new cable",
        owner: "Tove Lind",
        promised: "Today, 17:00",
    },
    Job {
        id: "job-2",
        bike: "Folding bike",
        work: "Hinge is loose",
        owner: "Omar Sall",
        promised: "Tomorrow",
    },
    Job {
        id: "job-3",
        bike: "Cargo bike with box",
        work: "Puncture, back wheel",
        owner: "Ines Rocha",
        promised: "Today, 15:30",
    },
    Job {
        id: "job-4",
        bike: "Road bike, 56 cm",
        work: "Gears jump under load",
        owner: "Kai Brandt",
        promised: "Thursday",
    },
    Job {
        id: "job-5",
        bike: "Child's bike, red",
        work: "Raise the saddle, check chain",
        owner: "Lena Moss",
        promised: "Friday",
    },
    Job {
        id: "job-6",
        bike: "Touring bike",
        work: "Full service",
        owner: "Per Holm",
        promised: "Ready since Monday",
    },
    Job {
        id: "job-7",
        bike: "Old tandem",
        work: "New tyres, both wheels",
        owner: "Ana Vidal",
        promised: "Friday",
    },
];

const STAGES: [(&str, &str, &str, &str); 3] = [
    ("waiting", "Waiting", "var(--series-3)", "Nobody is waiting"),
    (
        "stand",
        "On the stand",
        "var(--series-1)",
        "The stand is free",
    ),
    ("ready", "Ready", "var(--series-2)", "Nothing to pick up"),
];

fn first_zones() -> Vec<Zone> {
    vec![
        Zone::new("waiting", &["job-2", "job-4", "job-5", "job-7"]),
        Zone::new("stand", &["job-1", "job-3"]),
        Zone::new("ready", &["job-6"]),
    ]
}

fn job_of(id: &str) -> Job {
    let found = JOBS.into_iter().find(|job| job.id == id);
    found.unwrap_or(JOBS[0])
}

fn stage_label_of(id: &str) -> &'static str {
    let found = STAGES.into_iter().find(|stage| stage.0 == id);
    found.map(|stage| stage.1).unwrap_or_default()
}

fn ready_text_of(zones: &[Zone]) -> String {
    let count = cards_in(zones, "ready").len();
    match count {
        0 => "No bike to pick up".to_string(),
        _ => format!("{} to pick up", count_of(count, "bike", None)),
    }
}

fn moved_text_of(landing: Option<&Landing>) -> String {
    let Some(landing) = landing else {
        return "Drag a card, or focus it and press Space.".to_string();
    };
    let bike = job_of(&landing.card).bike;
    let stage = stage_label_of(&landing.to);
    format!("{bike}: {stage}")
}

fn job_face(id: String) -> Element {
    let job = job_of(&id);
    rsx! {
        div { class: "flex flex-col gap-2",
            div { class: "min-w-0",
                p { class: "truncate font-medium", "{job.bike}" }
                p { class: "text-muted-foreground text-xs text-pretty", "{job.work}" }
            }
            div { class: "text-muted-foreground flex items-center gap-1.5 text-xs",
                Avatar { seed: job.owner, class: "size-5" }
                span { class: "min-w-0 truncate", "{job.owner}" }
                span { class: "ms-auto flex shrink-0 items-center gap-1 tabular-nums",
                    ClockIcon { class: "size-3" }
                    "{job.promised}"
                }
            }
        }
    }
}

#[component]
pub fn Kanban01() -> Element {
    let mut zones = use_signal(first_zones);
    let mut last = use_signal(|| None::<Landing>);
    let label_of = use_callback(|id: String| job_of(&id).bike.to_string());
    let zone_label_of = use_callback(|id: String| stage_label_of(&id).to_string());
    let face = use_callback(job_face);
    let on_drop = use_callback(move |landing: Landing| last.set(Some(landing)));
    let undo = move |_: MouseEvent| {
        if let Some(landing) = last.take() {
            zones.set(landing.before);
        }
    };
    let ready_text = ready_text_of(&zones.read());
    let moved_text = moved_text_of(last.read().as_ref());
    let has_last = last.read().is_some();
    rsx! {
        section { aria_label: "Repair board", class: FRAME,
            div { class: "flex items-baseline justify-between gap-3 px-1",
                h3 { class: "truncate text-sm font-medium", "Harbour Cycles, repairs" }
                p { class: "text-muted-foreground shrink-0 text-xs tabular-nums", "{ready_text}" }
            }
            KanbanBoard { zones, label_of, zone_label_of, face, on_drop,
                div { class: LANES,
                    for (id , title , color , empty) in STAGES {
                        KanbanZone {
                            key: "{id}",
                            id,
                            empty,
                            class: LANE,
                            header: rsx! {
                                LaneHead { title, color, count: cards_in(&zones.read(), id).len() }
                            },
                        }
                    }
                }
            }
            div { class: "flex h-8 items-center justify-between gap-3 px-1",
                p { "aria-live": "polite", class: "text-muted-foreground min-w-0 truncate text-xs", "{moved_text}" }
                if has_last {
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: undo,
                        "Undo the move"
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
