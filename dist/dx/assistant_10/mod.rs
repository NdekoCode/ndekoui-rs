use dioxus::prelude::*;

use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{BookmarkIcon, CalendarCheckIcon, CheckIcon, MapPinIcon};

use crate::components::words::count_of;
use crate::components::button::{Button, ButtonSize, ButtonVariant};

use self::parts::bubble::Bubble;
use self::parts::panel::{ENTER, HINT, PanelCard, WELL};
use self::parts::picture::Picture;

const FACT: &str = "bg-foreground/[0.04] flex flex-col rounded-md px-2 py-1.5";

struct Home {
    name: &'static str,
    place: &'static str,
    price: u32,
    rooms: u32,
    size: u32,
    walk: u32,
    seed: u32,
    reason: &'static str,
}

static HOMES: [Home; 3] = [
    Home {
        name: "Harbour loft",
        place: "Quay Street",
        price: 1_480,
        rooms: 2,
        size: 64,
        walk: 6,
        seed: 11,
        reason: "Closest to the station",
    },
    Home {
        name: "Garden flat",
        place: "Elm Row",
        price: 1_320,
        rooms: 3,
        size: 71,
        walk: 14,
        seed: 24,
        reason: "Has the garden you asked for",
    },
    Home {
        name: "Top floor studio",
        place: "Mill Lane",
        price: 990,
        rooms: 1,
        size: 38,
        walk: 9,
        seed: 37,
        reason: "Well below your limit",
    },
];

const REFINES: [(&str, &str); 3] = [
    ("cheap", "Under 1,400"),
    ("rooms", "Two rooms or more"),
    ("near", "Ten minutes to the station"),
];

fn fits(home: &Home, refine: &str) -> bool {
    match refine {
        "cheap" => home.price < 1_400,
        "rooms" => home.rooms >= 2,
        "near" => home.walk <= 10,
        _ => true,
    }
}

fn homes_for(refine: Option<&'static str>) -> Vec<usize> {
    let wanted = refine.unwrap_or_default();
    let indexes = 0..HOMES.len();
    indexes
        .filter(|index| fits(&HOMES[*index], wanted))
        .collect()
}

fn reply_of(refine: Option<&'static str>) -> String {
    let count = homes_for(refine).len();
    let homes = count_of(count, "home", None);
    if refine.is_none() {
        return format!("I found {homes} near the harbour that are free in August.");
    }
    format!("That leaves {homes}.")
}

fn label_of(refine: &str) -> &'static str {
    let found = REFINES.iter().find(|(value, _)| *value == refine);
    found.map_or("", |(_, label)| label)
}

fn price_of(amount: u32) -> String {
    let thousands = amount / 1_000;
    let rest = amount % 1_000;
    if thousands == 0 {
        return format!("${rest}");
    }
    format!("${thousands},{rest:03}")
}

fn visits_line_of(count: usize) -> String {
    if count == 0 {
        return "No visit asked yet".to_string();
    }
    let visits = count_of(count, "visit", None);
    format!("{visits} asked, the agency confirms by email")
}

fn save_label_of(name: &str, is_saved: bool) -> String {
    if is_saved {
        return format!("Remove {name} from saved");
    }
    format!("Save {name}")
}

fn save_class_of(is_saved: bool) -> &'static str {
    if is_saved {
        return "bg-primary text-primary-foreground hover:bg-primary/90 absolute top-2 right-2";
    }
    "bg-card/90 hover:bg-card absolute top-2 right-2"
}

fn visit_label_of(is_asked: bool) -> &'static str {
    if is_asked {
        return "Visit asked";
    }
    "Ask for a visit"
}

fn visit_variant_of(is_asked: bool) -> ButtonVariant {
    if is_asked {
        return ButtonVariant::Secondary;
    }
    ButtonVariant::Outline
}

fn toggled(marks: [bool; 3], index: usize) -> [bool; 3] {
    let mut next = marks;
    next[index] = !next[index];
    next
}

fn marked(marks: [bool; 3]) -> usize {
    marks.into_iter().filter(|is_marked| *is_marked).count()
}

