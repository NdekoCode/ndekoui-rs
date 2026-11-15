//! The dismissal of Base UI 1.9.0's popups, without a DOM: when the Escape
//! key or a press outside closes a popup, as Floating UI's `useDismiss`
//! decides it inside Base UI. The flavours listen to the page while the
//! popup is open and read each event's target; a `DismissTracker` keeps the
//! press in progress and answers whether each event closes the popup.
//!
//! A press outside closes in one of two ways, chosen for each kind of
//! pointer: sloppy, as soon as it starts, or intentional, on the click that
//! ends it, and only when it neither started inside the popup nor began
//! before the popup opened.

const ESCAPE: &str = "Escape";
const PRIMARY_BUTTON: i16 = 0;
const MOUSE: &str = "mouse";
const TOUCH: &str = "touch";
const PEN: &str = "pen";
/// A touch that has moved this far, in pixels, closes when it ends.
const TOUCH_END_DISTANCE: f64 = 5.0;
/// A touch that moves this far, in pixels, closes at once.
const TOUCH_MOVE_DISTANCE: f64 = 10.0;

/// After this long, in milliseconds, a touch that started outside no longer
/// closes the popup when it ends.
pub const TOUCH_EXPIRY_MS: i32 = 1000;

/// How long WebKit keeps a composition going after `compositionend`, in
/// milliseconds: Safari sends that event before the `keydown` it ends.
pub const WEBKIT_COMPOSITION_END_MS: i32 = 5;

/// How a press outside the popup closes it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PressMode {
    /// As soon as the press starts.
    #[default]
    Sloppy,
    /// On the click that ends a press which started outside, after the
    /// popup opened.
    Intentional,
}

/// The press mode for each kind of pointer, as Base UI's
/// `outsidePressEvent` gives it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OutsidePressEvents {
    /// For a mouse, a pen, or a pointer the page has not named.
    pub mouse: PressMode,
    /// For a finger.
    pub touch: PressMode,
}

impl OutsidePressEvents {
    /// One mode for every pointer.
    pub const fn all(mode: PressMode) -> Self {
        Self {
            mouse: mode,
            touch: mode,
        }
    }

    /// The mode for a pointer.
    pub fn for_pointer(self, pointer: PointerKind) -> PressMode {
        let is_touch = pointer == PointerKind::Touch;
        if is_touch {
            return self.touch;
        }
        self.mouse
    }
}

/// The pointer of the press in progress.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PointerKind {
    /// None seen yet, or a pointer the page does not name.
    #[default]
    Unknown,
    /// A mouse.
    Mouse,
    /// A finger.
    Touch,
    /// A pen.
    Pen,
}

impl PointerKind {
    /// The pointer of a pointer event's `pointerType`.
    pub fn of_pointer_type(pointer_type: &str) -> Self {
        match pointer_type {
            MOUSE => Self::Mouse,
            TOUCH => Self::Touch,
            PEN => Self::Pen,
            _ => Self::Unknown,
        }
    }
}

/// The event a press outside reaches its target with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PressKind {
    /// A `pointerdown`.
    PointerDown,
    /// A `mousedown`, which also follows a touch.
    MouseDown,
    /// A `click`.
    Click,
    /// A `touchmove` that went far enough.
    TouchMove,
    /// A `touchend` after a touch that moved.
    TouchEnd,
}

/// What the page says about an event that reached its target, for the
/// popup to decide whether it closes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OutsidePress {
    /// The event.
    pub kind: PressKind,
    /// Whether the target is inside the popup, its trigger, or a popup
    /// opened from it.
    pub is_inside: bool,
    /// Whether the target is another trigger of the popup.
    pub is_on_trigger: bool,
    /// Whether the press landed on a scrollbar of its target.
    pub is_on_scrollbar: bool,
    /// The click count: 0 for a click from a key or assistive technology.
    pub detail: i32,
    /// Whether the click is virtual, made by a key or assistive technology.
    pub is_virtual: bool,
    /// The popup's own answer for this target, such as a modal dialog that
    /// closes only on its backdrop.
    pub is_allowed: bool,
}

