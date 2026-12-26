use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::Element;

use ndekoui_leptos::icons::{BrushIcon, EraserIcon, EyeIcon, UndoIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::spinner::Spinner;

use super::parts::panel::{HINT, PanelCard, use_delay};

const COLUMNS: usize = 24;

const ROWS: usize = 16;

const CELLS: usize = COLUMNS * ROWS;

const WORK_MS: u64 = 1_100;

const STAGE: &str = "focus-visible:ring-ring/40 relative grid aspect-[3/2] w-full cursor-crosshair touch-none grid-cols-[repeat(24,minmax(0,1fr))] grid-rows-[repeat(16,minmax(0,1fr))] overflow-hidden rounded-lg outline-none select-none focus-visible:ring-[3px]";

const CELL: &str = "pointer-events-none relative transition-[background-color] duration-300";

const SKY: &str = "color-mix(in oklab, var(--series-2) 22%, var(--card))";

const CLOUD: &str = "color-mix(in oklab, var(--series-2) 6%, var(--card))";

const FIELD: &str = "color-mix(in oklab, var(--series-3) 42%, var(--card))";

const FIELD_DARK: &str = "color-mix(in oklab, var(--series-3) 62%, var(--card))";

const WALL: &str = "color-mix(in oklab, var(--series-4) 38%, var(--card))";

const ROOF: &str = "color-mix(in oklab, var(--series-5) 72%, var(--card))";

const WATER: &str = "color-mix(in oklab, var(--series-2) 58%, var(--card))";

const FLOWER: &str = "color-mix(in oklab, var(--series-4) 80%, var(--card))";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Fill {
    Erase,
    Water,
    Flowers,
}

const FILLS: [(Fill, &str, &str); 3] = [
    (Fill::Erase, "erase", "Remove it"),
    (Fill::Water, "water", "Add water"),
    (Fill::Flowers, "flowers", "Add flowers"),
];

type Mask = [bool; CELLS];

type Patch = [Option<Fill>; CELLS];

const NO_PATCH: Patch = [None; CELLS];

const NO_MASK: Mask = [false; CELLS];

fn fill_of(value: &str) -> Fill {
    let found = FILLS.iter().find(|(_, name, _)| *name == value);
    match found {
        Some((fill, _, _)) => *fill,
        None => Fill::Erase,
    }
}

fn fill_segments() -> Vec<Segment> {
    let segments = FILLS.iter();
    segments
        .map(|(_, name, label)| Segment::new(*name, *label))
        .collect()
}

fn is_in_box(column: usize, row: usize, from: (usize, usize), to: (usize, usize)) -> bool {
    let is_across = (from.0..=to.0).contains(&column);
    let is_down = (from.1..=to.1).contains(&row);
    is_across && is_down
}

fn background_at(column: usize, row: usize) -> &'static str {
    if row < 9 {
        return SKY;
    }
    let is_tuft = (column * 5 + row * 3).is_multiple_of(7);
    if is_tuft {
        return FIELD_DARK;
    }
    FIELD
}

fn is_roof(column: usize, row: usize) -> bool {
    let is_level = (4..=6).contains(&row);
    if !is_level {
        return false;
    }
    let reach = row - 3;
    let distance = column.abs_diff(16);
    distance <= reach
}

fn scene_at(column: usize, row: usize) -> &'static str {
    if is_roof(column, row) {
        return ROOF;
    }
    if is_in_box(column, row, (14, 7), (18, 11)) {
        return WALL;
    }
    let is_cloud = is_in_box(column, row, (3, 3), (8, 3)) || is_in_box(column, row, (4, 2), (6, 2));
    if is_cloud {
        return CLOUD;
    }
    background_at(column, row)
}

fn filled_at(fill: Fill, column: usize, row: usize) -> &'static str {
    match fill {
        Fill::Erase => background_at(column, row),
        Fill::Water => WATER,
        Fill::Flowers => {
            let is_flower = (column * 3 + row * 5).is_multiple_of(4);
            if is_flower {
                return FLOWER;
            }
            background_at(column, row)
        }
    }
}

fn color_at(index: usize, patch: &Patch, shows_original: bool) -> &'static str {
    let column = index % COLUMNS;
    let row = index / COLUMNS;
    let original = scene_at(column, row);
    if shows_original {
        return original;
    }
    match patch[index] {
        Some(fill) => filled_at(fill, column, row),
        None => original,
    }
}

fn cell_style_of(color: &str) -> String {
    format!("background-color:{color}")
}

fn cell_at(x: f64, y: f64, width: f64, height: f64) -> usize {
    let column = (x / width * COLUMNS as f64).floor();
    let row = (y / height * ROWS as f64).floor();
    let column = column.clamp(0.0, (COLUMNS - 1) as f64);
    let row = row.clamp(0.0, (ROWS - 1) as f64);
    row as usize * COLUMNS + column as usize
}

fn brushed(mask: &Mask, center: usize, reach: usize, is_painting: bool) -> Mask {
    let mut next = *mask;
    let center_column = center % COLUMNS;
    let center_row = center / COLUMNS;
    for (index, cell) in next.iter_mut().enumerate() {
        let across = (index % COLUMNS).abs_diff(center_column);
        let down = (index / COLUMNS).abs_diff(center_row);
        let is_near = across.max(down) <= reach;
        if is_near {
            *cell = is_painting;
        }
    }
    next
}

