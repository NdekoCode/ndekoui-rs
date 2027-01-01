//! Drag and drop between lists, with the pointer or the keys. A web element took its part through a
//! mark and a style; here it takes `.carried(draggable)`, and its handle `.carried(x.handle())`.

use std::cell::Cell;
use std::collections::{BTreeMap, HashMap};
use std::rc::{Rc, Weak};

use gpui::{
    AnyWindowHandle, App, Bounds, Hitbox, KeyDownEvent, Keystroke, Modifiers, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, PlatformInput, ScrollDelta, ScrollEvent, Size,
    Subscription, TouchPhase, Window, canvas, deferred, point,
};
pub use ndekoui_core::dnd::*;
use ndekoui_core::motion::{CubicBezier, Transition};
pub use ndekoui_core::motion::{PageBox, Point};

use crate::effect::{Timer, start_timeout};
use crate::keyboard::web_key;
use crate::layer::{above_the_page_at, floating, parts};
use crate::live_announcer::{DEFAULT_TIMEOUT_MS, Politeness, announce};
use crate::motion::{Carry, Course, Mover, watch};
use crate::prelude::*;
use crate::state::owner::{self, Owner};
use crate::state::runtime;
use crate::time::{Frames, now_ms};

const ORIGIN: Point = Point { x: 0.0, y: 0.0 };

/// How long a list remembers that something was dragged, so that it moves to its last order.
const WAS_DRAGGING_MS: f64 = 50.0;

const KEYBOARD_MOVE_MS: u32 = 250;

const OVERLAY_PRIORITY: usize = OVERLAY_Z_INDEX as usize;

const LISTENER_PRIORITY: usize = OVERLAY_PRIORITY + 1;

/// A pointer this close to an edge of a list, as a share of its size, scrolls it.
const EDGE_SHARE: f64 = 0.2;

const FASTEST_SCROLL: f64 = 14.0;

/// GPUI turns a scroll along one axis into the other one for a box that only scrolls that way,
/// unless the other axis has a value too.
const OTHER_AXIS: f64 = 0.001;

thread_local! {
    static LAST_INSTANCE: Cell<u64> = const { Cell::new(0) };
}

fn next_instance() -> u64 {
    let instance = LAST_INSTANCE.get() + 1;
    LAST_INSTANCE.set(instance);
    instance
}

/// What a screen reader says during a drag.
#[derive(Clone, PartialEq)]
pub struct Announcements {
    pub on_drag_start: Callback<DragEvent, String>,
    pub on_drag_over: Callback<DragEvent, String>,
    pub on_drag_end: Callback<DragEvent, String>,
    pub on_drag_cancel: Callback<DragEvent, String>,
}

#[derive(Clone)]
struct Settings {
    sensors: Sensors,
    collision: Callback<CollisionArgs, Vec<Collision>>,
    modifier: Option<Modifier>,
    announcements: Option<Announcements>,
    instructions: &'static str,
    on_drag_start: Option<Callback<DragEvent>>,
    on_drag_move: Option<Callback<DragEvent>>,
    on_drag_over: Option<Callback<DragEvent>>,
    on_drag_end: Option<Callback<DragEvent>>,
    on_drag_cancel: Option<Callback<DragEvent>>,
}

impl Settings {
    fn new() -> Self {
        let collision = Callback::new(|args: CollisionArgs| rect_intersection(&args));
        Self {
            sensors: Sensors {
                mouse: Activation::Immediate,
                touch: Activation::Immediate,
                keyboard: Some(default_keyboard_coordinates),
            },
            collision,
            modifier: None,
            announcements: None,
            instructions: DEFAULT_INSTRUCTIONS,
            on_drag_start: None,
            on_drag_move: None,
            on_drag_over: None,
            on_drag_end: None,
            on_drag_cancel: None,
        }
    }
}

#[derive(Clone, Copy)]
enum Step {
    Start,
    Over,
    End,
    Cancel,
}

/// The list of an element, and its order there.
#[derive(Clone, Copy)]
struct Place {
    instance: u64,
    list: SortableList,
}

#[derive(Clone, Copy)]
struct SortableList {
    container: u64,
    items: CopyValue<Vec<String>>,
    strategy: SortingStrategy,
}

/// Where an element was drawn last, without its own move.
#[derive(Clone)]
struct Drawn {
    id: String,
    kind: MarkKind,
    rect: PageBox,
    /// What is left of the window once every list around has cut it.
    clip: PageBox,
}

/// The pointer is down on a handle.
#[derive(Clone)]
struct Press {
    id: String,
    initial: Point,
    is_active: bool,
    timer: Option<Timer>,
}

/// The copy of the element on its way to its place, once dropped.
#[derive(Clone, Debug, PartialEq)]
struct Dropping {
    id: String,
    rect: PageBox,
    translate: Point,
    target: Option<Point>,
    animation: DropAnimation,
}

#[derive(Clone, Copy)]
struct Dnd {
    window: AnyWindowHandle,
    owner: CopyValue<Weak<Owner>>,
    settings: CopyValue<Settings>,
    active: Signal<Option<String>>,
    over: Signal<Option<Over>>,
    translate: Signal<Point>,
    is_keyboard: Signal<bool>,
    initial_rect: Signal<Option<PageBox>>,
    rects: Signal<HashMap<String, PageBox>>,
    dropping: Signal<Option<Dropping>>,
    overlay: Signal<Option<Option<DropAnimation>>>,
    drawn: CopyValue<BTreeMap<u64, Drawn>>,
    places: CopyValue<HashMap<String, Place>>,
    press: CopyValue<Option<Press>>,
    session: CopyValue<Option<DragSession>>,
    window_size: CopyValue<Size<Pixels>>,
    keys: CopyValue<Option<Subscription>>,
}