/// A press that ends: `pointerup`, `mouseup` or `pointercancel`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PressEnding {
    /// Whether it is a `pointercancel`, which no click follows.
    pub is_cancel: bool,
    /// Whether its target is inside the popup or a popup opened from it.
    pub is_inside: bool,
    /// The popup's own answer for its target.
    pub is_allowed: bool,
}

/// What ending a press asks of the part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PressEnd {
    /// Nothing.
    Nothing,
    /// The next click outside is the end of a press that started inside:
    /// it closes nothing.
    SuppressNextClick,
    /// The same, for one task only: call `brief_suppression_over` with the
    /// number given after a 0 ms timer, since a press whose start was
    /// prevented may send no click at all.
    SuppressBriefly(u32),
}

/// A touch that started outside the popup, in sloppy mode.
#[derive(Clone, Copy, Debug, PartialEq)]
struct TouchPress {
    start_x: f64,
    start_y: f64,
    closes_on_end: bool,
    closes_on_mouse_down: bool,
}

/// The press in progress and the keys being composed, for one open popup.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DismissTracker {
    pointer: PointerKind,
    press_started_inside: bool,
    press_start_prevented: bool,
    saw_press_while_open: bool,
    suppress_next_click: bool,
    /// Counts the suppressions, so a brief one's timer ends only its own.
    suppression: u32,
    is_composing: bool,
    /// Counts the compositions, so an end's timer settles only its own.
    composition: u32,
    touch: Option<TouchPress>,
    /// Counts the touches, so an expiry timer ends only its own.
    touch_count: u32,
}

impl DismissTracker {
    /// A tracker for a popup that has just opened.
    pub fn new() -> Self {
        Self::default()
    }

    /// The popup has closed: the session's press and keys are forgotten.
    pub fn close(&mut self) {
        *self = Self::new();
    }

    /// The pointer of the press in progress.
    pub fn pointer(&self) -> PointerKind {
        self.pointer
    }

    /// The press mode that applies to the press in progress.
    pub fn mode(&self, events: OutsidePressEvents) -> PressMode {
        events.for_pointer(self.pointer)
    }

    /// A `pointerdown` anywhere, seen by the document before its target.
    pub fn pointer_captured(&mut self, button: i16, pointer: PointerKind) {
        self.end_touch_expiry();
        let is_primary = button == PRIMARY_BUTTON;
        if is_primary {
            self.saw_press_while_open = true;
        }
        self.pointer = pointer;
    }

    /// A `mousedown` anywhere, seen by the document before its target:
    /// whether its target's check runs. A mouse event that follows a touch
    /// which can no longer close the popup is skipped.
    pub fn mouse_captured(&mut self) -> bool {
        self.end_touch_expiry();
        let Some(touch) = self.touch else {
            return true;
        };
        touch.closes_on_mouse_down
    }

    /// A `click` anywhere, seen by the document before its target.
    pub fn click_captured(&mut self) {
        self.end_touch_expiry();
    }

    /// A `touchstart` anywhere, seen by the document before its target.
    pub fn touch_captured(&mut self) {
        self.pointer = PointerKind::Touch;
    }

    /// A primary press that starts inside the popup.
    pub fn press_started_inside(&mut self, button: i16) {
        let is_primary = button == PRIMARY_BUTTON;
        if !is_primary {
            return;
        }
        if self.press_started_inside {
            return;
        }
        self.press_started_inside = true;
        self.press_start_prevented = false;
    }

    /// The press that started inside had its default action prevented.
    pub fn inside_press_prevented(&mut self) {
        if self.press_started_inside {
            self.press_start_prevented = true;
        }
    }

