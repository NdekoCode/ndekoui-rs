//! Anchored positioning for Dioxus: places a positioner next to its anchor
//! with `ndekoui_core::position`, and places it again while both are in
//! the page, as Base UI's positioner does with floating-ui's `autoUpdate`.
//!
//! A script reads the page as floating-ui 1.8.0's DOM platform does and
//! watches what can move the positioner, since Dioxus desktop and mobile
//! run Rust outside the webview. Rust runs the placement: the script
//! sends what it measures, sets the variables Rust asks for and measures
//! again. The anchor, the positioner and the arrow carry their marks once
//! they have mounted, so the script finds them and the server render has
//! none.
//!
//! ```ignore
//! let anchor = use_anchor();
//! let options = PositionerOptions {
//!     side: Side::Top,
//!     side_offset: 8.0,
//!     ..PositionerOptions::default()
//! };
//! let anchored = use_anchor_position(options, Some(anchor));
//! rsx! {
//!     button {
//!         "data-ndekoui-anchor": anchor.mark(),
//!         onmounted: move |event| anchor.on_mounted(event),
//!         "Save"
//!     }
//!     div {
//!         "data-ndekoui-positioner": anchored.positioner_mark(),
//!         onmounted: move |event| anchored.on_positioner_mounted(event),
//!         style: anchored.positioner_style(),
//!         opacity: anchored.positioner_opacity(),
//!         "data-side": anchored.side().as_str(),
//!         div {
//!             "data-ndekoui-arrow": anchored.arrow_mark(),
//!             onmounted: move |event| anchored.on_arrow_mounted(event),
//!             style: anchored.arrow_style(),
//!             top: anchored.arrow_top(),
//!             left: anchored.arrow_left(),
//!         }
//!     }
//! }
//! ```
//!
//! Dioxus keeps the inline properties a new `style` leaves out, so a
//! property that comes and goes is an attribute of its own, which Dioxus
//! takes off when it is `None`.
//!
//! An element that anchors two popups carries both marks in its
//! `data-ndekoui-anchor`, apart by a space.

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

/// The script that measures the page and watches it.
const SCRIPT: &str = include_str!("position.js");
/// Where the script takes the positioner's mark.
const MARK_SLOT: &str = "__MARK__";
/// The arrow's inline style, its place aside: Base UI's arrow sits at the
/// positioner's corner until the first placement.
const UNPLACED_ARROW_STYLE: &str = "position: absolute;";

/// The number of the next anchor, for its mark.
static NEXT_ANCHOR: AtomicU64 = AtomicU64::new(0);
/// The number of the next positioner, for its mark.
static NEXT_POSITIONER: AtomicU64 = AtomicU64::new(0);

/// An element popups anchor to: write `"data-ndekoui-anchor": anchor.mark()`
/// on it and hand its `onmounted` event to `on_mounted`.
#[derive(Clone, Copy, PartialEq)]
pub struct Anchor {
    number: u64,
    is_mounted: Signal<bool>,
}

impl Anchor {
    /// The number its mark carries.
    pub(crate) fn number(&self) -> u64 {
        self.number
    }

    /// The value of the element's `data-ndekoui-anchor` attribute, once it
    /// has mounted, so the server render matches React's.
    pub fn mark(&self) -> Option<String> {
        mark_once_mounted(self.number, self.is_mounted)
    }

    /// Give it the element's `onmounted` event.
    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }
}

/// An element popups can anchor to, such as a trigger.
pub fn use_anchor() -> Anchor {
    let number = use_hook(next_anchor_number);
    let is_mounted = use_signal(|| false);
    Anchor { number, is_mounted }
}

