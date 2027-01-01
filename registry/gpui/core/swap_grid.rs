use gpui::{Bounds, KeyDownEvent, MouseDownEvent, Pixels, Role, canvas};
use ndekoui_gpui::control::use_focus_handle;
use ndekoui_gpui::live_announcer::{DEFAULT_TIMEOUT_MS, Politeness, announce};
use ndekoui_gpui::motion::{
    Carry, DragDirection, DragOptions, LayoutSlide, PanInfo, Point, Transition, use_drag,
    use_layout_slide,
};
use ndekoui_gpui::prelude::*;

pub struct SwapGridItem {
    pub id: String,
    pub label: String,
    pub content: AnyElement,
}

pub type SwapGridSlots = Vec<Option<String>>;

const SETTLE: Transition = Transition::spring(0.4, 0.0);

const DEFAULT_COLUMNS: usize = 3;

const TILE: &str = "tile";

const HINT: &str = "Press Enter or Space to pick up an item, the arrow keys to swap it with its neighbour, Enter to drop it and Escape to cancel.";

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
        "up" => (-1, 0),
        "down" => (1, 0),
        "left" => (0, -1),
        "right" => (0, 1),
        _ => return None,
    };
    Some(Step { rows, columns })
}

fn placement_of(index: usize, columns: usize) -> Look {
    let column = index % columns + 1;
    let row = index / columns + 1;
    Look::new().col_start(column as i16).row_start(row as i16)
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

fn is_activation_key(key: &str) -> bool {
    matches!(key, "enter" | "space")
}

#[derive(Clone, Copy)]
struct Grid {
    labels: CopyValue<Vec<(String, String)>>,
    columns: CopyValue<usize>,
    slots: Signal<SwapGridSlots>,
    settled: Signal<u64>,
    on_slots_change: CopyValue<Option<Callback<SwapGridSlots>>>,
    dragged: Signal<Option<String>>,
    target: Signal<Option<usize>>,
    grab: Signal<Option<Grab>>,
    slot_boxes: CopyValue<Vec<Bounds<Pixels>>>,
}

fn say(message: &str) {
    announce(message, Politeness::Polite, DEFAULT_TIMEOUT_MS);
}

impl Grid {
    fn label_of(self, id: &str) -> String {
        let labels = self.labels.peek();
        let found = labels.iter().find(|(known, _)| known == id);
        let label = found.map(|(_, label)| label.clone());
        label.unwrap_or_else(|| id.to_string())
    }

    fn position_now(self, slot: usize) -> String {
        let columns = *self.columns.peek();
        position_of(slot, columns)
    }

    fn slot_now(self, id: &str) -> usize {
        let slots = self.slots.peek();
        slot_of(&slots, id).unwrap_or_default()
    }

    fn slot_at(self, at: Point) -> Option<usize> {
        let at = gpui::point(px(at.x as f32), px(at.y as f32));
        let boxes = self.slot_boxes.peek();
        boxes.iter().position(|slot| slot.contains(&at))
    }

    fn settle(self) {
        self.settled.with_mut(|settled| *settled += 1);
        self.dragged.set(None);
        self.target.set(None);
    }

    fn commit_slots(self, next: SwapGridSlots) {
        self.settle();
        self.slots.set(next.clone());
        let on_slots_change = self.on_slots_change.get();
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
        say(&message);
        self.commit_slots(next);
    }

    fn follow_drag(self, id: &str, at: Point) {
        self.dragged.set(Some(id.to_string()));
        self.target.set(self.slot_at(at));
    }

    fn drop_dragged(self, id: &str, at: Point) {
        let origin = self.slot_now(id);
        let target = self.slot_at(at);
        let landing = target.filter(|target| *target != origin);
        let Some(landing) = landing else {
            self.settle();
            return;
        };
        self.swap(id, origin, landing);
    }

    fn pick_up(self, id: &str) {
        let slot = self.slot_now(id);
        let position = self.position_now(slot);
        let label = self.label_of(id);
        let origin_slots = self.slots.peek().clone();
        self.grab.set(Some(Grab {
            id: id.to_string(),
            origin_slots,
        }));
        say(&format!(
            "{label} picked up in {position}. Use the arrow keys to move it, Enter to drop it, Escape to cancel"
        ));
    }

    fn drop_tile(self, id: &str) {
        let slot = self.slot_now(id);
        let position = self.position_now(slot);
        let label = self.label_of(id);
        self.grab.set(None);
        say(&format!("{label} dropped in {position}"));
    }

    fn cancel_grab(self, cancelled: Grab) {
        let id = cancelled.id;
        let slot = slot_of(&cancelled.origin_slots, &id).unwrap_or_default();
        let position = self.position_now(slot);
        let label = self.label_of(&id);
        self.grab.set(None);
        say(&format!("Move cancelled. {label} is back in {position}"));
        self.commit_slots(cancelled.origin_slots);
    }

    fn grab_of(self, id: &str) -> Option<Grab> {
        let grab = self.grab.peek().clone();
        grab.filter(|grab| grab.id == id)
    }

    fn handle_key(self, id: &str, event: &KeyDownEvent, cx: &mut App) {
        let key = event.keystroke.key.as_str();
        let grab = self.grab_of(id);
        if is_activation_key(key) {
            cx.stop_propagation();
            if event.is_held {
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
        if key == "escape" {
            cx.stop_propagation();
            self.cancel_grab(grab);
            return;
        }
        let Some(step) = step_of(key) else {
            return;
        };
        cx.stop_propagation();
        let from = self.slot_now(id);
        let slot_count = self.slots.peek().len();
        let columns = *self.columns.peek();
        let to = neighbour_of(from, step, columns, slot_count);
        if let Some(to) = to {
            self.swap(id, from, to);
        }
    }

    /// Follows the box of a slot in the window.
    fn slot_probe(self, index: usize) -> impl IntoElement {
        let probe = canvas(
            move |bounds, _, _| {
                let mut boxes = self.slot_boxes.write();
                if boxes.len() <= index {
                    boxes.resize(index + 1, Bounds::default());
                }
                boxes[index] = bounds;
            },
            |_, (), _, _| {},
        );
        probe.absolute().inset_0()
    }
}

fn slot_look(is_empty: bool, is_target: bool) -> Look {
    let theme = theme();
    let look = Look::new()
        .relative()
        .border(theme.hairline)
        .border_dashed()
        .border_color(transparent_black())
        .rounded(theme.radius_xl)
        .transition(Moves::COLORS, 150, Curve::OutStrong);
    if is_target {
        return look
            .border_color(theme.primary.opacity(0.5))
            .bg(theme.primary.opacity(0.06));
    }
    if is_empty {
        return look.border_color(theme.foreground.opacity(0.15));
    }
    look
}

fn tile_look() -> Look {
    let theme = theme();
    Look::new()
        .relative()
        .rounded(theme.radius_xl)
        .cursor_grab()
        .select_none()
        .z(10)
        .focus_visible(move |look| look.outline(px(2.0), theme.ring).outline_offset(px(2.0)))
        .when_data("grabbed", |look| look.z(20))
        .when_data("dragging", |look| look.z(30).cursor_grabbing())
}

fn surface_look() -> Look {
    let theme = theme();
    let resting = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0));
    let lifted = BoxShadow::new(px(0.0), px(12.0), black().opacity(0.18))
        .blur_radius(px(32.0))
        .spread_radius(px(-8.0));
    let marked = theme.primary.opacity(0.6);
    Look::new()
        .size_full()
        .rounded(theme.radius_xl)
        .bg(theme.card)
        .text_color(theme.card_foreground)
        .hairline_ring()
        .ring_color(theme.border)
        .shadow_css(&[resting])
        .transition(Moves::MOVE | Moves::SHADOW, 150, Curve::OutStrong)
        .group_data(TILE, "grabbed", move |look| look.ring_color(marked))
        .group_data(TILE, "target", move |look| look.ring_color(marked))
        .group_data(TILE, "dragging", move |look| look.shadow_css(&[lifted]))
        .motion_safe(|look| {
            look.group_data(TILE, "dragging", |look| look.scale(1.03))
                .group_data(TILE, "grabbed", |look| look.scale(1.03))
        })
}

pub struct SwapGrid {
    key: Key,
    items: Vec<SwapGridItem>,
    columns: usize,
    default_slots: Option<SwapGridSlots>,
    on_slots_change: Option<Callback<SwapGridSlots>>,
    look: Look,
    item_look: Look,
    row_height: Option<Pixels>,
    aria_label: Option<SharedString>,
}

component!(SwapGrid);
ndekoui_gpui::default_new!(SwapGrid);

impl SwapGrid {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            items: Vec::new(),
            columns: DEFAULT_COLUMNS,
            default_slots: None,
            on_slots_change: None,
            look: Look::new(),
            item_look: Look::new(),
            row_height: None,
            aria_label: None,
        }
    }

    pub fn items(mut self, items: Vec<SwapGridItem>) -> Self {
        self.items = items;
        self
    }

    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = columns;
        self
    }

    pub fn default_slots(mut self, default_slots: SwapGridSlots) -> Self {
        self.default_slots = Some(default_slots);
        self
    }

    pub fn on_slots_change(mut self, on_change: impl Fn(SwapGridSlots) + 'static) -> Self {
        self.on_slots_change = Some(Callback::new(on_change));
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    /// The height of every row. A row is as tall as its tiles when it is absent.
    pub fn row_height(mut self, row_height: Pixels) -> Self {
        self.row_height = Some(row_height);
        self
    }

    pub fn item_look(mut self, item_look: Look) -> Self {
        self.item_look = item_look;
        self
    }

    pub fn aria_label(mut self, aria_label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(aria_label.into());
        self
    }
}