    /// A press ends, seen by the document.
    pub fn press_ended(&mut self, ending: PressEnding, events: OutsidePressEvents) -> PressEnd {
        if ending.is_cancel {
            self.saw_press_while_open = false;
        }
        if !self.press_started_inside {
            return PressEnd::Nothing;
        }
        let was_prevented = self.press_start_prevented;
        self.press_started_inside = false;
        self.press_start_prevented = false;
        let is_intentional = self.mode(events) == PressMode::Intentional;
        if !is_intentional {
            return PressEnd::Nothing;
        }
        if ending.is_cancel {
            return self.cancelled_press_end(was_prevented);
        }
        if ending.is_inside {
            return PressEnd::Nothing;
        }
        if was_prevented {
            return self.suppress_briefly();
        }
        if !ending.is_allowed {
            return PressEnd::Nothing;
        }
        self.suppression += 1;
        self.suppress_next_click = true;
        PressEnd::SuppressNextClick
    }

    fn cancelled_press_end(&mut self, was_prevented: bool) -> PressEnd {
        if was_prevented {
            return self.suppress_briefly();
        }
        PressEnd::Nothing
    }

    fn suppress_briefly(&mut self) -> PressEnd {
        self.suppression += 1;
        self.suppress_next_click = true;
        PressEnd::SuppressBriefly(self.suppression)
    }

    /// The task after a brief suppression has run.
    pub fn brief_suppression_over(&mut self, suppression: u32) {
        let is_current = suppression == self.suppression;
        if is_current {
            self.suppress_next_click = false;
        }
    }

    fn clear_suppression(&mut self) {
        self.suppression += 1;
        self.suppress_next_click = false;
    }

    /// A touch reaches its target: in sloppy mode, one that starts outside
    /// is followed. Gives the number to hand `touch_expired` after
    /// `TOUCH_EXPIRY_MS`.
    pub fn touch_started(
        &mut self,
        x: f64,
        y: f64,
        is_inside: bool,
        events: OutsidePressEvents,
    ) -> Option<u32> {
        let is_sloppy = self.mode(events) == PressMode::Sloppy;
        if !is_sloppy {
            return None;
        }
        if is_inside {
            return None;
        }
        self.touch_count += 1;
        self.touch = Some(TouchPress {
            start_x: x,
            start_y: y,
            closes_on_end: false,
            closes_on_mouse_down: true,
        });
        Some(self.touch_count)
    }

    /// The expiry timer of a touch has run.
    pub fn touch_expired(&mut self, touch: u32) {
        let is_current = touch == self.touch_count;
        if !is_current {
            return;
        }
        let Some(press) = self.touch.as_mut() else {
            return;
        };
        press.closes_on_end = false;
        press.closes_on_mouse_down = false;
    }

    fn end_touch_expiry(&mut self) {
        self.touch_count += 1;
    }

    /// A followed touch moves: whether to check it as a press outside,
    /// once it has moved far enough.
    pub fn touch_moved(
        &mut self,
        x: f64,
        y: f64,
        is_inside: bool,
        events: OutsidePressEvents,
    ) -> bool {
        let is_sloppy = self.mode(events) == PressMode::Sloppy;
        if !is_sloppy {
            return false;
        }
        if is_inside {
            return false;
        }
        let Some(press) = self.touch.as_mut() else {
            return false;
        };
        let distance = distance_between(press.start_x, press.start_y, x, y);
        let has_moved = distance > TOUCH_END_DISTANCE;
        if has_moved {
            press.closes_on_end = true;
        }
        let has_moved_far = distance > TOUCH_MOVE_DISTANCE;
        if !has_moved_far {
            return false;
        }
        self.touch = None;
        self.end_touch_expiry();
        true
    }