impl Dnd {
    fn new(window: AnyWindowHandle, window_size: Size<Pixels>) -> Self {
        let owner = Owner::current();
        let owner = owner.as_ref().map(Rc::downgrade);
        Self {
            window,
            owner: CopyValue::new(owner.unwrap_or_default()),
            settings: CopyValue::new(Settings::new()),
            active: Signal::new(None),
            over: Signal::new(None),
            translate: Signal::new(ORIGIN),
            is_keyboard: Signal::new(false),
            initial_rect: Signal::new(None),
            rects: Signal::new(HashMap::new()),
            dropping: Signal::new(None),
            overlay: Signal::new(None),
            drawn: CopyValue::new(BTreeMap::new()),
            places: CopyValue::new(HashMap::new()),
            press: CopyValue::new(None),
            session: CopyValue::new(None),
            window_size: CopyValue::new(window_size),
            keys: CopyValue::new(None),
        }
    }

    /// A task started in `work` stops with the context.
    fn enter(self, work: impl FnOnce()) {
        let owner = self.owner.peek().upgrade();
        owner::enter(owner, work);
    }

    fn is_busy(self) -> bool {
        let is_pressed = self.press.peek().is_some();
        let is_dragging = self.session.peek().is_some();
        is_pressed || is_dragging
    }

    /// The element that is dragged under this id. The last one written wins.
    fn source_of(self, id: &str) -> Option<PageBox> {
        let drawn = self.drawn.peek();
        let mut sources = drawn.values().rev();
        let source = sources.find(|drawn| drawn.kind.drags() && drawn.id == id)?;
        Some(source.rect)
    }

    fn droppables(self) -> Vec<Droppable> {
        let drawn = self.drawn.peek();
        let boxes = drawn.iter().map(|(instance, drawn)| {
            let mark = Mark {
                context: 0,
                instance: *instance,
                kind: drawn.kind,
                id: drawn.id.clone(),
            };
            (mark, drawn.rect)
        });
        let mut droppables = droppables_of(boxes.collect());
        self.places
            .with(|places| place_sortables(&mut droppables, places));
        droppables
    }

    fn measure(self) -> Vec<Droppable> {
        let droppables = self.droppables();
        let rects = droppables
            .iter()
            .map(|known| (known.id.clone(), known.rect));
        keep_current(self.rects, rects.collect());
        droppables
    }

    fn press(self, id: String, initial: Point) {
        if self.is_busy() {
            return;
        }
        let activation = self.settings.peek().sensors.mouse;
        self.press.set(Some(Press {
            id,
            initial,
            is_active: false,
            timer: None,
        }));
        match activation {
            Activation::Immediate => self.activate(),
            Activation::Distance(_) => {}
            Activation::Delay { delay_ms, .. } => self.enter(|| {
                let timer = start_timeout(move || self.activate(), delay_ms);
                self.press.with_mut(|press| {
                    if let Some(press) = press {
                        press.timer = Some(timer);
                    }
                });
            }),
        }
    }

    fn activate(self) {
        let press = self.press.peek().clone();
        let Some(press) = press.filter(|press| !press.is_active) else {
            return;
        };
        let has_started = self.start(&press.id, Some(press.initial));
        if !has_started {
            self.press.set(None);
            return;
        }
        self.press.set(Some(Press {
            is_active: true,
            ..press
        }));
        self.enter(|| {
            spawn(scroll_near_edges(self));
        });
    }

    fn pointer_moved(self, now: Point) {
        let press = self.press.peek().clone();
        let Some(press) = press else {
            return;
        };
        if press.is_active {
            self.move_pointer(now);
            return;
        }
        let activation = self.settings.peek().sensors.mouse;
        match pending_verdict(activation, press.initial, now) {
            Pending::Wait => {}
            Pending::Cancel => {
                self.release();
            }
            Pending::Start => {
                self.activate();
                self.move_pointer(now);
            }
        }
    }

    /// Forgets the press. Tells whether it was dragging something.
    fn release(self) -> bool {
        let press = self.press.with_mut(Option::take);
        let Some(press) = press else {
            return false;
        };
        if let Some(timer) = press.timer {
            timer.clear();
        }
        press.is_active
    }

    fn start(self, id: &str, pointer: Option<Point>) -> bool {
        let Some(rect) = self.source_of(id) else {
            return false;
        };
        let modifier = self.settings.peek().modifier;
        let session = DragSession::new(id.to_string(), rect, pointer, modifier);
        let event = session.event(None);
        self.session.set(Some(session));
        self.dropping.set(None);
        self.tell(Step::Start, &event);
        self.initial_rect.set(Some(rect));
        self.translate.set(ORIGIN);
        self.is_keyboard.set(pointer.is_none());
        self.active.set(Some(id.to_string()));
        self.detect(false);
        true
    }

    fn move_pointer(self, now: Point) {
        let session = self.session.peek().clone();
        let Some(mut session) = session else {
            return;
        };
        let Some(start) = session.activation else {
            return;
        };
        session.translate = Point {
            x: now.x - start.x,
            y: now.y - start.y,
        };
        self.moved(session);
    }

    fn move_by_key(self, code: &str) {
        let getter = self.settings.peek().sensors.keyboard;
        let session = self.session.peek().clone();
        let (Some(getter), Some(mut session)) = (getter, session) else {
            return;
        };
        let droppables = self.measure();
        let over = self.over.peek().clone();
        let args = session.keyboard_args(code, &droppables, over);
        let Some(coordinates) = getter(&args) else {
            return;
        };
        session.translate = session.keyboard_translate(coordinates);
        self.moved(session);
    }

