//! Drag with momentum for Leptos, as motion's `drag` moves an element. A
//! press becomes a drag once the pointer has moved 3 pixels. The element
//! then follows it, past its bounds only by the elastic share of the pull,
//! and once let go it glides on with the pointer's speed while a spring
//! brings it back inside its bounds, as `ndekoui-core` computes it.
//!
//! As motion does, the drag listens to the pointer on the window and reads
//! it once a frame, so the elements the pointer passes over still see it,
//! and it writes the element's `translate` at each frame, which composes
//! with a `rotate` or `scale` the way motion's transform does. The other
//! inline styles of the element go through `style:` properties: a `style`
//! attribute that changes would wipe the `translate`. Styles that follow the
//! drag, such as a tilt, read `offset()`.
//!
//! With `reorders`, the items of a list trade places as they are dragged,
//! as motion's `Reorder`: give each item `snaps_to_origin`, and have
//! `on_reorder` move the item in the list after a slide of the list's
//! children, as `layout` slides `Reorder.Item`s.
//!
//! ```ignore
//! let card = use_drag(DragOptions {
//!     limits: DragLimits::Sides(BoxSides {
//!         left: Some(0.0),
//!         right: Some(0.0),
//!         ..BoxSides::default()
//!     }),
//!     elastic: DragElastic::Uniform(0.18),
//!     on_end: Some(Callback::new(move |info: PanInfo| swipe(info))),
//!     ..DragOptions::new(Some(DragDirection::X))
//! });
//! view! { <div node_ref=card.node()>...</div> }
//! ```

use std::cell::Cell;

use js_sys::Reflect;
use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::tachys::html::node_ref::NodeRefContainer;
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use ndekoui_core::motion::{
    AxisBounds, BoxSides, DRAG_AXES, DragAxis, DragBounds, DragDirection, DragElastic, DragRelease,
    Glide, InertiaOptions, PageBox, PanHistory, PanInfo, PanSample, Point, Release, Transition,
    ValueVelocity, along, constrain, is_drag,
};
use web_sys::{
    AddEventListenerOptions, Element, Event, HtmlCollection, HtmlElement, PointerEvent, Window,
};

use super::timeline::now;

const TRANSLATE: &str = "translate";
const TOUCH_ACTION: &str = "touch-action";
const USER_SELECT: &str = "user-select";
const WEBKIT_USER_SELECT: &str = "-webkit-user-select";
const WEBKIT_TOUCH_CALLOUT: &str = "-webkit-touch-callout";
const NONE: &str = "none";
const DRAGGABLE: &str = "draggable";
const FALSE: &str = "false";
const POINTER_DOWN: &str = "pointerdown";
const POINTER_MOVE: &str = "pointermove";
const POINTER_UP: &str = "pointerup";
const POINTER_CANCEL: &str = "pointercancel";
const SCROLL: &str = "scroll";
const MOUSE: &str = "mouse";
const PAGE_X: &str = "pageX";
const PAGE_Y: &str = "pageY";
const AUTO: &str = "auto";
const OVERFLOW_X: &str = "overflow-x";
const OVERFLOW_Y: &str = "overflow-y";
const SCROLL_LEFT: &str = "scrollLeft";
const SCROLL_TOP: &str = "scrollTop";
/// The overflows that make a box scroll its content.
const SCROLLING_OVERFLOWS: [&str; 2] = [AUTO, SCROLL];
/// The elements a press goes to for typing, not for dragging, as motion
/// lists them.
const TEXT_INPUTS: [&str; 3] = ["INPUT", "SELECT", "TEXTAREA"];
const ORIGIN: Point = Point { x: 0.0, y: 0.0 };

thread_local! {
    /// The axes a drag holds on the page, x then y, as motion's drag lock:
    /// a drag along an axis another drag holds does not start.
    static HELD_AXES: Cell<[bool; 2]> = const { Cell::new([false, false]) };
}

/// How an element drags, as motion's drag props say.
#[derive(Clone, Copy)]
pub struct DragOptions {
    /// The axes the element follows the pointer along, as `drag`: `None`
    /// while it does not drag.
    pub direction: Signal<Option<DragDirection>>,
    /// How far it may go, as `dragConstraints`.
    pub limits: DragLimits,
    /// How much of a pull past its bounds it follows, as `dragElastic`.
    pub elastic: DragElastic,
    /// Whether it keeps the pointer's speed once let go, as `dragMomentum`.
    pub has_momentum: bool,
    /// Whether it goes back to where it rests once let go, as
    /// `dragSnapToOrigin`.
    pub snaps_to_origin: bool,
    /// Whether a press on the element starts a drag, as `dragListener`.
    /// Without it, only `Drag::start` does, from a handle's press.
    pub listens: bool,
    /// Runs when the press becomes a drag, as `onDragStart`.
    pub on_start: Option<Callback<PanInfo>>,
    /// Runs each frame the drag moves the element, as `onDrag`.
    pub on_drag: Option<Callback<PanInfo>>,
    /// Runs the frame after the element is let go, as `onDragEnd`.
    pub on_end: Option<Callback<PanInfo>>,
    /// Whether the element trades places with the sibling it is dragged
    /// past the middle of, as motion's `Reorder.Item`, along `direction`
    /// when it is `X` or `Y`. Its siblings are the items of the list, in
    /// the list's order, and it stays under the pointer as its place
    /// changes.
    pub reorders: bool,
    /// Moves the dragged item from the first index of the list to the
    /// second, as `Reorder.Group`'s `onReorder`.
    pub on_reorder: Option<Callback<(usize, usize)>>,
}

