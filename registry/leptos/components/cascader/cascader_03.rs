use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ChevronRightIcon, XIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;

use super::parts::looks::COLUMN;
use super::parts::places::{
    Path, child_of, columns_of, is_leaf, key_of, leaves_under, place_at, places_at, text_of,
};

const SHOWN_TAGS: usize = 3;

const TAG: &str = "bg-foreground/[0.06] flex h-6 max-w-full items-center gap-1 rounded-full pr-1 pl-2.5 text-xs transition-[opacity,scale] duration-200 ease-(--ease-out-strong) starting:scale-90 starting:opacity-0 motion-reduce:transition-opacity";

const DROP: &str = "text-muted-foreground hover:bg-foreground/10 hover:text-foreground focus-visible:ring-ring/40 flex size-4 cursor-pointer items-center justify-center rounded-full outline-none focus-visible:ring-[3px] [&_svg]:size-3";

const OPEN: &str = "focus-visible:ring-ring/40 flex h-8 min-w-0 flex-1 cursor-pointer items-center gap-2 rounded-md px-1.5 text-left text-[13px] outline-none hover:bg-foreground/5 focus-visible:ring-[3px] aria-expanded:bg-foreground/[0.07] [&_svg]:size-3.5";

#[derive(Clone, Copy, Debug, PartialEq)]
enum Tick {
    None,
    Some,
    All,
}

#[derive(Clone, Debug, PartialEq)]
struct Zones {
    chosen: Vec<Path>,
    column: Path,
}

impl Zones {
    fn new() -> Self {
        Self {
            chosen: leaves_under(&[0, 0]),
            column: vec![0],
        }
    }

    fn tick_of(&self, path: &[usize]) -> Tick {
        let leaves = leaves_under(path);
        let chosen = leaves.iter().filter(|leaf| self.chosen.contains(leaf));
        let count = chosen.count();
        if count == 0 {
            return Tick::None;
        }
        if count == leaves.len() {
            return Tick::All;
        }
        Tick::Some
    }

    fn toggle(&mut self, path: &[usize]) {
        let leaves = leaves_under(path);
        let was_full = self.tick_of(path) == Tick::All;
        self.chosen.retain(|kept| !leaves.contains(kept));
        if !was_full {
            self.chosen.extend(leaves);
        }
    }

    fn tags_under(&self, path: &[usize]) -> Vec<Path> {
        let is_full = !path.is_empty() && self.tick_of(path) == Tick::All;
        if is_full {
            return vec![path.to_vec()];
        }
        let mut tags = Vec::new();
        for index in 0..places_at(path).len() {
            tags.extend(self.tags_under(&child_of(path, index)));
        }
        tags
    }

    fn tags(&self) -> Vec<Path> {
        let mut tags = self.tags_under(&[]);
        tags.truncate(SHOWN_TAGS);
        tags
    }

    fn hidden_count(&self) -> usize {
        self.tags_under(&[]).len().saturating_sub(SHOWN_TAGS)
    }

    fn summary(&self) -> String {
        match self.chosen.len() {
            0 => "No place yet, the offer would reach nobody".to_string(),
            count => format!("The offer reaches {}", count_of(count, "place", None)),
        }
    }
}

fn children_of(parent: &[usize]) -> Vec<Path> {
    let indexes = 0..places_at(parent).len();
    indexes.map(|index| child_of(parent, index)).collect()
}

fn name_at(path: &[usize]) -> &'static str {
    place_at(path).map(|place| place.name).unwrap_or_default()
}

#[component]
fn ZoneRow(path: Path, zones: RwSignal<Zones>) -> impl IntoView {
    let name = name_at(&path);
    let is_final = is_leaf(&path);
    let path = RwSignal::new(path);
    let toggle = move |_: bool| {
        let path = path.read_untracked().clone();
        zones.write().toggle(&path);
    };
    let open = move |_: ev::MouseEvent| {
        let path = path.read_untracked().clone();
        if is_leaf(&path) {
            zones.write().toggle(&path);
            return;
        }
        zones.write().column = path;
    };
    view! {
        <div class="flex h-8 shrink-0 items-center gap-1.5 pl-2">
            <Checkbox
                attr:aria-label=format!("Choose {name}")
                checked=Signal::derive(move || zones.read().tick_of(&path.read()) == Tick::All)
                indeterminate=Signal::derive(move || zones.read().tick_of(&path.read()) == Tick::Some)
                on_checked_change=toggle
            />
            <button
                type="button"
                aria-expanded=move || zones.read().column.starts_with(&path.read()).to_string()
                class=OPEN
                on:click=open
            >
                <span class="min-w-0 flex-1 truncate">{name}</span>
                <Show when=move || !is_final>
                    <ChevronRightIcon class="text-muted-foreground" />
                </Show>
            </button>
        </div>
    }
}

#[component]
fn ZoneTag(path: Path, zones: RwSignal<Zones>) -> impl IntoView {
    let name = name_at(&path);
    let path = RwSignal::new(path);
    let remove = move |_: ev::MouseEvent| {
        let path = path.read_untracked().clone();
        zones.write().toggle(&path);
    };
    view! {
        <li class=TAG>
            <span class="truncate">{name}</span>
            <button type="button" aria-label=format!("Remove {name}") class=DROP on:click=remove>
                <XIcon />
            </button>
        </li>
    }
}

#[component]
pub fn Cascader03() -> impl IntoView {
    let zones = RwSignal::new(Zones::new());
    view! {
        <section
            aria-label="Where the offer shows"
            class="bg-card hairline-ring ring-border flex w-full min-w-0 max-w-xl flex-col overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <header class="hairline-b border-border flex flex-col gap-2 p-4">
                <div class="flex items-center justify-between gap-2">
                    <h3 class="text-sm font-medium">"Where the offer shows"</h3>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        disabled=Signal::derive(move || zones.read().chosen.is_empty())
                        on_click=move |_: ev::MouseEvent| zones.write().chosen.clear()
                    >
                        "Clear"
                    </Button>
                </div>
                <ul aria-label="Chosen places" class="flex min-h-6 flex-wrap items-center gap-1.5">
                    <For each=move || zones.read().tags() key=|path| key_of(path) let:path>
                        <ZoneTag path=path zones=zones />
                    </For>
                    <Show when={ move || zones.read().hidden_count() > 0 }>
                        <li class="text-muted-foreground text-xs tabular-nums">
                            {move || format!("and {} more", zones.read().hidden_count())}
                        </li>
                    </Show>
                    <Show when=move || zones.read().chosen.is_empty()>
                        <li class="text-muted-foreground text-xs">
                            "Tick a region, a town or a single shop"
                        </li>
                    </Show>
                </ul>
            </header>
            <div class="flex h-60 overflow-x-auto">
                <For
                    each=move || columns_of(&zones.read().column)
                    key=|parent| key_of(parent)
                    let:parent
                >
                    {
                        let column_label = text_of(&parent);
                        view! {
                    <div
                        role="group"
                        aria-label=column_label
                        class=cn(&[COLUMN, "min-w-40 flex-1"])
                    >
                        <For each=move || children_of(&parent) key=|path| key_of(path) let:path>
                            <ZoneRow path=path zones=zones />
                        </For>
                    </div>
                        }
                    }
                </For>
            </div>
            <footer class="hairline-t border-border px-4 py-2.5">
                <p role="status" class="text-muted-foreground text-xs tabular-nums">
                    {move || zones.read().summary()}
                </p>
            </footer>
        </section>
    }
}
