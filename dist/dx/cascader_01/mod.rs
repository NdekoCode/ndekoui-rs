use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, ChevronRightIcon, ChevronsUpDownIcon, MapPinIcon};
use ndekoui_dioxus::use_id;

use crate::components::page_moves::reveal_in;
use crate::components::popover::{
    Align, OpenChangeReason, Popover, PopoverContent, PopoverTrigger,
};

use self::parts::looks::{COLUMN, OPTION, POPUP, TRIGGER, present_if};
use self::parts::places::{
    Path, child_of, columns_of, is_leaf, key_of, moved_path, place_at, places_at, text_of,
};

fn starts_with(path: &[usize], parent: &[usize]) -> bool {
    path.starts_with(parent)
}

fn trigger_text_of(chosen: Option<&Path>) -> String {
    match chosen {
        Some(path) => text_of(path),
        None => "Choose a place".to_string(),
    }
}

fn option_id_of(base: &str, path: &[usize]) -> String {
    format!("{base}-{}", key_of(path))
}

fn children_of(parent: &[usize]) -> Vec<Path> {
    let indexes = 0..places_at(parent).len();
    indexes.map(|index| child_of(parent, index)).collect()
}

fn name_at(path: &[usize]) -> &'static str {
    place_at(path).map(|place| place.name).unwrap_or_default()
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Choice {
    chosen: Option<Path>,
    lit: Path,
    is_open: bool,
}

impl Choice {
    fn change_open(&mut self, is_open: bool) {
        self.is_open = is_open;
        if is_open {
            self.lit = self.chosen.clone().unwrap_or_else(|| vec![0]);
        }
    }

    fn step(&mut self, path: Path) {
        if !is_leaf(&path) {
            self.lit = path;
            return;
        }
        self.lit = path.clone();
        self.chosen = Some(path);
        self.is_open = false;
    }

    fn press(&mut self, key: &str) -> bool {
        if matches!(key, "Enter" | " ") {
            let lit = self.lit.clone();
            if is_leaf(&lit) {
                self.step(lit);
            } else {
                self.lit = child_of(&lit, 0);
            }
            return true;
        }
        let Some(next) = moved_path(&self.lit, key) else {
            return false;
        };
        self.lit = next;
        true
    }

    fn is_on(&self, path: &[usize]) -> bool {
        starts_with(&self.lit, path)
    }

    fn is_chosen(&self, path: &[usize]) -> bool {
        self.chosen.as_deref() == Some(path)
    }
}

#[component]
fn PlaceOption(path: Path, base: Signal<String>, mut choice: Signal<Choice>) -> Element {
    let is_final = is_leaf(&path);
    let name = name_at(&path);
    let id = option_id_of(&base.peek(), &path);
    let path = use_signal(|| path);
    let step = move |_: MouseEvent| {
        let path = path.peek().clone();
        choice.write().step(path);
    };
    rsx! {
        div {
            id,
            role: "treeitem",
            aria_selected: choice.read().is_chosen(&path.read()).to_string(),
            "data-on": present_if(choice.read().is_on(&path.read())),
            "data-lit": present_if(choice.read().lit == *path.read()),
            class: OPTION,
            onclick: step,
            span { class: "min-w-0 flex-1 truncate", {name} }
            if !is_final {
                ChevronRightIcon { class: "text-muted-foreground" }
            }
            if choice.read().is_chosen(&path.read()) {
                CheckIcon { class: "text-primary-ink" }
            }
        }
    }
}

#[component]
pub fn Cascader01() -> Element {
    let mut choice = use_signal(Choice::default);
    let id = use_id();
    let base = use_signal(|| id);
    let press_key = move |event: KeyboardEvent| {
        let is_handled = choice.write().press(&event.key().to_string());
        if !is_handled {
            return;
        }
        event.prevent_default();
        let id = option_id_of(&base.peek(), &choice.peek().lit);
        reveal_in(&base.peek(), &id, 8.0);
    };
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-1.5",
            span { id: format!("{}-label", base.peek()), class: "text-[13px] font-medium",
                "Pickup place"
            }
            Popover {
                open: choice.read().is_open,
                on_open_change: move |change: (bool, OpenChangeReason)| choice.write().change_open(change.0),
                PopoverTrigger {
                    class: TRIGGER,
                    aria_label: format!("Pickup place, {}", trigger_text_of(choice.read().chosen.as_ref())),
                    MapPinIcon {}
                    span { class: "min-w-0 flex-1 truncate",
                        {trigger_text_of(choice.read().chosen.as_ref())}
                    }
                    ChevronsUpDownIcon {}
                }
                PopoverContent { align: Align::Start, class: POPUP,
                    div {
                        id: base.peek().clone(),
                        role: "tree",
                        tabindex: "0",
                        aria_label: "Places",
                        aria_activedescendant: option_id_of(&base.peek(), &choice.read().lit),
                        class: "flex h-56 overflow-x-auto outline-none",
                        onkeydown: press_key,
                        for parent in columns_of(&choice.read().lit) {
                            div { key: "{key_of(&parent)}", role: "group", class: COLUMN,
                                for path in children_of(&parent) {
                                    PlaceOption { key: "{key_of(&path)}", path, base, choice }
                                }
                            }
                        }
                    }
                }
            }
            p { class: "text-muted-foreground text-xs",
                "The van stops there between eight and nine."
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