    fn moved(self, session: DragSession) {
        let modified = session.modified_translate();
        self.session.set(Some(session));
        self.translate.set(modified);
        self.detect(true);
    }

    /// Finds what the drag is over, and tells it.
    fn detect(self, has_moved: bool) {
        let session = self.session.peek().clone();
        let Some(session) = session else {
            return;
        };
        let droppables = self.measure();
        let settings = self.settings.get();
        let args = session.collision_args(&droppables);
        let collisions = settings.collision.call(args);
        let over = over_of(&collisions, &droppables);
        let previous = self.over.peek().clone();
        let is_same = is_same_over(over.as_ref(), previous.as_ref());
        keep_current(self.over, over.clone());
        let event = session.event(over);
        if let Some(on_drag_move) = settings.on_drag_move.filter(|_| has_moved) {
            on_drag_move.call(event.clone());
        }
        if is_same {
            return;
        }
        self.tell(Step::Over, &event);
        self.after_draw(move || self.detect(false));
    }

    /// Runs once the boxes are those of what has just changed.
    fn after_draw(self, work: impl FnOnce() + 'static) {
        self.enter(|| {
            spawn(async move {
                let mut frames = Frames::start();
                frames.next().await;
                frames.next().await;
                work();
            });
        });
    }

    fn tell(self, step: Step, event: &DragEvent) {
        let settings = self.settings.get();
        let said = announcement_of(settings.announcements.as_ref(), step, event);
        if let Some(callback) = callback_of(settings, step) {
            callback.call(event.clone());
        }
        announce(&said, Politeness::Assertive, DEFAULT_TIMEOUT_MS);
    }

    fn end(self, step: Step) {
        self.release();
        let session = self.session.with_mut(Option::take);
        let Some(session) = session else {
            return;
        };
        let over = self.over.peek().clone();
        let event = session.event(over);
        let overlay = *self.overlay.peek();
        let animation = overlay.flatten();
        if let Some(animation) = animation {
            self.dropping.set(Some(Dropping {
                id: session.active.clone(),
                rect: session.initial_rect,
                translate: session.modified_translate(),
                target: None,
                animation,
            }));
        }
        self.active.set(None);
        self.over.set(None);
        self.is_keyboard.set(false);
        self.tell(step, &event);
        if animation.is_some() {
            let id = session.active;
            self.after_draw(move || self.land(&id));
        }
    }

    /// Sends the copy to the place that the element has now.
    fn land(self, id: &str) {
        let dropping = self.dropping.peek().clone();
        let Some(dropping) = dropping.filter(|dropping| dropping.id == id) else {
            return;
        };
        let source = self.source_of(id);
        let target = source.map(|rect| drop_translate(dropping.rect, rect));
        let target = target.filter(|target| needs_drop_animation(dropping.translate, *target));
        let Some(target) = target else {
            self.dropping.set(None);
            return;
        };
        let duration_ms = u64::from(dropping.animation.duration_ms);
        let landing = Dropping {
            target: Some(target),
            ..dropping
        };
        self.dropping.set(Some(landing.clone()));
        let finish = move || {
            let is_same = self.dropping.peek().as_ref() == Some(&landing);
            if is_same {
                self.dropping.set(None);
            }
        };
        self.enter(|| {
            start_timeout(finish, duration_ms);
        });
    }

    /// The keys during a drag, before anything in the window. Tells whether the drag took the key.
    fn take_key(self, keystroke: &Keystroke) -> bool {
        let session = self.session.peek().clone();
        let Some(session) = session else {
            return false;
        };
        let code = code_of(keystroke);
        let action = key_action(&code);
        if action == KeyAction::Cancel {
            self.end(Step::Cancel);
            return true;
        }
        if !session.is_keyboard() {
            return false;
        }
        if action == KeyAction::End {
            self.end(Step::End);
            return true;
        }
        self.move_by_key(&code);
        is_arrow(&code)
    }

    fn hear_keys(self, cx: &mut App) {
        let is_hearing = self.keys.peek().is_some();
        if is_hearing {
            return;
        }
        let keys = cx.intercept_keystrokes(move |event, window, cx| {
            let is_ours = window.window_handle() == self.window;
            if !is_ours {
                return;
            }
            let is_taken = self.take_key(&event.keystroke);
            if is_taken {
                cx.stop_propagation();
            }
        });
        self.keys.set(Some(keys));
    }

    /// Runs on each draw, above everything else, so that the end of a drag is not a click on what
    /// is under the pointer.
    fn hear_pointer(self, window: &mut Window) {
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, _| {
            let is_heard = phase.capture() && self.press.peek().is_some();
            if !is_heard {
                return;
            }
            let is_held = event.pressed_button == Some(MouseButton::Left);
            if is_held {
                self.pointer_moved(place_of(event.position));
                return;
            }
            self.end(Step::Cancel);
        });
        window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
            let is_heard = phase.bubble() && event.button == MouseButton::Left;
            if !is_heard {
                return;
            }
            let was_dragging = self.release();
            if !was_dragging {
                return;
            }
            self.move_pointer(place_of(event.position));
            self.end(Step::End);
            cx.stop_propagation();
        });
    }

    fn follow_window(self, window: &mut Window, cx: &mut App) {
        let size = window.viewport_size();
        let is_same = *self.window_size.peek() == size;
        if is_same {
            return;
        }
        self.window_size.set(size);
        window.defer(cx, move |_, _| self.end(Step::Cancel));
    }
}

fn place_of(position: gpui::Point<Pixels>) -> Point {
    Point {
        x: position.x.into(),
        y: position.y.into(),
    }
}

