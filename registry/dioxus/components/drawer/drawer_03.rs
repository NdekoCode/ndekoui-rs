use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{HomeIcon, SlidersIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::drawer::{
    Drawer, DrawerBody, DrawerClose, DrawerContent, DrawerDescription, DrawerFooter, DrawerHeader,
    DrawerTitle, DrawerTrigger,
};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::slider::Slider;
use crate::components::ui::switch::Switch;

const CARD: &str = "bg-card hairline-ring ring-border flex w-full min-w-0 max-w-md flex-col gap-3 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const BAR: &str = "flex-1 rounded-t-sm transition-[background-color] duration-150";

const OPTION: &str = "hairline-ring ring-border hover:bg-foreground/5 focus-visible:ring-ring/25 h-8 cursor-pointer rounded-full px-3 text-[13px] transition-colors duration-150 outline-none focus-visible:ring-[3px]";

const OPTION_ON: &str = "bg-primary/10 text-primary-ink ring-primary/40";

const KINDS: [&str; 3] = ["Studio", "Cabin", "House"];

const TOP_PRICE: u32 = 240;

const LOWEST_PRICE: u32 = 60;

const PRICE_STEP: u32 = 20;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Stay {
    name: &'static str,
    kind: &'static str,
    price: u32,
    has_kitchen: bool,
}

const STAYS: [Stay; 8] = [
    Stay {
        name: "Fern Studio",
        kind: "Studio",
        price: 72,
        has_kitchen: true,
    },
    Stay {
        name: "Copper Attic",
        kind: "Studio",
        price: 95,
        has_kitchen: false,
    },
    Stay {
        name: "Pine Ridge Cabin",
        kind: "Cabin",
        price: 118,
        has_kitchen: true,
    },
    Stay {
        name: "Lake Hut",
        kind: "Cabin",
        price: 84,
        has_kitchen: false,
    },
    Stay {
        name: "Orchard House",
        kind: "House",
        price: 210,
        has_kitchen: true,
    },
    Stay {
        name: "The Boat Shed",
        kind: "Cabin",
        price: 146,
        has_kitchen: true,
    },
    Stay {
        name: "Garden Loft",
        kind: "Studio",
        price: 104,
        has_kitchen: true,
    },
    Stay {
        name: "Stone Farm",
        kind: "House",
        price: 178,
        has_kitchen: true,
    },
];

#[derive(Clone, Debug, PartialEq)]
struct Filters {
    kinds: Vec<&'static str>,
    top_price: u32,
    needs_kitchen: bool,
}

impl Filters {
    fn new() -> Self {
        Self {
            kinds: Vec::new(),
            top_price: TOP_PRICE,
            needs_kitchen: false,
        }
    }

    fn toggle_kind(&mut self, kind: &'static str) {
        if self.kinds.contains(&kind) {
            self.kinds.retain(|listed| *listed != kind);
            return;
        }
        self.kinds.push(kind);
    }

    fn accepts(&self, stay: &Stay) -> bool {
        let is_kind = self.kinds.is_empty() || self.kinds.contains(&stay.kind);
        let is_affordable = stay.price <= self.top_price;
        let is_equipped = stay.has_kitchen || !self.needs_kitchen;
        is_kind && is_affordable && is_equipped
    }

    fn count(&self) -> usize {
        let has_price = self.top_price < TOP_PRICE;
        self.kinds.len() + usize::from(has_price) + usize::from(self.needs_kitchen)
    }
}

fn results_of(filters: &Filters) -> Vec<Stay> {
    let kept = STAYS.into_iter().filter(|stay| filters.accepts(stay));
    kept.collect()
}

fn show_label_of(count: usize) -> String {
    if count == 0 {
        return "No stay matches".to_string();
    }
    let stays = count_of(count, "stay", None);
    format!("Show {stays}")
}

fn trigger_label_of(count: usize) -> String {
    if count == 0 {
        return "Filters".to_string();
    }
    format!("Filters, {count}")
}

fn price_from(values: &[f64]) -> u32 {
    values
        .first()
        .map(|value| *value as u32)
        .unwrap_or(TOP_PRICE)
}

fn bars() -> Vec<(u32, usize)> {
    let starts = (LOWEST_PRICE..TOP_PRICE).step_by(PRICE_STEP as usize);
    let counted = starts.map(|start| {
        let end = start + PRICE_STEP;
        let inside = STAYS
            .iter()
            .filter(|stay| (start..end).contains(&stay.price));
        (end, inside.count())
    });
    counted.collect()
}

fn bar_style_of(count: usize) -> String {
    let height = 12 + count * 40;
    format!("height:{height}%")
}

fn bar_tone_of(is_inside: bool) -> &'static str {
    if is_inside {
        return "bg-primary/60";
    }
    "bg-foreground/10"
}

