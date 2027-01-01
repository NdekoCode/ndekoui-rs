use std::cell::Cell;
use std::collections::HashMap;

use gpui::{
    App, Bounds, Hitbox, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    Pixels, Window, point,
};
use ndekoui_core::motion::{
    AxisBounds, BoxSides, DRAG_AXES, DragAxis, DragBounds, DragDirection, DragElastic, DragRelease,
    Glide, InertiaOptions, PageBox, PanHistory, PanInfo, PanSample, Point, Release, SpringSample,
    Transition, ValueVelocity, along, constrain, is_drag,
};

use super::carry::{Mover, watch};
use super::pose::pixels;
use crate::callback::Callback;
use crate::state::{CopyValue, Signal, use_hook};
use crate::time::now_ms;

const ORIGIN: Point = Point { x: 0.0, y: 0.0 };
const LONGEST_PLAY: f64 = 20_000.0;

thread_local! {
    /// The axes a drag holds, so that a drag inside another one does not move both.
    static HELD: Cell<[bool; 2]> = const { Cell::new([false; 2]) };
}

#[derive(Clone)]
pub struct DragOptions {
    pub direction: Option<DragDirection>,
    pub limits: DragLimits,
    pub elastic: DragElastic,
    pub has_momentum: bool,
    pub snaps_to_origin: bool,
    pub listens: bool,
    pub on_start: Option<Callback<PanInfo>>,
    pub on_drag: Option<Callback<PanInfo>>,
    pub on_end: Option<Callback<PanInfo>>,
    /// The list the element is reordered in, and its place there.
    pub reorders: Option<(DragArea, usize)>,
    pub on_reorder: Option<Callback<(usize, usize)>>,
}