fn page_box_of(bounds: Bounds<Pixels>) -> PageBox {
    PageBox {
        left: bounds.origin.x.into(),
        top: bounds.origin.y.into(),
        width: bounds.size.width.into(),
        height: bounds.size.height.into(),
    }
}

fn shift_of(by: Point) -> gpui::Point<Pixels> {
    point(px(by.x as f32), px(by.y as f32))
}

/// The rules name a key by its place on the keyboard.
fn code_of(keystroke: &Keystroke) -> String {
    let key = web_key(keystroke);
    let is_space = key == " ";
    if is_space {
        return "Space".to_string();
    }
    key
}

fn keep_current<T: PartialEq + 'static>(signal: Signal<T>, value: T) {
    let has_changed = *signal.peek() != value;
    if has_changed {
        signal.set(value);
    }
}

fn position_in(items: &[String], id: &str) -> Option<usize> {
    items.iter().position(|item| item == id)
}

fn place_sortables(droppables: &mut [Droppable], places: &HashMap<String, Place>) {
    for droppable in droppables {
        let Some(place) = places.get(&droppable.id) else {
            continue;
        };
        let index = position_in(&place.list.items.peek(), &droppable.id);
        let container = place.list.container.to_string();
        droppable.sortable = index.map(|index| SortablePlace { container, index });
    }
}

fn callback_of(settings: Settings, step: Step) -> Option<Callback<DragEvent>> {
    match step {
        Step::Start => settings.on_drag_start,
        Step::Over => settings.on_drag_over,
        Step::End => settings.on_drag_end,
        Step::Cancel => settings.on_drag_cancel,
    }
}

fn announcement_of(announcements: Option<&Announcements>, step: Step, event: &DragEvent) -> String {
    let Some(announcements) = announcements else {
        return default_announcement(step, event);
    };
    let say = match step {
        Step::Start => &announcements.on_drag_start,
        Step::Over => &announcements.on_drag_over,
        Step::End => &announcements.on_drag_end,
        Step::Cancel => &announcements.on_drag_cancel,
    };
    say.call(event.clone())
}

fn default_announcement(step: Step, event: &DragEvent) -> String {
    match step {
        Step::Start => default_start_announcement(event),
        Step::Over => default_over_announcement(event),
        Step::End => default_end_announcement(event),
        Step::Cancel => default_cancel_announcement(event),
    }
}

/// How fast to scroll along one axis: nothing away from the edges, and only the way the drag goes.
fn edge_speed(at: f64, start: f64, length: f64, travelled: f64) -> f64 {
    let zone = length * EDGE_SHARE;
    let from_start = at - start;
    let from_end = start + length - at;
    let is_near_start = from_start < zone && travelled < 0.0;
    let is_near_end = from_end < zone && travelled > 0.0;
    if is_near_start {
        let depth = (zone - from_start) / zone;
        return -FASTEST_SCROLL * depth.min(1.0);
    }
    if is_near_end {
        let depth = (zone - from_end) / zone;
        return FASTEST_SCROLL * depth.min(1.0);
    }
    0.0
}

fn holds(rect: PageBox, at: Point) -> bool {
    let is_across = at.x >= rect.left && at.x <= rect.left + rect.width;
    let is_down = at.y >= rect.top && at.y <= rect.top + rect.height;
    is_across && is_down
}

/// The speed under the pointer. Up and down follows the smallest list there, such as the lane of a
/// board, and sideways the widest one, the board itself.
fn scroll_speed(dnd: Dnd, at: Point, travelled: Point) -> Point {
    let drawn = dnd.drawn.peek();
    let around = drawn.values().filter(|drawn| holds(drawn.rect, at));
    let clips: Vec<PageBox> = around.map(|drawn| drawn.clip).collect();
    let by_height = clips
        .iter()
        .min_by(|one, other| one.height.total_cmp(&other.height));
    let by_width = clips
        .iter()
        .max_by(|one, other| one.width.total_cmp(&other.width));
    let mut speed = ORIGIN;
    if let Some(clip) = by_height {
        speed.y = edge_speed(at.y, clip.top, clip.height, travelled.y);
    }
    if let Some(clip) = by_width {
        speed.x = edge_speed(at.x, clip.left, clip.width, travelled.x);
    }
    speed
}

fn scroll_by(dnd: Dnd, at: Point, by: Point) {
    let event = PlatformInput::Scroll(ScrollEvent {
        position: shift_of(at),
        delta: ScrollDelta::Pixels(shift_of(Point { x: -by.x, y: -by.y })),
        modifiers: Modifiers::default(),
        touch_phase: TouchPhase::Moved,
        ..ScrollEvent::default()
    });
    let mut app = runtime::app();
    let _ = dnd.window.update(&mut app, |_, window, cx| {
        window.dispatch_event(event, cx);
    });
}

/// A list scrolls while the drag stays near one of its edges.
async fn scroll_near_edges(dnd: Dnd) {
    let mut frames = Frames::start();
    let mut has_scrolled = false;
    while frames.next().await.is_some() {
        let session = dnd.session.peek().clone();
        let Some(session) = session else {
            return;
        };
        let Some(at) = session.pointer() else {
            return;
        };
        if has_scrolled {
            dnd.detect(true);
        }
        let speed = scroll_speed(dnd, at, session.modified_translate());
        let goes_down = speed.y != 0.0;
        let goes_across = speed.x != 0.0;
        has_scrolled = goes_down || goes_across;
        if goes_down {
            scroll_by(
                dnd,
                at,
                Point {
                    x: OTHER_AXIS,
                    y: speed.y,
                },
            );
        }
        if goes_across {
            scroll_by(
                dnd,
                at,
                Point {
                    x: speed.x,
                    y: OTHER_AXIS,
                },
            );
        }
    }
}