impl DragOptions {
    /// Motion's defaults along `direction`: no bounds, elastic by 0.35,
    /// with momentum, started by a press on the element.
    pub fn new(direction: impl Into<Signal<Option<DragDirection>>>) -> Self {
        Self {
            direction: direction.into(),
            limits: DragLimits::Open,
            elastic: DragElastic::default(),
            has_momentum: true,
            snaps_to_origin: false,
            listens: true,
            on_start: None,
            on_drag: None,
            on_end: None,
            reorders: false,
            on_reorder: None,
        }
    }
}

/// How far a dragged element may go, as motion's `dragConstraints`.
#[derive(Clone, Copy)]
pub enum DragLimits {
    /// Anywhere.
    Open,
    /// How far from where it rests, up, left, down and right, as
    /// `dragConstraints={{ top, left, bottom, right }}`.
    Sides(BoxSides),
    /// Inside another element, as `dragConstraints={ref}`, measured when
    /// each drag starts.
    Inside(DragArea),
}

/// The element a drag stays inside: hand `node()` to its `node_ref`.
#[derive(Clone, Copy)]
pub struct DragArea {
    element: RwSignal<Option<Element>, LocalStorage>,
}

impl DragArea {
    pub fn new() -> Self {
        let element = RwSignal::new_local(None);
        Self { element }
    }

    /// What the area's `node_ref` takes.
    pub fn node(&self) -> DragAreaNode {
        DragAreaNode {
            element: self.element,
        }
    }
}

impl Default for DragArea {
    fn default() -> Self {
        Self::new()
    }
}

/// What the `node_ref` of a drag's area takes.
#[derive(Clone, Copy)]
pub struct DragAreaNode {
    element: RwSignal<Option<Element>, LocalStorage>,
}

impl<E: ElementType> NodeRefContainer<E> for DragAreaNode {
    fn load(self, element: &Element) {
        let loaded = element.clone();
        self.element.set(Some(loaded));
    }
}

/// A draggable element: hand `node()` to its `node_ref`.
#[derive(Clone, Copy)]
pub struct Drag {
    element: RwSignal<Option<HtmlElement>, LocalStorage>,
    options: StoredValue<DragOptions>,
    offset: RwSignal<Point>,
    is_dragging: RwSignal<bool>,
    state: StoredValue<DragState, LocalStorage>,
}

/// What a drag keeps between the events and frames of its gestures.
struct DragState {
    session: Option<PanSession>,
    lock: Option<DragLock>,
    /// Where the element was when its drag started.
    origin: Point,
    /// The bounds of the last drag, which motion keeps for a press that
    /// does not become one.
    bounds: Option<DragBounds>,
    /// The speed of the element along x and y, as its motion values
    /// measure it.
    speeds: [ValueVelocity; 2],
    /// Whether the frames of the pointer's path run.
    is_reading_frames: bool,
    /// Counts the runs of frames of the pointer's path and of the element's
    /// moves, so a run that a newer one replaced stops.
    path_run: u64,
    move_run: u64,
    /// The release or glide the element plays.
    playing: Option<Playing>,
    /// Whether the list moves the element to another place, which the
    /// page does not show yet, as `Reorder.Group` waits for its render.
    is_reordering: bool,
}

/// A pressed pointer, as motion's `PanSession` follows it.
struct PanSession {
    history: PanHistory,
    /// Where the pointer last moved, on the page.
    last_move: Option<Point>,
    has_pending_move: bool,
    is_started: bool,
    scroll: ScrollTrack,
    /// Removes its listeners from the window when dropped.
    _listeners: WindowListeners,
}

impl Drag {
    /// What the element's `node_ref` takes.
    pub fn node(&self) -> DragNode {
        DragNode {
            element: self.element,
        }
    }

    /// Where the element is drawn from where it rests, in pixels, followed
    /// each frame.
    pub fn offset(&self) -> Point {
        self.offset.get()
    }

    /// Whether the element is dragged, followed as it changes.
    pub fn is_dragging(&self) -> bool {
        self.is_dragging.get()
    }

    /// Starts a drag from a press elsewhere, such as a handle's, as
    /// motion's `dragControls.start`.
    pub fn start(&self, event: &PointerEvent) {
        self.start_session(event);
    }

    /// Moves the element to `target` with `transition`, from where it is
    /// and with the speed it has, as motion animates its `x` and `y`: a
    /// card let go past its threshold leaves with its momentum.
    pub fn animate_to(&self, target: Point, transition: Transition) {
        let time = clock();
        let Some(offset) = self.offset.try_get_untracked() else {
            return;
        };
        let speeds = self.state.try_with_value(|state| state.speeds);
        let Some([speed_x, speed_y]) = speeds else {
            return;
        };
        let velocity_x = speed_x.velocity(time);
        let velocity_y = speed_y.velocity(time);
        let glide_x = Glide::new(&transition, offset.x, target.x, velocity_x);
        let glide_y = Glide::new(&transition, offset.y, target.y, velocity_y);
        let glides = [Some(glide_x), Some(glide_y)];
        let boxed = Box::new(glides);
        let playing = Playing::Glides(boxed);
        self.play(playing, time);
    }

