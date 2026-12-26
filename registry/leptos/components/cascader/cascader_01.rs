use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, ChevronRightIcon, ChevronsUpDownIcon, MapPinIcon};
use ndekoui_leptos::use_id;

use crate::components::ui::page_moves::reveal_in;
use crate::components::ui::popover::{
    Align, OpenChangeReason, Popover, PopoverContent, PopoverTrigger,
};

use super::parts::looks::{COLUMN, OPTION, POPUP, TRIGGER, present_if};
use super::parts::places::{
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
fn PlaceOption(path: Path, base: RwSignal<String>, choice: RwSignal<Choice>) -> impl IntoView {
    let is_final = is_leaf(&path);
    let name = name_at(&path);
    let id = option_id_of(&base.read_untracked(), &path);
    let path = RwSignal::new(path);
    let step = move |_: ev::MouseEvent| {
        let path = path.read_untracked().clone();
        choice.write().step(path);
    };
    view! {
        <div
            id=id
            role="treeitem"
            aria-selected=move || choice.read().is_chosen(&path.read()).to_string()
            data-on=move || present_if(choice.read().is_on(&path.read()))
            data-lit=move || present_if(choice.read().lit == *path.read())
            class=OPTION
            on:click=step
        >
            <span class="min-w-0 flex-1 truncate">{name}</span>
            <Show when=move || !is_final>
                <ChevronRightIcon class="text-muted-foreground" />
            </Show>
            <Show when=move || choice.read().is_chosen(&path.read())>
                <CheckIcon class="text-primary-ink" />
            </Show>
        </div>
    }
}

#[component]
pub fn Cascader01() -> impl IntoView {
    let choice = RwSignal::new(Choice::default());
    let id = use_id();
    let base = RwSignal::new(id);
    let press_key = move |event: ev::KeyboardEvent| {
        let is_handled = choice.write().press(&event.key());
        if !is_handled {
            return;
        }
        event.prevent_default();
        let id = option_id_of(&base.read_untracked(), &choice.read_untracked().lit);
        reveal_in(&base.read_untracked(), &id, 8.0);
    };
    view! {
        <div class="flex w-full max-w-sm flex-col gap-1.5">
            <span id=format!("{}-label", base.read_untracked()) class="text-[13px] font-medium">
                "Pickup place"
            </span>
            <Popover
                open=Signal::derive(move || choice.read().is_open)
                on_open_change=move |change: (bool, OpenChangeReason)| choice.write().change_open(change.0)
            >
                <PopoverTrigger
                    class=TRIGGER
                    attr:aria-label=move || format!("Pickup place, {}", trigger_text_of(choice.read().chosen.as_ref()))
                >
                    <MapPinIcon />
                    <span class="min-w-0 flex-1 truncate">
                        {move || trigger_text_of(choice.read().chosen.as_ref())}
                    </span>
                    <ChevronsUpDownIcon />
                </PopoverTrigger>
                <PopoverContent align=Align::Start class=POPUP>
                    <div
                        id=base.read_untracked().clone()
                        role="tree"
                        tabindex="0"
                        aria-label="Places"
                        aria-activedescendant=move || option_id_of(&base.read_untracked(), &choice.read().lit)
                        class="flex h-56 overflow-x-auto outline-none"
                        on:keydown=press_key
                    >
                        <For
                            each=move || columns_of(&choice.read().lit)
                            key=|parent| key_of(parent)
                            let:parent
                        >
                            <div role="group" class=COLUMN>
                                <For
                                    each=move || children_of(&parent)
                                    key=|path| key_of(path)
                                    let:path
                                >
                                    <PlaceOption path=path base=base choice=choice />
                                </For>
                            </div>
                        </For>
                    </div>
                </PopoverContent>
            </Popover>
            <p class="text-muted-foreground text-xs">
                "The van stops there between eight and nine."
            </p>
        </div>
    }
}