fn curve_of(easing: &str) -> CubicBezier {
    let named = match easing {
        "linear" => Some(CubicBezier::new(0.0, 0.0, 1.0, 1.0)),
        "ease-in" => Some(CubicBezier::new(0.42, 0.0, 1.0, 1.0)),
        "ease-out" => Some(CubicBezier::new(0.0, 0.0, 0.58, 1.0)),
        "ease-in-out" => Some(CubicBezier::new(0.42, 0.0, 0.58, 1.0)),
        _ => None,
    };
    let written = named.or_else(|| written_curve(easing));
    written.unwrap_or(CubicBezier::new(0.25, 0.1, 0.25, 1.0))
}

/// `cubic-bezier(0.23, 1, 0.32, 1)`
fn written_curve(easing: &str) -> Option<CubicBezier> {
    let inner = easing.strip_prefix("cubic-bezier(")?;
    let inner = inner.strip_suffix(')')?;
    let numbers = inner.split(',').map(|number| number.trim().parse().ok());
    let numbers: Option<Vec<f64>> = numbers.collect();
    let numbers = numbers?;
    let [x1, y1, x2, y2] = numbers[..] else {
        return None;
    };
    Some(CubicBezier::new(x1, y1, x2, y2))
}

fn course_of(duration_ms: u32, easing: &str) -> Course {
    let seconds = f64::from(duration_ms) / 1000.0;
    Course::new(&Transition::tween(seconds, curve_of(easing)))
}

/// A move from one place to another, as a CSS transition on `transform` makes it.
#[derive(Clone, Copy)]
struct Shift {
    from: Point,
    to: Point,
    run: Option<(Course, f64)>,
}

impl Shift {
    const STILL: Self = Self {
        from: ORIGIN,
        to: ORIGIN,
        run: None,
    };

    fn running(from: Point, course: Course) -> Self {
        Self {
            from,
            to: ORIGIN,
            run: Some((course, now_ms())),
        }
    }

    fn is_moving(&self, now: f64) -> bool {
        self.run
            .is_some_and(|(course, started_at)| !course.is_over(now - started_at))
    }

    fn at(&self, now: f64) -> Point {
        let Some((course, started_at)) = self.run else {
            return self.to;
        };
        let share = course.share(now - started_at);
        Point {
            x: self.from.x + (self.to.x - self.from.x) * share,
            y: self.from.y + (self.to.y - self.from.y) * share,
        }
    }

    /// Without a course, the move is a jump.
    fn aim(&mut self, to: Point, course: Option<Course>) {
        let is_same = self.to == to;
        if is_same {
            return;
        }
        let now = now_ms();
        self.from = self.at(now);
        self.to = to;
        self.run = course.map(|course| (course, now));
    }
}

/// Holds what can be dragged and where it can go. Takes no box of its own around one child.
pub struct DndContext {
    key: Key,
    settings: Settings,
    children: Vec<AnyElement>,
}

component!(DndContext);

impl DndContext {
    #[allow(clippy::new_without_default)]
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            settings: Settings::new(),
            children: Vec::new(),
        }
    }

    /// On the web, the element that holds the instructions. Here `described_by` gives their text.
    pub fn id(self, _id: impl Into<SharedString>) -> Self {
        self
    }

    pub fn sensors(mut self, sensors: Sensors) -> Self {
        self.settings.sensors = sensors;
        self
    }

    pub fn collision(
        mut self,
        collision: impl Fn(CollisionArgs) -> Vec<Collision> + 'static,
    ) -> Self {
        self.settings.collision = Callback::new(collision);
        self
    }

    pub fn modifier(mut self, modifier: impl Into<Option<Modifier>>) -> Self {
        self.settings.modifier = modifier.into();
        self
    }

    pub fn announcements(mut self, announcements: impl Into<Option<Announcements>>) -> Self {
        self.settings.announcements = announcements.into();
        self
    }

    pub fn instructions(mut self, instructions: &'static str) -> Self {
        self.settings.instructions = instructions;
        self
    }

    pub fn on_drag_start(mut self, on_drag_start: impl Fn(DragEvent) + 'static) -> Self {
        self.settings.on_drag_start = Some(Callback::new(on_drag_start));
        self
    }

    pub fn on_drag_move(mut self, on_drag_move: impl Fn(DragEvent) + 'static) -> Self {
        self.settings.on_drag_move = Some(Callback::new(on_drag_move));
        self
    }

    pub fn on_drag_over(mut self, on_drag_over: impl Fn(DragEvent) + 'static) -> Self {
        self.settings.on_drag_over = Some(Callback::new(on_drag_over));
        self
    }

    pub fn on_drag_end(mut self, on_drag_end: impl Fn(DragEvent) + 'static) -> Self {
        self.settings.on_drag_end = Some(Callback::new(on_drag_end));
        self
    }

    pub fn on_drag_cancel(mut self, on_drag_cancel: impl Fn(DragEvent) + 'static) -> Self {
        self.settings.on_drag_cancel = Some(Callback::new(on_drag_cancel));
        self
    }
}

impl ParentElement for DndContext {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for DndContext {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let handle = window.window_handle();
        let size = window.viewport_size();
        let dnd = use_hook(window, cx, || Dnd::new(handle, size));
        dnd.settings.set(self.settings);
        dnd.hear_keys(cx);
        let ears = canvas(
            move |_, window, cx| dnd.follow_window(window, cx),
            move |_, (), window, _| dnd.hear_pointer(window),
        );
        let ears = deferred(ears).with_priority(LISTENER_PRIORITY);
        let mut children = self.children;
        children.push(floating(Some(ears.into_any_element())).into_any_element());
        provide(dnd, parts(children))
    }
}