impl RenderOnce for SwapGrid {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let columns = self.columns;
        let mut items = self.items;
        let default_slots = self.default_slots;
        let first_slots = initial_slots_of(&items, default_slots);
        let grid = Grid {
            labels: use_hook(window, cx, || CopyValue::new(Vec::new())),
            columns: use_hook(window, cx, || CopyValue::new(columns)),
            slots: use_signal(window, cx, || first_slots),
            settled: use_signal(window, cx, || 0),
            on_slots_change: use_hook(window, cx, || CopyValue::new(None)),
            dragged: use_signal(window, cx, || None),
            target: use_signal(window, cx, || None),
            grab: use_signal(window, cx, || None),
            slot_boxes: use_hook(window, cx, || CopyValue::new(Vec::new())),
        };
        let labels = items
            .iter()
            .map(|item| (item.id.clone(), item.label.clone()));
        grid.labels.set(labels.collect());
        grid.columns.set(columns);
        grid.on_slots_change.set(self.on_slots_change);
        let slide = use_layout_slide(window, cx);
        let is_still = prefers_reduced_motion(cx);
        slide.follow(&grid.settled.get().to_string(), &SETTLE, is_still);

        let slots = grid.slots.get();
        let dragged = grid.dragged.get();
        let target = grid.target.get();
        let grab = grid.grab.get();
        let places = slots.iter().enumerate().map(|(index, id)| {
            let look = slot_look(id.is_none(), target == Some(index));
            let look = look.when_some(self.row_height, |look, height| look.h(height));
            div()
                .look(cn([look, placement_of(index, columns)]))
                .child(grid.slot_probe(index))
        });
        let places: Vec<_> = places.collect();
        let surface = cn([surface_look(), self.item_look]);
        let mut tiles = Vec::new();
        for (slot, id) in slots.into_iter().enumerate() {
            let Some(id) = id else {
                continue;
            };
            let place = items.iter().position(|item| item.id == id);
            let content = place.map(|place| items.swap_remove(place).content);
            let label = grid.label_of(&id);
            let position = position_of(slot, columns);
            let is_other = dragged.as_ref().is_some_and(|dragged| *dragged != id);
            let is_under = target == Some(slot);
            tiles.push(SwapTile {
                key: Key::here().named(SharedString::from(id.clone())),
                grid,
                slide,
                label: SharedString::from(format!("{label}, {position}")),
                placement: placement_of(slot, columns),
                is_grabbed: grab.as_ref().is_some_and(|grab| grab.id == id),
                is_drop_target: is_other && is_under,
                surface: surface.clone(),
                id,
                content,
            });
        }
        let look = Look::new()
            .relative()
            .grid()
            .grid_cols(columns as u16)
            .gap_3();
        div()
            .id("swap-grid")
            .role(Role::Group)
            .when_some(self.aria_label, |grid, label| grid.aria_label(label))
            .look(cn([look, self.look]))
            .children(places)
            .children(tiles)
    }
}

