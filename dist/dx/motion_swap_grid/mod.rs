use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::core::Task;
use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::motion::{Transition, use_layout_slide};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

/// A tile of the grid.
#[derive(Clone, PartialEq)]
pub struct SwapGridItem {
    /// What the slots name the tile by.
    pub id: String,
    /// The name screen readers hear.
    pub label: String,
    /// What the tile shows.
    pub content: Element,
}

/// The id of the tile in each slot, or `None` for an empty slot.
pub type SwapGridSlots = Vec<Option<String>>;

/// How a tile settles in its slot.
const SETTLE: Transition = Transition::spring(0.4, 0.0);

const DEFAULT_COLUMNS: usize = 3;

/// Where the script takes the mark of the grid.
const MARK_SLOT: &str = "__MARK__";

/// Follows the pointer that drags a tile of the grid marked `__MARK__`. A
/// press becomes a drag after 4 px; the grid hears `start`, `move`, then
/// `drop` or `cancel`, each with the tile's place among the tiles, how far
/// it is drawn from its slot and the slot under the pointer. It stops at
/// the first message it receives.
const FOLLOW_POINTER: &str = r#"
await new Promise(requestAnimationFrame);
const grid = document.querySelector(`[data-ndekoui-swap-grid="__MARK__"]`);
if (!grid) {
  return;
}
const THRESHOLD = 4;
const CONTROLS =
  'button, a, input, select, textarea, [contenteditable="true"]';
const slots = () => [...grid.querySelectorAll(":scope > [data-empty]")];
const tiles = () => [...grid.querySelectorAll(":scope > [data-grabbed]")];
let session = null;
function slotAt(event) {
  return slots().findIndex((slot) => {
    const box = slot.getBoundingClientRect();
    const isInsideX = event.clientX >= box.left && event.clientX <= box.right;
    const isInsideY = event.clientY >= box.top && event.clientY <= box.bottom;
    return isInsideX && isInsideY;
  });
}
function tell(kind, event) {
  const x = session.originX + event.clientX - session.startX;
  const y = session.originY + event.clientY - session.startY;
  dioxus.send([kind, session.place, x, y, slotAt(event)]);
}
function press(event) {
  const isMainButton = event.button === 0;
  const isIgnored = session !== null || !isMainButton;
  if (isIgnored) {
    return;
  }
  const place = tiles().findIndex((tile) => tile.contains(event.target));
  if (place < 0) {
    return;
  }
  const tile = tiles()[place];
  const control = event.target.closest(CONTROLS);
  const isOnControl = control !== null && tile.contains(control);
  if (isOnControl) {
    return;
  }
  session = {
    tile,
    place,
    pointerId: event.pointerId,
    startX: event.clientX,
    startY: event.clientY,
    originX: 0,
    originY: 0,
    isActive: false,
  };
}
function activate() {
  const { tile, pointerId } = session;
  session.isActive = true;
  tile.setPointerCapture(pointerId);
  const drawn = tile.getBoundingClientRect();
  for (const animation of tile.getAnimations()) {
    animation.cancel();
  }
  const resting = tile.getBoundingClientRect();
  session.originX = drawn.left - resting.left;
  session.originY = drawn.top - resting.top;
  window.getSelection()?.removeAllRanges();
}
function isOfSession(event) {
  if (session === null) {
    return false;
  }
  const isSamePointer = event.pointerId === session.pointerId;
  return isSamePointer && session.tile.contains(event.target);
}
function follow(event) {
  if (!isOfSession(event)) {
    return;
  }
  if (session.isActive) {
    tell("move", event);
    return;
  }
  const deltaX = event.clientX - session.startX;
  const deltaY = event.clientY - session.startY;
  const distance = Math.hypot(deltaX, deltaY);
  if (distance < THRESHOLD) {
    return;
  }
  activate();
  tell("start", event);
}
function end(kind, event) {
  if (!isOfSession(event)) {
    return;
  }
  if (session.isActive) {
    tell(kind, event);
  }
  session = null;
}
const release = (event) => end("drop", event);
const cancel = (event) => end("cancel", event);
grid.addEventListener("pointerdown", press);
grid.addEventListener("pointermove", follow);
grid.addEventListener("pointerup", release);
grid.addEventListener("pointercancel", cancel);
await dioxus.recv();
grid.removeEventListener("pointerdown", press);
grid.removeEventListener("pointermove", follow);
grid.removeEventListener("pointerup", release);
grid.removeEventListener("pointercancel", cancel);
"#;