/// The order of the elements of one list. Takes no box of its own around one child.
pub struct SortableContext {
    key: Key,
    items: Vec<String>,
    strategy: SortingStrategy,
    children: Vec<AnyElement>,
}

component!(SortableContext);

impl SortableContext {
    #[allow(clippy::new_without_default)]
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            items: Vec::new(),
            strategy: SortingStrategy::VerticalList,
            children: Vec::new(),
        }
    }

    pub fn items(mut self, items: Vec<String>) -> Self {
        self.items = items;
        self
    }

    pub fn strategy(mut self, strategy: SortingStrategy) -> Self {
        self.strategy = strategy;
        self
    }
}

impl ParentElement for SortableContext {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// Several children without a box take the direction of the list, and the room of the box around.
fn listed(mut children: Vec<AnyElement>, strategy: SortingStrategy) -> AnyElement {
    let is_alone = children.len() == 1;
    if is_alone {
        return children.remove(0);
    }
    let list = div().flex().flex_1().min_w_0();
    let is_vertical = strategy == SortingStrategy::VerticalList;
    list.when(is_vertical, |list| list.flex_col())
        .children(children)
        .into_any_element()
}

impl RenderOnce for SortableContext {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let container = use_hook(window, cx, next_instance);
        let items = use_hook(window, cx, || CopyValue::new(Vec::new()));
        items.set(self.items);
        let list = SortableList {
            container,
            items,
            strategy: self.strategy,
        };
        provide(list, listed(self.children, self.strategy))
    }
}

/// The copy that follows the pointer, above the page. Without one, the element itself moves.
pub struct DragOverlay {
    key: Key,
    drop_animation: Option<DropAnimation>,
    render: Option<Callback<String, AnyElement>>,
}

component!(DragOverlay);

impl DragOverlay {
    #[allow(clippy::new_without_default)]
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            drop_animation: None,
            render: None,
        }
    }

    pub fn drop_animation(mut self, drop_animation: impl Into<Option<DropAnimation>>) -> Self {
        self.drop_animation = drop_animation.into();
        self
    }

    pub fn render<E: IntoElement>(mut self, render: impl Fn(String) -> E + 'static) -> Self {
        let render = move |id| render(id).into_any_element();
        self.render = Some(Callback::new(render));
        self
    }
}

struct Shown {
    id: String,
    rect: PageBox,
    translate: Point,
    course: Option<Course>,
}

fn dragged_in(dnd: Dnd, is_still: bool) -> Option<Shown> {
    let id = dnd.active.get()?;
    let rect = dnd.initial_rect.get()?;
    let glides = dnd.is_keyboard.get() && !is_still;
    let course = glides.then(|| course_of(KEYBOARD_MOVE_MS, "ease"));
    Some(Shown {
        id,
        rect,
        translate: dnd.translate.get(),
        course,
    })
}

fn dropped_in(dnd: Dnd) -> Option<Shown> {
    let dropping = dnd.dropping.get()?;
    let animation = dropping.animation;
    Some(Shown {
        id: dropping.id,
        rect: dropping.rect,
        translate: dropping.target.unwrap_or(dropping.translate),
        course: Some(course_of(animation.duration_ms, animation.easing)),
    })
}

struct Shifted(CopyValue<Shift>);

impl Mover for Shifted {
    fn placed(&self, _: Bounds<Pixels>, window: &mut Window, _: &mut App) -> gpui::Point<Pixels> {
        let now = now_ms();
        let shift = *self.0.peek();
        if shift.is_moving(now) {
            window.request_animation_frame();
        }
        shift_of(shift.at(now))
    }
}

impl RenderOnce for DragOverlay {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let dnd = use_context::<Dnd>(window, cx);
        keep_current(dnd.overlay, Some(self.drop_animation));
        use_drop(window, cx, move || dnd.overlay.set(None));
        let shift = use_hook(window, cx, || CopyValue::new(Shift::STILL));
        let shown = dragged_in(dnd, use_prefers_reduced_motion(cx)).or_else(|| dropped_in(dnd));
        let (Some(shown), Some(render)) = (shown, self.render) else {
            shift.set(Shift::STILL);
            return floating(None);
        };
        shift.with_mut(|shift| shift.aim(shown.translate, shown.course));
        let copy = div()
            .absolute()
            .left(px(shown.rect.left as f32))
            .top(px(shown.rect.top as f32))
            .w(px(shown.rect.width as f32))
            .h(px(shown.rect.height as f32))
            .block_mouse_except_scroll()
            .child(render.call(shown.id))
            .carried(Shifted(shift));
        floating(Some(above_the_page_at(copy, OVERLAY_PRIORITY, window)))
    }
}

/// One element of the drag, whatever it can do.
#[derive(Clone, Copy)]
struct Part {
    dnd: Dnd,
    instance: u64,
    kind: MarkKind,
    id: CopyValue<String>,
}

#[track_caller]
fn use_part(window: &mut Window, cx: &mut App, id: String, kind: MarkKind) -> Part {
    let dnd = use_context::<Dnd>(window, cx);
    let part = use_hook(window, cx, || Part {
        dnd,
        instance: next_instance(),
        kind,
        id: CopyValue::new(String::new()),
    });
    part.id.set(id);
    use_drop(window, cx, move || part.forget());
    part
}

impl Part {
    fn record(self, bounds: Bounds<Pixels>, window: &Window) {
        let clip = window.content_mask().bounds;
        let drawn = Drawn {
            id: self.id.get(),
            kind: self.kind,
            rect: page_box_of(bounds),
            clip: page_box_of(clip),
        };
        self.dnd.drawn.write().insert(self.instance, drawn);
    }

