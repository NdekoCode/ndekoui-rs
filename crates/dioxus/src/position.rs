use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
pub use ndekoui_core::position::{
    Align, AlignAvoidance, CollisionAvoidance, DROPDOWN_COLLISION_AVOIDANCE, FallbackAxisSide,
    POPUP_COLLISION_AVOIDANCE, PhysicalSide, Position, PositionerOptions, Side, SideAvoidance,
    Sides, UNPLACED_POSITIONER_STYLE,
};
use ndekoui_core::position::{
    ArrowMeasures, Frame, Measures, PositionRun, PositionerVars, Rect, RunStep, Size,
};
use ndekoui_core::position::{UNPLACED_POSITIONER_OPACITY, UNPLACED_POSITIONER_PLACE};
use serde::{Deserialize, Serialize};

const SCRIPT: &str = include_str!("position.js");
const MARK_SLOT: &str = "__MARK__";
const UNPLACED_ARROW_STYLE: &str = "position: absolute;";

static NEXT_ANCHOR: AtomicU64 = AtomicU64::new(0);
static NEXT_POSITIONER: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, PartialEq)]
pub struct Anchor {
    number: u64,
    is_mounted: Signal<bool>,
}

impl Anchor {
    pub(crate) fn number(&self) -> u64 {
        self.number
    }

    pub fn mark(&self) -> Option<String> {
        mark_once_mounted(self.number, self.is_mounted)
    }

    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }
}

pub fn use_anchor() -> Anchor {
    let number = use_hook(next_anchor_number);
    let is_mounted = use_signal(|| false);
    Anchor { number, is_mounted }
}

#[derive(Clone, Copy, PartialEq)]
pub struct AnchorPosition {
    number: u64,
    is_positioner_mounted: Signal<bool>,
    is_arrow_mounted: Signal<bool>,
    options: CopyValue<PositionerOptions>,
    position: Signal<Option<Position>>,
    script: CopyValue<Option<Eval>>,
    has_followed: CopyValue<bool>,
}

impl AnchorPosition {
    pub(crate) fn number(&self) -> u64 {
        self.number
    }

    pub fn positioner_mark(&self) -> Option<String> {
        mark_once_mounted(self.number, self.is_positioner_mounted)
    }

    pub fn on_positioner_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_positioner_mounted;
        is_mounted.set(true);
    }

    pub fn arrow_mark(&self) -> Option<String> {
        mark_once_mounted(self.number, self.is_arrow_mounted)
    }

    pub fn on_arrow_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_arrow_mounted;
        is_mounted.set(true);
    }

    pub fn position(&self) -> Option<Position> {
        let position = self.position;
        position()
    }

    pub fn is_positioned(&self) -> bool {
        self.position.read().is_some()
    }

    pub fn positioner_style(&self) -> String {
        let position = self.position.read();
        match position.as_ref() {
            Some(placed) => placed.positioner_style(),
            None => UNPLACED_POSITIONER_PLACE.to_string(),
        }
    }

    pub fn positioner_opacity(&self) -> Option<&'static str> {
        let is_placed = self.position.read().is_some();
        if is_placed {
            return None;
        }
        Some(UNPLACED_POSITIONER_OPACITY)
    }

    pub fn arrow_style(&self) -> String {
        UNPLACED_ARROW_STYLE.to_string()
    }

    pub fn arrow_top(&self) -> Option<String> {
        let position = self.position.read();
        let placed = position.as_ref()?;
        placed.arrow.top()
    }

    pub fn arrow_left(&self) -> Option<String> {
        let position = self.position.read();
        let placed = position.as_ref()?;
        placed.arrow.left()
    }

    pub fn side(&self) -> Side {
        let position = self.position.read();
        match position.as_ref() {
            Some(placed) => placed.side,
            None => self.options.peek().side,
        }
    }

    pub fn align(&self) -> Align {
        let position = self.position.read();
        match position.as_ref() {
            Some(placed) => placed.align,
            None => self.options.peek().align,
        }
    }

    pub fn anchor_hidden(&self) -> bool {
        let position = self.position.read();
        position.as_ref().is_some_and(|placed| placed.anchor_hidden)
    }

    pub fn arrow_uncentered(&self) -> bool {
        let position = self.position.read();
        position
            .as_ref()
            .is_some_and(|placed| placed.arrow.is_uncentered())
    }

    pub fn update(&self) {
        self.send(&PageMessage::Update);
    }

    fn watch(self, anchor: Option<Anchor>) {
        let is_positioner_mounted = self.is_positioner_mounted;
        let is_arrow_mounted = self.is_arrow_mounted;
        let is_ready = is_positioner_mounted();
        let arrow = is_arrow_mounted();
        let anchor_mark = anchor.and_then(|found| found.mark());
        if !is_ready {
            return;
        }
        self.open();
        let message = PageMessage::Watch {
            anchor: anchor_mark,
            arrow,
        };
        self.send(&message);
    }

    fn follow_options(self) {
        let mut has_followed = self.has_followed;
        let is_first = !*has_followed.peek();
        if is_first {
            has_followed.set(true);
            return;
        }
        self.update();
    }

    fn open(self) {
        let is_open = self.script.peek().is_some();
        if is_open {
            return;
        }
        let mark = self.number.to_string();
        let source = SCRIPT.replace(MARK_SLOT, &mark);
        let script = document::eval(&source);
        let mut stored = self.script;
        stored.set(Some(script));
        spawn(listen(self, script));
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

    fn set_position(self, placed: Position) {
        let mut position = self.position;
        let is_same = position.peek().as_ref() == Some(&placed);
        if is_same {
            return;
        }
        position.set(Some(placed));
    }
}