/// What the script sends: the kind of step, the tile's place among the
/// tiles, how far it is drawn from its slot across and down, and the slot
/// under the pointer, or -1.
type PointerStep = (String, usize, f64, f64, i64);

/// The number of the next grid, for its mark.
static NEXT_GRID: AtomicU64 = AtomicU64::new(0);

const GRID: &str = "relative grid gap-3";

const SLOT: &str = "hairline-border rounded-xl border-dashed border-transparent transition-colors duration-150 ease-(--ease-out-strong) data-[empty=true]:border-foreground/15 data-[target=true]:border-primary/50 data-[target=true]:bg-primary/[0.06]";

const TILE: &str = "group/tile relative z-10 cursor-grab touch-none rounded-xl outline-none select-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring data-[dragging=true]:z-30 data-[dragging=true]:cursor-grabbing data-[grabbed=true]:z-20";

const TILE_SURFACE: &str = "size-full rounded-xl bg-card text-card-foreground hairline-ring ring-border shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-[scale,box-shadow] duration-150 ease-(--ease-out-strong) motion-safe:group-data-[dragging=true]/tile:scale-[1.03] motion-safe:group-data-[grabbed=true]/tile:scale-[1.03] group-data-[dragging=true]/tile:shadow-[0_12px_32px_-8px_rgb(0_0_0/0.18)] group-data-[grabbed=true]/tile:ring-primary/60 group-data-[target=true]/tile:ring-primary/60";

const HINT: &str = "Press Enter or Space to pick up an item, the arrow keys to swap it with its neighbour, Enter to drop it and Escape to cancel.";

/// A distance across and down, in pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Offset {
    x: f64,
    y: f64,
}

/// A tile picked up with the keyboard.
#[derive(Clone)]
struct Grab {
    id: String,
    origin_slots: SwapGridSlots,
}

#[derive(Clone, Copy)]
struct Step {
    rows: isize,
    columns: isize,
}

fn step_of(key: &str) -> Option<Step> {
    let (rows, columns) = match key {
        "ArrowUp" => (-1, 0),
        "ArrowDown" => (1, 0),
        "ArrowLeft" => (0, -1),
        "ArrowRight" => (0, 1),
        _ => return None,
    };
    Some(Step { rows, columns })
}

fn placement_of(index: usize, columns: usize) -> String {
    let column = index % columns + 1;
    let row = index / columns + 1;
    format!("grid-column:{column};grid-row:{row}")
}

fn position_of(index: usize, columns: usize) -> String {
    let column = index % columns + 1;
    let row = index / columns + 1;
    format!("row {row}, column {column}")
}

fn neighbour_of(index: usize, step: Step, columns: usize, slot_count: usize) -> Option<usize> {
    let column = index % columns;
    let row = index / columns;
    let next_column = column.checked_add_signed(step.columns)?;
    let next_row = row.checked_add_signed(step.rows)?;
    let is_outside_row = next_column >= columns;
    if is_outside_row {
        return None;
    }
    let row_start = next_row * columns;
    let next_index = row_start + next_column;
    let is_inside_grid = next_index < slot_count;
    is_inside_grid.then_some(next_index)
}

fn initial_slots_of(items: &[SwapGridItem], default_slots: Option<SwapGridSlots>) -> SwapGridSlots {
    if let Some(slots) = default_slots {
        return slots;
    }
    items.iter().map(|item| Some(item.id.clone())).collect()
}

fn slot_of(slots: &[Option<String>], id: &str) -> Option<usize> {
    slots.iter().position(|slot| slot.as_deref() == Some(id))
}

/// The transform of a tile drawn at `offset` from its slot.
fn transform_of(offset: Offset) -> String {
    let is_at_rest = offset == Offset::default();
    if is_at_rest {
        return "none".to_string();
    }
    let Offset { x, y } = offset;
    format!("translateX({x}px) translateY({y}px)")
}

fn is_activation_key(key: &str) -> bool {
    matches!(key, "Enter" | " ")
}

/// The tile the pointer drags.
#[derive(Clone, PartialEq)]
struct DraggedTile {
    id: String,
    offset: Offset,
}

/// The grid's state, shared by its tiles.
#[derive(Clone, Copy, PartialEq)]
struct Grid {
    /// The items as the caller last gave them.
    items: CopyValue<Vec<SwapGridItem>>,
    columns: CopyValue<usize>,
    slots: Signal<SwapGridSlots>,
    /// Counts the times the tiles settle, so they slide even when the slots
    /// stay the same.
    settled: Signal<u64>,
    on_slots_change: CopyValue<Option<EventHandler<SwapGridSlots>>>,
    dragged: Signal<Option<DraggedTile>>,
    target: Signal<Option<usize>>,
    grab: Signal<Option<Grab>>,
    announcement: Signal<String>,
    /// The tile that takes the focus back once the page has the new order.
    wants_focus: Signal<Option<String>>,
    /// A tile that changes slot leaves the page for a moment: that blur
    /// keeps it picked up.
    is_moving: CopyValue<bool>,
}