fn option_tone_of(is_on: bool) -> &'static str {
    if is_on {
        return OPTION_ON;
    }
    ""
}

#[component]
pub fn Drawer03() -> Element {
    let mut applied = use_signal(Filters::new);
    let mut draft = use_signal(Filters::new);
    let results = results_of(&applied.read());
    let is_empty = results.is_empty();
    let found = results_of(&draft.read()).len();
    let count = applied.read().count();
    let top_price = draft.read().top_price;
    let trigger = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    let results_text = count_of(results.len(), "stay", None);
    rsx! {
        section { aria_label: "Stays", class: CARD,
            div { class: "flex items-center justify-between gap-3",
                div {
                    h3 { class: "text-sm font-medium", "Stays near Vellin Lake" }
                    p { "aria-live": "polite", class: "text-muted-foreground text-xs tabular-nums", "{results_text}" }
                }
                Drawer {
                    on_open_change: move |next: bool| {
                        if next {
                            draft.set(applied.cloned());
                        }
                    },
                    DrawerTrigger { class: trigger,
                        SlidersIcon {}
                        "{trigger_label_of(count)}"
                    }
                    DrawerContent { class: "max-w-md",
                        DrawerHeader {
                            DrawerTitle { "Filter the stays" }
                            DrawerDescription { "Nothing changes in the list until you press Show." }
                        }
                        DrawerBody { class: "flex flex-col gap-6",
                            fieldset { class: "flex flex-col gap-2",
                                legend { class: "mb-2 text-[13px] font-medium", "Kind of place" }
                                div { class: "flex flex-wrap gap-2",
                                    for kind in KINDS {
                                        button {
                                            key: "{kind}",
                                            r#type: "button",
                                            aria_pressed: "{draft.read().kinds.contains(&kind)}",
                                            class: cn(&[OPTION, option_tone_of(draft.read().kinds.contains(&kind))]),
                                            onclick: move |_| draft.write().toggle_kind(kind),
                                            "{kind}"
                                        }
                                    }
                                }
                            }
                            div { class: "flex flex-col",
                                div { class: "mb-2 flex justify-between text-[13px]",
                                    span { class: "font-medium", "Price per night" }
                                    span { class: "tabular-nums", "Up to ${top_price}" }
                                }
                                div { "aria-hidden": "true", class: "mb-3 flex h-14 items-end gap-0.5",
                                    for (end , count) in bars() {
                                        span {
                                            key: "{end}",
                                            class: cn(&[BAR, bar_tone_of(end <= top_price)]),
                                            style: bar_style_of(count),
                                        }
                                    }
                                }
                                Slider {
                                    value: vec![f64::from(top_price)],
                                    min: f64::from(LOWEST_PRICE),
                                    max: f64::from(TOP_PRICE),
                                    step: f64::from(PRICE_STEP),
                                    thumb_labels: vec!["Highest price per night".to_string()],
                                    on_value_change: move |values: Vec<f64>| {
                                        draft.write().top_price = price_from(&values);
                                    },
                                }
                            }
                            label { class: "flex items-center justify-between gap-3 text-[13px] font-medium",
                                "Has a kitchen"
                                Switch {
                                    checked: draft.read().needs_kitchen,
                                    on_checked_change: move |next: bool| draft.write().needs_kitchen = next,
                                }
                            }
                        }
                        DrawerFooter {
                            DrawerClose {
                                class: button_variants(ButtonVariant::Default, ButtonSize::Lg),
                                disabled: found == 0,
                                onclick: move |_| applied.set(draft.cloned()),
                                "{show_label_of(found)}"
                            }
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Lg,
                                disabled: draft.read().count() == 0,
                                onclick: move |_| draft.set(Filters::new()),
                                "Clear the filters"
                            }
                        }
                    }
                }
            }
            if is_empty {
                EmptyState {
                    title: "No stay matches",
                    icon: rsx! {
                        HomeIcon {}
                    },
                    Button { variant: ButtonVariant::Outline, onclick: move |_| applied.set(Filters::new()),
                        "Clear the filters"
                    }
                }
            }
            ul { tabindex: "0", aria_label: "Stays", class: "grid max-h-72 grid-cols-2 gap-3 overflow-y-auto focus-visible:ring-ring/25 outline-none focus-visible:ring-[3px] focus-visible:ring-inset",
                for stay in results {
                    li { key: "{stay.name}", class: "min-w-0 transition-opacity duration-200 starting:opacity-0",
                        MeshTile { seed: stay.name, class: "h-20 w-full rounded-lg" }
                        p { class: "mt-1.5 truncate text-[13px] font-medium", "{stay.name}" }
                        p { class: "text-muted-foreground truncate text-xs tabular-nums", "{stay.kind}, ${stay.price} a night" }
                    }
                }
            }
        }
    }
}