    /// Stops the release or glide the element plays, where it is.
    pub fn stop(&self) {
        let _ = self.state.try_update_value(|state| {
            state.move_run += 1;
            state.playing = None;
        });
    }

    fn options(self) -> Option<DragOptions> {
        self.options.try_get_value()
    }

    /// Follows a pressed pointer, as motion's `PanSession` starts.
    fn start_session(self, event: &PointerEvent) {
        let is_primary = is_primary_pointer(event);
        if !is_primary {
            return;
        }
        let Some(element) = self.element.try_get_untracked().flatten() else {
            return;
        };
        let Some(window) = web_sys::window() else {
            return;
        };
        self.end_session();
        self.stop();
        let point = page_point(event);
        let time = clock();
        let press = PanSample { point, time };
        let history = PanHistory::new(press);
        let scroll = ScrollTrack::start(&element, &window);
        let listeners = WindowListeners::attach(&window, self);
        let session = PanSession {
            history,
            last_move: None,
            has_pending_move: false,
            is_started: false,
            scroll,
            _listeners: listeners,
        };
        let _ = self.state.try_update_value(|state| {
            state.session = Some(session);
        });
    }

    fn on_press(self, event: &PointerEvent) {
        let Some(options) = self.options() else {
            return;
        };
        let direction = options.direction.try_get_untracked().flatten();
        let is_on = direction.is_some() && options.listens;
        if !is_on {
            return;
        }
        let Some(element) = self.element.try_get_untracked().flatten() else {
            return;
        };
        let is_typing = presses_text_input(event, &element);
        if is_typing {
            return;
        }
        self.start_session(event);
    }

    fn on_pointer_move(self, event: &PointerEvent) {
        self.on_window_scroll();
        let point = page_point(event);
        let has_session = self.state.try_update_value(|state| {
            let Some(session) = state.session.as_mut() else {
                return false;
            };
            session.last_move = Some(point);
            session.has_pending_move = true;
            true
        });
        if has_session == Some(true) {
            self.read_frames();
        }
    }

    /// Reads the pointer at every frame from now on, as motion keeps its
    /// update alive until the press ends.
    fn read_frames(self) {
        let started = self.state.try_update_value(|state| {
            if state.is_reading_frames {
                return None;
            }
            state.is_reading_frames = true;
            state.path_run += 1;
            Some(state.path_run)
        });
        let Some(Some(run)) = started else {
            return;
        };
        request_animation_frame(move || self.path_frame(run));
    }

    fn path_frame(self, run: u64) {
        let is_current = self.state.try_with_value(|state| state.path_run == run);
        if is_current != Some(true) {
            return;
        }
        let time = clock();
        self.update_point(time);
        request_animation_frame(move || self.path_frame(run));
    }

    /// Reads where the pointer moved, as motion's `updatePoint`: the press
    /// becomes a drag past 3 pixels, then the element follows.
    fn update_point(self, time: f64) {
        let read = self.state.try_update_value(|state| {
            let session = state.session.as_mut()?;
            let point = session.last_move?;
            session.has_pending_move = false;
            let info = session.history.info(point);
            let was_started = session.is_started;
            let is_past_threshold = is_drag(info.offset);
            let is_still_a_press = !was_started && !is_past_threshold;
            if is_still_a_press {
                return None;
            }
            let sample = PanSample { point, time };
            session.history.push(sample);
            session.is_started = true;
            Some((info, was_started))
        });
        let Some(Some((info, was_started))) = read else {
            return;
        };
        if !was_started {
            self.begin_drag(info);
        }
        self.follow(info, time);
    }

    /// Starts the drag, as motion's `onStart`.
    fn begin_drag(self, info: PanInfo) {
        let Some(options) = self.options() else {
            return;
        };
        let Some(direction) = options.direction.try_get_untracked().flatten() else {
            return;
        };
        let Some(lock) = DragLock::take(direction) else {
            return;
        };
        let Some(origin) = self.offset.try_get_untracked() else {
            return;
        };
        let bounds = self.resolve_bounds(&options.limits, origin);
        let _ = self.state.try_update_value(|state| {
            state.lock = Some(lock);
            state.bounds = bounds;
            state.origin = origin;
        });
        let _ = self.is_dragging.try_set(true);
        if let Some(on_start) = options.on_start {
            on_start.run(info);
        }
    }

    /// Moves the element with the pointer, as motion's `onMove`.
    fn follow(self, info: PanInfo, time: f64) {
        let held = self.state.try_with_value(|state| {
            let has_lock = state.lock.is_some();
            has_lock.then_some((state.origin, state.bounds))
        });
        let Some(Some((origin, bounds))) = held else {
            return;
        };
        let Some(options) = self.options() else {
            return;
        };
        let Some(direction) = options.direction.try_get_untracked().flatten() else {
            return;
        };
        let Some(mut next) = self.offset.try_get_untracked() else {
            return;
        };
        for axis in DRAG_AXES {
            let moves = direction.moves(axis);
            if !moves {
                continue;
            }
            let start = along(origin, axis);
            let pulled = along(info.offset, axis);
            let wanted = start + pulled;
            let value = bounded(wanted, bounds, options.elastic, axis);
            set_along(&mut next, axis, value);
        }
        self.place(next, time);
        let reorder_axis = reorder_axis_of(direction);
        let reorders = options.reorders.then_some(reorder_axis).flatten();
        if let Some(axis) = reorders {
            let velocity = along(info.velocity, axis);
            self.reorder(axis, velocity);
        }
        if let Some(on_drag) = options.on_drag {
            on_drag.run(info);
        }
    }

