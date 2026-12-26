use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::kanban::parts::board::{KanbanBoard, KanbanZone, LANE, LANES};
use crate::components::kanban::parts::lane_head::LaneHead;
use crate::components::kanban::parts::moves::{Zone, cards_in};
use crate::components::lib::words::count_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chip::Chip;

const FRAME: &str = "bg-background hairline-ring ring-border flex w-full min-w-0 max-w-4xl flex-col gap-3 rounded-2xl p-3";

const PERSON: &str = "focus-visible:ring-ring/40 cursor-pointer rounded-full p-0.5 opacity-60 transition-[opacity,background-color] duration-150 outline-none hover:opacity-100 focus-visible:ring-[3px] aria-pressed:bg-primary aria-pressed:opacity-100";

const LABEL: &str = "focus-visible:ring-ring/40 cursor-pointer rounded-full opacity-60 transition-opacity duration-150 outline-none hover:opacity-100 focus-visible:ring-[3px] aria-pressed:opacity-100";

const PEOPLE: [&str; 4] = ["Edda Storm", "Jules Okafor", "Nils Weber", "Pia Lund"];

const LABELS: [(&str, &str); 4] = [
    ("Beds", "var(--series-2)"),
    ("Water", "var(--series-1)"),
    ("Tools", "var(--series-4)"),
    ("Visitors", "var(--series-5)"),
];

#[derive(Clone, Copy, Debug, PartialEq)]
struct Chore {
    id: &'static str,
    title: &'static str,
    who: &'static str,
    label: &'static str,
}

const fn chore(
    id: &'static str,
    title: &'static str,
    who: &'static str,
    label: &'static str,
) -> Chore {
    Chore {
        id,
        title,
        who,
        label,
    }
}

const CHORES: [Chore; 9] = [
    chore("chore-1", "Thin the carrots", "Edda Storm", "Beds"),
    chore("chore-2", "Fix the drip line", "Nils Weber", "Water"),
    chore("chore-3", "Sharpen the hoes", "Jules Okafor", "Tools"),
    chore("chore-4", "Tour for the school", "Pia Lund", "Visitors"),
    chore("chore-5", "Empty the rain barrel", "Edda Storm", "Water"),
    chore("chore-6", "Compost on bed four", "Jules Okafor", "Beds"),
    chore("chore-7", "Paint the visitor sign", "Pia Lund", "Visitors"),
    chore("chore-8", "Order a new spade", "Nils Weber", "Tools"),
    chore("chore-9", "Sow the late beans", "Edda Storm", "Beds"),
];

const STAGES: [(&str, &str, &str); 3] = [
    ("open", "This week", "var(--series-3)"),
    ("doing", "Started", "var(--series-1)"),
    ("done", "Done", "var(--series-2)"),
];

#[derive(Clone, Debug, Default, PartialEq)]
struct Filter {
    people: Vec<&'static str>,
    labels: Vec<&'static str>,
}

impl Filter {
    fn is_empty(&self) -> bool {
        self.people.is_empty() && self.labels.is_empty()
    }

    fn shows(&self, chore: Chore) -> bool {
        let fits_person = self.people.is_empty() || self.people.contains(&chore.who);
        let fits_label = self.labels.is_empty() || self.labels.contains(&chore.label);
        fits_person && fits_label
    }
}

fn first_zones() -> Vec<Zone> {
    vec![
        Zone::new("open", &["chore-1", "chore-2", "chore-4", "chore-8"]),
        Zone::new("doing", &["chore-3", "chore-6", "chore-7"]),
        Zone::new("done", &["chore-5", "chore-9"]),
    ]
}

fn chore_of(id: &str) -> Chore {
    let found = CHORES.into_iter().find(|chore| chore.id == id);
    found.unwrap_or(CHORES[0])
}

fn stage_label_of(id: &str) -> String {
    let found = STAGES.into_iter().find(|stage| stage.0 == id);
    found.map(|stage| stage.1.to_string()).unwrap_or_default()
}

fn colour_of(label: &str) -> &'static str {
    let found = LABELS.into_iter().find(|listed| listed.0 == label);
    found.map(|listed| listed.1).unwrap_or_default()
}

fn toggle_in(list: &mut Vec<&'static str>, value: &'static str) {
    if list.contains(&value) {
        list.retain(|listed| *listed != value);
        return;
    }
    list.push(value);
}

