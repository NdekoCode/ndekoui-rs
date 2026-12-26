use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::ClockIcon;

use crate::components::kanban::parts::board::{KanbanBoard, KanbanZone, LANE, LANES, Landing};
use crate::components::kanban::parts::lane_head::LaneHead;
use crate::components::kanban::parts::moves::{Zone, cards_in};
use crate::components::lib::words::count_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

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

fn job_face(id: String) -> AnyView {
    let job = job_of(&id);
    view! {
        <div class="flex flex-col gap-2">
            <div class="min-w-0">
                <p class="truncate font-medium">{job.bike}</p>
                <p class="text-muted-foreground text-xs text-pretty">{job.work}</p>
            </div>
            <div class="text-muted-foreground flex items-center gap-1.5 text-xs">
                <Avatar seed=job.owner class="size-5" />
                <span class="min-w-0 truncate">{job.owner}</span>
                <span class="ms-auto flex shrink-0 items-center gap-1 tabular-nums">
                    <ClockIcon class="size-3" />
                    {job.promised}
                </span>
            </div>
        </div>
    }
    .into_any()
}

#[component]
pub fn Kanban01() -> impl IntoView {
    let zones = RwSignal::new(first_zones());
    let last = RwSignal::new(None::<Landing>);
    let undo = move |_: ev::MouseEvent| {
        if let Some(landing) = last.get_untracked() {
            zones.set(landing.before);
        }
        last.set(None);
    };
    let ready_text = move || zones.with(|zones| ready_text_of(zones));
    let moved_text = move || last.with(|last| moved_text_of(last.as_ref()));
    let lanes = move || {
        let lanes = STAGES.into_iter().map(move |(id, title, color, empty)| {
            let count = Signal::derive(move || zones.with(|zones| cards_in(zones, id).len()));
            view! {
                <KanbanZone
                    id=id
                    empty=empty
                    class=LANE
                    header=move || view! { <LaneHead title=title color=color count=count /> }
                />
            }
        });
        lanes.collect_view()
    };
    view! {
        <section aria-label="Repair board" class=FRAME>
            <div class="flex items-baseline justify-between gap-3 px-1">
                <h3 class="truncate text-sm font-medium">"Harbour Cycles, repairs"</h3>
                <p class="text-muted-foreground shrink-0 text-xs tabular-nums">{ready_text}</p>
            </div>
            <KanbanBoard
                zones=zones
                label_of=|id: String| job_of(&id).bike.to_string()
                zone_label_of=|id: String| stage_label_of(&id).to_string()
                face=job_face
                on_drop=move |landing: Landing| last.set(Some(landing))
            >
                <div class=LANES>{lanes()}</div>
            </KanbanBoard>
            <div class="flex h-8 items-center justify-between gap-3 px-1">
                <p
                    aria-live="polite"
                    class="text-muted-foreground min-w-0 truncate text-xs"
                >
                    {moved_text}
                </p>
                <Show when=move || last.with(Option::is_some)>
                    <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm on_click=undo>
                        "Undo the move"
                    </Button>
                </Show>
            </div>
        </section>
    }
}
