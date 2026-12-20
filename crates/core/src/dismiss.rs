const ESCAPE: &str = "Escape";
const PRIMARY_BUTTON: i16 = 0;
const MOUSE: &str = "mouse";
const TOUCH: &str = "touch";
const PEN: &str = "pen";
const TOUCH_END_DISTANCE: f64 = 5.0;
const TOUCH_MOVE_DISTANCE: f64 = 10.0;

pub const TOUCH_EXPIRY_MS: i32 = 1000;

// NOTE: Safari sends `compositionend` before the `keydown` it ends.
pub const WEBKIT_COMPOSITION_END_MS: i32 = 5;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PressMode {
    #[default]
    Sloppy,
    Intentional,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OutsidePressEvents {
    pub mouse: PressMode,
    pub touch: PressMode,
}

impl OutsidePressEvents {
    pub const fn all(mode: PressMode) -> Self {
        Self {
            mouse: mode,
            touch: mode,
        }
    }

    pub fn for_pointer(self, pointer: PointerKind) -> PressMode {
        let is_touch = pointer == PointerKind::Touch;
        if is_touch {
            return self.touch;
        }
        self.mouse
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PointerKind {
    #[default]
    Unknown,
    Mouse,
    Touch,
    Pen,
}

impl PointerKind {
    pub fn of_pointer_type(pointer_type: &str) -> Self {
        match pointer_type {
            MOUSE => Self::Mouse,
            TOUCH => Self::Touch,
            PEN => Self::Pen,
            _ => Self::Unknown,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PressKind {
    PointerDown,
    MouseDown,
    Click,
    TouchMove,
    TouchEnd,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OutsidePress {
    pub kind: PressKind,
    pub is_inside: bool,
    pub is_on_trigger: bool,
    pub is_on_scrollbar: bool,
    pub detail: i32,
    pub is_virtual: bool,
    pub is_allowed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PressEnding {
    pub is_cancel: bool,
    pub is_inside: bool,
    pub is_allowed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PressEnd {
    Nothing,
    SuppressNextClick,
    SuppressBriefly(u32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct TouchPress {
    start_x: f64,
    start_y: f64,
    closes_on_end: bool,
    closes_on_mouse_down: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DismissTracker {
    pointer: PointerKind,
    press_started_inside: bool,
    press_start_prevented: bool,
    saw_press_while_open: bool,
    suppress_next_click: bool,
    suppression: u32,
    is_composing: bool,
    composition: u32,
    touch: Option<TouchPress>,
    touch_count: u32,
}

impl DismissTracker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn close(&mut self) {
        *self = Self::new();
    }

    pub fn pointer(&self) -> PointerKind {
        self.pointer
    }

    pub fn mode(&self, events: OutsidePressEvents) -> PressMode {
        events.for_pointer(self.pointer)
    }

    pub fn pointer_captured(&mut self, button: i16, pointer: PointerKind) {
        self.end_touch_expiry();
        let is_primary = button == PRIMARY_BUTTON;
        if is_primary {
            self.saw_press_while_open = true;
        }
        self.pointer = pointer;
    }

    pub fn mouse_captured(&mut self) -> bool {
        self.end_touch_expiry();
        let Some(touch) = self.touch else {
            return true;
        };
        touch.closes_on_mouse_down
    }

    pub fn click_captured(&mut self) {
        self.end_touch_expiry();
    }

    pub fn touch_captured(&mut self) {
        self.pointer = PointerKind::Touch;
    }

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

    pub fn inside_press_prevented(&mut self) {
        if self.press_started_inside {
            self.press_start_prevented = true;
        }
    }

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

    pub fn composition_started(&mut self) {
        self.composition += 1;
        self.is_composing = true;
    }

    pub fn composition_ended(&mut self) -> u32 {
        self.composition += 1;
        self.is_composing = true;
        self.composition
    }

    pub fn composition_settled(&mut self, composition: u32) {
        let is_current = composition == self.composition;
        if is_current {
            self.is_composing = false;
        }
    }

    pub fn escape_closes(&self, key: &str, is_composing: bool, listens: bool) -> bool {
        let is_escape = key == ESCAPE;
        let composes = self.is_composing || is_composing;
        listens && is_escape && !composes
    }
}

fn checks_pointer_down(mode: PressMode, pointer: PointerKind, is_inside: bool) -> bool {
    let is_sloppy = mode == PressMode::Sloppy;
    let is_touch = pointer == PointerKind::Touch;
    is_sloppy && !is_touch && !is_inside
}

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
