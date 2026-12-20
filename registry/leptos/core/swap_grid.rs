use leptos::children::ViewFn;
use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::js_sys::{Array, Function, Reflect};
use leptos::web_sys::{Element, HtmlElement};
use ndekoui_leptos::motion::{BothNodes, LayoutSlide, Transition, use_layout_slide};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

/// A tile of the grid.
#[derive(Clone)]
pub struct SwapGridItem {
    /// What the slots name the tile by.
    pub id: String,
    /// The name screen readers hear.
    pub label: String,
    /// What the tile shows.
    pub content: ViewFn,
}

/// The id of the tile in each slot, or `None` for an empty slot.
pub type SwapGridSlots = Vec<Option<String>>;

/// How a tile settles in its slot.
const SETTLE: Transition = Transition::spring(0.4, 0.0);

/// How far the pointer moves before a press becomes a drag, in pixels.
const DRAG_THRESHOLD: f64 = 4.0;

const MAIN_BUTTON: i16 = 0;

const DEFAULT_COLUMNS: usize = 3;

const CONTROLS: &str = "button, a, input, select, textarea, [contenteditable=\"true\"]";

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

/// A pointer pressed on a tile.
#[derive(Clone)]
struct DragSession {
    id: String,
    pointer_id: i32,
    start: Offset,
    /// Where the tile was drawn from its slot when the drag began.
    origin: Offset,
    origin_slot: usize,
    is_active: bool,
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

fn starts_on_control(event: &ev::PointerEvent, tile: &HtmlElement) -> bool {
    let target = event.target();
    let element = target.and_then(|target| target.dyn_into::<Element>().ok());
    let control = element.and_then(|element| element.closest(CONTROLS).ok().flatten());
    control.is_some_and(|control| tile.contains(Some(&control)))
}

fn is_activation_key(key: &str) -> bool {
    matches!(key, "Enter" | " ")
}

fn pointer_of(event: &ev::PointerEvent) -> Offset {
    Offset {
        x: f64::from(event.client_x()),
        y: f64::from(event.client_y()),
    }
}

fn method_of(object: &JsValue, name: &str) -> Option<Function> {
    let key = JsValue::from_str(name);
    let found = Reflect::get(object, &key).ok()?;
    found.dyn_into::<Function>().ok()
}

/// Ends the slide the tile is playing, so the drag can draw it.
fn cancel_slides(tile: &HtmlElement) {
    let Some(list) = method_of(tile, "getAnimations") else {
        return;
    };
    let Ok(found) = list.call0(tile) else {
        return;
    };
    let animations = Array::from(&found);
    for animation in animations.iter() {
        let Some(cancel) = method_of(&animation, "cancel") else {
            continue;
        };
        let _ = cancel.call0(&animation);
    }
}

/// The grid's state, shared by its tiles.
#[derive(Clone, Copy)]
struct Grid {
    root: NodeRef<Div>,
    items: Signal<Vec<SwapGridItem>>,
    columns: usize,
    slots: RwSignal<SwapGridSlots>,
    on_slots_change: Option<Callback<SwapGridSlots>>,
    session: StoredValue<Option<DragSession>>,
    dragging: RwSignal<Option<String>>,
    offset: RwSignal<Offset>,
    target: RwSignal<Option<usize>>,
    grab: RwSignal<Option<Grab>>,
    announcement: RwSignal<String>,
    slide: LayoutSlide,
    reduces_motion: Signal<bool>,
    /// A tile that changes slot leaves the page for a moment: that blur
    /// keeps it picked up.
    is_moving: StoredValue<bool>,
}

impl Grid {
    fn label_of(self, id: &str) -> String {
        self.items.with(|items| {
            let item = items.iter().find(|item| item.id == id);
            let label = item.map(|item| item.label.clone());
            label.unwrap_or_else(|| id.to_string())
        })
    }

    /// The slot of the tile, from 0.
    fn slot_now(self, id: &str) -> usize {
        let slot = self.slots.with_untracked(|slots| slot_of(slots, id));
        slot.unwrap_or_default()
    }

    /// The element of a slot: the slots come first in the grid.
    fn slot_element(self, index: usize) -> Option<Element> {
        let root = self.root.get_untracked()?;
        let place = u32::try_from(index).ok()?;
        root.children().item(place)
    }

    fn slot_at(self, pointer: Offset) -> Option<usize> {
        let count = self.slots.with_untracked(Vec::len);
        (0..count).find(|index| {
            let Some(element) = self.slot_element(*index) else {
                return false;
            };
            let rect = element.get_bounding_client_rect();
            let is_inside_x = pointer.x >= rect.left() && pointer.x <= rect.right();
            let is_inside_y = pointer.y >= rect.top() && pointer.y <= rect.bottom();
            is_inside_x && is_inside_y
        })
    }

