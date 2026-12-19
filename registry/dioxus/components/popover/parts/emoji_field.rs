use dioxus::core::Task;
use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ndekoui_dioxus::time::{Frames, now_ms};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use super::emoji_data::{Cell, EmojiItem, hex_spiral_of, neighbor_index_of, reach_of};
use crate::components::hooks::use_timeouts::use_timeouts;

const FIELD_DIAMETER_PX: f64 = 272.0;

const RADIUS_PX: f64 = FIELD_DIAMETER_PX / 2.0;

const SPACING_PX: f64 = 46.0;

const DRAG_THRESHOLD_PX: f64 = 5.0;

const REPACK_MS: u64 = 340;

const RESTING_SPEED: f64 = 0.02;

const COMFORT_SHARE: f64 = 0.55;

const KEY_LANDING_SHARE: f64 = 0.3;

/// A frame that comes late, after a long task, moves the field no further
/// than this would.
const MAX_ELAPSED_MS: f64 = 32.0;

/// A drag whose pointer rested this long before letting go does not throw
/// the field.
const RESTING_MS: f64 = 90.0;

const FIELD: &str = "group/field bg-foreground/[0.04] relative shrink-0 touch-none overflow-hidden rounded-full select-none";

const FIELD_STYLE: &str = "width:272px;height:272px";

const ITEM: &str = "focus-visible:ring-ring absolute top-1/2 left-1/2 flex cursor-pointer items-center justify-center rounded-full text-xl outline-none focus-visible:ring-2 group-data-[repack=true]/field:transition-[transform,opacity] group-data-[repack=true]/field:duration-300 group-data-[repack=true]/field:ease-(--ease-out-strong)";

const EMPTY: &str = "text-muted-foreground absolute inset-0 flex items-center justify-center px-12 text-center text-[13px]";

const SELECTOR_SLOT: &str = "__SELECTOR__";

const POINTER_SLOT: &str = "__POINTER__";

/// Moves the focus to the element the selector finds, without scrolling.
const FOCUS: &str = r#"
document.querySelector(`__SELECTOR__`)?.focus({ preventScroll: true });
"#;

/// Keeps the pointer on the field while it drags, even off its edge.
const CAPTURE: &str = r#"
document.querySelector(`__SELECTOR__`)?.setPointerCapture(__POINTER__);
"#;

/// Where the field stands, and where it is going: towards a target, or
/// thrown at a speed that fades.
#[derive(Clone, Copy, Default)]
struct Motion {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    target: Option<Cell>,
}

/// A press on the field, which turns into a drag once it travels.
#[derive(Clone, Copy)]
struct Drag {
    start_x: f64,
    start_y: f64,
    last_x: f64,
    last_y: f64,
    last_time: f64,
    has_moved: bool,
}

#[derive(Clone, Copy)]
struct FieldActions {
    glide_to: Callback<&'static str>,
    pick: Callback<&'static str>,
    focus_first: Callback<()>,
}

/// Moves the field from outside, for a demonstration or the search.
#[derive(Clone, Copy, PartialEq)]
pub struct EmojiFieldHandle {
    actions: CopyValue<Option<FieldActions>>,
}

impl EmojiFieldHandle {
    /// Brings this emoji towards the centre, as a person's drag would.
    pub fn glide_to(&self, glyph: &'static str) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.glide_to.call(glyph);
    }

    /// Adds this emoji, as a press on it does.
    pub fn pick(&self, glyph: &'static str) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.pick.call(glyph);
    }

    /// Moves the focus to the first emoji.
    pub fn focus_first(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.focus_first.call(());
    }
}

/// A handle for one `EmojiField`. Call it on every render.
pub fn use_emoji_field_handle() -> EmojiFieldHandle {
    let actions = use_hook(|| CopyValue::new(None));
    EmojiFieldHandle { actions }
}

/// Larger towards the centre.
fn swell_of(distance: f64) -> f64 {
    let share = (distance / RADIUS_PX).min(1.0);
    1.35 - 0.9 * share
}

