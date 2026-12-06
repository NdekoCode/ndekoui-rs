//! Drag with momentum for Dioxus, as motion's `drag` moves an element. A
//! press becomes a drag once the pointer has moved 3 pixels. The element
//! then follows it, past its bounds only by the elastic share of the pull,
//! and once let go it glides on with the pointer's speed while a spring
//! brings it back inside its bounds.
//!
//! A script follows the pointer and draws the element, since Dioxus
//! desktop and mobile run Rust outside the webview. Like motion, it listens
//! to the pointer on the window and reads it once a frame, so the elements
//! the pointer passes over still see it, and it writes the element's
//! `translate`, which composes with a `rotate` or `scale` the way motion's
//! transform does. Rust computes each release and glide with `ndekoui-core`
//! and sends them as one value per millisecond, which the script plays at
//! whole milliseconds, as motion samples them. The element carries its
//! `data-ndekoui-drag` mark once it has mounted, so the script finds it and
//! the server render has none. The other inline styles of the element go
//! through style attributes of their own: a `style` string that changes
//! would wipe the `translate`. Styles that follow the drag, such as a
//! tilt, read `offset()`.
//!
//! With `reorders`, the items of a list trade places as they are dragged,
//! as motion's `Reorder`: give each item `snaps_to_origin`, and have
//! `on_reorder` move the item in the list while the list's children slide,
//! as `layout` slides `Reorder.Item`s. The script measures the list and
//! keeps the dragged item under the pointer as its place changes.
//!
//! ```ignore
//! let card = use_drag(DragOptions {
//!     limits: DragLimits::Sides(BoxSides {
//!         left: Some(0.0),
//!         right: Some(0.0),
//!         ..BoxSides::default()
//!     }),
//!     elastic: DragElastic::Uniform(0.18),
//!     on_end: Some(use_callback(move |info: PanInfo| swipe(info))),
//!     ..DragOptions::new(Some(DragDirection::X))
//! });
//! rsx! {
//!     div {
//!         "data-ndekoui-drag": card.mark(),
//!         onmounted: move |event| card.on_mounted(event),
//!         ...
//!     }
//! }
//! ```

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::{Eval, EvalError};
use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ndekoui_core::motion::{
    AxisBounds, AxisElastic, BoxSides, DRAG_AXES, DragAxis, DragBounds, DragDirection, DragElastic,
    DragRelease, Glide, InertiaOptions, PanInfo, Point, Release, SpringSample, Transition, along,
};
use serde::{Deserialize, Serialize};

/// The script that follows the pointer and draws the element.
const SCRIPT: &str = include_str!("drag.js");
/// Where the script takes the mark of the element it drags.
const MARK_SLOT: &str = "__MARK__";
/// How long a release or glide plays at most, in milliseconds, as motion
/// calls a longer one endless.
const LONGEST_PLAY: f64 = 20_000.0;
/// The step of the values sent to the script, in milliseconds.
const PLAY_STEP: f64 = 1.0;
/// The values sent to the script keep a thousandth of a pixel.
const VALUE_PRECISION: f64 = 1000.0;
const ORIGIN: Point = Point { x: 0.0, y: 0.0 };
const X: &str = "x";
const Y: &str = "y";
const BOTH: &str = "both";

/// The number of the next drag, for its mark.
static NEXT_DRAG: AtomicU64 = AtomicU64::new(0);
/// The number of the next area, for its mark.
static NEXT_AREA: AtomicU64 = AtomicU64::new(0);

/// How an element drags, as motion's drag props say.
#[derive(Clone, Copy, PartialEq)]
pub struct DragOptions {
    /// The axes the element follows the pointer along, as `drag`: `None`
    /// while it does not drag.
    pub direction: Option<DragDirection>,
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
    /// Without it, only `start` does.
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
            reorders: false,
            on_reorder: None,
        }
    }
}

/// How far a dragged element may go, as motion's `dragConstraints`.
#[derive(Clone, Copy, PartialEq)]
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

/// The element a drag stays inside: write
/// `"data-ndekoui-drag-area": area.mark()` on it and hand its `onmounted`
/// event to `on_mounted`.
#[derive(Clone, Copy, PartialEq)]
pub struct DragArea {
    number: u64,
    is_mounted: Signal<bool>,
}

