use dioxus::prelude::*;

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
fn TileBody(tile: Tile, on_hide: Option<EventHandler<()>>) -> Element {
    rsx! {
        div { class: "flex flex-col gap-3 p-3",
            div { class: "flex h-7 items-center justify-between gap-2",
                p { class: "text-muted-foreground truncate text-xs", "{tile.name}" }
                if let Some(on_hide) = on_hide {
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        aria_label: "Hide {tile.name}",
                        onclick: move |_| on_hide.call(()),
                        "Hide"
                    }
                }
            }
            div { class: "flex items-end justify-between gap-3",
                div { class: "min-w-0",
                    p { class: "truncate text-lg font-semibold tabular-nums", "{tile.value}" }
                    p { class: "text-muted-foreground truncate text-xs", "{tile.note}" }
                }
                div { "aria-hidden": "true", class: "flex h-9 w-16 shrink-0 items-end gap-0.5",
                    for (index , value) in tile.trend.into_iter().enumerate() {
                        span { key: "{index}", class: BAR, style: bar_style_of(value) }
                    }
                }
            }
        }
    }
}

#[component]
pub fn Sortable02() -> Element {
    let mut shown = use_signal(|| TILES[..FIRST_SHOWN].to_vec());
    let mut is_editing = use_signal(|| true);
    let hidden = hidden_of(&shown.read());
    let has_hidden = !hidden.is_empty();
    let hint = hint_of(is_editing());
    rsx! {
        section { aria_label: "Bakery overview", class: FRAME,
            div { class: "flex items-center justify-between gap-3 px-1",
                h3 { class: "text-sm font-medium", "Bakery, this morning" }
                label { class: "flex items-center gap-2 text-[13px]",
                    "Arrange"
                    Switch {
                        checked: is_editing(),
                        on_checked_change: move |next: bool| is_editing.set(next),
                    }
                }
            }
            if is_editing() {
                Sortable {
                    items: shown(),
                    layout: SortableLayout::Grid,
                    has_handle: true,
                    aria_label: "Tiles",
                    class: "grid-cols-1 sm:grid-cols-2",
                    on_reorder: move |next: Vec<Tile>| shown.set(next),
                    get_key: move |tile: Tile| tile.name.to_string(),
                    get_label: move |tile: Tile| tile.name.to_string(),
                    render_item: move |tile: Tile| rsx! {
                        TileBody {
                            tile,
                            on_hide: move |_: ()| {
                                let next = without(&shown.read(), tile.name);
                                shown.set(next);
                            },
                        }
                    },
                }
            } else {
                ul { class: "grid grid-cols-1 gap-3 sm:grid-cols-2",
                    for tile in shown.cloned() {
                        li {
                            key: "{tile.name}",
                            class: "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                            TileBody { tile }
                        }
                    }
                }
            }
            if is_editing() && has_hidden {
                div { class: "flex flex-wrap gap-2 px-1 transition-opacity duration-150 starting:opacity-0",
                    for tile in hidden {
                        button {
                            key: "{tile.name}",
                            r#type: "button",
                            class: ADD,
                            onclick: move |_| shown.write().push(tile),
                            "Add {tile.name}"
                        }
                    }
                }
            }
            p { class: "text-muted-foreground px-1 text-xs", "{hint}" }
        }
    }
}