/// Fainter near the rim.
fn fade_of(distance: f64) -> f64 {
    let past = (distance - RADIUS_PX * 0.7) / (RADIUS_PX * 0.4);
    let share = past.clamp(0.0, 1.0);
    1.0 - share * 0.65
}

/// The point kept within `reach` of the centre, and whether it was out.
fn within_reach(x: f64, y: f64, reach: f64) -> (Cell, bool) {
    let distance = x.hypot(y);
    if distance <= reach {
        return (Cell { x, y }, false);
    }
    let shrink = reach / distance;
    let kept = Cell {
        x: x * shrink,
        y: y * shrink,
    };
    (kept, true)
}

fn tab_index_of(is_active: bool) -> i32 {
    if is_active {
        return 0;
    }
    -1
}

/// The arrow keys' steps on the grid.
fn direction_of(key: &Key) -> Option<Cell> {
    match key {
        Key::ArrowRight => Some(Cell { x: 1.0, y: 0.0 }),
        Key::ArrowLeft => Some(Cell { x: -1.0, y: 0.0 }),
        Key::ArrowDown => Some(Cell { x: 0.0, y: 1.0 }),
        Key::ArrowUp => Some(Cell { x: 0.0, y: -1.0 }),
        _ => None,
    }
}

fn item_style_of(cell: Cell, offset: Cell) -> String {
    let x = cell.x + offset.x;
    let y = cell.y + offset.y;
    let distance = x.hypot(y);
    let scale = swell_of(distance);
    let opacity = fade_of(distance);
    format!(
        "width:36px;height:36px;margin-left:-18px;margin-top:-18px;transform:translate({x}px, {y}px) scale({scale});opacity:{opacity}"
    )
}

/// The emoji the Tab key reaches: the one last focused while it is shown,
/// else the first.
fn focusable_glyph_of(items: &[EmojiItem], active_glyph: &str) -> &'static str {
    let shown = items.iter().find(|item| item.glyph == active_glyph);
    if let Some(item) = shown {
        return item.glyph;
    }
    let first = items.first();
    first.map(|item| item.glyph).unwrap_or_default()
}

fn run_on(script: &str, selector: &str) {
    let source = script.replace(SELECTOR_SLOT, selector);
    // The script needs no answer: it runs on its own.
    let _ = document::eval(&source);
}

impl Motion {
    /// One frame of travel: towards the target, or on with the speed
    /// fading. Whether the field still moves.
    fn advance(&mut self, elapsed: f64, reach: f64) -> bool {
        let is_moving = match self.target {
            Some(target) => self.follow(target, elapsed),
            None => self.coast(elapsed),
        };
        let (kept, is_out) = within_reach(self.x, self.y, reach);
        self.x = kept.x;
        self.y = kept.y;
        if is_out {
            self.vx = 0.0;
            self.vy = 0.0;
        }
        is_moving
    }

    fn follow(&mut self, target: Cell, elapsed: f64) -> bool {
        let follow = 1.0 - (-elapsed / 110.0).exp();
        self.x += (target.x - self.x) * follow;
        self.y += (target.y - self.y) * follow;
        let gap = (target.x - self.x).hypot(target.y - self.y);
        let is_moving = gap > 0.4;
        if !is_moving {
            self.x = target.x;
            self.y = target.y;
            self.target = None;
        }
        is_moving
    }

    fn coast(&mut self, elapsed: f64) -> bool {
        self.x += self.vx * elapsed;
        self.y += self.vy * elapsed;
        let decay = (-elapsed / 360.0).exp();
        self.vx *= decay;
        self.vy *= decay;
        let speed = self.vx.hypot(self.vy);
        speed > RESTING_SPEED
    }
}