impl DragArea {
    /// The value of the area's `data-ndekoui-drag-area` attribute, once it
    /// has mounted.
    pub fn mark(&self) -> Option<String> {
        mark_once_mounted(self.number, self.is_mounted)
    }

    /// Give it the area's `onmounted` event.
    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }
}

/// Starts an element that a drag stays inside.
pub fn use_drag_area() -> DragArea {
    let number = use_hook(next_area_number);
    let is_mounted = use_signal(|| false);
    DragArea { number, is_mounted }
}

/// A draggable element: write `"data-ndekoui-drag": drag.mark()` on it and
/// hand its `onmounted` event to `on_mounted`. A handle that starts the
/// drag, as motion's `dragControls`, hands its `onpointerdown` event to
/// `start`.
#[derive(Clone, Copy, PartialEq)]
pub struct Drag {
    number: u64,
    is_mounted: Signal<bool>,
    offset: Signal<Point>,
    is_dragging: Signal<bool>,
    options: CopyValue<DragOptions>,
    script: CopyValue<Option<Eval>>,
    glide: CopyValue<Option<PendingGlide>>,
    glide_count: CopyValue<u64>,
}

/// A glide asked for, waiting for the script to say where the element is.
#[derive(Clone, Copy)]
struct PendingGlide {
    token: u64,
    target: Point,
    transition: Transition,
}

impl Drag {
    /// The value of the element's `data-ndekoui-drag` attribute, once it
    /// has mounted, so the server render matches React's.
    pub fn mark(&self) -> Option<String> {
        mark_once_mounted(self.number, self.is_mounted)
    }

    /// Starts a drag from a press elsewhere, such as on a handle, with or
    /// without `listens`, as motion's `dragControls.start`.
    pub fn start(&self, event: &PointerData) {
        let point = event.page_coordinates();
        let button = event.trigger_button().map(MouseButton::into_web_code);
        let press = PressMessage {
            page_x: point.x,
            page_y: point.y,
            pointer_type: event.pointer_type(),
            is_primary: event.is_primary(),
            button,
        };
        let message = PageMessage::Press { press };
        self.send(&message);
    }

    /// Give it the element's `onmounted` event.
    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }

    /// Where the element is drawn from where it rests, in pixels, followed
    /// each frame.
    pub fn offset(&self) -> Point {
        let offset = self.offset;
        offset()
    }

    /// Whether the element is dragged, followed as it changes.
    pub fn is_dragging(&self) -> bool {
        let is_dragging = self.is_dragging;
        is_dragging()
    }

    /// Moves the element to `target` with `transition`, from where it is
    /// and with the speed it has, as motion animates its `x` and `y`: a
    /// card let go past its threshold leaves with its momentum.
    pub fn animate_to(&self, target: Point, transition: Transition) {
        let mut glide_count = self.glide_count;
        let token = *glide_count.peek() + 1;
        glide_count.set(token);
        let pending = PendingGlide {
            token,
            target,
            transition,
        };
        let mut glide = self.glide;
        glide.set(Some(pending));
        let message = PageMessage::Animate { token };
        self.send(&message);
    }

    /// Stops the release or glide the element plays, where it is.
    pub fn stop(&self) {
        let mut glide = self.glide;
        glide.set(None);
        self.send(&PageMessage::Stop);
    }

    /// Starts the script, once the element carries its mark.
    fn open(self) {
        let is_open = self.script.peek().is_some();
        if is_open {
            return;
        }
        let number = self.number;
        let mark = number.to_string();
        let source = SCRIPT.replace(MARK_SLOT, &mark);
        let script = document::eval(&source);
        let latest = *self.options.peek();
        let options = page_options_of(&latest);
        let opening = PageMessage::Options { options };
        let _ = script.send(opening);
        let mut stored = self.script;
        stored.set(Some(script));
        spawn(listen(self, script));
    }

    fn send_options(self, options: PageOptions) {
        let message = PageMessage::Options { options };
        self.send(&message);
    }

    fn send(self, message: &PageMessage) {
        let script = self.script.try_peek();
        let Ok(script) = script else {
            return;
        };
        let Some(script) = *script else {
            return;
        };
        let _ = script.send(message);
    }

    fn close(self) {
        self.send(&PageMessage::Close);
    }

    fn receive(self, message: ScriptMessage) {
        let options = *self.options.peek();
        match message {
            ScriptMessage::Start { info } => {
                self.set_dragging(true);
                run(options.on_start, info);
            }
            ScriptMessage::Drag { info, x, y } => {
                self.set_offset(x, y);
                run(options.on_drag, info);
            }
            ScriptMessage::Frame { x, y } => self.set_offset(x, y),
            ScriptMessage::End { info } => run(options.on_end, info),
            ScriptMessage::Reorder { from, to } => {
                if let Some(on_reorder) = options.on_reorder {
                    on_reorder.call((from, to));
                }
            }
            ScriptMessage::Release {
                id,
                x,
                y,
                velocity,
                bounds,
            } => {
                self.set_dragging(false);
                let offset = Point { x, y };
                let velocity = velocity.into();
                let bounds = bounds.map(DragBounds::from);
                let [x, y] = release_values(&options, offset, velocity, bounds);
                let play = PageMessage::Play { id, x, y };
                self.send(&play);
            }
            ScriptMessage::Glide {
                id,
                token,
                x,
                y,
                velocity,
            } => {
                let pending = *self.glide.peek();
                let Some(pending) = pending.filter(|pending| pending.token == token) else {
                    return;
                };
                let offset = Point { x, y };
                let velocity = velocity.into();
                let [x, y] = glide_values(&pending, offset, velocity);
                let play = PageMessage::Play { id, x, y };
                self.send(&play);
            }
        }
    }

    fn set_dragging(self, value: bool) {
        let mut is_dragging = self.is_dragging;
        let current = *is_dragging.peek();
        if current != value {
            is_dragging.set(value);
        }
    }

    fn set_offset(self, x: f64, y: f64) {
        let mut offset = self.offset;
        offset.set(Point { x, y });
    }
}

