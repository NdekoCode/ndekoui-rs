use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::kanban_08::parts::board::{KanbanBoard, KanbanZone, LANE, LANES};
use crate::components::kanban_08::parts::lane_head::LaneHead;
use crate::components::kanban_08::parts::moves::{Zone, cards_in};
use crate::components::words::count_of;
use crate::components::avatar::Avatar;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chip::Chip;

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

#[component]
fn ChoreFace(chore: Chore) -> Element {
    rsx! {
        p { class: "font-medium text-pretty", "{chore.title}" }
        div { class: "mt-1.5 flex items-center justify-between gap-2",
            Chip { color: colour_of(chore.label), "{chore.label}" }
            Avatar { seed: chore.who, class: "size-5" }
        }
    }
}

#[component]
pub fn Kanban08() -> Element {
    let zones = use_signal(first_zones);
    let mut filter = use_signal(Filter::default);
    let label_of = use_callback(|id: String| {
        let chore = chore_of(&id);
        format!("{}, {}, {}", chore.title, chore.label, chore.who)
    });
    let zone_label_of = use_callback(|id: String| stage_label_of(&id));
    let face = use_callback(|id: String| {
        rsx! {
            ChoreFace { chore: chore_of(&id) }
        }
    });
    let shown_text = shown_text_of(&filter.read());
    let has_filter = !filter.read().is_empty();
    rsx! {
        section { aria_label: "Garden board", class: FRAME,
            div { class: "flex flex-wrap items-center gap-x-4 gap-y-2 px-1",
                h3 { class: "text-sm font-medium", "Mill Lane garden" }
                div { role: "group", aria_label: "Filter by person", class: "flex items-center",
                    for name in PEOPLE {
                        button {
                            key: "{name}",
                            r#type: "button",
                            title: name,
                            aria_label: name,
                            aria_pressed: "{filter.read().people.contains(&name)}",
                            class: PERSON,
                            onclick: move |_| toggle_in(&mut filter.write().people, name),
                            Avatar { seed: name, class: "size-6" }
                        }
                    }
                }
                div { role: "group", aria_label: "Filter by label", class: "flex flex-wrap items-center gap-1",
                    for (name , color) in LABELS {
                        button {
                            key: "{name}",
                            r#type: "button",
                            aria_pressed: "{filter.read().labels.contains(&name)}",
                            class: LABEL,
                            onclick: move |_| toggle_in(&mut filter.write().labels, name),
                            Chip { color, "{name}" }
                        }
                    }
                }
                div { class: "ms-auto flex h-7 items-center gap-2",
                    p { "aria-live": "polite", class: "text-muted-foreground text-xs tabular-nums", "{shown_text}" }
                    if has_filter {
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            onclick: move |_| filter.set(Filter::default()),
                            "Show all"
                        }
                    }
                }
            }
            KanbanBoard { zones, label_of, zone_label_of, face,
                div { class: cn(&[LANES, "min-h-72"]),
                    for (id , title , color) in STAGES {
                        KanbanZone {
                            key: "{id}",
                            id,
                            empty: empty_text_of(&zones.read(), id),
                            cards: shown_in(&zones.read(), id, &filter.read()),
                            class: LANE,
                            header: rsx! {
                                LaneHead {
                                    title,
                                    color,
                                    count: shown_in(&zones.read(), id, &filter.read()).len(),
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
