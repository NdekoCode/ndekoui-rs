use dioxus::prelude::*;
use ndekoui_dioxus::icons::{MapPinIcon, SearchIcon, XIcon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::button::{Button, ButtonSize, ButtonVariant};

use self::parts::looks::{OPTION, present_if};
use self::parts::places::{Path, key_of, leaves_under, place_at, text_of};

const RESULTS_SHOWN: usize = 6;

fn all_leaves() -> Vec<Path> {
    leaves_under(&[])
}

fn matches(path: &[usize], query: &str) -> bool {
    let text = text_of(path).to_lowercase();
    let mut words = query.split_whitespace();
    words.all(|word| text.contains(word))
}

fn results_of(query: &str) -> Vec<Path> {
    let query = query.trim().to_lowercase();
    let mut results = all_leaves();
    results.retain(|path| matches(path, &query));
    results.truncate(RESULTS_SHOWN);
    results
}

fn parents_text_of(path: &[usize]) -> String {
    let parents = &path[..path.len().saturating_sub(1)];
    text_of(parents)
}

fn name_at(path: &[usize]) -> &'static str {
    place_at(path).map(|place| place.name).unwrap_or_default()
}

struct Piece {
    key: String,
    text: String,
    is_match: bool,
}

fn piece(order: usize, text: &str, is_match: bool) -> Piece {
    Piece {
        key: format!("{order}{text}"),
        text: text.to_string(),
        is_match,
    }
}

fn pieces_of(name: &str, query: &str) -> Vec<Piece> {
    let word = query.split_whitespace().last().unwrap_or_default();
    let lower_name = name.to_ascii_lowercase();
    let start = lower_name.find(&word.to_ascii_lowercase());
    let Some(start) = start.filter(|_| !word.is_empty()) else {
        return vec![piece(0, name, false)];
    };
    let end = start + word.len();
    vec![
        piece(0, &name[..start], false),
        piece(1, &name[start..end], true),
        piece(2, &name[end..], false),
    ]
}

fn piece_class_of(is_match: bool) -> &'static str {
    if is_match {
        return "text-primary-ink font-semibold";
    }
    ""
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Finder {
    query: String,
    lit: usize,
    chosen: Option<Path>,
    is_open: bool,
}

impl Finder {
    fn results(&self) -> Vec<Path> {
        results_of(&self.query)
    }

    fn numbered_results(&self) -> Vec<(usize, Path)> {
        self.results().into_iter().enumerate().collect()
    }

    fn type_text(&mut self, text: String) {
        self.query = text;
        self.lit = 0;
        self.is_open = true;
    }

    fn choose(&mut self, path: Path) {
        self.query = text_of(&path);
        self.chosen = Some(path);
        self.is_open = false;
    }

    fn clear(&mut self) {
        *self = Self::default();
    }

    fn leave(&mut self) {
        self.is_open = false;
        self.query = self.chosen.as_deref().map(text_of).unwrap_or_default();
    }

    fn open(&mut self) {
        if self.is_open {
            return;
        }
        self.is_open = true;
        self.lit = 0;
        self.query = String::new();
    }

    fn press(&mut self, key: &str) -> bool {
        let results = self.results();
        let count = results.len();
        match key {
            "ArrowDown" if !self.is_open => self.open(),
            "ArrowDown" if count > 0 => self.lit = (self.lit + 1) % count,
            "ArrowUp" if count > 0 => self.lit = (self.lit + count - 1) % count,
            "Enter" => {
                let Some(path) = results.get(self.lit).filter(|_| self.is_open) else {
                    return false;
                };
                self.choose(path.clone());
            }
            "Escape" if self.is_open => self.leave(),
            _ => return false,
        }
        true
    }
}

fn row_key_of(row: &(usize, Path)) -> String {
    let (index, path) = row;
    format!("{index}:{}", key_of(path))
}

fn option_id_of(base: &str, index: usize) -> String {
    format!("{base}-{index}")
}

const FIELD: &str = "bg-background hairline-ring ring-border focus-within:ring-ring/50 flex h-9 items-center gap-2 rounded-md pr-1 pl-3 transition-shadow duration-150 focus-within:ring-[3px] [&_svg]:size-4 [&_svg]:shrink-0";