    /// Trades the element's place with the sibling it is dragged past the
    /// middle of, as motion's `Reorder.Group` does once per render.
    fn reorder(self, axis: DragAxis, velocity: f64) {
        let is_still = velocity == 0.0;
        if is_still {
            return;
        }
        let is_reordering = self.state.try_with_value(|state| state.is_reordering);
        if is_reordering != Some(false) {
            return;
        }
        let Some(on_reorder) = self.options().and_then(|options| options.on_reorder) else {
            return;
        };
        let Some(element) = self.element.try_get_untracked().flatten() else {
            return;
        };
        let Some(list) = element.parent_element() else {
            return;
        };
        let items = list.children();
        let Some(index) = index_among(&items, &element) else {
            return;
        };
        let Some(offset) = self.offset.try_get_untracked() else {
            return;
        };
        let moved_by = along(offset, axis);
        let target = reorder_target(&items, index, axis, moved_by, velocity);
        let Some(target) = target else {
            return;
        };
        let _ = self
            .state
            .try_update_value(|state| state.is_reordering = true);
        let before = layout_point_of(&element);
        // Asked before the list's slide, so it runs first in the frame
        // that shows the new order.
        request_animation_frame(move || self.keep_place(&element, before));
        on_reorder.run((index, target));
    }

    /// Keeps the element where it is drawn while its place in the list
    /// moves, as motion moves a dragged element's origin with its layout.
    fn keep_place(self, element: &HtmlElement, before: Point) {
        let after = layout_point_of(element);
        let moved = between(before, after);
        let was_dragging = self.state.try_update_value(|state| {
            state.is_reordering = false;
            let is_dragging = state.lock.is_some();
            if is_dragging {
                state.origin = between(moved, state.origin);
            }
            is_dragging
        });
        if was_dragging != Some(true) {
            return;
        }
        let Some(offset) = self.offset.try_get_untracked() else {
            return;
        };
        let kept = between(moved, offset);
        self.place(kept, clock());
    }

    /// Ends the press, as motion's `handlePointerUp`.
    fn on_pointer_up(self, event: &PointerEvent, is_cancel: bool) {
        let has_pending_move = self.state.try_with_value(|state| {
            let session = state.session.as_ref();
            session.is_some_and(|session| session.has_pending_move)
        });
        if has_pending_move == Some(true) {
            let time = clock();
            self.update_point(time);
        }
        let Some(session) = self.take_session() else {
            return;
        };
        let Some(options) = self.options() else {
            return;
        };
        let needs_resume = options.snaps_to_origin || !session.is_started;
        if needs_resume {
            self.resume();
        }
        let Some(last_move) = session.last_move else {
            return;
        };
        let mut point = page_point(event);
        if is_cancel {
            point = last_move;
        }
        let info = session.history.info(point);
        drop(session);
        self.finish_drag(info);
    }

    /// Lets go of the element, as motion's `stop`: its release starts, and
    /// `on_end` runs the next frame.
    fn finish_drag(self, info: PanInfo) {
        let was_dragging = self.is_dragging.try_get_untracked();
        self.cancel();
        if was_dragging != Some(true) {
            return;
        }
        self.release(info.velocity);
        let Some(options) = self.options() else {
            return;
        };
        if let Some(on_end) = options.on_end {
            request_animation_frame(move || on_end.run(info));
        }
    }

    /// Ends the drag without a release, as motion's `cancel`.
    fn cancel(self) {
        let was_dragging = self.is_dragging.try_get_untracked();
        if was_dragging == Some(true) {
            let _ = self.is_dragging.try_set(false);
        }
        self.end_session();
        let _ = self.state.try_update_value(|state| {
            state.lock = None;
        });
    }

    /// Starts the release again after a press that did not become a drag,
    /// as motion's `resumeAnimation`.
    fn resume(self) {
        let Some(options) = self.options() else {
            return;
        };
        let has_bounds = self.state.try_with_value(|state| state.bounds.is_some());
        let needs_release = options.snaps_to_origin || has_bounds == Some(true);
        if needs_release {
            self.release(ORIGIN);
        }
    }

    /// Plays the release of each axis the element drags along, as motion's
    /// `startAnimation`, dated from now.
    fn release(self, velocity: Point) {
        let Some(options) = self.options() else {
            return;
        };
        let Some(direction) = options.direction.try_get_untracked().flatten() else {
            return;
        };
        let Some(offset) = self.offset.try_get_untracked() else {
            return;
        };
        let bounds = self.state.try_with_value(|state| state.bounds).flatten();
        let flags = DragRelease {
            has_momentum: options.has_momentum,
            snaps_to_origin: options.snaps_to_origin,
            is_elastic: options.elastic.is_on(),
        };
        let mut releases = [None, None];
        for (index, axis) in DRAG_AXES.into_iter().enumerate() {
            let moves = direction.moves(axis);
            if !moves {
                continue;
            }
            let axis_bounds = bounds_along(bounds, axis);
            let axis_velocity = along(velocity, axis);
            let inertia = InertiaOptions::released(axis_velocity, axis_bounds, flags);
            let origin = along(offset, axis);
            let release = Release::new(origin, &inertia);
            releases[index] = Some(release);
        }
        let time = clock();
        let boxed = Box::new(releases);
        let playing = Playing::Releases(boxed);
        self.play(playing, time);
    }

