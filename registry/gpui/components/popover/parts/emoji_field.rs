use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::{Spot, WebKey};
use ndekoui_gpui::pointer_area::{PointerSpot, PointerStep, use_pointer_area};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::{Frames, now_ms};
use ndekoui_gpui::{html, page};

use crate::components::hooks::use_timeouts::use_timeouts;

use super::emoji_data::{Cell, EmojiItem, hex_spiral_of, neighbor_index_of, reach_of};

const FIELD_DIAMETER_PX: f64 = 272.0;

const RADIUS_PX: f64 = FIELD_DIAMETER_PX / 2.0;

const SPACING_PX: f64 = 46.0;

const DRAG_THRESHOLD_PX: f64 = 5.0;

const REPACK_MS: u64 = 340;

const RESTING_SPEED: f64 = 0.02;

const COMFORT_SHARE: f64 = 0.55;

const KEY_LANDING_SHARE: f64 = 0.3;

const MAX_ELAPSED_MS: f64 = 32.0;

const RESTING_MS: f64 = 90.0;

fn field_look() -> Look {
    Look::new()
        .group("field")
        .bg(theme().foreground.opacity(0.04))
        .relative()
        .flex_shrink_0()
        .overflow_hidden()
        .rounded_full()
        .select_none()
}

fn field_style_look() -> Look {
    Look::new().w(px(272.0)).h(px(272.0))
}

fn item_look() -> Look {
    Look::new()
        .absolute()
        .top_1_2()
        .left_1_2()
        .flex()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded_full()
        .text_xl()
        .line_height(rems(1.75))
        .group_data("field", "repack=true", |look| {
            look.transition(Moves::MOVE | Moves::OPACITY, 300, Curve::OutStrong)
        })
        .focus_visible(|look| look.ring(px(2.0), theme().ring))
}

fn empty_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .px_12()
        .text_center()
        .text_size(px(13.0))
}

#[derive(Clone, Copy, Default)]
struct Motion {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    target: Option<Cell>,
}

#[derive(Clone, Copy)]
struct Drag {
    start_x: f64,
    start_y: f64,
    last_x: f64,
    last_y: f64,
    last_time: f64,
    has_moved: bool,
}

#[derive(Clone)]
struct FieldActions {
    glide_to: Callback<&'static str>,
    pick: Callback<&'static str>,
    focus_first: Callback<()>,
}

#[derive(Clone, Copy, PartialEq)]
pub struct EmojiFieldHandle {
    actions: CopyValue<Option<FieldActions>>,
}

impl EmojiFieldHandle {
    pub fn glide_to(&self, glyph: &'static str) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.glide_to.call(glyph);
    }

    pub fn pick(&self, glyph: &'static str) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.pick.call(glyph);
    }

    pub fn focus_first(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.focus_first.call(());
    }
}

#[track_caller]
pub fn use_emoji_field_handle(window: &mut Window, cx: &mut App) -> EmojiFieldHandle {
    let actions = use_hook(window, cx, || CopyValue::new(None));
    EmojiFieldHandle { actions }
}

fn swell_of(distance: f64) -> f64 {
    let share = (distance / RADIUS_PX).min(1.0);
    1.35 - 0.9 * share
}

fn fade_of(distance: f64) -> f64 {
    let past = (distance - RADIUS_PX * 0.7) / (RADIUS_PX * 0.4);
    let share = past.clamp(0.0, 1.0);
    1.0 - share * 0.65
}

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

fn direction_of(key: &WebKey) -> Option<Cell> {
    match key {
        WebKey::ArrowRight => Some(Cell { x: 1.0, y: 0.0 }),
        WebKey::ArrowLeft => Some(Cell { x: -1.0, y: 0.0 }),
        WebKey::ArrowDown => Some(Cell { x: 0.0, y: 1.0 }),
        WebKey::ArrowUp => Some(Cell { x: 0.0, y: -1.0 }),
        _ => None,
    }
}

fn item_style_of(cell: Cell, offset: Cell) -> Look {
    let x = cell.x + offset.x;
    let y = cell.y + offset.y;
    let distance = x.hypot(y);
    let scale = swell_of(distance);
    let opacity = fade_of(distance);
    Look::new()
        .w(px(36.0))
        .h(px(36.0))
        .ml(px(-18.0))
        .mt(px(-18.0))
        .translate(px(x as f32), px(y as f32))
        .scale(scale as f32)
        .opacity(opacity as f32)
}

fn focusable_glyph_of(items: &[EmojiItem], active_glyph: &str) -> &'static str {
    let shown = items.iter().find(|item| item.glyph == active_glyph);
    if let Some(item) = shown {
        return item.glyph;
    }
    let first = items.first();
    first.map(|item| item.glyph).unwrap_or_default()
}

impl Motion {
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

#[derive(Clone)]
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
    fn paint(&self) {
        let state = *self.motion.peek();
        let offset = self.offset;
        offset.set(Cell {
            x: state.x,
            y: state.y,
        });
    }