pub fn use_anchor_position(options: PositionerOptions, anchor: Option<Anchor>) -> AnchorPosition {
    let number = use_hook(next_positioner_number);
    let is_positioner_mounted = use_signal(|| false);
    let is_arrow_mounted = use_signal(|| false);
    let mut latest = use_hook(|| CopyValue::new(options));
    latest.set(options);
    let position = use_signal(|| None);
    let script = use_hook(|| CopyValue::new(None));
    let has_followed = use_hook(|| CopyValue::new(false));
    let anchored = AnchorPosition {
        number,
        is_positioner_mounted,
        is_arrow_mounted,
        options: latest,
        position,
        script,
        has_followed,
    };
    let watch = use_reactive((&anchor,), move |(anchor,)| anchored.watch(anchor));
    use_effect(watch);
    let follow = use_reactive((&options,), move |_| anchored.follow_options());
    use_effect(follow);
    use_drop(move || anchored.close());
    anchored
}

async fn listen(anchored: AnchorPosition, mut script: Eval) {
    let mut run: Option<PositionRun> = None;
    let mut latest: Option<Measures> = None;
    loop {
        let received = script.recv::<ScriptMessage>().await;
        let message = match received {
            Ok(message) => message,
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        };
        match message {
            ScriptMessage::Start { measures } => {
                let measures = Measures::from(measures);
                let options = *anchored.options.peek();
                run = Some(PositionRun::new(options, measures));
                latest = Some(measures);
            }
            ScriptMessage::Resume { measures } => {
                if let Some(measured) = measures {
                    latest = Some(Measures::from(measured));
                }
                let Some(current) = run.as_mut() else {
                    continue;
                };
                let Some(measures) = latest else {
                    continue;
                };
                current.resume(measures);
            }
        }
        let Some(current) = run.as_mut() else {
            continue;
        };
        let step = current.step();
        match step {
            RunStep::Apply(vars) => {
                let vars = vars_of(&vars);
                anchored.send(&PageMessage::Vars { vars });
            }
            RunStep::Done(position) => {
                run = None;
                anchored.set_position(position);
                anchored.send(&PageMessage::Done);
            }
        }
    }
}

fn vars_of(vars: &PositionerVars) -> Vec<(&'static str, String)> {
    let properties = vars.properties();
    properties.into_iter().collect()
}

fn mark_once_mounted(number: u64, is_mounted: Signal<bool>) -> Option<String> {
    let has_mounted = is_mounted();
    if !has_mounted {
        return None;
    }
    let value = number.to_string();
    Some(value)
}

fn next_anchor_number() -> u64 {
    NEXT_ANCHOR.fetch_add(1, Ordering::Relaxed)
}

fn next_positioner_number() -> u64 {
    NEXT_POSITIONER.fetch_add(1, Ordering::Relaxed)
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum PageMessage {
    Watch { anchor: Option<String>, arrow: bool },
    Update,
    Vars { vars: Vec<(&'static str, String)> },
    Done,
    Close,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum ScriptMessage {
    Start { measures: MeasuresMessage },
    Resume { measures: Option<MeasuresMessage> },
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
struct MeasuresMessage {
    anchor: RectMessage,
    positioner: SizeMessage,
    positioner_client: SizeMessage,
    arrow: Option<ArrowMessage>,
    frame: FrameMessage,
    boundary: RectMessage,
    anchor_boundary: RectMessage,
    container: SizeMessage,
    has_transition: bool,
    rtl: bool,
    device_pixel_ratio: f64,
}

#[derive(Clone, Copy, Deserialize)]
pub(crate) struct RectMessage {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

#[derive(Clone, Copy, Deserialize)]
struct SizeMessage {
    width: f64,
    height: f64,
}

#[derive(Clone, Copy, Deserialize)]
struct ArrowMessage {
    size: SizeMessage,
    client: SizeMessage,
    drawn: SizeMessage,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
struct FrameMessage {
    origin_x: f64,
    origin_y: f64,
    scale_x: f64,
    scale_y: f64,
}

impl From<RectMessage> for Rect {
    fn from(rect: RectMessage) -> Self {
        Rect {
            x: rect.x,
            y: rect.y,
            width: rect.width,
            height: rect.height,
        }
    }
}

impl From<SizeMessage> for Size {
    fn from(size: SizeMessage) -> Self {
        Size {
            width: size.width,
            height: size.height,
        }
    }
}

impl From<ArrowMessage> for ArrowMeasures {
    fn from(arrow: ArrowMessage) -> Self {
        ArrowMeasures {
            size: arrow.size.into(),
            client: arrow.client.into(),
            drawn: arrow.drawn.into(),
        }
    }
}

impl From<FrameMessage> for Frame {
    fn from(frame: FrameMessage) -> Self {
        Frame {
            origin_x: frame.origin_x,
            origin_y: frame.origin_y,
            scale_x: frame.scale_x,
            scale_y: frame.scale_y,
        }
    }
}

impl From<MeasuresMessage> for Measures {
    fn from(measures: MeasuresMessage) -> Self {
        let arrow = measures.arrow.map(ArrowMeasures::from);
        Measures {
            anchor: measures.anchor.into(),
            positioner: measures.positioner.into(),
            positioner_client: measures.positioner_client.into(),
            arrow,
            frame: measures.frame.into(),
            boundary: measures.boundary.into(),
            anchor_boundary: measures.anchor_boundary.into(),
            container: measures.container.into(),
            has_transition: measures.has_transition,
            rtl: measures.rtl,
            device_pixel_ratio: measures.device_pixel_ratio,
        }
    }
}