/// Makes the element that carries `mark()` draggable, as motion's `drag`
/// and the props next to it say.
pub fn use_drag(options: DragOptions) -> Drag {
    let number = use_hook(next_drag_number);
    let is_mounted = use_signal(|| false);
    let offset = use_signal(|| ORIGIN);
    let is_dragging = use_signal(|| false);
    let mut latest = use_hook(|| CopyValue::new(options));
    latest.set(options);
    let script = use_hook(|| CopyValue::new(None));
    let glide = use_hook(|| CopyValue::new(None));
    let glide_count = use_hook(|| CopyValue::new(0));
    let drag = Drag {
        number,
        is_mounted,
        offset,
        is_dragging,
        options: latest,
        script,
        glide,
        glide_count,
    };
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let has_mounted = is_mounted();
        if has_mounted {
            drag.open();
        }
    });
    let page_options = page_options_of(&options);
    let follow = use_reactive((&page_options,), move |(page_options,)| {
        drag.send_options(page_options);
    });
    use_effect(follow);
    use_drop(move || drag.close());
    drag
}

/// Reads the script's messages for as long as the element lives.
async fn listen(drag: Drag, mut script: Eval) {
    loop {
        let received = script.recv::<ScriptMessage>().await;
        match received {
            Ok(message) => drag.receive(message),
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

fn run(callback: Option<Callback<PanInfo>>, info: InfoMessage) {
    let Some(callback) = callback else {
        return;
    };
    let info = PanInfo::from(info);
    callback.call(info);
}

/// The values of the release of each axis the element drags along, one
/// per millisecond from the release, as motion's `startAnimation` plays it.
fn release_values(
    options: &DragOptions,
    offset: Point,
    velocity: Point,
    bounds: Option<DragBounds>,
) -> [Option<Vec<f64>>; 2] {
    let mut values = [None, None];
    let Some(direction) = options.direction else {
        return values;
    };
    let flags = DragRelease {
        has_momentum: options.has_momentum,
        snaps_to_origin: options.snaps_to_origin,
        is_elastic: options.elastic.is_on(),
    };
    for (index, axis) in DRAG_AXES.into_iter().enumerate() {
        let moves = direction.moves(axis);
        if !moves {
            continue;
        }
        let axis_bounds = bounds_along(bounds, axis);
        let axis_velocity = along(velocity, axis);
        let inertia = InertiaOptions::released(axis_velocity, axis_bounds, flags);
        let origin = along(offset, axis);
        let mut release = Release::new(origin, &inertia);
        let duration = release.duration();
        let played = values_of(duration, |time| release.sample(time));
        values[index] = Some(played);
    }
    values
}

/// The values of a glide on each axis, one per millisecond.
fn glide_values(pending: &PendingGlide, offset: Point, velocity: Point) -> [Option<Vec<f64>>; 2] {
    let mut values = [None, None];
    for (index, axis) in DRAG_AXES.into_iter().enumerate() {
        let from = along(offset, axis);
        let to = along(pending.target, axis);
        let axis_velocity = along(velocity, axis);
        let glide = Glide::new(&pending.transition, from, to, axis_velocity);
        let duration = glide.duration();
        let played = values_of(duration, |time| glide.sample(time));
        values[index] = Some(played);
    }
    values
}

/// One value per millisecond from 0 to `duration`. An endless move stops
/// where it rests, or after 20 s.
fn values_of(duration: f64, mut sample: impl FnMut(f64) -> SpringSample) -> Vec<f64> {
    let is_measured = duration.is_finite();
    let mut last = LONGEST_PLAY;
    if is_measured {
        last = duration.ceil();
    }
    let mut values = Vec::new();
    let mut time = 0.0;
    while time <= last {
        let sampled = sample(time);
        let value = kept_precision(sampled.value);
        values.push(value);
        let rests = !is_measured && sampled.is_done;
        if rests {
            break;
        }
        time += PLAY_STEP;
    }
    values
}

fn kept_precision(value: f64) -> f64 {
    let scaled = value * VALUE_PRECISION;
    let rounded = scaled.round();
    rounded / VALUE_PRECISION
}

/// The bounds along `axis`, open without bounds, as motion's
/// `constraints[axis] || {}`.
fn bounds_along(bounds: Option<DragBounds>, axis: DragAxis) -> AxisBounds {
    let Some(bounds) = bounds else {
        return AxisBounds::OPEN;
    };
    bounds.along(axis)
}

fn mark_once_mounted(number: u64, is_mounted: Signal<bool>) -> Option<String> {
    let has_mounted = is_mounted();
    if !has_mounted {
        return None;
    }
    let value = number.to_string();
    Some(value)
}

fn next_drag_number() -> u64 {
    NEXT_DRAG.fetch_add(1, Ordering::Relaxed)
}

fn next_area_number() -> u64 {
    NEXT_AREA.fetch_add(1, Ordering::Relaxed)
}

/// What the script needs of the options.
#[derive(Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct PageOptions {
    direction: Option<&'static str>,
    touch_action: &'static str,
    listens: bool,
    snaps_to_origin: bool,
    reorders: bool,
    elastic: PageElastic,
    limits: PageLimits,
}

#[derive(Clone, PartialEq, Serialize)]
struct PageElastic {
    x: PageAxisElastic,
    y: PageAxisElastic,
}

#[derive(Clone, PartialEq, Serialize)]
struct PageAxisElastic {
    min: f64,
    max: f64,
}

impl From<AxisElastic> for PageAxisElastic {
    fn from(elastic: AxisElastic) -> Self {
        Self {
            min: elastic.min,
            max: elastic.max,
        }
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum PageLimits {
    Open,
    Bounds { x: BoundsMessage, y: BoundsMessage },
    Inside { area: String },
}

fn page_options_of(options: &DragOptions) -> PageOptions {
    let direction = options.direction.map(direction_name);
    let touch_action = options.direction.map(DragDirection::touch_action);
    let elastic_x = options.elastic.along(DragAxis::X);
    let elastic_y = options.elastic.along(DragAxis::Y);
    let elastic = PageElastic {
        x: elastic_x.into(),
        y: elastic_y.into(),
    };
    let limits = page_limits_of(&options.limits);
    PageOptions {
        direction,
        touch_action: touch_action.unwrap_or_default(),
        listens: options.listens,
        snaps_to_origin: options.snaps_to_origin,
        reorders: options.reorders,
        elastic,
        limits,
    }
}

fn page_limits_of(limits: &DragLimits) -> PageLimits {
    match limits {
        DragLimits::Open => PageLimits::Open,
        DragLimits::Sides(sides) => {
            let bounds = DragBounds::from_sides(*sides);
            PageLimits::Bounds {
                x: bounds.x.into(),
                y: bounds.y.into(),
            }
        }
        DragLimits::Inside(area) => {
            let area = area.number.to_string();
            PageLimits::Inside { area }
        }
    }
}

fn direction_name(direction: DragDirection) -> &'static str {
    match direction {
        DragDirection::X => X,
        DragDirection::Y => Y,
        DragDirection::Both => BOTH,
    }
}

/// What Rust tells the script.
#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum PageMessage {
    Options {
        options: PageOptions,
    },
    Press {
        press: PressMessage,
    },
    /// Asks where the element is and how fast it moves, for a glide.
    Animate {
        token: u64,
    },
    /// The values to play for the script's request `id`.
    Play {
        id: u64,
        x: Option<Vec<f64>>,
        y: Option<Vec<f64>>,
    },
    Stop,
    Close,
}

/// A press as the script reads a pointer event.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PressMessage {
    page_x: f64,
    page_y: f64,
    pointer_type: String,
    is_primary: bool,
    button: Option<i16>,
}

/// What the script tells Rust.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum ScriptMessage {
    Start {
        info: InfoMessage,
    },
    Drag {
        info: InfoMessage,
        x: f64,
        y: f64,
    },
    Frame {
        x: f64,
        y: f64,
    },
    End {
        info: InfoMessage,
    },
    /// The dragged item passed the middle of a sibling.
    Reorder {
        from: usize,
        to: usize,
    },
    Release {
        id: u64,
        x: f64,
        y: f64,
        velocity: PointMessage,
        bounds: Option<DragBoundsMessage>,
    },
    Glide {
        id: u64,
        token: u64,
        x: f64,
        y: f64,
        velocity: PointMessage,
    },
}

