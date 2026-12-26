use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronsLeftIcon, ChevronsRightIcon};
use ndekoui_leptos::{cn, use_id};

use crate::components::kanban::parts::board::{KanbanBoard, KanbanZone, LANE, LANES, Landing};
use crate::components::kanban::parts::lane_head::LaneHead;
use crate::components::kanban::parts::moves::{Zone, cards_in};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::page_moves::focus_on;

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

fn person_face(id: String) -> AnyView {
    let person = person_of(&id);
    view! {
        <div class="flex items-center gap-2">
            <Avatar seed=person.name class="size-7 shrink-0" />
            <div class="min-w-0 flex-1">
                <p class="flex items-baseline justify-between gap-2">
                    <span class="truncate font-medium">{person.name}</span>
                    <span class="text-muted-foreground shrink-0 text-xs tabular-nums">
                        {person.since}
                    </span>
                </p>
                <p class="text-muted-foreground truncate text-xs">{person.detail}</p>
            </div>
        </div>
    }
    .into_any()
}

fn fold_id_of(base: &str, id: &str) -> String {
    format!("{base}-{id}")
}

#[component]
fn FoldingHead(
    #[prop(into)] id: Signal<String>,
    title: &'static str,
    color: &'static str,
    #[prop(into)] count: Signal<usize>,
    #[prop(into)] is_folded: Signal<bool>,
    #[prop(into)] on_fold: Callback<bool>,
) -> impl IntoView {
    let open_head = move || {
        view! {
            <LaneHead title=title color=color count=count>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:id=move || id.get()
                    attr:aria-expanded="true"
                    attr:aria-label=format!("Fold {title}")
                    on_click=move |_: ev::MouseEvent| on_fold.run(true)
                >
                    <ChevronsLeftIcon />
                </Button>
            </LaneHead>
        }
    };
    view! {
        <Show when=move || is_folded.get() fallback=open_head>
            <button
                id=move || id.get()
                type="button"
                aria-expanded="false"
                aria-label=move || format!("Open {title}, {} inside", count.get())
                class=UNFOLD
                on:click=move |_| on_fold.run(false)
            >
                <ChevronsRightIcon class="size-4 shrink-0" />
                <span aria-hidden="true" class="text-xs tabular-nums">
                    {move || count.get()}
                </span>
                <span aria-hidden="true" class="font-medium [writing-mode:vertical-rl]">
                    {title}
                </span>
            </button>
        </Show>
    }
}

#[component]
pub fn Kanban05() -> impl IntoView {
    let base = RwSignal::new(use_id());
    let zones = RwSignal::new(first_zones());
    let folded = RwSignal::new(first_folded());
    let last = RwSignal::new(None::<Landing>);
    let on_target = move |id: String| {
        if folded.with_untracked(|folded| holds(folded, &id)) {
            folded.update(|folded| folded.retain(|listed| *listed != id));
        }
    };
    let news = move || last.with(|last| news_of(last.as_ref()));
    let lanes = move || {
        let lanes = STAGES.into_iter().map(move |(id, title, color)| {
            let count = Signal::derive(move || zones.with(|zones| cards_in(zones, id).len()));
            let is_folded = Signal::derive(move || folded.with(|folded| holds(folded, id)));
            let class = MaybeProp::derive(move || {
                let class = lane_class_of(is_folded.get());
                Some(class.to_string())
            });
            let fold_id = Signal::derive(move || fold_id_of(&base.read(), id));
            let fold = move |wants_fold: bool| {
                focus_on(&fold_id.get_untracked());
                if wants_fold {
                    folded.update(|folded| folded.push(id.to_string()));
                    return;
                }
                folded.update(|folded| folded.retain(|listed| listed != id));
            };
            let header = move || {
                view! {
                    <FoldingHead
                        id=fold_id
                        title=title
                        color=color
                        count=count
                        is_folded=is_folded
                        on_fold=fold
                    />
                }
            };
            view! {
                <KanbanZone
                    id=id
                    empty="Nobody here"
                    is_folded=is_folded
                    class=class
                    header=header
                />
            }
        });
        lanes.collect_view()
    };
    view! {
        <section aria-label="Hiring board" class=FRAME>
            <div class="px-1">
                <h3 class="text-sm font-medium">"Kitchen porter, two places"</h3>
                <p aria-live="polite" class="text-muted-foreground text-xs text-pretty">
                    {news}
                </p>
            </div>
            <KanbanBoard
                zones=zones
                label_of=|id: String| person_of(&id).name.to_string()
                zone_label_of=|id: String| stage_label_of(&id).to_string()
                face=person_face
                on_target=on_target
                on_drop=move |landing: Landing| last.set(Some(landing))
            >
                <div class=cn(&[LANES, "items-stretch"])>{lanes()}</div>
            </KanbanBoard>
        </section>
    }
}