/// A positioner placed next to its anchor while both are in the page.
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
    /// The number the positioner's mark carries.
    pub(crate) fn number(&self) -> u64 {
        self.number
    }

    /// The value of the positioner's `data-ndekoui-positioner` attribute,
    /// once it has mounted.
    pub fn positioner_mark(&self) -> Option<String> {
        mark_once_mounted(self.number, self.is_positioner_mounted)
    }

    /// Give it the positioner's `onmounted` event.
    pub fn on_positioner_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_positioner_mounted;
        is_mounted.set(true);
    }

    /// The value of the arrow's `data-ndekoui-arrow` attribute, once it has
    /// mounted.
    pub fn arrow_mark(&self) -> Option<String> {
        mark_once_mounted(self.number, self.is_arrow_mounted)
    }

    /// Give it the arrow's `onmounted` event.
    pub fn on_arrow_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_arrow_mounted;
        is_mounted.set(true);
    }

    /// The last placement, once there is one.
    pub fn position(&self) -> Option<Position> {
        let position = self.position;
        position()
    }

    /// Whether the positioner has been placed: Base UI's `isPositioned`.
    pub fn is_positioned(&self) -> bool {
        self.position.read().is_some()
    }

    /// The positioner's inline style: unplaced until the first placement.
    /// Its opacity comes apart, from [`Self::positioner_opacity`].
    pub fn positioner_style(&self) -> String {
        let position = self.position.read();
        match position.as_ref() {
            Some(placed) => placed.positioner_style(),
            None => UNPLACED_POSITIONER_PLACE.to_string(),
        }
    }

    /// The positioner's `opacity`: see-through until the first placement.
    pub fn positioner_opacity(&self) -> Option<&'static str> {
        let is_placed = self.position.read().is_some();
        if is_placed {
            return None;
        }
        Some(UNPLACED_POSITIONER_OPACITY)
    }

    /// The arrow's inline style. Its `top` and `left` come apart, from
    /// [`Self::arrow_top`] and [`Self::arrow_left`].
    pub fn arrow_style(&self) -> String {
        UNPLACED_ARROW_STYLE.to_string()
    }

    /// The arrow's `top`, for a popup beside the anchor.
    pub fn arrow_top(&self) -> Option<String> {
        let position = self.position.read();
        let placed = position.as_ref()?;
        placed.arrow.top()
    }

    /// The arrow's `left`, for a popup above or below the anchor.
    pub fn arrow_left(&self) -> Option<String> {
        let position = self.position.read();
        let placed = position.as_ref()?;
        placed.arrow.left()
    }

    /// The side Base UI reports in `data-side`: the one asked for until the
    /// first placement.
    pub fn side(&self) -> Side {
        let position = self.position.read();
        match position.as_ref() {
            Some(placed) => placed.side,
            None => self.options.peek().side,
        }
    }

    /// The alignment Base UI reports in `data-align`.
    pub fn align(&self) -> Align {
        let position = self.position.read();
        match position.as_ref() {
            Some(placed) => placed.align,
            None => self.options.peek().align,
        }
    }

    /// Whether the anchor is out of view: Base UI's `data-anchor-hidden`.
    pub fn anchor_hidden(&self) -> bool {
        let position = self.position.read();
        position.as_ref().is_some_and(|placed| placed.anchor_hidden)
    }

    /// Whether the arrow sits off the popup's centre: Base UI's
    /// `data-uncentered`.
    pub fn arrow_uncentered(&self) -> bool {
        let position = self.position.read();
        position
            .as_ref()
            .is_some_and(|placed| placed.arrow.is_uncentered())
    }

    /// Places the positioner now.
    pub fn update(&self) {
        self.send(&PageMessage::Update);
    }

    /// Watches the anchor and the positioner once both carry their marks,
    /// and the arrow once it does.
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

    /// Places the positioner again when the options change, after the
    /// first watch has placed it.
    fn follow_options(self) {
        let mut has_followed = self.has_followed;
        let is_first = !*has_followed.peek();
        if is_first {
            has_followed.set(true);
            return;
        }
        self.update();
    }

    /// Starts the script, once the positioner carries its mark.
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

/// Places a positioner next to `anchor` while both are in the page, and
/// again whenever the page scrolls or resizes, the anchor or the
/// positioner changes size, the anchor moves, or the options change. Call
/// it in the part that draws the positioner: a positioner drawn again
/// starts unplaced, as Base UI's does.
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
    // Effects run once the page has the render, and never on the server.
    let watch = use_reactive((&anchor,), move |(anchor,)| anchored.watch(anchor));
    use_effect(watch);
    let follow = use_reactive((&options,), move |_| anchored.follow_options());
    use_effect(follow);
    use_drop(move || anchored.close());
    anchored
}

/// Runs the placements the script asks for, for as long as the
/// positioner lives.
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

/// What Rust tells the script.
#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum PageMessage {
    /// Watch the anchor with this mark, and the arrow when it is there.
    Watch { anchor: Option<String>, arrow: bool },
    /// Measure now.
    Update,
    /// Set these variables on the positioner and measure again.
    Vars { vars: Vec<(&'static str, String)> },
    /// The placement is done.
    Done,
    /// The positioner is gone.
    Close,
}

/// What the script tells Rust.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum ScriptMessage {
    /// A placement starts with these measures.
    Start { measures: MeasuresMessage },
    /// The variables are set: the measures again, or none when no
    /// variable changed.
    Resume { measures: Option<MeasuresMessage> },
}

/// What the script measures, as `Measures` holds it.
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

/// A rectangle the page measured.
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