const LIST: &str = "surface-raised absolute inset-x-0 top-full z-20 mt-1.5 flex flex-col gap-px rounded-xl p-1 transition-[opacity,translate] duration-150 ease-(--ease-out-strong) starting:-translate-y-1 starting:opacity-0 motion-reduce:transition-opacity";

#[component]
fn ResultOption(
    index: usize,
    path: Path,
    base: Signal<String>,
    mut finder: Signal<Finder>,
) -> Element {
    let name = name_at(&path);
    let parents = parents_text_of(&path);
    let path = use_signal(|| path);
    let choose = move |_: MouseEvent| {
        let path = path.peek().clone();
        finder.write().choose(path);
    };
    rsx! {
        div {
            id: option_id_of(&base.peek(), index),
            role: "option",
            aria_selected: (finder.read().lit == index).to_string(),
            "data-on": present_if(finder.read().lit == index),
            class: cn(&[OPTION, "h-11"]),
            onpointerdown: move |event: PointerEvent| event.prevent_default(),
            onpointerenter: move |_| finder.write().lit = index,
            onclick: choose,
            MapPinIcon { class: "text-muted-foreground" }
            span { class: "flex min-w-0 flex-1 flex-col",
                span { class: "truncate",
                    for piece in pieces_of(name, &finder.read().query) {
                        span { key: "{piece.key}", class: piece_class_of(piece.is_match),
                            {piece.text}
                        }
                    }
                }
                span { class: "text-muted-foreground truncate text-xs", {parents} }
            }
        }
    }
}

#[component]
pub fn Cascader02() -> Element {
    let mut finder = use_signal(Finder::default);
    let id = use_id();
    let base = use_signal(|| id);
    let press_key = move |event: KeyboardEvent| {
        let is_handled = finder.write().press(&event.key().to_string());
        if is_handled {
            event.prevent_default();
        }
    };
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-1.5",
            label { r#for: format!("{}-field", base.peek()), class: "text-[13px] font-medium",
                "Where should it go?"
            }
            div { class: "relative",
                div { class: FIELD,
                    SearchIcon { class: "text-muted-foreground" }
                    input {
                        id: format!("{}-field", base.peek()),
                        r#type: "text",
                        role: "combobox",
                        autocomplete: "off",
                        placeholder: "Type a shop, a town or a region",
                        aria_expanded: finder.read().is_open.to_string(),
                        aria_controls: finder.read().is_open.then(|| format!("{}-list", base.peek())),
                        aria_activedescendant: finder.read().is_open.then(|| option_id_of(&base.peek(), finder.read().lit)),
                        class: "placeholder:text-muted-foreground/75 h-full min-w-0 flex-1 bg-transparent text-base outline-none md:text-[13px]",
                        value: finder.read().query.clone(),
                        oninput: move |event: FormEvent| finder.write().type_text(event.value()),
                        onfocus: move |_| finder.write().open(),
                        onblur: move |_| finder.write().leave(),
                        onkeydown: press_key,
                    }
                    if finder.read().chosen.is_some() {
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconSm,
                            aria_label: "Clear the place",
                            onclick: move |_| finder.write().clear(),
                            XIcon {}
                        }
                    }
                }
                if finder.read().is_open {
                    div {
                        id: format!("{}-list", base.peek()),
                        role: "listbox",
                        aria_label: "Places",
                        class: LIST,
                        for result in finder.read().numbered_results() {
                            ResultOption {
                                key: "{row_key_of(&result)}",
                                index: result.0,
                                path: result.1,
                                base,
                                finder,
                            }
                        }
                        if finder.read().results().is_empty() {
                            p {
                                role: "status",
                                class: "text-muted-foreground px-3 py-6 text-center text-[13px]",
                                "No place matches. Try the name of the town."
                            }
                        }
                    }
                }
            }
            p { class: "text-muted-foreground text-xs", role: "status",
                if finder.read().chosen.is_some() {
                    "Saved. Orders after nine leave the next day."
                } else {
                    "Several words narrow the list, like mill room."
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