    /// Plays `playing` once a frame from `start`, replacing what played.
    fn play(self, playing: Playing, start: f64) {
        let run = self.state.try_update_value(|state| {
            state.move_run += 1;
            state.playing = Some(playing);
            state.move_run
        });
        let Some(run) = run else {
            return;
        };
        request_animation_frame(move || self.move_frame(run, start));
    }

    fn move_frame(self, run: u64, start: f64) {
        let time = clock();
        let elapsed = time - start;
        let Some(current) = self.offset.try_get_untracked() else {
            return;
        };
        let frame = self.state.try_update_value(|state| {
            let is_current = state.move_run == run;
            if !is_current {
                return None;
            }
            let playing = state.playing.as_mut()?;
            let frame = playing.sample(elapsed, current);
            if frame.is_done {
                state.playing = None;
            }
            Some(frame)
        });
        let Some(Some(frame)) = frame else {
            return;
        };
        self.place(frame.offset, time);
        if !frame.is_done {
            request_animation_frame(move || self.move_frame(run, start));
        }
    }

    /// Draws the element at `offset`, as of `time`.
    fn place(self, offset: Point, time: f64) {
        let _ = self.state.try_update_value(|state| {
            let [speed_x, speed_y] = &mut state.speeds;
            speed_x.set(offset.x, time);
            speed_y.set(offset.y, time);
        });
        let _ = self.offset.try_set(offset);
        let Some(element) = self.element.try_get_untracked().flatten() else {
            return;
        };
        write_translate(&element, offset);
    }

    /// The bounds of a drag that starts with the element at `offset`.
    fn resolve_bounds(self, limits: &DragLimits, offset: Point) -> Option<DragBounds> {
        match limits {
            DragLimits::Open => None,
            DragLimits::Sides(sides) => {
                let bounds = DragBounds::from_sides(*sides);
                Some(bounds)
            }
            DragLimits::Inside(area) => {
                let element = self.element.try_get_untracked().flatten()?;
                let container = area.element.try_get_untracked().flatten()?;
                let drawn = box_of(&element);
                let resting = PageBox {
                    left: drawn.left - offset.x,
                    top: drawn.top - offset.y,
                    ..drawn
                };
                let container_box = box_of(&container);
                let bounds = DragBounds::inside(&resting, &container_box);
                Some(bounds)
            }
        }
    }

    fn take_session(self) -> Option<PanSession> {
        let session = self.state.try_update_value(|state| {
            state.is_reading_frames = false;
            state.path_run += 1;
            state.session.take()
        });
        session.flatten()
    }

    /// Stops following the pointer, as motion's `end`.
    fn end_session(self) {
        let session = self.take_session();
        drop(session);
    }

    /// Follows the window's scroll under a still pointer, as motion's
    /// `handleScroll(window)`: the pointer's page point moves with it.
    fn on_window_scroll(self) {
        let Some(window) = web_sys::window() else {
            return;
        };
        let scrolled = window_scroll_of(&window);
        let has_moved = self.state.try_update_value(|state| {
            let session = state.session.as_mut()?;
            let shift = between(session.scroll.window, scrolled);
            let is_still = shift == ORIGIN;
            if is_still {
                return None;
            }
            if let Some(last_move) = session.last_move.as_mut() {
                last_move.x += shift.x;
                last_move.y += shift.y;
            }
            session.scroll.window = scrolled;
            Some(())
        });
        if let Some(Some(())) = has_moved {
            self.read_frames();
        }
    }

    /// Follows the scroll of a box around the element, as motion's
    /// `handleScroll`: where the drag started moves against it.
    fn on_box_scroll(self, event: &Event) {
        let target = event.target();
        let Some(target) = target.and_then(|target| target.dyn_into::<Element>().ok()) else {
            return;
        };
        let scrolled = scroll_of(&target);
        let has_moved = self.state.try_update_value(|state| {
            let session = state.session.as_mut()?;
            let watched = session.scroll.boxes.iter_mut();
            let mut found = watched.filter(|(element, _)| *element == target);
            let (_, at) = found.next()?;
            let shift = between(*at, scrolled);
            let is_still = shift == ORIGIN;
            if is_still {
                return None;
            }
            *at = scrolled;
            let against = Point {
                x: -shift.x,
                y: -shift.y,
            };
            session.history.move_press(against);
            Some(())
        });
        if let Some(Some(())) = has_moved {
            self.read_frames();
        }
    }

    fn teardown(self) {
        self.end_session();
        self.stop();
        let _ = self.state.try_update_value(|state| {
            state.lock = None;
        });
    }
}

/// What a draggable element's `node_ref` takes.
#[derive(Clone, Copy)]
pub struct DragNode {
    element: RwSignal<Option<HtmlElement>, LocalStorage>,
}

impl<E: ElementType> NodeRefContainer<E> for DragNode {
    fn load(self, element: &Element) {
        let html = element.dyn_ref::<HtmlElement>();
        let loaded = html.cloned();
        self.element.set(loaded);
    }
}