    /// Slides every tile from where the page draws it to where it stands
    /// after the change that follows.
    fn settle(self) {
        let reduces_motion = self.reduces_motion.get_untracked();
        self.slide.slide_on_change(SETTLE, reduces_motion);
        self.offset.set(Offset::default());
        self.dragging.set(None);
        self.target.set(None);
    }

    fn commit_slots(self, next: SwapGridSlots) {
        self.settle();
        self.keep_focus();
        self.slots.set(next.clone());
        if let Some(on_slots_change) = self.on_slots_change {
            on_slots_change.run(next);
        }
    }

    /// Gives the focus back to the element that has it, once the page has
    /// the new order.
    fn keep_focus(self) {
        let focused = document().active_element();
        self.is_moving.set_value(true);
        request_animation_frame(move || {
            let focused = focused.and_then(|element| element.dyn_into::<HtmlElement>().ok());
            if let Some(focused) = focused {
                let _ = focused.focus();
            }
            let _ = self.is_moving.try_set_value(false);
        });
    }

    fn swap_message(self, id: &str, from: usize, to: usize) -> String {
        let label = self.label_of(id);
        let position = position_of(to, self.columns);
        let displaced = self.slots.with_untracked(|slots| slots[to].clone());
        let Some(displaced) = displaced else {
            return format!("{label} moved to {position}");
        };
        let displaced_label = self.label_of(&displaced);
        let displaced_position = position_of(from, self.columns);
        format!(
            "{label} swapped with {displaced_label}. {label} is in {position}, {displaced_label} in {displaced_position}"
        )
    }

    fn swap(self, id: &str, from: usize, to: usize) {
        let message = self.swap_message(id, from, to);
        let mut next = self.slots.get_untracked();
        next.swap(from, to);
        self.announcement.set(message);
        self.commit_slots(next);
    }

    fn press_tile(self, id: String, event: &ev::PointerEvent, tile: &HtmlElement) {
        let is_busy = self.session.with_value(Option::is_some);
        let is_main_button = event.button() == MAIN_BUTTON;
        let is_ignored = is_busy || !is_main_button;
        if is_ignored {
            return;
        }
        if starts_on_control(event, tile) {
            return;
        }
        let origin_slot = self.slot_now(&id);
        let session = DragSession {
            id,
            pointer_id: event.pointer_id(),
            start: pointer_of(event),
            origin: Offset::default(),
            origin_slot,
            is_active: false,
        };
        self.session.set_value(Some(session));
    }

    /// Turns the press into a drag, from where the page draws the tile.
    fn activate_drag(self, session: &mut DragSession, tile: &HtmlElement) {
        session.is_active = true;
        let _ = tile.set_pointer_capture(session.pointer_id);
        if let Some(slot) = self.slot_element(session.origin_slot) {
            let drawn = tile.get_bounding_client_rect();
            let resting = slot.get_bounding_client_rect();
            session.origin = Offset {
                x: drawn.left() - resting.left(),
                y: drawn.top() - resting.top(),
            };
        }
        cancel_slides(tile);
        let selection = window().get_selection();
        if let Some(selection) = selection.ok().flatten() {
            let _ = selection.remove_all_ranges();
        }
        self.dragging.set(Some(session.id.clone()));
    }

    fn move_tile(self, event: &ev::PointerEvent, tile: &HtmlElement) {
        let Some(mut session) = self.session.get_value() else {
            return;
        };
        let is_other_pointer = event.pointer_id() != session.pointer_id;
        if is_other_pointer {
            return;
        }
        let pointer = pointer_of(event);
        let delta_x = pointer.x - session.start.x;
        let delta_y = pointer.y - session.start.y;
        let distance = delta_x.hypot(delta_y);
        let is_still_a_press = !session.is_active && distance < DRAG_THRESHOLD;
        if is_still_a_press {
            return;
        }
        if !session.is_active {
            self.activate_drag(&mut session, tile);
        }
        self.offset.set(Offset {
            x: session.origin.x + delta_x,
            y: session.origin.y + delta_y,
        });
        self.target.set(self.slot_at(pointer));
        self.session.set_value(Some(session));
    }