#[component]
fn HomeCard(
    index: usize,
    is_saved: bool,
    is_asked: bool,
    on_save: EventHandler<usize>,
    on_visit: EventHandler<usize>,
) -> Element {
    let home = &HOMES[index];
    rsx! {
        article { class: cn(&[WELL, ENTER, "flex w-60 shrink-0 snap-start flex-col overflow-hidden"]),
            div { class: "relative",
                Picture { seed: home.seed, label: "{home.name}", class: "aspect-[16/10] w-full" }
                Button {
                    size: ButtonSize::IconSm,
                    variant: ButtonVariant::Ghost,
                    class: save_class_of(is_saved),
                    aria_pressed: "{is_saved}",
                    aria_label: save_label_of(home.name, is_saved),
                    onclick: move |_| on_save.call(index),
                    BookmarkIcon {}
                }
            }
            div { class: "flex flex-1 flex-col gap-2.5 p-3",
                div {
                    div { class: "flex items-baseline justify-between gap-2",
                        h4 { class: "truncate text-[13px] font-medium", "{home.name}" }
                        span { class: "text-[13px] tabular-nums", {price_of(home.price)} }
                    }
                    p { class: cn(&[HINT, "flex items-center gap-1"]),
                        MapPinIcon { class: "size-3" }
                        "{home.place}"
                    }
                }
                dl { class: "grid grid-cols-3 gap-1 text-xs",
                    div { class: FACT,
                        dt { class: "text-muted-foreground", "Rooms" }
                        dd { class: "font-medium tabular-nums", "{home.rooms}" }
                    }
                    div { class: FACT,
                        dt { class: "text-muted-foreground", "Size" }
                        dd { class: "font-medium tabular-nums", "{home.size} m²" }
                    }
                    div { class: FACT,
                        dt { class: "text-muted-foreground", "Station" }
                        dd { class: "font-medium tabular-nums", "{home.walk} min" }
                    }
                }
                p { class: "text-xs text-pretty", "{home.reason}" }
                Button {
                    class: "mt-auto w-full",
                    variant: visit_variant_of(is_asked),
                    aria_pressed: "{is_asked}",
                    onclick: move |_| on_visit.call(index),
                    if is_asked {
                        CheckIcon {}
                    } else {
                        CalendarCheckIcon {}
                    }
                    {visit_label_of(is_asked)}
                }
            }
        }
    }
}

#[component]
pub fn Assistant10() -> Element {
    let mut refine = use_signal(|| None::<&'static str>);
    let mut saved = use_signal(|| [false; 3]);
    let mut asked = use_signal(|| [false; 3]);
    let current = refine();
    let save = move |index: usize| {
        let next = toggled(saved(), index);
        saved.set(next);
    };
    let visit = move |index: usize| {
        let next = toggled(asked(), index);
        asked.set(next);
    };

    rsx! {
        PanelCard {
            class: "max-w-2xl",
            title: "Find a home",
            note: "Fictional homes and drawn pictures.",
            div { "aria-live": "polite", class: "flex flex-col gap-3",
                Bubble { is_mine: true, "Something near the harbour, free in August, up to 1,500 a month." }
                if let Some(value) = current {
                    Bubble { key: "{value}", is_mine: true, {label_of(value)} }
                }
                Bubble { key: "reply-{current.unwrap_or_default()}", {reply_of(current)} }
            }
            div { class: "-mx-4 flex snap-x gap-3 overflow-x-auto px-4 pb-1 [scroll-padding-inline:1rem] sm:-mx-5 sm:px-5 sm:[scroll-padding-inline:1.25rem]", tabindex: "0", role: "group", "aria-label": "Homes found",
                for index in homes_for(current) {
                    HomeCard {
                        key: "{index}",
                        index,
                        is_saved: saved()[index],
                        is_asked: asked()[index],
                        on_save: save,
                        on_visit: visit,
                    }
                }
            }
            div { class: "flex flex-wrap items-center gap-1.5",
                if current.is_some() {
                    Button { size: ButtonSize::Sm, variant: ButtonVariant::Ghost, onclick: move |_| refine.set(None), "Show all three" }
                }
                for (value, label) in REFINES {
                    if current != Some(value) {
                        Button {
                            key: "{value}",
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Outline,
                            onclick: move |_| refine.set(Some(value)),
                            "{label}"
                        }
                    }
                }
            }
            p { "aria-live": "polite", class: HINT, "{marked(saved())} saved. {visits_line_of(marked(asked()))}." }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