    /// A followed touch ends: whether to check it as a press outside, when
    /// it has moved.
    pub fn touch_ended(&mut self, is_inside: bool, events: OutsidePressEvents) -> bool {
        let is_sloppy = self.mode(events) == PressMode::Sloppy;
        if !is_sloppy {
            return false;
        }
        if is_inside {
            return false;
        }
        let Some(press) = self.touch.take() else {
            return false;
        };
        self.end_touch_expiry();
        press.closes_on_end
    }

    /// Whether an event that reached its target closes the popup.
    pub fn closes(&mut self, press: OutsidePress, events: OutsidePressEvents) -> bool {
        let mode = self.mode(events);
        let is_pointer_down = press.kind == PressKind::PointerDown;
        if is_pointer_down {
            let checks = checks_pointer_down(mode, self.pointer, press.is_inside);
            if !checks {
                return false;
            }
        }
        let ignores = ignores_event(mode, press.kind);
        if ignores {
            self.ignore(press);
            return false;
        }
        if press.is_on_trigger {
            return false;
        }
        if press.is_on_scrollbar {
            return false;
        }
        if press.is_inside {
            return false;
        }
        let is_intentional = mode == PressMode::Intentional;
        if is_intentional {
            let is_intended = self.is_intended_click(press);
            if !is_intended {
                return false;
            }
        }
        press.is_allowed
    }

    /// A press that starts outside clears what a press from inside left.
    fn ignore(&mut self, press: OutsidePress) {
        let is_click = press.kind == PressKind::Click;
        let starts_outside = !is_click && !press.is_inside;
        if starts_outside {
            self.clear_suppression();
        }
    }

    fn is_intended_click(&mut self, press: OutsidePress) -> bool {
        let has_count = press.detail != 0;
        let is_pointer_click = has_count && !press.is_virtual;
        let began_before_open = is_pointer_click && !self.saw_press_while_open;
        if began_before_open {
            return false;
        }
        if self.suppress_next_click {
            self.clear_suppression();
            return false;
        }
        true
    }

    /// A `compositionstart`: keys are being composed.
    pub fn composition_started(&mut self) {
        self.composition += 1;
        self.is_composing = true;
    }

    /// A `compositionend`. Gives the number to hand `composition_settled`
    /// after a timer: `WEBKIT_COMPOSITION_END_MS` in WebKit, 0 elsewhere.
    pub fn composition_ended(&mut self) -> u32 {
        self.composition += 1;
        self.is_composing = true;
        self.composition
    }

    /// The timer of a composition's end has run.
    pub fn composition_settled(&mut self, composition: u32) {
        let is_current = composition == self.composition;
        if is_current {
            self.is_composing = false;
        }
    }

    /// Whether a `keydown` closes the popup: Escape, outside a composition,
    /// while the popup listens to it.
    pub fn escape_closes(&self, key: &str, is_composing: bool, listens: bool) -> bool {
        let is_escape = key == ESCAPE;
        let composes = self.is_composing || is_composing;
        listens && is_escape && !composes
    }
}

/// Whether a `pointerdown` goes on to the checks: only in sloppy mode, for
/// a pointer other than a finger, which closes on its own events, and from
/// outside.
fn checks_pointer_down(mode: PressMode, pointer: PointerKind, is_inside: bool) -> bool {
    let is_sloppy = mode == PressMode::Sloppy;
    let is_touch = pointer == PointerKind::Touch;
    is_sloppy && !is_touch && !is_inside
}

/// Whether a mode skips an event: intentional mode waits for the click,
/// sloppy mode has closed before it.
fn ignores_event(mode: PressMode, kind: PressKind) -> bool {
    let is_click = kind == PressKind::Click;
    let waits_for_click = mode == PressMode::Intentional && !is_click;
    let has_closed_before = mode == PressMode::Sloppy && is_click;
    waits_for_click || has_closed_before
}

fn distance_between(start_x: f64, start_y: f64, x: f64, y: f64) -> f64 {
    let across = (x - start_x).abs();
    let down = (y - start_y).abs();
    across.hypot(down)
}