    fn end_drag(self, event: &ev::PointerEvent, can_drop: bool) {
        let Some(session) = self.session.get_value() else {
            return;
        };
        let is_other_pointer = event.pointer_id() != session.pointer_id;
        if is_other_pointer {
            return;
        }
        self.session.set_value(None);
        if !session.is_active {
            return;
        }
        let target = self.slot_at(pointer_of(event));
        let other_slot = target.filter(|target| *target != session.origin_slot);
        let landing = other_slot.filter(|_| can_drop);
        let Some(landing) = landing else {
            self.settle();
            return;
        };
        self.swap(&session.id, session.origin_slot, landing);
    }

    fn pick_up(self, id: String) {
        let slot = self.slot_now(&id);
        let position = position_of(slot, self.columns);
        let label = self.label_of(&id);
        let origin_slots = self.slots.get_untracked();
        self.grab.set(Some(Grab { id, origin_slots }));
        self.announcement.set(format!(
            "{label} picked up in {position}. Use the arrow keys to move it, Enter to drop it, Escape to cancel"
        ));
    }

    fn drop_tile(self, id: &str) {
        let slot = self.slot_now(id);
        let position = position_of(slot, self.columns);
        let label = self.label_of(id);
        self.grab.set(None);
        self.announcement
            .set(format!("{label} dropped in {position}"));
    }

    fn cancel_grab(self, grab: Grab) {
        let slot = slot_of(&grab.origin_slots, &grab.id).unwrap_or_default();
        let position = position_of(slot, self.columns);
        let label = self.label_of(&grab.id);
        self.grab.set(None);
        self.announcement
            .set(format!("Move cancelled. {label} is back in {position}"));
        self.commit_slots(grab.origin_slots);
    }

    fn grab_of(self, id: &str) -> Option<Grab> {
        let grab = self.grab.get_untracked();
        grab.filter(|grab| grab.id == id)
    }

    fn handle_key(self, id: &str, event: &ev::KeyboardEvent) {
        let is_on_tile = event.target() == event.current_target();
        if !is_on_tile {
            return;
        }
        let key = event.key();
        let grab = self.grab_of(id);
        if is_activation_key(&key) {
            event.prevent_default();
            if event.repeat() {
                return;
            }
            if grab.is_some() {
                self.drop_tile(id);
                return;
            }
            self.pick_up(id.to_string());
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
        let slot_count = self.slots.with_untracked(Vec::len);
        let to = neighbour_of(from, step, self.columns, slot_count);
        if let Some(to) = to {
            self.swap(id, from, to);
        }
    }

    fn handle_blur(self, id: &str) {
        let is_moving = self.is_moving.get_value();
        let is_grabbed = self.grab_of(id).is_some();
        let has_left = is_grabbed && !is_moving;
        if has_left {
            self.drop_tile(id);
        }
    }
}

fn tile_of(event: &ev::PointerEvent) -> Option<HtmlElement> {
    let tile = event.current_target()?;
    tile.dyn_into::<HtmlElement>().ok()
}

/// A grid whose tiles trade places: drag one over another slot, or pick it
/// up with Enter and move it with the arrow keys. Tiles slide to their new
/// slots; under reduced motion they change place at once.
#[component]
pub fn SwapGrid(
    /// The tiles.
    #[prop(into)]
    items: Signal<Vec<SwapGridItem>>,
    /// How many columns the grid has.
    #[prop(default = DEFAULT_COLUMNS)]
    columns: usize,
    /// The tile of each slot at first, with `None` for an empty slot. The
    /// items fill the slots in order when it is not given.
    #[prop(into, optional)]
    default_slots: Option<SwapGridSlots>,
    /// Runs with the new slots after each move.
    #[prop(into, optional)]
    on_slots_change: Option<Callback<SwapGridSlots>>,
    /// Classes for the grid.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Classes for each tile's surface.
    #[prop(into, optional)]
    item_class: MaybeProp<String>,
    /// The name of the grid for screen readers.
    #[prop(into, optional)]
    aria_label: MaybeProp<String>,
) -> impl IntoView {
    let first_slots = items.with_untracked(|items| initial_slots_of(items, default_slots));
    let slot_count = first_slots.len();
    let root = NodeRef::<Div>::new();
    let slide = use_layout_slide();
    let grid = Grid {
        root,
        items,
        columns,
        slots: RwSignal::new(first_slots),
        on_slots_change,
        session: StoredValue::new(None),
        dragging: RwSignal::new(None),
        offset: RwSignal::new(Offset::default()),
        target: RwSignal::new(None),
        grab: RwSignal::new(None),
        announcement: RwSignal::new(String::new()),
        slide,
        reduces_motion: use_prefers_reduced_motion(),
        is_moving: StoredValue::new(false),
    };
    let hint_id = use_id();
    let described_by = StoredValue::new(hint_id.clone());
    let classes = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[GRID, &caller_class])
    };
    let slot_views = (0..slot_count)
        .map(|index| view! { <SwapSlot grid=grid index=index /> })
        .collect_view();
    let placed_ids = move || {
        let slots = grid.slots.get();
        slots.into_iter().flatten().collect::<Vec<String>>()
    };
    view! {
        <div
            node_ref=BothNodes(root, slide.node())
            role="group"
            aria-label=move || aria_label.get()
            class=classes
            style=format!("grid-template-columns:repeat({columns}, minmax(0, 1fr))")
        >
            {slot_views}
            <For
                each=placed_ids
                key=|id| id.clone()
                children=move |id| {
                    view! {
                        <SwapTile grid=grid id=id hint_id=described_by.get_value() class=item_class />
                    }
                }
            />
        </div>
        <p id=hint_id class="sr-only">
            {HINT}
        </p>
        <p aria-live="polite" class="sr-only">
            {move || grid.announcement.get()}
        </p>
    }
}

