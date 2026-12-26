use leptos::ev;
use leptos::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::sortable::{Sortable, SortableLayout};
use crate::components::ui::switch::Switch;

const FRAME: &str = "bg-background hairline-ring ring-border flex w-full min-w-0 max-w-2xl flex-col gap-3 rounded-2xl p-3";

const BAR: &str = "bg-primary/70 min-w-0 flex-1 origin-bottom rounded-t-xs";

const ADD: &str = "hairline-border text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 h-8 cursor-pointer rounded-full border-dashed px-3 text-[13px] transition-colors duration-150 outline-none focus-visible:ring-[3px]";

#[derive(Clone, Copy, Debug, PartialEq)]
struct Tile {
    name: &'static str,
    value: &'static str,
    note: &'static str,
    trend: [u32; 7],
}

const TILES: [Tile; 6] = [
    Tile {
        name: "Bread sold",
        value: "184",
        note: "loaves today",
        trend: [52, 60, 48, 70, 66, 88, 92],
    },
    Tile {
        name: "Oven time",
        value: "6 h 40",
        note: "since 4 am",
        trend: [80, 74, 78, 82, 70, 76, 84],
    },
    Tile {
        name: "Flour left",
        value: "92 kg",
        note: "about four days",
        trend: [100, 88, 76, 64, 90, 72, 58],
    },
    Tile {
        name: "Pre-orders",
        value: "27",
        note: "for tomorrow",
        trend: [30, 34, 28, 44, 52, 60, 48],
    },
    Tile {
        name: "Waste",
        value: "3%",
        note: "of the day before",
        trend: [40, 32, 36, 24, 20, 22, 16],
    },
    Tile {
        name: "Takings",
        value: "$1,120",
        note: "illustrative",
        trend: [55, 58, 62, 60, 74, 82, 86],
    },
];

const FIRST_SHOWN: usize = 4;

fn hidden_of(shown: &[Tile]) -> Vec<Tile> {
    let hidden = TILES.into_iter().filter(|tile| !shown.contains(tile));
    hidden.collect()
}

fn without(shown: &[Tile], name: &str) -> Vec<Tile> {
    let kept = shown.iter().filter(|tile| tile.name != name);
    kept.copied().collect()
}

fn hint_of(is_editing: bool) -> &'static str {
    if is_editing {
        return "Drag a tile by its handle, or focus the handle and press Space, then the arrow keys.";
    }
    "Turn on Arrange to move the tiles."
}

fn bar_style_of(value: u32) -> String {
    format!("height:{value}%")
}

#[component]
fn TileBody(tile: Tile, #[prop(into, optional)] on_hide: Option<Callback<()>>) -> impl IntoView {
    let hide = on_hide.map(|on_hide| {
        view! {
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                attr:aria-label=format!("Hide {}", tile.name)
                on_click=move |_: ev::MouseEvent| on_hide.run(())
            >
                "Hide"
            </Button>
        }
    });
    let bars = tile
        .trend
        .into_iter()
        .map(|value| view! { <span class=BAR style=bar_style_of(value)></span> });
    view! {
        <div class="flex flex-col gap-3 p-3">
            <div class="flex h-7 items-center justify-between gap-2">
                <p class="text-muted-foreground truncate text-xs">{tile.name}</p>
                {hide}
            </div>
            <div class="flex items-end justify-between gap-3">
                <div class="min-w-0">
                    <p class="truncate text-lg font-semibold tabular-nums">{tile.value}</p>
                    <p class="text-muted-foreground truncate text-xs">{tile.note}</p>
                </div>
                <div aria-hidden="true" class="flex h-9 w-16 shrink-0 items-end gap-0.5">
                    {bars.collect_view()}
                </div>
            </div>
        </div>
    }
}

#[component]
pub fn Sortable02() -> impl IntoView {
    let shown = RwSignal::new(TILES[..FIRST_SHOWN].to_vec());
    let is_editing = RwSignal::new(true);
    let hidden = Memo::new(move |_| shown.with(|shown| hidden_of(shown)));
    let has_choices = move || is_editing.get() && !hidden.with(Vec::is_empty);
    let hint = move || hint_of(is_editing.get());
    let render_item = move |tile: Tile| {
        let hide = move |_: ()| shown.update(|shown| *shown = without(shown, tile.name));
        view! { <TileBody tile=tile on_hide=hide /> }.into_any()
    };
    let resting = move || {
        view! {
            <ul class="grid grid-cols-1 gap-3 sm:grid-cols-2">
                <For each=move || shown.get() key=|tile| tile.name let:tile>
                    <li class="bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
                        <TileBody tile=tile />
                    </li>
                </For>
            </ul>
        }
    };
    view! {
        <section aria-label="Bakery overview" class=FRAME>
            <div class="flex items-center justify-between gap-3 px-1">
                <h3 class="text-sm font-medium">"Bakery, this morning"</h3>
                <label class="flex items-center gap-2 text-[13px]">
                    "Arrange"
                    <Switch
                        checked=is_editing
                        on_checked_change=move |next: bool| is_editing.set(next)
                    />
                </label>
            </div>
            <Show when=move || is_editing.get() fallback=resting>
                <Sortable
                    items=shown
                    layout=SortableLayout::Grid
                    has_handle=true
                    aria_label="Tiles"
                    class="grid-cols-1 sm:grid-cols-2"
                    on_reorder={move |next: Vec<Tile>| shown.set(next)}
                    get_key=move |tile: Tile| tile.name.to_string()
                    get_label=move |tile: Tile| tile.name.to_string()
                    render_item=render_item
                />
            </Show>
            <Show when=has_choices>
                <div class="flex flex-wrap gap-2 px-1 transition-opacity duration-150 starting:opacity-0">
                    <For each=move || hidden.get() key=|tile| tile.name let:tile>
                        <button
                            type="button"
                            class=ADD
                            on:click=move |_| shown.update(|shown| shown.push(tile))
                        >
                            {format!("Add {}", tile.name)}
                        </button>
                    </For>
                </div>
            </Show>
            <p class="text-muted-foreground px-1 text-xs">{hint}</p>
        </section>
    }
}