impl Grid {
    fn label_of(self, id: &str) -> String {
        let items = self.items.peek();
        let item = items.iter().find(|item| item.id == id);
        let label = item.map(|item| item.label.clone());
        label.unwrap_or_else(|| id.to_string())
    }

    /// Where the tile is, in words.
    fn position_now(self, slot: usize) -> String {
        let columns = *self.columns.peek();
        position_of(slot, columns)
    }

    /// The slot of the tile, from 0.
    fn slot_now(self, id: &str) -> usize {
        let slots = self.slots.peek();
        slot_of(&slots, id).unwrap_or_default()
    }

    fn announce(self, message: String) {
        let mut announcement = self.announcement;
        announcement.set(message);
    }

    /// Lets the dragged tile go: the next render slides every tile from
    /// where the page draws it.
    fn settle(self) {
        let mut settled = self.settled;
        settled += 1;
        let mut dragged = self.dragged;
        dragged.set(None);
        let mut target = self.target;
        target.set(None);
    }

    fn commit_slots(self, id: &str, next: SwapGridSlots) {
        self.settle();
        let mut is_moving = self.is_moving;
        is_moving.set(true);
        let mut slots = self.slots;
        slots.set(next.clone());
        let mut wants_focus = self.wants_focus;
        wants_focus.set(Some(id.to_string()));
        let on_slots_change = *self.on_slots_change.peek();
        if let Some(on_slots_change) = on_slots_change {
            on_slots_change.call(next);
        }
    }

    fn swap_message(self, id: &str, from: usize, to: usize) -> String {
        let label = self.label_of(id);
        let position = self.position_now(to);
        let displaced = self.slots.peek()[to].clone();
        let Some(displaced) = displaced else {
            return format!("{label} moved to {position}");
        };
        let displaced_label = self.label_of(&displaced);
        let displaced_position = self.position_now(from);
        format!(
            "{label} swapped with {displaced_label}. {label} is in {position}, {displaced_label} in {displaced_position}"
        )
    }

    fn swap(self, id: &str, from: usize, to: usize) {
        let message = self.swap_message(id, from, to);
        let mut next = self.slots.peek().clone();
        next.swap(from, to);
        self.announce(message);
        self.commit_slots(id, next);
    }

    /// The tile at `place` among the tiles, which follow the slots' order.
    fn tile_at(self, place: usize) -> Option<String> {
        let slots = self.slots.peek();
        slots.iter().flatten().nth(place).cloned()
    }

    fn take_pointer_step(self, step: PointerStep) {
        let (kind, place, x, y, under) = step;
        let target_slot = usize::try_from(under).ok();
        let mut dragged = self.dragged;
        let mut target = self.target;
        match kind.as_str() {
            "start" => {
                let offset = Offset { x, y };
                let tile = self.tile_at(place);
                dragged.set(tile.map(|id| DraggedTile { id, offset }));
                target.set(target_slot);
            }
            "move" => {
                if let Some(tile) = dragged.write().as_mut() {
                    tile.offset = Offset { x, y };
                }
                target.set(target_slot);
            }
            "drop" => self.drop_dragged(target_slot),
            _ => self.settle(),
        }
    }

    fn drop_dragged(self, target: Option<usize>) {
        let dragged = self.dragged.peek().clone();
        let Some(tile) = dragged else {
            return;
        };
        let origin = self.slot_now(&tile.id);
        let landing = target.filter(|target| *target != origin);
        let Some(landing) = landing else {
            self.settle();
            return;
        };
        self.swap(&tile.id, origin, landing);
    }

    fn pick_up(self, id: &str) {
        let slot = self.slot_now(id);
        let position = self.position_now(slot);
        let label = self.label_of(id);
        let origin_slots = self.slots.peek().clone();
        let mut grab = self.grab;
        grab.set(Some(Grab {
            id: id.to_string(),
            origin_slots,
        }));
        self.announce(format!(
            "{label} picked up in {position}. Use the arrow keys to move it, Enter to drop it, Escape to cancel"
        ));
    }

    fn drop_tile(self, id: &str) {
        let slot = self.slot_now(id);
        let position = self.position_now(slot);
        let label = self.label_of(id);
        let mut grab = self.grab;
        grab.set(None);
        self.announce(format!("{label} dropped in {position}"));
    }

