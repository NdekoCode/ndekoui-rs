use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{MapPinIcon, SearchIcon, XIcon};
use ndekoui_leptos::{cn, use_id};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::looks::{OPTION, present_if};
use super::parts::places::{Path, key_of, leaves_under, place_at, text_of};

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
    base: RwSignal<String>,
    finder: RwSignal<Finder>,
) -> impl IntoView {
    let name = name_at(&path);
    let parents = parents_text_of(&path);
    let path = RwSignal::new(path);
    let choose = move |_: ev::MouseEvent| {
        let path = path.read_untracked().clone();
        finder.write().choose(path);
    };
    view! {
        <div
            id=option_id_of(&base.read_untracked(), index)
            role="option"
            aria-selected=move || (finder.read().lit == index).to_string()
            data-on=move || present_if(finder.read().lit == index)
            class=cn(&[OPTION, "h-11"])
            on:pointerdown=move |event| event.prevent_default()
            on:pointerenter=move |_| finder.write().lit = index
            on:click=choose
        >
            <MapPinIcon class="text-muted-foreground" />
            <span class="flex min-w-0 flex-1 flex-col">
                <span class="truncate">
                    <For
                        each=move || pieces_of(name, &finder.read().query)
                        key=|piece| piece.key.clone()
                        let:piece
                    >
                        <span class=piece_class_of(piece.is_match)>{piece.text}</span>
                    </For>
                </span>
                <span class="text-muted-foreground truncate text-xs">{parents}</span>
            </span>
        </div>
    }
}

#[component]
pub fn Cascader02() -> impl IntoView {
    let finder = RwSignal::new(Finder::default());
    let id = use_id();
    let base = RwSignal::new(id);
    let press_key = move |event: ev::KeyboardEvent| {
        let is_handled = finder.write().press(&event.key());
        if is_handled {
            event.prevent_default();
        }
    };
    view! {
        <div class="flex w-full max-w-sm flex-col gap-1.5">
            <label for=format!("{}-field", base.read_untracked()) class="text-[13px] font-medium">
                "Where should it go?"
            </label>
            <div class="relative">
                <div class=FIELD>
                    <SearchIcon class="text-muted-foreground" />
                    <input
                        id=format!("{}-field", base.read_untracked())
                        type="text"
                        role="combobox"
                        autocomplete="off"
                        placeholder="Type a shop, a town or a region"
                        aria-expanded=move || finder.read().is_open.to_string()
                        aria-controls=move || {
                            let is_open = finder.read().is_open;
                            is_open.then(|| format!("{}-list", base.read_untracked()))
                        }
                        aria-activedescendant=move || {
                            let finder = finder.read();
                            let base = base.read_untracked();
                            finder.is_open.then(|| option_id_of(&base, finder.lit))
                        }
                        class="placeholder:text-muted-foreground/75 h-full min-w-0 flex-1 bg-transparent text-base outline-none md:text-[13px]"
                        prop:value=move || finder.read().query.clone()
                        on:input=move |event| finder.write().type_text(event_target_value(&event))
                        on:focus=move |_| finder.write().open()
                        on:blur=move |_| finder.write().leave()
                        on:keydown=press_key
                    />
                    <Show when=move || finder.read().chosen.is_some()>
                        <Button
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::IconSm
                            attr:aria-label="Clear the place"
                            on_click=move |_: ev::MouseEvent| finder.write().clear()
                        >
                            <XIcon />
                        </Button>
                    </Show>
                </div>
                <Show when=move || finder.read().is_open>
                    <div
                        id=format!("{}-list", base.read_untracked())
                        role="listbox"
                        aria-label="Places"
                        class=LIST
                    >
                        <For
                            each=move || finder.read().numbered_results()
                            key=row_key_of
                            let:result
                        >
                            <ResultOption index=result.0 path=result.1 base=base finder=finder />
                        </For>
                        <Show when=move || finder.read().results().is_empty()>
                            <p
                                role="status"
                                class="text-muted-foreground px-3 py-6 text-center text-[13px]"
                            >
                                "No place matches. Try the name of the town."
                            </p>
                        </Show>
                    </div>
                </Show>
            </div>
            <p class="text-muted-foreground text-xs" role="status">
                <Show
                    when=move || finder.read().chosen.is_some()
                    fallback=move || {
                        view! {
                            "Several words narrow the list, like mill room."
                        }
                    }
                >
                    "Saved. Orders after nine leave the next day."
                </Show>
            </p>
        </div>
    }
}