fn stroke_between(from: usize, to: usize) -> Vec<usize> {
    let from_column = (from % COLUMNS) as f64;
    let from_row = (from / COLUMNS) as f64;
    let across = (to % COLUMNS) as f64 - from_column;
    let down = (to / COLUMNS) as f64 - from_row;
    let longest = across.abs().max(down.abs());
    let steps = longest.max(1.0);
    let mut cells = Vec::new();
    for step in 1..=steps as usize {
        let share = step as f64 / steps;
        let column = (from_column + across * share).round() as usize;
        let row = (from_row + down * share).round() as usize;
        cells.push(row * COLUMNS + column);
    }
    cells
}

fn patched(patch: &Patch, mask: &Mask, fill: Fill) -> Patch {
    let mut next = *patch;
    for (index, is_masked) in mask.iter().enumerate() {
        if *is_masked {
            next[index] = Some(fill);
        }
    }
    next
}

fn moved(cursor: usize, key: &str) -> Option<usize> {
    let column = cursor % COLUMNS;
    let row = cursor / COLUMNS;
    let (column, row) = match key {
        "ArrowLeft" => (column.saturating_sub(1), row),
        "ArrowRight" => ((column + 1).min(COLUMNS - 1), row),
        "ArrowUp" => (column, row.saturating_sub(1)),
        "ArrowDown" => (column, (row + 1).min(ROWS - 1)),
        _ => return None,
    };
    Some(row * COLUMNS + column)
}

fn reach_of(size: &str) -> usize {
    match size {
        "small" => 0,
        "large" => 2,
        _ => 1,
    }
}

fn size_segments() -> Vec<Segment> {
    vec![
        Segment::new("small", "Small"),
        Segment::new("medium", "Medium"),
        Segment::new("large", "Large"),
    ]
}

fn mask_line_of(count: usize) -> String {
    if count == 0 {
        return "Paint over the part to change.".to_string();
    }
    let squares = count_of(count, "square", None);
    format!("{squares} selected")
}

fn tool_variant_of(is_on: bool) -> ButtonVariant {
    if is_on {
        return ButtonVariant::Secondary;
    }
    ButtonVariant::Ghost
}

fn cell_under(event: &ev::PointerEvent) -> Option<usize> {
    let target = event.current_target()?;
    let element = target.dyn_into::<Element>().ok()?;
    let rect = element.get_bounding_client_rect();
    let x = f64::from(event.client_x()) - rect.left();
    let y = f64::from(event.client_y()) - rect.top();
    Some(cell_at(x, y, rect.width(), rect.height()))
}