/// Makes the element that takes `node()` draggable, as motion's `drag` and
/// the props next to it say.
pub fn use_drag(options: DragOptions) -> Drag {
    let element = RwSignal::new_local(None);
    let state = DragState {
        session: None,
        lock: None,
        origin: ORIGIN,
        bounds: None,
        speeds: [ValueVelocity::new(0.0, 0.0), ValueVelocity::new(0.0, 0.0)],
        is_reading_frames: false,
        path_run: 0,
        move_run: 0,
        playing: None,
        is_reordering: false,
    };
    let drag = Drag {
        element,
        options: StoredValue::new(options),
        offset: RwSignal::new(ORIGIN),
        is_dragging: RwSignal::new(false),
        state: StoredValue::new_local(state),
    };
    let direction = options.direction;
    let listens = options.listens;
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let current = direction.get();
        let Some(element) = element.get() else {
            return;
        };
        write_drag_styles(&element, current, listens);
    });
    Effect::new(move |_| {
        let Some(element) = element.get() else {
            return;
        };
        let listener = PressListener::attach(&element, drag);
        // Owned by this run of the effect, so the listener is dropped, which
        // removes it, when the effect runs again or goes away.
        StoredValue::new_local(listener);
    });
    on_cleanup(move || drag.teardown());
    drag
}

/// What plays on the element: the release of each axis, or a glide. Both
/// carry springs, so they live on the heap.
enum Playing {
    Releases(Box<[Option<Release>; 2]>),
    Glides(Box<[Option<Glide>; 2]>),
}

/// One frame of what plays.
struct PlayedFrame {
    offset: Point,
    is_done: bool,
}

impl Playing {
    /// The element's place `elapsed` milliseconds in. An axis with nothing
    /// to play stays at `current`.
    fn sample(&mut self, elapsed: f64, current: Point) -> PlayedFrame {
        let mut offset = current;
        let mut is_done = true;
        for (index, axis) in DRAG_AXES.into_iter().enumerate() {
            let sample = match self {
                Self::Releases(releases) => {
                    let release = releases[index].as_mut();
                    release.map(|release| release.sample(elapsed))
                }
                Self::Glides(glides) => {
                    let glide = glides[index].as_ref();
                    glide.map(|glide| glide.sample(elapsed))
                }
            };
            let Some(sample) = sample else {
                continue;
            };
            set_along(&mut offset, axis, sample.value);
            is_done = is_done && sample.is_done;
        }
        PlayedFrame { offset, is_done }
    }
}

/// The axes one drag holds on the page, given back when dropped.
struct DragLock {
    axes: [bool; 2],
}

impl DragLock {
    /// Takes the axes `direction` moves along, as motion's `setDragLock`:
    /// none when another drag holds one of them.
    fn take(direction: DragDirection) -> Option<Self> {
        let moves_x = direction.moves(DragAxis::X);
        let moves_y = direction.moves(DragAxis::Y);
        let axes = [moves_x, moves_y];
        HELD_AXES.with(|held| {
            let [held_x, held_y] = held.get();
            let is_x_taken = moves_x && held_x;
            let is_y_taken = moves_y && held_y;
            let is_taken = is_x_taken || is_y_taken;
            if is_taken {
                return None;
            }
            let now_x = held_x || moves_x;
            let now_y = held_y || moves_y;
            held.set([now_x, now_y]);
            Some(Self { axes })
        })
    }
}

impl Drop for DragLock {
    fn drop(&mut self) {
        let [moves_x, moves_y] = self.axes;
        HELD_AXES.with(|held| {
            let [held_x, held_y] = held.get();
            let now_x = held_x && !moves_x;
            let now_y = held_y && !moves_y;
            held.set([now_x, now_y]);
        });
    }
}

/// Where the window and the boxes around a dragged element were scrolled,
/// as motion's `startScrollTracking` records them.
struct ScrollTrack {
    window: Point,
    boxes: Vec<(Element, Point)>,
}

impl ScrollTrack {
    fn start(element: &HtmlElement, window: &Window) -> Self {
        let mut boxes = Vec::new();
        let mut current = element.parent_element();
        while let Some(parent) = current {
            let scrolls = is_scrolling_box(window, &parent);
            if scrolls {
                let at = scroll_of(&parent);
                boxes.push((parent.clone(), at));
            }
            current = parent.parent_element();
        }
        let window = window_scroll_of(window);
        Self { window, boxes }
    }
}

/// The listeners of a press on the window, removed when dropped.
struct WindowListeners {
    window: Window,
    entries: Vec<WindowListener>,
}

struct WindowListener {
    event: &'static str,
    is_capture: bool,
    callback: Closure<dyn FnMut(Event)>,
}

impl WindowListeners {
    /// Listens in the capture phase, as motion does, so a child that stops
    /// an event does not stop the drag.
    fn attach(window: &Window, drag: Drag) -> Self {
        let on_move = pointer_callback(move |event| drag.on_pointer_move(event));
        let on_up = pointer_callback(move |event| drag.on_pointer_up(event, false));
        let on_cancel = pointer_callback(move |event| drag.on_pointer_up(event, true));
        let on_box_scroll = Closure::<dyn FnMut(Event)>::new(move |event: Event| {
            drag.on_box_scroll(&event);
        });
        let on_window_scroll = Closure::<dyn FnMut(Event)>::new(move |_: Event| {
            drag.on_window_scroll();
        });
        let entries = vec![
            capturing(POINTER_MOVE, on_move),
            capturing(POINTER_UP, on_up),
            capturing(POINTER_CANCEL, on_cancel),
            capturing(SCROLL, on_box_scroll),
            WindowListener {
                event: SCROLL,
                is_capture: false,
                callback: on_window_scroll,
            },
        ];
        for entry in &entries {
            let options = AddEventListenerOptions::new();
            options.set_capture(entry.is_capture);
            options.set_passive(true);
            let callback = entry.callback.as_ref().unchecked_ref();
            let _ = window.add_event_listener_with_callback_and_add_event_listener_options(
                entry.event,
                callback,
                &options,
            );
        }
        let window = window.clone();
        Self { window, entries }
    }
}