impl DragOptions {
    pub fn new(direction: Option<DragDirection>) -> Self {
        Self {
            direction,
            limits: DragLimits::Open,
            elastic: DragElastic::default(),
            has_momentum: true,
            snaps_to_origin: false,
            listens: true,
            on_start: None,
            on_drag: None,
            on_end: None,
            reorders: None,
            on_reorder: None,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum DragLimits {
    Open,
    Sides(BoxSides),
    Inside(DragArea),
}

#[derive(Default)]
struct AreaBoxes {
    own: Option<Bounds<Pixels>>,
    items: HashMap<usize, Bounds<Pixels>>,
}

/// The box a drag stays in, with `.child(area.probe())` or `.carried(area)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DragArea {
    boxes: CopyValue<AreaBoxes>,
}

impl DragArea {
    pub fn probe(&self) -> impl IntoElement + use<> {
        watch(*self)
    }

    fn item(self, index: usize) -> Option<Bounds<Pixels>> {
        self.boxes.with(|boxes| boxes.items.get(&index).copied())
    }
}

impl Mover for DragArea {
    fn placed(&self, bounds: Bounds<Pixels>, _: &mut Window, _: &mut App) -> gpui::Point<Pixels> {
        self.boxes.with_mut(|boxes| boxes.own = Some(bounds));
        gpui::Point::default()
    }
}

#[track_caller]
pub fn use_drag_area(window: &mut Window, cx: &mut App) -> DragArea {
    let boxes = use_hook(window, cx, || CopyValue::new(AreaBoxes::default()));
    DragArea { boxes }
}

struct Press {
    history: PanHistory,
    last_move: Option<Point>,
    is_started: bool,
    lock: Option<[bool; 2]>,
}

enum Path {
    Release(Release),
    Glide(Glide),
}

impl Path {
    fn sample(&mut self, elapsed: f64) -> SpringSample {
        match self {
            Self::Release(release) => release.sample(elapsed),
            Self::Glide(glide) => glide.sample(elapsed),
        }
    }
}

struct Playing {
    started_at: f64,
    paths: [Option<Path>; 2],
}

struct Dragging {
    options: DragOptions,
    offset: [f64; 2],
    speeds: [ValueVelocity; 2],
    origin: [f64; 2],
    bounds: Option<DragBounds>,
    press: Option<Press>,
    playing: Option<Playing>,
    is_dragging: bool,
    place: Option<Bounds<Pixels>>,
    place_before_reorder: Option<Bounds<Pixels>>,
}

/// What the drag tells its caller, once its own state is free again.
enum News {
    Start(PanInfo),
    Drag(PanInfo),
    End(PanInfo),
    Reorder(usize, usize),
}

impl Dragging {
    fn new(options: DragOptions) -> Self {
        let still = ValueVelocity::new(0.0, now_ms());
        Self {
            options,
            offset: [0.0; 2],
            speeds: [still; 2],
            origin: [0.0; 2],
            bounds: None,
            press: None,
            playing: None,
            is_dragging: false,
            place: None,
            place_before_reorder: None,
        }
    }

    fn press_at(&mut self, at: Point) {
        self.end_press();
        self.playing = None;
        let sample = PanSample {
            point: at,
            time: now_ms(),
        };
        self.press = Some(Press {
            history: PanHistory::new(sample),
            last_move: None,
            is_started: false,
            lock: None,
        });
    }

    fn move_to(&mut self, at: Point) -> Vec<News> {
        let mut news = Vec::new();
        let now = now_ms();
        let Some(press) = &mut self.press else {
            return news;
        };
        press.last_move = Some(at);
        let info = press.history.info(at);
        let is_still_a_press = !press.is_started && !is_drag(info.offset);
        if is_still_a_press {
            return news;
        }
        press.history.push(PanSample {
            point: at,
            time: now,
        });
        let begins = !press.is_started;
        press.is_started = true;
        if begins && self.begin() {
            news.push(News::Start(info));
        }
        if !self.is_dragging {
            return news;
        }
        self.follow(&info, now);
        news.push(News::Drag(info));
        news.extend(self.reorder(&info));
        news
    }

    fn begin(&mut self) -> bool {
        let Some(direction) = self.options.direction else {
            return false;
        };
        let Some(lock) = take_lock(direction) else {
            return false;
        };
        if let Some(press) = &mut self.press {
            press.lock = Some(lock);
        }
        self.is_dragging = true;
        self.place_before_reorder = None;
        self.bounds = self.resolve_bounds();
        self.origin = self.offset;
        true
    }

    fn resolve_bounds(&self) -> Option<DragBounds> {
        match self.options.limits {
            DragLimits::Open => None,
            DragLimits::Sides(sides) => Some(DragBounds::from_sides(sides)),
            DragLimits::Inside(area) => {
                let container = area.boxes.with(|boxes| boxes.own)?;
                let element = page_box_of(self.place?);
                Some(DragBounds::inside(&element, &page_box_of(container)))
            }
        }
    }

    fn moves(&self, axis: DragAxis) -> bool {
        let direction = self.options.direction;
        direction.is_some_and(|direction| direction.moves(axis))
    }

    fn follow(&mut self, info: &PanInfo, now: f64) {
        for (index, axis) in DRAG_AXES.into_iter().enumerate() {
            if !self.moves(axis) {
                continue;
            }
            let wanted = self.origin[index] + along(info.offset, axis);
            let elastic = self.options.elastic.along(axis);
            self.offset[index] = constrain(wanted, self.bounds_along(axis), elastic);
        }
        self.keep_speeds(now);
    }

    fn bounds_along(&self, axis: DragAxis) -> AxisBounds {
        self.bounds
            .map_or(AxisBounds::OPEN, |bounds| bounds.along(axis))
    }

    fn keep_speeds(&mut self, now: f64) {
        for (speed, value) in self.speeds.iter_mut().zip(self.offset) {
            speed.set(value, now);
        }
    }

    fn reorder(&mut self, info: &PanInfo) -> Option<News> {
        let (list, index) = self.options.reorders?;
        let axis = match self.options.direction? {
            DragDirection::X => DragAxis::X,
            DragDirection::Y => DragAxis::Y,
            DragDirection::Both => return None,
        };
        let velocity = along(info.velocity, axis);
        let is_waiting = self.place_before_reorder.is_some();
        if is_waiting || velocity == 0.0 {
            return None;
        }
        let goes_forward = velocity > 0.0;
        let target = match goes_forward {
            true => index + 1,
            false => index.checked_sub(1)?,
        };
        let place = self.place?;
        let (start, end) = span_of(place, axis);
        let (next_start, next_end) = span_of(list.item(target)?, axis);
        let next_middle = (next_start + next_end) / 2.0;
        let moved = self.offset[axis as usize];
        let passes = match goes_forward {
            true => end + moved > next_middle,
            false => start + moved < next_middle,
        };
        if !passes {
            return None;
        }
        self.place_before_reorder = Some(place);
        Some(News::Reorder(index, target))
    }

    /// Keeps the element under the pointer once the list has given it its new place.
    fn keep_place(&mut self, bounds: Bounds<Pixels>) {
        let Some(before) = self.place_before_reorder else {
            return;
        };
        let moved = bounds.origin - before.origin;
        let is_same_place = moved == gpui::Point::default();
        if is_same_place {
            return;
        }
        self.place_before_reorder = None;
        if !self.is_dragging {
            return;
        }
        for (index, shift) in [moved.x, moved.y].into_iter().enumerate() {
            let shift = f64::from(shift);
            self.origin[index] -= shift;
            self.offset[index] -= shift;
        }
    }

    fn release_at(&mut self, at: Point) -> Option<News> {
        let press = self.press.as_ref()?;
        let was_started = press.is_started;
        let has_moved = press.last_move.is_some();
        let info = press.history.info(at);
        let was_dragging = self.is_dragging;
        self.end_press();
        let snaps_back = self.options.snaps_to_origin;
        let was_only_pressed = !was_started && self.bounds.is_some();
        if snaps_back || was_only_pressed {
            self.let_go(ORIGIN);
        }
        let has_dragged = has_moved && was_dragging;
        if !has_dragged {
            return None;
        }
        self.let_go(info.velocity);
        Some(News::End(info))
    }

    fn end_press(&mut self) {
        self.is_dragging = false;
        let press = self.press.take();
        let lock = press.and_then(|press| press.lock);
        if let Some(lock) = lock {
            give_lock_back(lock);
        }
    }

    fn let_go(&mut self, velocity: Point) {
        let release = DragRelease {
            has_momentum: self.options.has_momentum,
            snaps_to_origin: self.options.snaps_to_origin,
            is_elastic: self.options.elastic.is_on(),
        };
        let mut paths = [None, None];
        for (index, axis) in DRAG_AXES.into_iter().enumerate() {
            if !self.moves(axis) {
                continue;
            }
            let speed = along(velocity, axis);
            let inertia = InertiaOptions::released(speed, self.bounds_along(axis), release);
            let path = Release::new(self.offset[index], &inertia);
            paths[index] = Some(Path::Release(path));
        }
        self.playing = Some(Playing {
            started_at: now_ms(),
            paths,
        });
    }

    fn glide_to(&mut self, target: Point, transition: &Transition) {
        let now = now_ms();
        let mut paths = [None, None];
        for (index, axis) in DRAG_AXES.into_iter().enumerate() {
            let from = self.offset[index];
            let to = along(target, axis);
            let speed = self.speeds[index].velocity(now);
            let glide = Glide::new(transition, from, to, speed);
            paths[index] = Some(Path::Glide(glide));
        }
        self.playing = Some(Playing {
            started_at: now,
            paths,
        });
    }

    fn advance(&mut self) -> bool {
        let Some(playing) = &mut self.playing else {
            return false;
        };
        let now = now_ms();
        let elapsed = now - playing.started_at;
        let mut is_done = true;
        for (offset, path) in self.offset.iter_mut().zip(&mut playing.paths) {
            let Some(path) = path else {
                continue;
            };
            let sample = path.sample(elapsed);
            *offset = sample.value;
            is_done = is_done && sample.is_done;
        }
        self.keep_speeds(now);
        if is_done || elapsed > LONGEST_PLAY {
            self.playing = None;
        }
        true
    }
}

impl Drop for Dragging {
    fn drop(&mut self) {
        self.end_press();
    }
}

fn take_lock(direction: DragDirection) -> Option<[bool; 2]> {
    let held = HELD.get();
    let wanted = DRAG_AXES.map(|axis| direction.moves(axis));
    let is_taken = (wanted[0] && held[0]) || (wanted[1] && held[1]);
    if is_taken {
        return None;
    }
    HELD.set([held[0] || wanted[0], held[1] || wanted[1]]);
    Some(wanted)
}

fn give_lock_back(lock: [bool; 2]) {
    let held = HELD.get();
    HELD.set([held[0] && !lock[0], held[1] && !lock[1]]);
}

fn span_of(bounds: Bounds<Pixels>, axis: DragAxis) -> (f64, f64) {
    let (start, end) = match axis {
        DragAxis::X => (bounds.left(), bounds.right()),
        DragAxis::Y => (bounds.top(), bounds.bottom()),
    };
    (f64::from(start), f64::from(end))
}

fn page_box_of(bounds: Bounds<Pixels>) -> PageBox {
    PageBox {
        left: f64::from(bounds.origin.x),
        top: f64::from(bounds.origin.y),
        width: f64::from(bounds.size.width),
        height: f64::from(bounds.size.height),
    }
}

fn point_of(position: gpui::Point<Pixels>) -> Point {
    Point {
        x: f64::from(position.x),
        y: f64::from(position.y),
    }
}

/// `element.carried(drag)` listens to the press and moves the element with the pointer.
#[derive(Clone, Copy, PartialEq)]
pub struct Drag {
    dragging: CopyValue<Dragging>,
    turn: Signal<u64>,
}

impl Drag {
    /// Starts from a press on another element, such as a handle.
    pub fn start(&self, event: &MouseDownEvent) {
        let at = point_of(event.position);
        self.dragging.with_mut(|dragging| dragging.press_at(at));
        self.wake();
    }

    pub fn offset(&self) -> Point {
        let [x, y] = self.dragging.with(|dragging| dragging.offset);
        Point { x, y }
    }

    pub fn is_dragging(&self) -> bool {
        self.dragging.with(|dragging| dragging.is_dragging)
    }

    pub fn animate_to(&self, target: Point, transition: Transition) {
        self.dragging
            .with_mut(|dragging| dragging.glide_to(target, &transition));
        self.wake();
    }

    pub fn stop(&self) {
        self.dragging.with_mut(|dragging| dragging.playing = None);
    }

    /// Asks for a draw.
    fn wake(self) {
        self.turn.with_mut(|turn| *turn += 1);
    }

    fn tell(self, news: News) {
        let options = self.dragging.with(|dragging| dragging.options.clone());
        let (callback, info) = match news {
            News::Start(info) => (options.on_start, info),
            News::Drag(info) => (options.on_drag, info),
            News::End(info) => (options.on_end, info),
            News::Reorder(from, to) => {
                if let Some(on_reorder) = options.on_reorder {
                    on_reorder.call((from, to));
                }
                return;
            }
        };
        if let Some(callback) = callback {
            callback.call(info);
        }
    }

    fn is_pressed(self) -> bool {
        let dragging = self.dragging.try_peek();
        dragging.is_ok_and(|dragging| dragging.press.is_some())
    }

    fn moved(self, at: Point) {
        let news = self.dragging.with_mut(|dragging| dragging.move_to(at));
        let has_news = !news.is_empty();
        for told in news {
            self.tell(told);
        }
        if has_news {
            self.wake();
        }
    }

    fn released(self, at: Point) {
        let news = self.dragging.with_mut(|dragging| dragging.release_at(at));
        if let Some(news) = news {
            self.tell(news);
        }
        self.wake();
    }
}

impl Mover for Drag {
    fn placed(&self, bounds: Bounds<Pixels>, _: &mut Window, _: &mut App) -> gpui::Point<Pixels> {
        self.dragging.with_mut(|dragging| {
            dragging.keep_place(bounds);
            dragging.place = Some(bounds);
            if let Some((list, index)) = dragging.options.reorders {
                list.boxes
                    .with_mut(|boxes| boxes.items.insert(index, bounds));
            }
            let [x, y] = dragging.offset;
            point(pixels(x), pixels(y))
        })
    }

    fn listens(&self) -> bool {
        true
    }

    fn listen(&self, hitbox: Hitbox, window: &mut Window, _: &mut App) {
        let drag = *self;
        let is_on = drag.dragging.with(|dragging| {
            let has_direction = dragging.options.direction.is_some();
            has_direction && dragging.options.listens
        });
        if is_on {
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, _| {
                let is_main_button = event.button == MouseButton::Left;
                let is_over = hitbox.is_hovered(window);
                if phase.bubble() && is_main_button && is_over {
                    drag.start(event);
                }
            });
        }
        // The one on top is told first, so it is the one that holds the axis.
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, _| {
            if phase.bubble() && drag.is_pressed() {
                drag.moved(point_of(event.position));
            }
        });
        window.on_mouse_event(move |event: &MouseUpEvent, phase, _, _| {
            if phase.capture() && drag.is_pressed() {
                drag.released(point_of(event.position));
            }
        });
    }
}

#[track_caller]
pub fn use_drag(window: &mut Window, cx: &mut App, options: DragOptions) -> Drag {
    let drag = use_hook(window, cx, || Drag {
        dragging: CopyValue::new(Dragging::new(options.clone())),
        turn: Signal::new(0),
    });
    let is_playing = drag.dragging.with_mut(|dragging| {
        dragging.options = options;
        dragging.advance()
    });
    if is_playing {
        window.request_animation_frame();
    }
    drag
}