    fn cancel_grab(self, cancelled: Grab) {
        let id = cancelled.id;
        let slot = slot_of(&cancelled.origin_slots, &id).unwrap_or_default();
        let position = self.position_now(slot);
        let label = self.label_of(&id);
        let mut grab = self.grab;
        grab.set(None);
        self.announce(format!("Move cancelled. {label} is back in {position}"));
        self.commit_slots(&id, cancelled.origin_slots);
    }

    fn grab_of(self, id: &str) -> Option<Grab> {
        let grab = self.grab.peek().clone();
        grab.filter(|grab| grab.id == id)
    }

    fn handle_key(self, id: &str, event: &KeyboardEvent) {
        let key = event.key().to_string();
        let grab = self.grab_of(id);
        if is_activation_key(&key) {
            event.prevent_default();
            if event.is_auto_repeating() {
                return;
            }
            if grab.is_some() {
                self.drop_tile(id);
                return;
            }
            self.pick_up(id);
            return;
        }
        let Some(grab) = grab else {
            return;
        };
        if key == "Escape" {
            event.prevent_default();
            self.cancel_grab(grab);
            return;
        }
        let Some(step) = step_of(&key) else {
            return;
        };
        event.prevent_default();
        let from = self.slot_now(id);
        let slot_count = self.slots.peek().len();
        let columns = *self.columns.peek();
        let to = neighbour_of(from, step, columns, slot_count);
        if let Some(to) = to {
            self.swap(id, from, to);
        }
    }

    fn handle_blur(self, id: &str) {
        let is_moving = *self.is_moving.peek();
        let is_grabbed = self.grab_of(id).is_some();
        let has_left = is_grabbed && !is_moving;
        if has_left {
            self.drop_tile(id);
        }
    }
}

/// The script that follows the pointer, with the task that hears it.
type RunningScript = (Eval, Task);

/// Follows the pointer over the grid marked `number`, once it has mounted
/// and until its component goes.
fn use_pointer(grid: Grid, number: u64, is_mounted: Signal<bool>) {
    let mut running = use_hook(|| CopyValue::new(None::<RunningScript>));
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        if !is_mounted() {
            return;
        }
        let mark = number.to_string();
        let source = FOLLOW_POINTER.replace(MARK_SLOT, &mark);
        let mut script = document::eval(&source);
        let hearing = spawn(async move {
            while let Ok(step) = script.recv::<PointerStep>().await {
                grid.take_pointer_step(step);
            }
        });
        running.set(Some((script, hearing)));
    });
    use_drop(move || {
        let started = *running.peek();
        if let Some((script, hearing)) = started {
            let _ = script.send(true);
            hearing.cancel();
        }
    });
}