impl Drop for WindowListeners {
    fn drop(&mut self) {
        for entry in &self.entries {
            let callback = entry.callback.as_ref().unchecked_ref();
            let _ = self.window.remove_event_listener_with_callback_and_bool(
                entry.event,
                callback,
                entry.is_capture,
            );
        }
    }
}

fn capturing(event: &'static str, callback: Closure<dyn FnMut(Event)>) -> WindowListener {
    WindowListener {
        event,
        is_capture: true,
        callback,
    }
}

/// A listener of the primary pointer's events, as motion's
/// `addPointerEvent` filters them.
fn pointer_callback(handle: impl Fn(&PointerEvent) + 'static) -> Closure<dyn FnMut(Event)> {
    Closure::<dyn FnMut(Event)>::new(move |event: Event| {
        let Some(pointer) = event.dyn_ref::<PointerEvent>() else {
            return;
        };
        let is_primary = is_primary_pointer(pointer);
        if is_primary {
            handle(pointer);
        }
    })
}

/// The element's own press listener, removed when dropped.
struct PressListener {
    element: HtmlElement,
    callback: Closure<dyn FnMut(Event)>,
}

impl PressListener {
    fn attach(element: &HtmlElement, drag: Drag) -> Self {
        let callback = pointer_callback(move |event| drag.on_press(event));
        let listener = callback.as_ref().unchecked_ref();
        let _ = element.add_event_listener_with_callback(POINTER_DOWN, listener);
        let element = element.clone();
        Self { element, callback }
    }
}

impl Drop for PressListener {
    fn drop(&mut self) {
        let listener = self.callback.as_ref().unchecked_ref();
        let _ = self
            .element
            .remove_event_listener_with_callback(POINTER_DOWN, listener);
    }
}

/// The time on the page's clock, in milliseconds.
fn clock() -> f64 {
    now().unwrap_or_default()
}

/// Whether the event comes from the pointer a drag follows, as motion's
/// `isPrimaryPointer`: a mouse's main button, or the first touch.
fn is_primary_pointer(event: &PointerEvent) -> bool {
    let kind = event.pointer_type();
    let is_mouse = kind == MOUSE;
    if is_mouse {
        let button = event.button();
        return button <= 0;
    }
    event.is_primary()
}

/// The pointer's page point, with its fractions: the typed `page_x` drops
/// them.
fn page_point(event: &PointerEvent) -> Point {
    let x = number_of(event, PAGE_X);
    let y = number_of(event, PAGE_Y);
    Point { x, y }
}

fn number_of(object: &JsValue, name: &str) -> f64 {
    let key = JsValue::from_str(name);
    let found = Reflect::get(object, &key);
    let value = found.ok().and_then(|value| value.as_f64());
    value.unwrap_or_default()
}

/// Whether the press lands on a field inside the element, which motion
/// leaves to typing.
fn presses_text_input(event: &PointerEvent, element: &HtmlElement) -> bool {
    let target = event.target();
    let Some(target) = target.and_then(|target| target.dyn_into::<HtmlElement>().ok()) else {
        return false;
    };
    let is_element = &target == element;
    if is_element {
        return false;
    }
    let tag = target.tag_name();
    let is_field = TEXT_INPUTS.contains(&tag.as_str());
    is_field || target.is_content_editable()
}

/// Writes or removes what motion renders on an element that a press drags:
/// the touch action that keeps the page scrolling across the drag, no text
/// selection and no native drag.
fn write_drag_styles(element: &HtmlElement, direction: Option<DragDirection>, listens: bool) {
    let style = element.style();
    let drags_on_press = direction.filter(|_| listens);
    let Some(direction) = drags_on_press else {
        let _ = style.remove_property(TOUCH_ACTION);
        let _ = style.remove_property(USER_SELECT);
        let _ = style.remove_property(WEBKIT_USER_SELECT);
        let _ = style.remove_property(WEBKIT_TOUCH_CALLOUT);
        let _ = element.remove_attribute(DRAGGABLE);
        return;
    };
    let touch_action = direction.touch_action();
    let _ = style.set_property(TOUCH_ACTION, touch_action);
    let _ = style.set_property(USER_SELECT, NONE);
    let _ = style.set_property(WEBKIT_USER_SELECT, NONE);
    let _ = style.set_property(WEBKIT_TOUCH_CALLOUT, NONE);
    let _ = element.set_attribute(DRAGGABLE, FALSE);
}

fn write_translate(element: &HtmlElement, offset: Point) {
    let style = element.style();
    let Point { x, y } = offset;
    let translate = format!("{x}px {y}px");
    let _ = style.set_property(TRANSLATE, &translate);
}

