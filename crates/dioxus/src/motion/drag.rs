use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::{Eval, EvalError};
use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ndekoui_core::motion::{
    AxisBounds, AxisElastic, BoxSides, DRAG_AXES, DragAxis, DragBounds, DragDirection, DragElastic,
    DragRelease, Glide, InertiaOptions, PanInfo, Point, Release, SpringSample, Transition, along,
};
use serde::{Deserialize, Serialize};

const SCRIPT: &str = include_str!("drag.js");
const MARK_SLOT: &str = "__MARK__";
const LONGEST_PLAY: f64 = 20_000.0;
const PLAY_STEP: f64 = 1.0;
const VALUE_PRECISION: f64 = 1000.0;
const ORIGIN: Point = Point { x: 0.0, y: 0.0 };
const X: &str = "x";
const Y: &str = "y";
const BOTH: &str = "both";

static NEXT_DRAG: AtomicU64 = AtomicU64::new(0);
static NEXT_AREA: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, PartialEq)]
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
    pub reorders: bool,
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
            reorders: false,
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

#[derive(Clone, Copy, PartialEq)]
pub struct DragArea {
    number: u64,
    is_mounted: Signal<bool>,
}

impl DragArea {
    pub fn mark(&self) -> Option<String> {
        mark_once_mounted(self.number, self.is_mounted)
    }

    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }
}

pub fn use_drag_area() -> DragArea {
    let number = use_hook(next_area_number);
    let is_mounted = use_signal(|| false);
    DragArea { number, is_mounted }
}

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

#[derive(Clone, Copy)]
struct PendingGlide {
    token: u64,
    target: Point,
    transition: Transition,
}

impl Drag {
    pub fn mark(&self) -> Option<String> {
        mark_once_mounted(self.number, self.is_mounted)
    }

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

    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }

    pub fn offset(&self) -> Point {
        let offset = self.offset;
        offset()
    }

    pub fn is_dragging(&self) -> bool {
        let is_dragging = self.is_dragging;
        is_dragging()
    }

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

    pub fn stop(&self) {
        let mut glide = self.glide;
        glide.set(None);
        self.send(&PageMessage::Stop);
    }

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

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum PageMessage {
    Options {
        options: PageOptions,
    },
    Press {
        press: PressMessage,
    },
    Animate {
        token: u64,
    },
    Play {
        id: u64,
        x: Option<Vec<f64>>,
        y: Option<Vec<f64>>,
    },
    Stop,
    Close,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PressMessage {
    page_x: f64,
    page_y: f64,
    pointer_type: String,
    is_primary: bool,
    button: Option<i16>,
}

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