#[derive(Clone, Copy, Deserialize)]
struct PointMessage {
    x: f64,
    y: f64,
}

impl From<PointMessage> for Point {
    fn from(point: PointMessage) -> Self {
        Self {
            x: point.x,
            y: point.y,
        }
    }
}

#[derive(Clone, Copy, Deserialize)]
struct InfoMessage {
    point: PointMessage,
    delta: PointMessage,
    offset: PointMessage,
    velocity: PointMessage,
}

impl From<InfoMessage> for PanInfo {
    fn from(info: InfoMessage) -> Self {
        Self {
            point: info.point.into(),
            delta: info.delta.into(),
            offset: info.offset.into(),
            velocity: info.velocity.into(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
struct BoundsMessage {
    min: Option<f64>,
    max: Option<f64>,
}

impl From<AxisBounds> for BoundsMessage {
    fn from(bounds: AxisBounds) -> Self {
        Self {
            min: bounds.min,
            max: bounds.max,
        }
    }
}

impl From<BoundsMessage> for AxisBounds {
    fn from(bounds: BoundsMessage) -> Self {
        Self {
            min: bounds.min,
            max: bounds.max,
        }
    }
}

#[derive(Clone, Copy, Deserialize)]
struct DragBoundsMessage {
    x: BoundsMessage,
    y: BoundsMessage,
}

impl From<DragBoundsMessage> for DragBounds {
    fn from(bounds: DragBoundsMessage) -> Self {
        Self {
            x: bounds.x.into(),
            y: bounds.y.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rested_release_has_its_last_value_at_its_length() {
        let options = DragOptions {
            limits: DragLimits::Sides(BoxSides {
                left: Some(0.0),
                right: Some(0.0),
                ..BoxSides::default()
            }),
            ..DragOptions::new(Some(DragDirection::X))
        };
        let offset = Point { x: 30.0, y: 0.0 };
        let velocity = Point { x: 500.0, y: 0.0 };
        let bounds = DragBounds::from_sides(BoxSides {
            left: Some(0.0),
            right: Some(0.0),
            ..BoxSides::default()
        });

        let [x, y] = release_values(&options, offset, velocity, Some(bounds));

        let x = x.unwrap_or_default();
        assert_eq!(x.len(), 701);
        assert_eq!(x.first().copied(), Some(30.0));
        assert_eq!(x.last().copied(), Some(0.0));
        assert!(y.is_none());
    }
}