/// Where `wanted` lands along `axis` within `bounds`, with the elastic
/// pull past them.
fn bounded(wanted: f64, bounds: Option<DragBounds>, elastic: DragElastic, axis: DragAxis) -> f64 {
    let Some(bounds) = bounds else {
        return wanted;
    };
    let axis_bounds = bounds.along(axis);
    let axis_elastic = elastic.along(axis);
    constrain(wanted, axis_bounds, axis_elastic)
}

/// The bounds along `axis`, open without bounds, as motion's
/// `constraints[axis] || {}`.
fn bounds_along(bounds: Option<DragBounds>, axis: DragAxis) -> AxisBounds {
    let Some(bounds) = bounds else {
        return AxisBounds::OPEN;
    };
    bounds.along(axis)
}

fn set_along(point: &mut Point, axis: DragAxis, value: f64) {
    match axis {
        DragAxis::X => point.x = value,
        DragAxis::Y => point.y = value,
    }
}

/// The axis a reordered list runs along, as `Reorder.Group`'s `axis`.
fn reorder_axis_of(direction: DragDirection) -> Option<DragAxis> {
    match direction {
        DragDirection::X => Some(DragAxis::X),
        DragDirection::Y => Some(DragAxis::Y),
        DragDirection::Both => None,
    }
}

/// Where `element` stands among `items`.
fn index_among(items: &HtmlCollection, element: &Element) -> Option<usize> {
    let count = items.length();
    for position in 0..count {
        let item = items.item(position);
        let is_element = item.as_ref() == Some(element);
        if is_element {
            return usize::try_from(position).ok();
        }
    }
    None
}

/// Where the item at `index` goes as it is dragged by `offset` along
/// `axis` with `velocity`, as motion's `checkReorder`: one place on, once
/// its edge passes the middle of the next item in the way it moves.
fn reorder_target(
    items: &HtmlCollection,
    index: usize,
    axis: DragAxis,
    offset: f64,
    velocity: f64,
) -> Option<usize> {
    let moves_forward = velocity > 0.0;
    let target = next_index_of(index, moves_forward)?;
    let item = layout_span_of(items, index, axis)?;
    let next = layout_span_of(items, target, axis)?;
    let next_middle = next.middle();
    if moves_forward {
        let edge = item.end + offset;
        let passes = edge > next_middle;
        return passes.then_some(target);
    }
    let edge = item.start + offset;
    let passes = edge < next_middle;
    passes.then_some(target)
}

/// The index of the next item in the way the dragged one moves.
fn next_index_of(index: usize, moves_forward: bool) -> Option<usize> {
    if moves_forward {
        return index.checked_add(1);
    }
    index.checked_sub(1)
}

/// Where an item starts and ends along an axis of its list's layout, as
/// motion measures a layout: without the transforms drawn on it.
struct LayoutSpan {
    start: f64,
    end: f64,
}

impl LayoutSpan {
    fn middle(&self) -> f64 {
        let length = self.end - self.start;
        self.start + length / 2.0
    }
}

fn layout_span_of(items: &HtmlCollection, index: usize, axis: DragAxis) -> Option<LayoutSpan> {
    let position = u32::try_from(index).ok()?;
    let item = items.item(position)?;
    let item = item.dyn_into::<HtmlElement>().ok()?;
    let (start, length) = match axis {
        DragAxis::X => (item.offset_left(), item.offset_width()),
        DragAxis::Y => (item.offset_top(), item.offset_height()),
    };
    let start = f64::from(start);
    let end = start + f64::from(length);
    Some(LayoutSpan { start, end })
}

/// Where the element stands in its list's layout, without the transforms
/// drawn on it.
fn layout_point_of(element: &HtmlElement) -> Point {
    let x = f64::from(element.offset_left());
    let y = f64::from(element.offset_top());
    Point { x, y }
}

/// The way from `from` to `to`.
fn between(from: Point, to: Point) -> Point {
    let x = to.x - from.x;
    let y = to.y - from.y;
    Point { x, y }
}

/// The element's box as the page draws it, in the viewport.
fn box_of(element: &Element) -> PageBox {
    let rect = element.get_bounding_client_rect();
    PageBox {
        left: rect.left(),
        top: rect.top(),
        width: rect.width(),
        height: rect.height(),
    }
}

fn is_scrolling_box(window: &Window, element: &Element) -> bool {
    let computed = window.get_computed_style(element);
    let Ok(Some(computed)) = computed else {
        return false;
    };
    let overflow_x = computed.get_property_value(OVERFLOW_X);
    let overflow_y = computed.get_property_value(OVERFLOW_Y);
    let overflow_x = overflow_x.unwrap_or_default();
    let overflow_y = overflow_y.unwrap_or_default();
    let scrolls_x = SCROLLING_OVERFLOWS.contains(&overflow_x.as_str());
    let scrolls_y = SCROLLING_OVERFLOWS.contains(&overflow_y.as_str());
    scrolls_x || scrolls_y
}

fn scroll_of(element: &Element) -> Point {
    let x = number_of(element, SCROLL_LEFT);
    let y = number_of(element, SCROLL_TOP);
    Point { x, y }
}

fn window_scroll_of(window: &Window) -> Point {
    let x = window.scroll_x().unwrap_or_default();
    let y = window.scroll_y().unwrap_or_default();
    Point { x, y }
}