/// A place of the grid, drawn when it is empty or under a dragged tile.
#[component]
fn SwapSlot(grid: Grid, index: usize) -> impl IntoView {
    let is_empty = move || {
        let is_empty = grid.slots.with(|slots| slots[index].is_none());
        is_empty.to_string()
    };
    let is_target = move || {
        let is_target = grid.target.get() == Some(index);
        is_target.to_string()
    };
    view! {
        <div
            aria-hidden="true"
            data-empty=is_empty
            data-target=is_target
            class=SLOT
            style=placement_of(index, grid.columns)
        ></div>
    }
}

#[component]
fn SwapTile(grid: Grid, id: String, hint_id: String, class: MaybeProp<String>) -> impl IntoView {
    let own_id = StoredValue::new(id);
    let slot = Memo::new(move |last: Option<&usize>| {
        let id = own_id.get_value();
        let found = grid.slots.with(|slots| slot_of(slots, &id));
        found.or(last.copied()).unwrap_or_default()
    });
    let is_dragging = Memo::new(move |_| {
        let id = own_id.get_value();
        grid.dragging
            .with(|dragging| dragging.as_ref() == Some(&id))
    });
    let is_grabbed = Memo::new(move |_| {
        let id = own_id.get_value();
        grid.grab
            .with(|grab| grab.as_ref().is_some_and(|grab| grab.id == id))
    });
    let is_drop_target = move || {
        let has_drag = grid.dragging.with(Option::is_some);
        let is_other = has_drag && !is_dragging.get();
        let is_under = grid.target.get() == Some(slot.get());
        let is_drop_target = is_other && is_under;
        is_drop_target.to_string()
    };
    let label = move || {
        let label = grid.label_of(&own_id.get_value());
        let position = position_of(slot.get(), grid.columns);
        format!("{label}, {position}")
    };
    let style = move || {
        let placement = placement_of(slot.get(), grid.columns);
        let mut offset = Offset::default();
        if is_dragging.get() {
            offset = grid.offset.get();
        }
        let transform = transform_of(offset);
        format!("{placement};transform:{transform}")
    };
    let surface = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[TILE_SURFACE, &caller_class])
    };
    let content = move || {
        let id = own_id.get_value();
        let found = grid.items.with(|items| {
            let item = items.iter().find(|item| item.id == id);
            item.map(|item| item.content.clone())
        });
        found.map(|content| content.run())
    };
    let press = move |event: ev::PointerEvent| {
        if let Some(tile) = tile_of(&event) {
            grid.press_tile(own_id.get_value(), &event, &tile);
        }
    };
    let follow = move |event: ev::PointerEvent| {
        if let Some(tile) = tile_of(&event) {
            grid.move_tile(&event, &tile);
        }
    };
    view! {
        <div
            role="button"
            tabindex="0"
            aria-roledescription="swappable item"
            aria-label=label
            aria-describedby=hint_id
            aria-pressed=move || is_grabbed.get().to_string()
            data-dragging=move || is_dragging.get().to_string()
            data-grabbed=move || is_grabbed.get().to_string()
            data-target=is_drop_target
            class=TILE
            style=style
            on:pointerdown=press
            on:pointermove=follow
            on:pointerup=move |event| grid.end_drag(&event, true)
            on:pointercancel=move |event| grid.end_drag(&event, false)
            on:keydown=move |event| grid.handle_key(&own_id.get_value(), &event)
            on:focusout=move |_| grid.handle_blur(&own_id.get_value())
        >
            <div class=surface>{content}</div>
        </div>
    }
}