    fn button_selector(&self, index: usize) -> String {
        let mark = self.mark.cloned();
        format!("[data-ndekoui-field-item=\"{mark}-{index}\"]")
    }

    fn index_of(&self, glyph: &str) -> Option<usize> {
        // The handle outlives the picker: once closed, it finds nothing.
        let items = self.items.try_peek().ok()?;
        items.iter().position(|item| item.glyph == glyph)
    }

    fn cell_at(&self, index: usize) -> Option<Cell> {
        let cells = self.cells.peek();
        cells.get(index).copied()
    }

    fn start_loop(&self) {
        let is_running = self.frames.peek().is_some();
        if is_running {
            return;
        }
        let task = spawn(run_frames(self.clone()));
        let frames = self.frames;
        frames.set(Some(task));
    }

    fn stop(&self) {
        let Ok(frames) = self.frames.try_peek() else {
            return;
        };
        let Some(task) = *frames else {
            return;
        };
        task.cancel();
    }

    fn land_at(&self, target: Cell) {
        let reach = *self.reach.peek();
        let (kept, _) = within_reach(target.x, target.y, reach);
        let motion = self.motion;
        motion.set(Motion {
            x: kept.x,
            y: kept.y,
            ..Motion::default()
        });
        self.paint();
    }

    fn travel_to(&self, target: Cell) {
        let reduces_motion = *self.reduces_motion.peek();
        if reduces_motion {
            self.land_at(target);
            return;
        }
        let motion = self.motion;
        motion.write().target = Some(target);
        self.start_loop();
    }