/// The field: the list and places of its emoji as last drawn, its travel,
/// its frames and the offset its emoji are drawn at.
#[derive(Clone, Copy)]
struct Field {
    mark: CopyValue<String>,
    items: CopyValue<Vec<EmojiItem>>,
    cells: CopyValue<Vec<Cell>>,
    motion: CopyValue<Motion>,
    reach: CopyValue<f64>,
    frames: CopyValue<Option<Task>>,
    reduces_motion: CopyValue<bool>,
    offset: Signal<Cell>,
    on_pick: EventHandler<(EmojiItem, String)>,
}

impl Field {
    fn paint(self) {
        let state = *self.motion.peek();
        let mut offset = self.offset;
        offset.set(Cell {
            x: state.x,
            y: state.y,
        });
    }

    fn button_selector(self, index: usize) -> String {
        let mark = self.mark.cloned();
        let place = index + 1;
        format!("[data-ndekoui-field=\"{mark}\"] > button:nth-of-type({place})")
    }

    fn index_of(self, glyph: &str) -> Option<usize> {
        let items = self.items.peek();
        items.iter().position(|item| item.glyph == glyph)
    }

    fn cell_at(self, index: usize) -> Option<Cell> {
        let cells = self.cells.peek();
        cells.get(index).copied()
    }

    /// Frames run until the field rests.
    fn start_loop(self) {
        let is_running = self.frames.peek().is_some();
        if is_running {
            return;
        }
        let task = spawn(run_frames(self));
        let mut frames = self.frames;
        frames.set(Some(task));
    }

    fn stop(self) {
        let Ok(frames) = self.frames.try_peek() else {
            return;
        };
        let Some(task) = *frames else {
            return;
        };
        task.cancel();
    }

    /// Lands where the field was going at once, for reduced motion.
    fn land_at(self, target: Cell) {
        let reach = *self.reach.peek();
        let (kept, _) = within_reach(target.x, target.y, reach);
        let mut motion = self.motion;
        motion.set(Motion {
            x: kept.x,
            y: kept.y,
            ..Motion::default()
        });
        self.paint();
    }

    fn travel_to(self, target: Cell) {
        let reduces_motion = *self.reduces_motion.peek();
        if reduces_motion {
            self.land_at(target);
            return;
        }
        let mut motion = self.motion;
        motion.write().target = Some(target);
        self.start_loop();
    }

    /// The offset that brings the emoji at `index` near the centre, when it
    /// sits far out.
    fn offset_to_land(self, index: usize) -> Option<Cell> {
        let cell = self.cell_at(index)?;
        let state = *self.motion.peek();
        let x = cell.x + state.x;
        let y = cell.y + state.y;
        let distance = x.hypot(y);
        let is_comfortable = distance <= RADIUS_PX * COMFORT_SHARE;
        if is_comfortable {
            return None;
        }
        let landing = RADIUS_PX * KEY_LANDING_SHARE / distance;
        let target = Cell {
            x: state.x + x * landing - x,
            y: state.y + y * landing - y,
        };
        Some(target)
    }

    fn glide_to_index(self, index: usize) {
        let Some(target) = self.offset_to_land(index) else {
            return;
        };
        self.travel_to(target);
    }

    fn glide_to_glyph(self, glyph: &str) {
        let Some(index) = self.index_of(glyph) else {
            return;
        };
        let Some(cell) = self.cell_at(index) else {
            return;
        };
        self.travel_to(Cell {
            x: -cell.x * 0.7,
            y: -cell.y * 0.7,
        });
    }

    fn pick_at(self, index: usize) {
        let item = self.items.peek().get(index).copied();
        let Some(item) = item else {
            return;
        };
        let selector = self.button_selector(index);
        self.on_pick.call((item, selector));
    }

    fn pick_glyph(self, glyph: &str) {
        let Some(index) = self.index_of(glyph) else {
            return;
        };
        self.pick_at(index);
    }

    fn focus_at(self, index: usize) {
        let selector = self.button_selector(index);
        run_on(FOCUS, &selector);
    }