fn shown_in(zones: &[Zone], id: &str, filter: &Filter) -> Vec<String> {
    let mut cards = cards_in(zones, id);
    cards.retain(|card| filter.shows(chore_of(card)));
    cards
}

fn empty_text_of(zones: &[Zone], id: &str) -> String {
    let hidden = cards_in(zones, id).len();
    match hidden {
        0 => "Nothing here".to_string(),
        _ => format!("{} hidden by the filter", count_of(hidden, "chore", None)),
    }
}

fn shown_text_of(filter: &Filter) -> String {
    let whole = CHORES.len();
    let shown = CHORES.into_iter().filter(|chore| filter.shows(*chore));
    let count = shown.count();
    if filter.is_empty() {
        return format!("All {whole} chores");
    }
    format!("{count} of {whole} chores")
}

fn chore_face(id: String) -> AnyView {
    let chore = chore_of(&id);
    view! {
        <p class="font-medium text-pretty">{chore.title}</p>
        <div class="mt-1.5 flex items-center justify-between gap-2">
            <Chip color=colour_of(chore.label)>{chore.label}</Chip>
            <Avatar seed=chore.who class="size-5" />
        </div>
    }
    .into_any()
}

#[component]
pub fn Kanban08() -> impl IntoView {
    let zones = RwSignal::new(first_zones());
    let filter = RwSignal::new(Filter::default());
    let label_of = |id: String| {
        let chore = chore_of(&id);
        format!("{}, {}, {}", chore.title, chore.label, chore.who)
    };
    let people = PEOPLE.into_iter().map(move |name| {
        let is_on = move || filter.with(|filter| filter.people.contains(&name));
        view! {
            <button
                type="button"
                title=name
                aria-label=name
                aria-pressed=move || is_on().to_string()
                class=PERSON
                on:click=move |_| filter.update(|filter| toggle_in(&mut filter.people, name))
            >
                <Avatar seed=name class="size-6" />
            </button>
        }
    });
    let labels = LABELS.into_iter().map(move |(name, color)| {
        let is_on = move || filter.with(|filter| filter.labels.contains(&name));
        view! {
            <button
                type="button"
                aria-pressed=move || is_on().to_string()
                class=LABEL
                on:click=move |_| filter.update(|filter| toggle_in(&mut filter.labels, name))
            >
                <Chip color=color>{name}</Chip>
            </button>
        }
    });
    let lanes = move || {
        let lanes = STAGES.into_iter().map(move |(id, title, color)| {
            let shown = Memo::new(move |_| {
                let filter = filter.get();
                zones.with(|zones| shown_in(zones, id, &filter))
            });
            let count = Signal::derive(move || shown.with(Vec::len));
            let empty = Signal::derive(move || zones.with(|zones| empty_text_of(zones, id)));
            view! {
                <KanbanZone
                    id=id
                    empty=empty
                    cards=MaybeProp::derive(move || Some(shown.get()))
                    class=LANE
                    header=move || view! { <LaneHead title=title color=color count=count /> }
                />
            }
        });
        lanes.collect_view()
    };
    view! {
        <section aria-label="Garden board" class=FRAME>
            <div class="flex flex-wrap items-center gap-x-4 gap-y-2 px-1">
                <h3 class="text-sm font-medium">"Mill Lane garden"</h3>
                <div role="group" aria-label="Filter by person" class="flex items-center">
                    {people.collect_view()}
                </div>
                <div
                    role="group"
                    aria-label="Filter by label"
                    class="flex flex-wrap items-center gap-1"
                >
                    {labels.collect_view()}
                </div>
                <div class="ms-auto flex h-7 items-center gap-2">
                    <p
                        aria-live="polite"
                        class="text-muted-foreground text-xs tabular-nums"
                    >
                        {move || filter.with(shown_text_of)}
                    </p>
                    <Show when=move || filter.with(|filter| !filter.is_empty())>
                        <Button
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Sm
                            on_click=move |_: ev::MouseEvent| filter.set(Filter::default())
                        >
                            "Show all"
                        </Button>
                    </Show>
                </div>
            </div>
            <KanbanBoard
                zones=zones
                label_of=label_of
                zone_label_of=|id: String| stage_label_of(&id)
                face=chore_face
            >
                <div class=cn(&[LANES, "min-h-72"])>{lanes()}</div>
            </KanbanBoard>
        </section>
    }
}