    fn offset_to_land(&self, index: usize) -> Option<Cell> {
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

    fn glide_to_index(&self, index: usize) {
        let Some(target) = self.offset_to_land(index) else {
            return;
        };
        self.travel_to(target);
    }

    fn glide_to_glyph(&self, glyph: &str) {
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

    fn pick_at(&self, index: usize) {
        let item = self.items.peek().get(index).copied();
        let Some(item) = item else {
            return;
        };
        let selector = self.button_selector(index);
        self.on_pick.call((item, selector));
    }

    fn pick_glyph(&self, glyph: &str) {
        let Some(index) = self.index_of(glyph) else {
            return;
        };
        self.pick_at(index);
    }

    fn focus_at(&self, index: usize) {
        let selector = self.button_selector(index);
        page::focus_on(&selector);
    }

    fn repack(&self, count: usize) {
        let placed = hex_spiral_of(count, SPACING_PX);
        let reach = self.reach;
        reach.set(reach_of(&placed));
        let motion = self.motion;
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

async fn run_frames(field: Field) {
    let mut frames = Frames::start();
    let mut last = 0.0;
    while let Some(at) = frames.next().await {
        let elapsed = (at - last).min(MAX_ELAPSED_MS);
        last = at;
        // The picker may close while the field still glides.
        let Ok(reach) = field.reach.try_peek().map(|reach| *reach) else {
            return;
        };
        let motion = field.motion;
        let is_moving = motion.with_mut(|state| state.advance(elapsed, reach));
        field.paint();
        if !is_moving {
            break;
        }
    }
    let running = field.frames;
    running.set(None);
}

pub struct EmojiField {
    key: Key,
    items: Vec<EmojiItem>,
    query: String,
    on_pick: EventHandler<(EmojiItem, String)>,
    handle: EmojiFieldHandle,
}

component!(EmojiField);

#[allow(dead_code)]
impl EmojiField {
    #[track_caller]
    pub fn new(items: Vec<EmojiItem>, handle: EmojiFieldHandle) -> Self {
        Self {
            key: Key::here(),
            items,
            query: String::new(),
            on_pick: Callback::new(|_| {}),
            handle,
        }
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn((EmojiItem, String)) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for EmojiField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            items,
            query,
            on_pick,
            handle,
            ..
        } = self;

        let mark = use_id(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let timeouts = use_timeouts(window, cx);
        let is_repacking = use_signal(window, cx, || false);
        let active_glyph = use_signal(window, cx, || "");
        let drag = use_hook(window, cx, || CopyValue::new(None::<Drag>));
        let cells = hex_spiral_of(items.len(), SPACING_PX);
        let field = Field {
            mark: use_hook(window, cx, || CopyValue::new(String::new())),
            items: use_hook(window, cx, || CopyValue::new(Vec::new())),
            cells: use_hook(window, cx, || CopyValue::new(Vec::new())),
            motion: use_hook(window, cx, || CopyValue::new(Motion::default())),
            reach: use_hook(window, cx, || CopyValue::new(0.0)),
            frames: use_hook(window, cx, || CopyValue::new(None)),
            reduces_motion: use_hook(window, cx, || CopyValue::new(false)),
            offset: use_signal(window, cx, Cell::default),
            on_pick,
        };
        let latest_mark = field.mark;
        latest_mark.set(mark.clone());
        let latest_items = field.items;
        latest_items.set(items.clone());
        let latest_cells = field.cells;
        latest_cells.set(cells.clone());
        let latest_reduces_motion = field.reduces_motion;
        latest_reduces_motion.set(should_reduce_motion());
        let count = items.len();
        use_reactive_effect(window, cx, (query.clone(), count), {
            let field = field.clone();
            let is_repacking = is_repacking.clone();
            move |(_, count)| {
                field.repack(count);
                is_repacking.set(true);
                timeouts.clear_all();
                timeouts.schedule(
                    {
                        let is_repacking = is_repacking.clone();
                        move || is_repacking.set(false)
                    },
                    REPACK_MS,
                );
            }
        });
        use_drop(window, cx, {
            let field = field.clone();
            move || field.stop()
        });
        let glide_to = use_callback(window, cx, {
            let field = field.clone();
            move |glyph: &'static str| field.glide_to_glyph(glyph)
        });
        let pick = use_callback(window, cx, {
            let field = field.clone();
            move |glyph: &'static str| field.pick_glyph(glyph)
        });
        let focus_first = use_callback(window, cx, {
            let field = field.clone();
            move |()| field.focus_at(0)
        });
        let kept = handle.actions;
        kept.set(Some(FieldActions {
            glide_to,
            pick,
            focus_first,
        }));
        let area = use_pointer_area(window, cx);
        let start_drag = {
            let drag = drag.clone();
            move |spot: PointerSpot| {
                let point = Spot::from(spot.position);
                drag.set(Some(Drag {
                    start_x: point.x,
                    start_y: point.y,
                    last_x: point.x,
                    last_y: point.y,
                    last_time: now_ms(),
                    has_moved: false,
                }));
            }
        };
        let move_drag = {
            let drag = drag.clone();
            let field = field.clone();
            move |spot: PointerSpot| {
                let Some(mut current) = drag.cloned() else {
                    return;
                };
                let point = Spot::from(spot.position);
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
                let motion = field.motion;
                motion.set(state);
                field.paint();
            }
        };
        let end_drag = {
            let drag = drag.clone();
            let field = field.clone();
            move || {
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
                    let motion = field.motion;
                    motion.with_mut(|state| {
                        state.vx = 0.0;
                        state.vy = 0.0;
                    });
                }
                if reduces_motion {
                    return;
                }
                field.start_loop();
            }
        };
        let move_focus = {
            let active_glyph = active_glyph.clone();
            let field = field.clone();
            move |event: KeyDownEvent, index: usize| {
                let key = html::key_of(&event);
                let last_index = field.items.peek().len().saturating_sub(1);
                let direction = direction_of(&key);
                let mut next = direction.and_then(|step| {
                    let cells = field.cells.peek();
                    neighbor_index_of(&cells, index, step.x, step.y)
                });
                if key == WebKey::Home {
                    next = Some(0);
                }
                if key == WebKey::End {
                    next = Some(last_index);
                }
                let Some(next) = next else {
                    return;
                };
                prevent_default();
                let next_item = field.items.peek().get(next).copied();
                if let Some(next_item) = next_item {
                    let active = active_glyph;
                    active.set(next_item.glyph);
                }
                field.focus_at(next);
                field.glide_to_index(next);
            }
        };
        let focusable = focusable_glyph_of(&items, active_glyph());
        let offset = (field.offset)();
        let repack_mark = is_repacking().then_some("true");
        let is_empty = items.is_empty();
        let trimmed = query.trim().to_string();
        html::tag()
            .look(cn([field_look(), field_style_look()]))
            .role(Role::Group)
            .aria_label("Emoji")
            .data(format!("ndekoui-field={}", mark), true)
            .child(area.layer(move |step, spot| match step {
                PointerStep::Press => start_drag(spot),
                PointerStep::Drag => move_drag(spot),
                PointerStep::Release => end_drag(),
                PointerStep::Hover | PointerStep::Leave => {}
            }))
            .data("repack=true", repack_mark.is_some())
            .children(items.iter().copied().enumerate().map(|(index, item)| {
                html::button()
                    .key(item.glyph)
                    .data(format!("ndekoui-field-item={mark}-{index}"), true)
                    .look(cn([item_look(), item_style_of(cells[index], offset)]))
                    .aria_label(item.name)
                    .tabindex(tab_index_of(item.glyph == focusable))
                    .on_click({
                        let field = field.clone();
                        let drag = drag.clone();
                        move |_| {
                            let was_dragged = drag.peek().is_some_and(|drag| drag.has_moved);
                            if !was_dragged {
                                field.pick_at(index);
                            }
                        }
                    })
                    .on_key_down({
                        let move_focus = move_focus.clone();
                        move |event| move_focus(event, index)
                    })
                    .on_focus({
                        let active_glyph = active_glyph.clone();
                        let item = item.clone();
                        move |_| active_glyph.set(item.glyph)
                    })
                    .child(item.glyph)
            }))
            .when(is_empty, |parent| {
                parent.child(
                    div()
                        .look(empty_look())
                        .child(format!("No emoji for “{trimmed}”")),
                )
            })
    }
}