/// A grid whose tiles trade places: drag one over another slot, or pick it
/// up with Enter and move it with the arrow keys. Tiles slide to their new
/// slots; under reduced motion they change place at once.
#[component]
pub fn SwapGrid(
    /// The tiles.
    items: Vec<SwapGridItem>,
    /// How many columns the grid has.
    #[props(default = DEFAULT_COLUMNS)]
    columns: usize,
    /// The tile of each slot at first, with `None` for an empty slot. The
    /// items fill the slots in order when it is not given.
    default_slots: Option<SwapGridSlots>,
    /// Runs with the new slots after each move.
    on_slots_change: Option<EventHandler<SwapGridSlots>>,
    /// Classes for the grid.
    #[props(into)]
    class: Option<String>,
    /// Classes for each tile's surface.
    #[props(into)]
    item_class: Option<String>,
    /// The name of the grid for screen readers.
    #[props(into)]
    aria_label: Option<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let number = use_hook(|| NEXT_GRID.fetch_add(1, Ordering::Relaxed));
    let mut is_mounted = use_signal(|| false);
    let hint_id = use_id();
    let grid = use_hook(|| Grid {
        items: CopyValue::new(items.clone()),
        columns: CopyValue::new(columns),
        slots: Signal::new(initial_slots_of(&items, default_slots)),
        settled: Signal::new(0),
        on_slots_change: CopyValue::new(None),
        dragged: Signal::new(None),
        target: Signal::new(None),
        grab: Signal::new(None),
        announcement: Signal::new(String::new()),
        wants_focus: Signal::new(None),
        is_moving: CopyValue::new(false),
    });
    let mut latest_items = grid.items;
    latest_items.set(items.clone());
    let mut latest_columns = grid.columns;
    latest_columns.set(columns);
    let mut latest_handler = grid.on_slots_change;
    latest_handler.set(on_slots_change);
    use_pointer(grid, number, is_mounted);
    let slots = (grid.slots)();
    let settled = (grid.settled)();
    let slide = use_layout_slide();
    // Before the render changes the page, the tiles measure where they are
    // drawn.
    slide.follow(&settled.to_string(), &SETTLE, should_reduce_motion());
    let has_mounted = is_mounted();
    let mark = has_mounted.then(|| number.to_string());
    let dragged = (grid.dragged)();
    let target = (grid.target)();
    let grab = (grid.grab)();
    let announcement = grid.announcement;
    let caller_class = class.unwrap_or_default();
    let classes = cn(&[GRID, &caller_class]);
    let surface = cn(&[TILE_SURFACE, &item_class.unwrap_or_default()]);
    let tiles = slots.iter().enumerate().filter_map(|(slot, id)| {
        let id = id.clone()?;
        let item = items.iter().find(|item| item.id == id);
        let content = item.map(|item| item.content.clone());
        let own_drag = dragged.as_ref().filter(|dragged| dragged.id == id);
        let is_other = dragged.is_some() && own_drag.is_none();
        let is_under = target == Some(slot);
        let position = position_of(slot, columns);
        let label = grid.label_of(&id);
        Some(rsx! {
            SwapTile {
                key: "{id}",
                grid,
                label: "{label}, {position}",
                placement: placement_of(slot, columns),
                offset: own_drag.map(|dragged| dragged.offset),
                is_grabbed: grab.as_ref().is_some_and(|grab| grab.id == id),
                is_drop_target: is_other && is_under,
                hint_id: hint_id.clone(),
                class: surface.clone(),
                id,
                {content}
            }
        })
    });
    rsx! {
        div {
            role: "group",
            "aria-label": aria_label,
            class: classes,
            style: "grid-template-columns:repeat({columns}, minmax(0, 1fr))",
            "data-ndekoui-swap-grid": mark,
            "data-ndekoui-slide": slide.mark(),
            onmounted: move |event: MountedEvent| {
                is_mounted.set(true);
                slide.on_mounted(event);
            },
            for (index, id) in slots.iter().enumerate() {
                div {
                    key: "{index}",
                    "aria-hidden": "true",
                    "data-empty": "{id.is_none()}",
                    "data-target": "{target == Some(index)}",
                    class: SLOT,
                    style: placement_of(index, columns),
                }
            }
            {tiles}
        }
        p { id: hint_id.clone(), class: "sr-only", {HINT} }
        p { "aria-live": "polite", class: "sr-only", "{announcement}" }
    }
}

#[component]
fn SwapTile(
    grid: Grid,
    id: String,
    label: String,
    placement: String,
    /// How far the pointer has dragged the tile from its slot.
    offset: Option<Offset>,
    is_grabbed: bool,
    is_drop_target: bool,
    hint_id: String,
    class: String,
    children: Element,
) -> Element {
    let mut element = use_signal(|| None::<Rc<MountedData>>);
    // Whether the tile itself has the focus: its keys answer only then.
    let mut is_focused = use_hook(|| CopyValue::new(false));
    let focused_id = id.clone();
    // Focuses the tile again once it stands in its new slot.
    use_effect(move || {
        let wanted = (grid.wants_focus)();
        let is_this_tile = wanted.as_ref() == Some(&focused_id);
        if !is_this_tile {
            return;
        }
        let Some(tile) = element.peek().clone() else {
            return;
        };
        let mut is_moving = grid.is_moving;
        spawn(async move {
            let _ = tile.set_focus(true).await;
            is_moving.set(false);
        });
    });
    let is_dragging = offset.is_some();
    let transform = transform_of(offset.unwrap_or_default());
    let key_id = id.clone();
    rsx! {
        div {
            role: "button",
            tabindex: "0",
            "aria-roledescription": "swappable item",
            "aria-label": label,
            "aria-describedby": hint_id,
            "aria-pressed": "{is_grabbed}",
            "data-dragging": "{is_dragging}",
            "data-grabbed": "{is_grabbed}",
            "data-target": "{is_drop_target}",
            class: TILE,
            style: "{placement};transform:{transform}",
            onmounted: move |event: MountedEvent| element.set(Some(event.data())),
            onkeydown: move |event: KeyboardEvent| {
                let is_on_tile = *is_focused.peek();
                if is_on_tile {
                    grid.handle_key(&key_id, &event);
                }
            },
            onfocus: move |_| is_focused.set(true),
            onblur: move |_| is_focused.set(false),
            onfocusout: move |_| grid.handle_blur(&id),
            div { class, {children} }
        }
    }
}
