use std::time::Duration;

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{FocusOptions, HtmlElement};
use ndekoui_leptos::use_prefers_reduced_motion;

use super::emoji_data::{Cell, EmojiItem, hex_spiral_of, neighbor_index_of, reach_of};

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

/// Where the field stands, and where it is going: towards a target, or
/// thrown at a speed that fades.
#[derive(Clone, Copy, Default)]
struct Motion {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    target: Option<Cell>,
    last_time: f64,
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
#[derive(Clone, Copy)]
pub struct EmojiFieldHandle {
    actions: StoredValue<Option<FieldActions>>,
}

impl Default for EmojiFieldHandle {
    fn default() -> Self {
        Self {
            actions: StoredValue::new(None),
        }
    }
}

impl EmojiFieldHandle {
    /// Brings this emoji towards the centre, as a person's drag would.
    pub fn glide_to(&self, glyph: &'static str) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.glide_to.run(glyph);
    }

    /// Adds this emoji, as a press on it does.
    pub fn pick(&self, glyph: &'static str) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.pick.run(glyph);
    }

    /// Moves the focus to the first emoji.
    pub fn focus_first(&self) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.focus_first.run(());
    }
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

fn now_of() -> f64 {
    let performance = window().performance();
    performance.map(|clock| clock.now()).unwrap_or_default()
}

/// The arrow keys' steps on the grid.
fn direction_of(key: &str) -> Option<Cell> {
    match key {
        "ArrowRight" => Some(Cell { x: 1.0, y: 0.0 }),
        "ArrowLeft" => Some(Cell { x: -1.0, y: 0.0 }),
        "ArrowDown" => Some(Cell { x: 0.0, y: 1.0 }),
        "ArrowUp" => Some(Cell { x: 0.0, y: -1.0 }),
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

fn center_of(element: &HtmlElement) -> Cell {
    let rect = element.get_bounding_client_rect();
    Cell {
        x: rect.left() + rect.width() / 2.0,
        y: rect.top() + rect.height() / 2.0,
    }
}

/// The button of the emoji at `index`: the buttons are the field's first
/// children, in the order of the list.
fn button_at(field: NodeRef<Div>, index: usize) -> Option<HtmlElement> {
    let element = field.get_untracked()?;
    let position = u32::try_from(index).ok()?;
    let children = element.children();
    let child = children.item(position)?;
    child.dyn_into::<HtmlElement>().ok()
}

fn focus_quietly(element: &HtmlElement) {
    let options = FocusOptions::new();
    options.set_prevent_scroll(true);
    let _ = element.focus_with_options(&options);
}

impl Motion {
    /// One frame of travel: towards the target, or on with the speed
    /// fading. Whether the field still moves.
    fn advance(&mut self, now: f64, reach: f64) -> bool {
        let elapsed = (now - self.last_time).min(MAX_ELAPSED_MS);
        self.last_time = now;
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

/// The field's travel: its state, its frame, the reach of its places and
/// the offset its emoji are drawn at.
#[derive(Clone, Copy)]
struct FieldMotion {
    state: StoredValue<Motion>,
    frame: StoredValue<Option<AnimationFrameRequestHandle>>,
    reach: StoredValue<f64>,
    offset: RwSignal<Cell>,
}

impl FieldMotion {
    fn paint(self) {
        let state = self.state.get_value();
        self.offset.set(Cell {
            x: state.x,
            y: state.y,
        });
    }

    /// Frames run until the field rests.
    fn start_loop(self) {
        let is_running = self.frame.get_value().is_some();
        if is_running {
            return;
        }
        let now = now_of();
        self.state.update_value(|state| state.last_time = now);
        request_frame(self);
    }

    /// Lands where the field was going at once, for reduced motion.
    fn land_at(self, target: Cell) {
        let reach = self.reach.get_value();
        let (kept, _) = within_reach(target.x, target.y, reach);
        self.state.update_value(|state| {
            state.x = kept.x;
            state.y = kept.y;
            state.vx = 0.0;
            state.vy = 0.0;
            state.target = None;
        });
        self.paint();
    }

    fn travel_to(self, target: Cell, reduces_motion: bool) {
        if reduces_motion {
            self.land_at(target);
            return;
        }
        self.state.update_value(|state| state.target = Some(target));
        self.start_loop();
    }

    fn stop(self) {
        let frame = self.frame.try_update_value(Option::take);
        let Some(Some(frame)) = frame else {
            return;
        };
        frame.cancel();
    }
}

fn request_frame(motion: FieldMotion) {
    let requested = request_animation_frame_with_handle(move || tick(motion));
    motion.frame.set_value(requested.ok());
}

fn tick(motion: FieldMotion) {
    let is_alive = motion.frame.try_set_value(None).is_none();
    if !is_alive {
        return;
    }
    let now = now_of();
    let reach = motion.reach.get_value();
    let mut state = motion.state.get_value();
    let is_moving = state.advance(now, reach);
    motion.state.set_value(state);
    motion.paint();
    if is_moving {
        request_frame(motion);
    }
}

/// The emoji in a round field, spiralling out from the centre and larger
/// there. A drag throws the field, the arrow keys walk the grid and glide
/// the focused emoji in, and a press or Enter picks one, with the point it
/// left from.
#[component]
pub fn EmojiField(
    #[prop(into)] items: Signal<Vec<EmojiItem>>,
    #[prop(into)] query: Signal<String>,
    /// The emoji picked and the centre of its button in the window.
    on_pick: Callback<(EmojiItem, Cell)>,
    handle: EmojiFieldHandle,
) -> impl IntoView {
    let field_ref = NodeRef::<Div>::new();
    let motion = FieldMotion {
        state: StoredValue::new(Motion::default()),
        frame: StoredValue::new(None),
        reach: StoredValue::new(0.0),
        offset: RwSignal::new(Cell::default()),
    };
    let drag = StoredValue::new(None::<Drag>);
    let repack_timer = StoredValue::new(None::<TimeoutHandle>);
    let is_repacking = RwSignal::new(false);
    let active_glyph = RwSignal::new("");
    let prefers_reduced_motion = use_prefers_reduced_motion();
    let cells = Memo::new(move |_| {
        let count = items.with(Vec::len);
        hex_spiral_of(count, SPACING_PX)
    });
    let index_of = move |glyph: &str| {
        items.with_untracked(|shown| shown.iter().position(|item| item.glyph == glyph))
    };
    let cell_at = move |index: usize| cells.with_untracked(|placed| placed.get(index).copied());
    // Each new search packs the emoji again from the centre, gliding them
    // to their new places.
    Effect::new(move |_| {
        items.track();
        query.track();
        let reach = cells.with(|placed| reach_of(placed));
        motion.reach.set_value(reach);
        motion.state.update_value(|state| {
            state.x = 0.0;
            state.y = 0.0;
            state.vx = 0.0;
            state.vy = 0.0;
            state.target = None;
        });
        motion.paint();
        is_repacking.set(true);
        let previous = repack_timer.try_update_value(Option::take).flatten();
        if let Some(previous) = previous {
            previous.clear();
        }
        let timer = set_timeout_with_handle(
            move || is_repacking.set(false),
            Duration::from_millis(REPACK_MS),
        );
        repack_timer.set_value(timer.ok());
    });
    on_cleanup(move || {
        motion.stop();
        let timer = repack_timer.try_update_value(Option::take).flatten();
        if let Some(timer) = timer {
            timer.clear();
        }
    });
    let offset_to_land = move |index: usize| {
        let cell = cell_at(index)?;
        let state = motion.state.get_value();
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
    };
    let glide_to_index = move |index: usize| {
        let Some(target) = offset_to_land(index) else {
            return;
        };
        motion.travel_to(target, prefers_reduced_motion.get_untracked());
    };
    let pick_at = move |index: usize| {
        let Some(element) = button_at(field_ref, index) else {
            return;
        };
        let item = items.with_untracked(|shown| shown.get(index).copied());
        let Some(item) = item else {
            return;
        };
        on_pick.run((item, center_of(&element)));
    };
    let actions = FieldActions {
        glide_to: Callback::new(move |glyph: &'static str| {
            let Some(index) = index_of(glyph) else {
                return;
            };
            let Some(cell) = cell_at(index) else {
                return;
            };
            let target = Cell {
                x: -cell.x * 0.7,
                y: -cell.y * 0.7,
            };
            motion.travel_to(target, prefers_reduced_motion.get_untracked());
        }),
        pick: Callback::new(move |glyph: &'static str| {
            let Some(index) = index_of(glyph) else {
                return;
            };
            pick_at(index);
        }),
        focus_first: Callback::new(move |()| {
            let Some(first) = button_at(field_ref, 0) else {
                return;
            };
            focus_quietly(&first);
        }),
    };
    handle.actions.set_value(Some(actions));
    let start_drag = move |event: ev::PointerEvent| {
        if event.button() != 0 {
            return;
        }
        let x = f64::from(event.client_x());
        let y = f64::from(event.client_y());
        drag.set_value(Some(Drag {
            start_x: x,
            start_y: y,
            last_x: x,
            last_y: y,
            last_time: event.time_stamp(),
            has_moved: false,
        }));
    };
    let move_drag = move |event: ev::PointerEvent| {
        let Some(mut current) = drag.get_value() else {
            return;
        };
        let x = f64::from(event.client_x());
        let y = f64::from(event.client_y());
        let travel = (x - current.start_x).hypot(y - current.start_y);
        let is_short = travel < DRAG_THRESHOLD_PX;
        let is_still_a_press = !current.has_moved && is_short;
        if is_still_a_press {
            return;
        }
        let mut state = motion.state.get_value();
        if !current.has_moved {
            current.has_moved = true;
            if let Some(field) = field_ref.get_untracked() {
                let _ = field.set_pointer_capture(event.pointer_id());
            }
            state.target = None;
            state.vx = 0.0;
            state.vy = 0.0;
        }
        let elapsed = (event.time_stamp() - current.last_time).max(1.0);
        let dx = x - current.last_x;
        let dy = y - current.last_y;
        state.vx = state.vx * 0.5 + dx / elapsed * 0.5;
        state.vy = state.vy * 0.5 + dy / elapsed * 0.5;
        let reach = motion.reach.get_value();
        let (kept, _) = within_reach(state.x + dx, state.y + dy, reach);
        state.x = kept.x;
        state.y = kept.y;
        current.last_x = x;
        current.last_y = y;
        current.last_time = event.time_stamp();
        drag.set_value(Some(current));
        motion.state.set_value(state);
        motion.paint();
    };
    let end_drag = move |event: ev::PointerEvent| {
        let ended = drag.get_value();
        drag.set_value(None);
        let Some(current) = ended else {
            return;
        };
        if !current.has_moved {
            return;
        }
        let idle_ms = event.time_stamp() - current.last_time;
        let is_resting = idle_ms > RESTING_MS;
        let reduces_motion = prefers_reduced_motion.get_untracked();
        let stops = is_resting || reduces_motion;
        if stops {
            motion.state.update_value(|state| {
                state.vx = 0.0;
                state.vy = 0.0;
            });
        }
        if reduces_motion {
            return;
        }
        motion.start_loop();
    };
    let move_focus = move |event: ev::KeyboardEvent, glyph: &'static str| {
        let Some(index) = index_of(glyph) else {
            return;
        };
        let key = event.key();
        let last_index = items.with_untracked(Vec::len).saturating_sub(1);
        let direction = direction_of(&key);
        let mut next = direction.and_then(|step| {
            cells.with_untracked(|placed| neighbor_index_of(placed, index, step.x, step.y))
        });
        if key == "Home" {
            next = Some(0);
        }
        if key == "End" {
            next = Some(last_index);
        }
        let Some(next) = next else {
            return;
        };
        event.prevent_default();
        let next_item = items.with_untracked(|shown| shown.get(next).copied());
        if let Some(next_item) = next_item {
            active_glyph.set(next_item.glyph);
        }
        if let Some(button) = button_at(field_ref, next) {
            focus_quietly(&button);
        }
        glide_to_index(next);
    };
    let focusable_glyph = Memo::new(move |_| {
        let active = active_glyph.get();
        items.with(|shown| focusable_glyph_of(shown, active))
    });
    let repack = move || is_repacking.get().then_some("true");
    let is_empty = move || items.with(Vec::is_empty);
    let empty_message = move || {
        is_empty().then(|| {
            let typed = query.get();
            let trimmed = typed.trim().to_string();
            view! { <p class=EMPTY>"No emoji for " "“" {trimmed} "”"</p> }
        })
    };
    view! {
        <div
            node_ref=field_ref
            role="group"
            aria-label="Emoji"
            on:pointerdown=start_drag
            on:pointermove=move_drag
            on:pointerup=end_drag
            on:pointercancel=end_drag
            class=FIELD
            style=FIELD_STYLE
            data-repack=repack
        >
            <For each=move || items.get() key=|item| item.glyph let:item>
                {
                    let glyph = item.glyph;
                    let style = move || {
                        let index = items.with(|shown| {
                            shown.iter().position(|shown_item| shown_item.glyph == glyph)
                        });
                        let cell = cells.with(|placed| {
                            index.and_then(|index| placed.get(index).copied())
                        });
                        item_style_of(cell.unwrap_or_default(), motion.offset.get())
                    };
                    let tab_index = move || tab_index_of(focusable_glyph.get() == glyph);
                    let pick = move |_: ev::MouseEvent| {
                        let Some(index) = index_of(glyph) else {
                            return;
                        };
                        pick_at(index);
                    };
                    view! {
                        <button
                            type="button"
                            aria-label=item.name
                            tabindex=tab_index
                            on:click=pick
                            on:keydown=move |event| move_focus(event, glyph)
                            on:focus=move |_| active_glyph.set(glyph)
                            class=ITEM
                            style=style
                        >
                            {glyph}
                        </button>
                    }
                }
            </For>
            {empty_message}
        </div>
    }
}