    fn last_box(self) -> Option<PageBox> {
        let drawn = self.dnd.drawn.peek();
        drawn.get(&self.instance).map(|drawn| drawn.rect)
    }

    fn forget(self) {
        if let Ok(mut drawn) = self.dnd.drawn.try_write() {
            drawn.remove(&self.instance);
        }
        let Ok(mut places) = self.dnd.places.try_write() else {
            return;
        };
        places.retain(|_, place| place.instance != self.instance);
    }

    fn is_dragging(self) -> bool {
        let active = self.dnd.active.read();
        active.as_ref() == Some(&*self.id.peek())
    }

    fn is_over(self) -> bool {
        let over = self.dnd.over.read();
        let over_id = over.as_ref().map(|over| &over.id);
        over_id == Some(&*self.id.peek())
    }

    fn instructions(self) -> SharedString {
        let settings = self.dnd.settings.peek();
        SharedString::from(settings.instructions)
    }

    /// The element is dimmed while its copy comes back to it.
    fn look(self) -> Look {
        let dropping = self.dnd.dropping.read();
        let landing = dropping.as_ref().filter(|dropping| {
            let is_own = dropping.id == *self.id.peek();
            is_own && dropping.target.is_some()
        });
        let opacity = landing.and_then(|landing| landing.animation.active_opacity.parse().ok());
        let Some(opacity) = opacity else {
            return Look::new();
        };
        Look::new().opacity(opacity)
    }

    fn start_by_key(self) -> bool {
        let has_keys = self.dnd.settings.peek().sensors.keyboard.is_some();
        let can_start = has_keys && !self.dnd.is_busy();
        can_start && self.dnd.start(&self.id.get(), None)
    }
}

/// `.carried(draggable.handle())` on what the pointer or the keys take the element by, before
/// `.carried(draggable)` when it is the same element.
pub struct DragHandle(Part);

impl Mover for DragHandle {
    fn placed(&self, _: Bounds<Pixels>, _: &mut Window, _: &mut App) -> gpui::Point<Pixels> {
        gpui::Point::default()
    }

    fn listens(&self) -> bool {
        true
    }

    fn listen(&self, hitbox: Hitbox, window: &mut Window, _: &mut App) {
        let part = self.0;
        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, _| {
            let is_pressed = phase.bubble() && event.button == MouseButton::Left;
            let is_ours = is_pressed && hitbox.is_hovered(window);
            if is_ours {
                let at = place_of(event.position);
                part.dnd.press(part.id.get(), at);
            }
        });
        window.on_key_event(move |event: &KeyDownEvent, phase, _, cx| {
            let starts = phase.capture() && starts_drag(&code_of(&event.keystroke));
            let has_started = starts && part.start_by_key();
            if has_started {
                cx.stop_propagation();
            }
        });
    }
}

/// What can be dragged: `.look(cn([.., draggable.look()]))` and `.carried(draggable)`.
#[derive(Clone, Copy)]
pub struct Draggable {
    part: Part,
}

impl Draggable {
    pub fn handle(&self) -> DragHandle {
        DragHandle(self.part)
    }

    pub fn look(&self) -> Look {
        self.part.look()
    }

    pub fn is_dragging(&self) -> bool {
        self.part.is_dragging()
    }

    pub fn aria_pressed(&self) -> bool {
        self.part.is_dragging()
    }

    /// The instructions, for `.aria_description(..)`.
    pub fn described_by(&self) -> SharedString {
        self.part.instructions()
    }
}

impl Mover for Draggable {
    fn placed(
        &self,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        _: &mut App,
    ) -> gpui::Point<Pixels> {
        self.part.record(bounds, window);
        gpui::Point::default()
    }
}

/// Where something can be dropped: `.child(droppable.probe())` or `.carried(droppable)`.
#[derive(Clone, Copy)]
pub struct DroppableHandle {
    part: Part,
}

impl DroppableHandle {
    pub fn probe(&self) -> impl IntoElement + use<> {
        watch(*self)
    }

    pub fn is_over(&self) -> bool {
        self.part.is_over()
    }
}

impl Mover for DroppableHandle {
    fn placed(
        &self,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        _: &mut App,
    ) -> gpui::Point<Pixels> {
        self.part.record(bounds, window);
        gpui::Point::default()
    }
}

/// What the last draw of an element of a list knew.
#[derive(Clone)]
struct Previous {
    items: Vec<String>,
    index: Option<usize>,
    new_index: usize,
    active: Option<String>,
    /// When the drag that `active` names has ended.
    ended_at: Option<f64>,
}

impl Previous {
    fn follow_active(&mut self, active: Option<String>) {
        let is_same = self.active == active;
        if is_same {
            self.ended_at = None;
            return;
        }
        let is_new_drag = active.is_some() && self.active.is_none();
        let now = now_ms();
        let ended_at = *self.ended_at.get_or_insert(now);
        let is_over = now - ended_at >= WAS_DRAGGING_MS;
        if is_new_drag || is_over {
            self.active = active;
            self.ended_at = None;
        }
    }
}

/// An element of a `SortableContext`: `.carried(sortable)` makes room for what is dragged over it,
/// and moves it when it has no copy above the page.
#[derive(Clone, Copy)]
pub struct Sortable {
    part: Part,
    /// The room it makes, as `transform` does on the web.
    shift: CopyValue<Shift>,
    /// The way from where it was before the order changed.
    slide: CopyValue<Shift>,
    slides_from: CopyValue<Option<(PageBox, Course)>>,
    /// Where it was when it started to follow the pointer: its list can scroll meanwhile.
    held_at: CopyValue<Option<PageBox>>,
}