    /// Packs the emoji again from the centre, for a new search.
    fn repack(self, count: usize) {
        let placed = hex_spiral_of(count, SPACING_PX);
        let mut reach = self.reach;
        reach.set(reach_of(&placed));
        let mut motion = self.motion;
        motion.with_mut(|state| {
            state.x = 0.0;
            state.y = 0.0;
            state.vx = 0.0;
            state.vy = 0.0;
            state.target = None;
        });
        self.paint();
    }
}

/// Moves the field once a frame until it rests.
async fn run_frames(field: Field) {
    let mut frames = Frames::start();
    let mut last = 0.0;
    while let Some(at) = frames.next().await {
        let elapsed = (at - last).min(MAX_ELAPSED_MS);
        last = at;
        let reach = *field.reach.peek();
        let mut motion = field.motion;
        let is_moving = motion.with_mut(|state| state.advance(elapsed, reach));
        field.paint();
        if !is_moving {
            break;
        }
    }
    let mut running = field.frames;
    running.set(None);
}

/// The emoji in a round field, spiralling out from the centre and larger
/// there. A drag throws the field, the arrow keys walk the grid and glide
/// the focused emoji in, and a press or Enter picks one, with a selector
/// of the button it left from.
#[component]
pub fn EmojiField(
    items: Vec<EmojiItem>,
    query: String,
    /// The emoji picked and a selector of its button.
    on_pick: EventHandler<(EmojiItem, String)>,
    handle: EmojiFieldHandle,
) -> Element {
    let mark = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let timeouts = use_timeouts();
    let mut is_repacking = use_signal(|| false);
    let mut active_glyph = use_signal(|| "");
    let mut drag = use_hook(|| CopyValue::new(None::<Drag>));
    let cells = hex_spiral_of(items.len(), SPACING_PX);
    let field = Field {
        mark: use_hook(|| CopyValue::new(String::new())),
        items: use_hook(|| CopyValue::new(Vec::new())),
        cells: use_hook(|| CopyValue::new(Vec::new())),
        motion: use_hook(|| CopyValue::new(Motion::default())),
        reach: use_hook(|| CopyValue::new(0.0)),
        frames: use_hook(|| CopyValue::new(None)),
        reduces_motion: use_hook(|| CopyValue::new(false)),
        offset: use_signal(Cell::default),
        on_pick,
    };
    let mut latest_mark = field.mark;
    latest_mark.set(mark.clone());
    let mut latest_items = field.items;
    latest_items.set(items.clone());
    let mut latest_cells = field.cells;
    latest_cells.set(cells.clone());
    let mut latest_reduces_motion = field.reduces_motion;
    latest_reduces_motion.set(should_reduce_motion());
    let count = items.len();
    // Each new search packs the emoji again from the centre, gliding them
    // to their new places.
    let repack = use_reactive((&query, &count), move |(_, count)| {
        field.repack(count);
        is_repacking.set(true);
        timeouts.clear_all();
        timeouts.schedule(move || is_repacking.set(false), REPACK_MS);
    });
    use_effect(repack);
    use_drop(move || field.stop());
    let glide_to = use_callback(move |glyph: &'static str| field.glide_to_glyph(glyph));
    let pick = use_callback(move |glyph: &'static str| field.pick_glyph(glyph));
    let focus_first = use_callback(move |()| field.focus_at(0));
    let mut kept = handle.actions;
    kept.set(Some(FieldActions {
        glide_to,
        pick,
        focus_first,
    }));
    let start_drag = move |event: PointerEvent| {
        let is_main_button = event.trigger_button() == Some(MouseButton::Primary);
        if !is_main_button {
            return;
        }
        let point = event.client_coordinates();
        drag.set(Some(Drag {
            start_x: point.x,
            start_y: point.y,
            last_x: point.x,
            last_y: point.y,
            last_time: now_ms(),
            has_moved: false,
        }));
    };
    let move_drag = move |event: PointerEvent| {
        let Some(mut current) = drag.cloned() else {
            return;
        };
        let point = event.client_coordinates();
        let travel = (point.x - current.start_x).hypot(point.y - current.start_y);
        let is_short = travel < DRAG_THRESHOLD_PX;
        let is_still_a_press = !current.has_moved && is_short;
        if is_still_a_press {
            return;
        }
        let now = now_ms();
        let mut state = *field.motion.peek();
        if !current.has_moved {
            current.has_moved = true;
            let pointer = event.pointer_id().to_string();
            let selector = format!("[data-ndekoui-field=\"{}\"]", field.mark.cloned());
            let capture = CAPTURE.replace(POINTER_SLOT, &pointer);
            run_on(&capture, &selector);
            state.target = None;
            state.vx = 0.0;
            state.vy = 0.0;
        }
        let elapsed = (now - current.last_time).max(1.0);
        let dx = point.x - current.last_x;
        let dy = point.y - current.last_y;
        state.vx = state.vx * 0.5 + dx / elapsed * 0.5;
        state.vy = state.vy * 0.5 + dy / elapsed * 0.5;
        let reach = *field.reach.peek();
        let (kept, _) = within_reach(state.x + dx, state.y + dy, reach);
        state.x = kept.x;
        state.y = kept.y;
        current.last_x = point.x;
        current.last_y = point.y;
        current.last_time = now;
        drag.set(Some(current));
        let mut motion = field.motion;
        motion.set(state);
        field.paint();
    };
    let end_drag = move |_: PointerEvent| {
        let ended = drag.cloned();
        drag.set(None);
        let Some(current) = ended else {
            return;
        };
        if !current.has_moved {
            return;
        }
        let idle_ms = now_ms() - current.last_time;
        let is_resting = idle_ms > RESTING_MS;
        let reduces_motion = *field.reduces_motion.peek();
        let stops = is_resting || reduces_motion;
        if stops {
            let mut motion = field.motion;
            motion.with_mut(|state| {
                state.vx = 0.0;
                state.vy = 0.0;
            });
        }
        if reduces_motion {
            return;
        }
        field.start_loop();
    };
    let move_focus = move |event: KeyboardEvent, index: usize| {
        let key = event.key();
        let last_index = field.items.peek().len().saturating_sub(1);
        let direction = direction_of(&key);
        let mut next = direction.and_then(|step| {
            let cells = field.cells.peek();
            neighbor_index_of(&cells, index, step.x, step.y)
        });
        if key == Key::Home {
            next = Some(0);
        }
        if key == Key::End {
            next = Some(last_index);
        }
        let Some(next) = next else {
            return;
        };
        event.prevent_default();
        let next_item = field.items.peek().get(next).copied();
        if let Some(next_item) = next_item {
            let mut active = active_glyph;
            active.set(next_item.glyph);
        }
        field.focus_at(next);
        field.glide_to_index(next);
    };
    let focusable = focusable_glyph_of(&items, active_glyph());
    let offset = (field.offset)();
    let repack_mark = is_repacking().then_some("true");
    let is_empty = items.is_empty();
    let trimmed = query.trim().to_string();
    rsx! {
        div {
            role: "group",
            "aria-label": "Emoji",
            "data-ndekoui-field": mark,
            onpointerdown: start_drag,
            onpointermove: move_drag,
            onpointerup: end_drag,
            onpointercancel: end_drag,
            class: FIELD,
            style: FIELD_STYLE,
            "data-repack": repack_mark,
            for (index, item) in items.iter().copied().enumerate() {
                button {
                    key: "{item.glyph}",
                    r#type: "button",
                    "aria-label": item.name,
                    tabindex: tab_index_of(item.glyph == focusable),
                    onclick: move |_| field.pick_at(index),
                    onkeydown: move |event| move_focus(event, index),
                    onfocus: move |_| active_glyph.set(item.glyph),
                    class: ITEM,
                    style: item_style_of(cells[index], offset),
                    "{item.glyph}"
                }
            }
            if is_empty {
                p { class: EMPTY, "No emoji for “{trimmed}”" }
            }
        }
    }
}