struct SwapTile {
    key: Key,
    grid: Grid,
    slide: LayoutSlide,
    id: String,
    label: SharedString,
    placement: Look,
    is_grabbed: bool,
    is_drop_target: bool,
    surface: Look,
    content: Option<AnyElement>,
}

component!(SwapTile);

impl RenderOnce for SwapTile {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let grid = self.grid;
        let id = self.id;
        let focus = use_focus_handle(window, cx);
        let dropped_at = use_signal(window, cx, || None::<Point>);
        let mut options = DragOptions::new(Some(DragDirection::Both));
        options.has_momentum = false;
        options.listens = false;
        let dragged_id = id.clone();
        options.on_drag = Some(Callback::new(move |info: PanInfo| {
            grid.follow_drag(&dragged_id, info.point);
        }));
        options.on_end = Some(Callback::new(move |info: PanInfo| {
            dropped_at.set(Some(info.point));
        }));
        let drag = use_drag(window, cx, options);
        let is_dragging = drag.is_dragging();

        // The slide takes over from where the pointer left the tile.
        let landed_id = id.clone();
        use_effect(window, cx, move || {
            let Some(at) = dropped_at.get() else {
                return;
            };
            dropped_at.set(None);
            drag.animate_to(Point { x: 0.0, y: 0.0 }, Transition::Instant);
            grid.drop_dragged(&landed_id, at);
        });
        let is_focused = focus.is_focused(window);
        let left_id = id.clone();
        use_reactive_effect(window, cx, is_focused, move |is_focused| {
            let is_grabbed = grid.grab_of(&left_id).is_some();
            if is_grabbed && !is_focused {
                grid.drop_tile(&left_id);
            }
        });
        let slid = self.slide.item(&id).held(is_dragging);
        let key_id = id.clone();
        let key_focus = focus.clone();
        div()
            .id("tile")
            .role(Role::Button)
            .aria_label(self.label)
            .aria_description(HINT)
            .track_focus(&focus.tab_stop(true))
            .on_mouse_down(
                MouseButton::Left,
                move |event: &MouseDownEvent, window, _| {
                    // A control of the tile has already taken the press.
                    let is_free = !window.default_prevented();
                    if is_free {
                        drag.start(event);
                    }
                },
            )
            .on_key_down(move |event, window, cx| {
                if key_focus.is_focused(window) {
                    grid.handle_key(&key_id, event, cx);
                }
            })
            .look(cn([tile_look(), self.placement]))
            .group(TILE)
            .data("dragging", is_dragging)
            .data("grabbed", self.is_grabbed)
            .data("target", self.is_drop_target)
            .child(div().look(self.surface).children(self.content))
            .carried(slid)
            .carried(drag)
    }
}