#[component]
pub fn AiStudio08() -> impl IntoView {
    let mask = RwSignal::new(NO_MASK);
    let patch = RwSignal::new(NO_PATCH);
    let past = RwSignal::new(Vec::<Patch>::new());
    let fill = RwSignal::new("erase".to_string());
    let size = RwSignal::new("medium".to_string());
    let is_painting = RwSignal::new(true);
    let is_down = RwSignal::new(false);
    let is_working = RwSignal::new(false);
    let shows_original = RwSignal::new(false);
    let cursor = RwSignal::new(5 * COLUMNS + 16);
    let has_keys = RwSignal::new(false);
    let notice = RwSignal::new(String::new());
    let masked = Memo::new(move |_| mask.with(|cells| cells.iter().filter(|cell| **cell).count()));

    use_delay(is_working, WORK_MS, move || {
        let before = patch.get_untracked();
        let chosen = fill.with_untracked(|name| fill_of(name));
        let next = mask.with_untracked(|cells| patched(&before, cells, chosen));
        past.update(|kept| kept.push(before));
        patch.set(next);
        mask.set(NO_MASK);
        is_working.set(false);
        notice.set("The selected part was redrawn".to_string());
    });

    let brush_at = move |cell: usize| {
        let reach = size.with_untracked(|name| reach_of(name));
        let paints = is_painting.get_untracked();
        let next = mask.with_untracked(|cells| brushed(cells, cell, reach, paints));
        mask.set(next);
        cursor.set(cell);
    };
    let drag_to = move |cell: usize| {
        let start = cursor.get_untracked();
        for passed in stroke_between(start, cell) {
            brush_at(passed);
        }
    };
    let paint_from = move |event: &ev::PointerEvent, is_start: bool| {
        if is_working.get_untracked() {
            return;
        }
        let Some(cell) = cell_under(event) else {
            return;
        };
        if is_start {
            brush_at(cell);
            return;
        }
        drag_to(cell);
    };
    let press = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let is_brush_key = key == " " || key == "Enter";
        if is_brush_key {
            event.prevent_default();
            if !is_working.get_untracked() {
                brush_at(cursor.get_untracked());
            }
            return;
        }
        let Some(next) = moved(cursor.get_untracked(), &key) else {
            return;
        };
        event.prevent_default();
        has_keys.set(true);
        cursor.set(next);
    };
    let undo = move |_: ev::MouseEvent| {
        let last = past.try_update(Vec::pop).flatten();
        if let Some(last) = last {
            patch.set(last);
            shows_original.set(false);
            notice.set("Last change undone".to_string());
        }
    };
    let has_no_past = Signal::derive(move || past.with(Vec::is_empty));
    let cannot_undo = Signal::derive(move || has_no_past.get() || is_working.get());
    let cannot_redraw = Signal::derive(move || {
        let is_empty = masked.get() == 0;
        is_empty || is_working.get()
    });
    let paint_variant = Signal::derive(move || tool_variant_of(is_painting.get()));
    let rub_variant = Signal::derive(move || tool_variant_of(!is_painting.get()));
    let choose_paint = move |_: ev::MouseEvent| is_painting.set(true);
    let choose_rub = move |_: ev::MouseEvent| is_painting.set(false);
    let change_size = move |next: String| size.set(next);
    let change_fill = move |next: String| fill.set(next);
    let toggle_original = move |_: ev::MouseEvent| shows_original.update(|shown| *shown = !*shown);
    let redraw = move |_: ev::MouseEvent| {
        shows_original.set(false);
        is_working.set(true);
    };
    let cells = (0..CELLS).map(move |index| {
        let style = move || {
            let color = patch.with(|current| color_at(index, current, shows_original.get()));
            cell_style_of(color)
        };
        let is_masked = move || mask.with(|current| current[index]);
        let is_cursor = move || {
            let is_here = cursor.get() == index;
            has_keys.get() && is_here
        };
        view! {
            <span aria-hidden="true" class=CELL style=style>
                <Show when=is_masked>
                    <span class="bg-primary/55 absolute inset-0"></span>
                </Show>
                <Show when=is_cursor>
                    <span class="ring-foreground absolute inset-0 z-10 rounded-[2px] ring-2"></span>
                </Show>
            </span>
        }
    });

    view! {
        <PanelCard
            class="max-w-xl"
            title="Edit a part of the picture"
            hint="Only what you paint over is redrawn."
            note="Simulated edit on a small drawn scene."
            action=move || {
                view! {
                    <Button variant=ButtonVariant::Ghost disabled=cannot_undo on_click=undo>
                        <UndoIcon />
                        "Undo"
                    </Button>
                }
            }
        >
            <div class="flex flex-wrap items-center gap-2">
                <div role="group" aria-label="Tool" class="flex gap-1">
                    <Button
                        size=ButtonSize::Sm
                        variant=paint_variant
                        attr:aria-pressed=move || is_painting.get().to_string()
                        on_click=choose_paint
                    >
                        <BrushIcon />
                        "Paint"
                    </Button>
                    <Button
                        size=ButtonSize::Sm
                        variant=rub_variant
                        attr:aria-pressed=move || (!is_painting.get()).to_string()
                        on_click=choose_rub
                    >
                        <EraserIcon />
                        "Rub out"
                    </Button>
                </div>
                <Segments
                    value=size
                    segments=size_segments()
                    label="Brush size"
                    on_value_change=change_size
                />
            </div>
            <div class="relative">
                <div
                    role="application"
                    tabindex="0"
                    aria-label="Picture of a house in a field. Use the arrow keys to move and Space to paint."
                    class=STAGE
                    on:pointerdown=move |event| {
                        is_down.set(true);
                        has_keys.set(false);
                        paint_from(&event, true);
                    }
                    on:pointermove=move |event| {
                        if is_down.get_untracked() {
                            paint_from(&event, false);
                        }
                    }
                    on:pointerup=move |_| is_down.set(false)
                    on:pointercancel=move |_| is_down.set(false)
                    on:pointerleave=move |_| is_down.set(false)
                    on:blur=move |_| has_keys.set(false)
                    on:keydown=press
                >
                    {cells.collect_view()}
                </div>
                <Show when=move || is_working.get()>
                    <div class="bg-card/60 absolute inset-0 flex items-center justify-center rounded-lg transition-opacity duration-200 starting:opacity-0">
                        <Spinner label="Redrawing the selected part" />
                    </div>
                </Show>
            </div>
            <div class="flex flex-wrap items-center justify-between gap-2">
                <p class=HINT>{move || mask_line_of(masked.get())}</p>
                <Button
                    size=ButtonSize::Sm
                    variant=ButtonVariant::Ghost
                    disabled=has_no_past
                    attr:aria-pressed=move || shows_original.get().to_string()
                    on_click=toggle_original
                >
                    <EyeIcon />
                    <Show when=move || shows_original.get() fallback=|| "Show the original">
                        "Show the edit"
                    </Show>
                </Button>
            </div>
            <div class="flex flex-wrap items-center gap-2">
                <Segments
                    value=fill
                    segments=fill_segments()
                    label="What to draw instead"
                    on_value_change=change_fill
                />
                <Button
                    class="ms-auto"
                    disabled=cannot_redraw
                    focusable_when_disabled=true
                    on_click=redraw
                >
                    "Redraw selection"
                </Button>
            </div>
            <LiveRegion message=notice />
        </PanelCard>
    }
}