impl Sortable {
    pub fn handle(&self) -> DragHandle {
        DragHandle(self.part)
    }

    pub fn look(&self) -> Look {
        self.part.look()
    }

    pub fn is_dragging(&self) -> bool {
        self.part.is_dragging()
    }

    pub fn is_over(&self) -> bool {
        self.part.is_over()
    }

    pub fn aria_pressed(&self) -> bool {
        self.part.is_dragging()
    }

    /// The instructions, for `.aria_description(..)`.
    pub fn described_by(&self) -> SharedString {
        self.part.instructions()
    }

    fn follows_pointer(self) -> bool {
        let dnd = self.part.dnd;
        let has_copy = dnd.overlay.peek().is_some();
        let is_by_key = *dnd.is_keyboard.peek();
        self.is_dragging() && !has_copy && !is_by_key
    }

    /// How far the list has scrolled under an element that follows the pointer.
    fn drift(self, now: PageBox) -> Point {
        if !self.follows_pointer() {
            self.held_at.set(None);
            return ORIGIN;
        }
        let held_at = *self.held_at.write().get_or_insert(now);
        let drift = derived_translate(held_at, now).unwrap_or(ORIGIN);
        let modifier = self.part.dnd.settings.peek().modifier;
        modifier.map_or(drift, |modifier| modifier.apply(drift))
    }

    fn start_slide(self, now: PageBox) {
        let Some((before, course)) = self.slides_from.with_mut(Option::take) else {
            return;
        };
        if let Some(from) = derived_translate(before, now) {
            self.slide.set(Shift::running(from, course));
        }
    }
}

impl Mover for Sortable {
    fn placed(
        &self,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        _: &mut App,
    ) -> gpui::Point<Pixels> {
        self.part.record(bounds, window);
        let rect = page_box_of(bounds);
        self.start_slide(rect);
        let drift = self.drift(rect);
        let now = now_ms();
        let shift = *self.shift.peek();
        let slide = *self.slide.peek();
        let is_moving = shift.is_moving(now) || slide.is_moving(now);
        if is_moving {
            window.request_animation_frame();
        }
        let room = shift.at(now);
        let left = slide.at(now);
        shift_of(Point {
            x: (room.x + left.x + drift.x).round(),
            y: (room.y + left.y + drift.y).round(),
        })
    }
}

#[track_caller]
pub fn use_draggable(window: &mut Window, cx: &mut App, id: String) -> Draggable {
    let part = use_part(window, cx, id, MarkKind::Drag);
    Draggable { part }
}

#[track_caller]
pub fn use_droppable(window: &mut Window, cx: &mut App, id: String) -> DroppableHandle {
    let part = use_part(window, cx, id, MarkKind::Drop);
    DroppableHandle { part }
}

#[track_caller]
pub fn use_sortable(
    window: &mut Window,
    cx: &mut App,
    id: String,
    transition: Option<SortTransition>,
) -> Sortable {
    let list = use_context::<SortableList>(window, cx);
    let part = use_part(window, cx, id.clone(), MarkKind::Sort);
    let dnd = part.dnd;
    let place = Place {
        instance: part.instance,
        list,
    };
    dnd.places.write().insert(id.clone(), place);
    let index = position_in(&list.items.peek(), &id);
    let previous = use_hook(window, cx, || {
        CopyValue::new(Previous {
            items: list.items.get(),
            index,
            new_index: index.unwrap_or_default(),
            active: dnd.active.get(),
            ended_at: None,
        })
    });
    let sortable = use_hook(window, cx, || Sortable {
        part,
        shift: CopyValue::new(Shift::STILL),
        slide: CopyValue::new(Shift::STILL),
        slides_from: CopyValue::new(None),
        held_at: CopyValue::new(None),
    });
    previous.with_mut(|previous| previous.follow_active(dnd.active.get()));
    let look = look_of(dnd, list, &id, &previous.peek(), transition);
    let course = transition.map(|chosen| course_of(chosen.duration_ms, chosen.easing));
    let is_smooth = look
        .transition
        .as_ref()
        .is_some_and(|chosen| chosen != DISABLED_TRANSITION);
    let room = look.transform.unwrap_or(ORIGIN);
    sortable
        .shift
        .with_mut(|shift| shift.aim(room, course.filter(|_| is_smooth)));
    let has_moved = previous.peek().index != index;
    let slides = has_moved && look.animates_layout;
    if slides {
        let from = part.last_box().zip(course);
        sortable.slides_from.set(from);
    }
    let is_sorting = dnd.active.peek().is_some();
    let mut previous = previous.write();
    previous.index = index;
    previous.items = list.items.get();
    if is_sorting {
        previous.new_index = look.new_index;
    }
    sortable
}

fn look_of(
    dnd: Dnd,
    list: SortableList,
    id: &str,
    previous: &Previous,
    transition: Option<SortTransition>,
) -> SortableLook {
    let items = list.items.peek();
    let active = dnd.active.get();
    let over = dnd.over.get();
    let rects = dnd.rects.read();
    let listed_rects = items.iter().map(|item| rects.get(item).copied());
    let listed_rects: Vec<Option<PageBox>> = listed_rects.collect();
    sortable_look(&SortableArgs {
        id,
        items: &items,
        previous_items: &previous.items,
        previous_new_index: previous.new_index,
        was_dragging: previous.active.is_some(),
        active: active.as_deref(),
        over: over.as_ref().map(|over| over.id.as_str()),
        rects: &listed_rects,
        active_rect: dnd.initial_rect.get(),
        strategy: list.strategy,
        uses_overlay: dnd.overlay.read().is_some(),
        is_keyboard: dnd.is_keyboard.get(),
        translate: dnd.translate.get(),
        transition,
    })
}
