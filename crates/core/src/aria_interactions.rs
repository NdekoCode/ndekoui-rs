#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modality {
    Keyboard,
    Pointer,
    Virtual,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModalityTracker {
    pub current: Option<Modality>,
    has_event_before_focus: bool,
    has_blurred_window_recently: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModalityKey<'a> {
    pub key: &'a str,
    pub meta: bool,
    pub alt: bool,
    pub ctrl: bool,
    pub is_mac: bool,
}

impl ModalityKey<'_> {
    fn is_valid(&self) -> bool {
        let is_alt_shortcut = self.alt && !self.is_mac;
        let has_shortcut_modifier = self.meta || is_alt_shortcut || self.ctrl;
        let is_modifier_key = matches!(self.key, "Control" | "Shift" | "Meta");
        let is_shortcut = has_shortcut_modifier || is_modifier_key;
        !is_shortcut
    }
}

const NON_TEXT_INPUT_TYPES: [&str; 9] = [
    "checkbox", "radio", "range", "color", "file", "image", "button", "submit", "reset",
];

const TEXT_INPUT_RING_KEYS: [&str; 2] = ["Tab", "Escape"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActiveElement<'a> {
    pub input_type: Option<&'a str>,
    pub edits_text: bool,
}

impl ActiveElement<'_> {
    pub fn takes_text(&self) -> bool {
        let is_text_input = self.input_type.is_some_and(is_text_input_type);
        is_text_input || self.edits_text
    }
}

pub fn is_text_input_type(input_type: &str) -> bool {
    !NON_TEXT_INPUT_TYPES.contains(&input_type)
}

pub fn key_reaches_rings(key: &str, active: ActiveElement<'_>) -> bool {
    let takes_text = active.takes_text();
    if !takes_text {
        return true;
    }
    TEXT_INPUT_RING_KEYS.contains(&key)
}

impl ModalityTracker {
    pub fn is_focus_visible(&self) -> bool {
        self.current != Some(Modality::Pointer)
    }

    pub fn key(&mut self, key: ModalityKey<'_>) -> Option<Modality> {
        self.has_event_before_focus = true;
        if !key.is_valid() {
            return None;
        }
        self.current = Some(Modality::Keyboard);
        Some(Modality::Keyboard)
    }

    pub fn pointer(&mut self, is_down: bool) -> Option<Modality> {
        self.current = Some(Modality::Pointer);
        if !is_down {
            return None;
        }
        self.has_event_before_focus = true;
        Some(Modality::Pointer)
    }

    pub fn virtual_click(&mut self) {
        self.has_event_before_focus = true;
        self.current = Some(Modality::Virtual);
    }

    pub fn focus_call(&mut self) {
        self.has_event_before_focus = true;
    }

    pub fn element_focus(&mut self) -> Option<Modality> {
        let came_unannounced = !self.has_event_before_focus && !self.has_blurred_window_recently;
        self.has_event_before_focus = false;
        self.has_blurred_window_recently = false;
        if !came_unannounced {
            return None;
        }
        self.current = Some(Modality::Virtual);
        Some(Modality::Virtual)
    }

    pub fn window_focus(&mut self) {
        self.has_blurred_window_recently = true;
    }

    pub fn window_blur(&mut self) {
        self.has_event_before_focus = false;
        self.has_blurred_window_recently = true;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PressPointer {
    Mouse,
    Pen,
    Touch,
    Keyboard,
    Virtual,
}

impl PressPointer {
    pub fn from_pointer_type(pointer_type: &str) -> Self {
        match pointer_type {
            "pen" => Self::Pen,
            "touch" => Self::Touch,
            _ => Self::Mouse,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PressCallback {
    Start(PressPointer),
    Up(PressPointer),
    End(PressPointer),
    Press(PressPointer),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PressResponse {
    pub callbacks: Vec<PressCallback>,
    pub stops: bool,
    pub prevents_default: bool,
    pub listens_for_release: bool,
    pub stops_listening: bool,
    pub awaits_click: bool,
}

pub const CLICK_WAIT_MS: u64 = 80;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PressTracker {
    is_pressed: bool,
    is_over_target: bool,
    did_fire_press_start: bool,
    pointer: Option<PressPointer>,
    active_pointer_id: Option<i32>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointerShape<'a> {
    pub width: f64,
    pub height: f64,
    pub pressure: f32,
    pub detail: i32,
    pub pointer_type: &'a str,
}

pub fn is_virtual_pointer(shape: PointerShape<'_>, is_android: bool) -> bool {
    let has_no_size = shape.width == 0.0 && shape.height == 0.0;
    let is_sizeless = has_no_size && !is_android;
    let is_one_pixel = shape.width == 1.0 && shape.height == 1.0;
    let presses_nothing = shape.pressure == 0.0 && shape.detail == 0;
    let is_mouse = shape.pointer_type == "mouse";
    let is_talkback = is_one_pixel && presses_nothing && is_mouse;
    is_sizeless || is_talkback
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClickShape<'a> {
    pub detail: i32,
    pub pointer_type: &'a str,
    pub buttons: u16,
    pub moz_input_source: Option<f64>,
    pub is_trusted: bool,
}

pub fn is_virtual_click(click: ClickShape<'_>, is_android: bool) -> bool {
    let is_firefox_reader = click.moz_input_source == Some(0.0) && click.is_trusted;
    if is_firefox_reader {
        return true;
    }
    let has_pointer_type = !click.pointer_type.is_empty();
    if is_android && has_pointer_type {
        return click.buttons == 1;
    }
    click.detail == 0 && !has_pointer_type
}

pub fn prevents_key_default(key: &str, is_mac: bool) -> bool {
    let is_mac_enter = is_mac && key == "Enter";
    !is_mac_enter
}

pub fn is_press_key(key: &str, code: &str) -> bool {
    let is_enter = key == "Enter";
    let is_space_key = matches!(key, " " | "Spacebar");
    let is_space_code = code == "Space";
    is_enter || is_space_key || is_space_code
}

impl PressTracker {
    pub fn shows_pressed(&self) -> bool {
        self.did_fire_press_start
    }

    pub fn is_pressed(&self) -> bool {
        self.is_pressed
    }

    fn start(
        &mut self,
        pointer: PressPointer,
        is_disabled: bool,
        callbacks: &mut Vec<PressCallback>,
    ) -> bool {
        let is_blocked = is_disabled || self.did_fire_press_start;
        if is_blocked {
            return false;
        }
        callbacks.push(PressCallback::Start(pointer));
        self.did_fire_press_start = true;
        true
    }

    fn end(
        &mut self,
        pointer: PressPointer,
        was_pressed: bool,
        is_disabled: bool,
        callbacks: &mut Vec<PressCallback>,
    ) {
        if !self.did_fire_press_start {
            return;
        }
        self.did_fire_press_start = false;
        callbacks.push(PressCallback::End(pointer));
        let completes = was_pressed && !is_disabled;
        if completes {
            callbacks.push(PressCallback::Press(pointer));
        }
    }

    fn up(pointer: PressPointer, is_disabled: bool, callbacks: &mut Vec<PressCallback>) {
        if is_disabled {
            return;
        }
        callbacks.push(PressCallback::Up(pointer));
    }

    pub fn cancel(&mut self, is_disabled: bool) -> PressResponse {
        let mut response = PressResponse::default();
        if !self.is_pressed {
            return response;
        }
        if let Some(pointer) = self.pointer {
            self.end(pointer, false, is_disabled, &mut response.callbacks);
        }
        self.is_pressed = false;
        self.is_over_target = false;
        self.active_pointer_id = None;
        self.pointer = None;
        response.stops_listening = true;
        response
    }

    pub fn pointer_down(
        &mut self,
        button: i16,
        pointer_id: i32,
        pointer_type: &str,
        is_virtual: bool,
        is_disabled: bool,
    ) -> PressResponse {
        let mut response = PressResponse::default();
        if button != 0 {
            return response;
        }
        if is_virtual {
            self.pointer = Some(PressPointer::Virtual);
            return response;
        }
        let pointer = PressPointer::from_pointer_type(pointer_type);
        self.pointer = Some(pointer);
        let mut stops = true;
        if !self.is_pressed {
            self.is_pressed = true;
            self.is_over_target = true;
            self.active_pointer_id = Some(pointer_id);
            stops = self.start(pointer, is_disabled, &mut response.callbacks);
            response.listens_for_release = true;
        }
        response.stops = stops;
        response
    }

    pub fn pointer_enter(&mut self, pointer_id: i32, is_disabled: bool) -> PressResponse {
        let mut response = PressResponse::default();
        let is_active = self.active_pointer_id == Some(pointer_id);
        let came_back = is_active && self.is_pressed && !self.is_over_target;
        if !came_back {
            return response;
        }
        let Some(pointer) = self.pointer else {
            return response;
        };
        self.is_over_target = true;
        self.start(pointer, is_disabled, &mut response.callbacks);
        response
    }

    pub fn pointer_leave(
        &mut self,
        pointer_id: i32,
        cancels_on_exit: bool,
        is_disabled: bool,
    ) -> PressResponse {
        let mut response = PressResponse::default();
        let is_active = self.active_pointer_id == Some(pointer_id);
        let left = is_active && self.is_pressed && self.is_over_target;
        if !left {
            return response;
        }
        let Some(pointer) = self.pointer else {
            return response;
        };
        self.is_over_target = false;
        self.end(pointer, false, is_disabled, &mut response.callbacks);
        if cancels_on_exit {
            let cancelled = self.cancel(is_disabled);
            response.callbacks.extend(cancelled.callbacks);
            response.stops_listening = cancelled.stops_listening;
        }
        response
    }

    pub fn pointer_up_here(
        &mut self,
        button: i16,
        pointer_type: &str,
        is_disabled: bool,
    ) -> PressResponse {
        let mut response = PressResponse::default();
        let is_virtual = self.pointer == Some(PressPointer::Virtual);
        let is_free = button == 0 && !self.is_pressed;
        if is_virtual || !is_free {
            return response;
        }
        let pointer = self
            .pointer
            .unwrap_or_else(|| PressPointer::from_pointer_type(pointer_type));
        Self::up(pointer, is_disabled, &mut response.callbacks);
        response
    }

    pub fn page_pointer_up(
        &mut self,
        pointer_id: i32,
        button: i16,
        is_over_part: bool,
        is_disabled: bool,
    ) -> PressResponse {
        let is_active = self.active_pointer_id == Some(pointer_id);
        let ends = is_active && self.is_pressed && button == 0;
        if !ends {
            return PressResponse::default();
        }
        self.is_over_target = false;
        if is_over_part {
            return PressResponse {
                awaits_click: true,
                ..PressResponse::default()
            };
        }
        self.cancel(is_disabled)
    }

    pub fn click(&mut self, button: i16, is_virtual: bool, is_disabled: bool) -> PressResponse {
        let mut response = PressResponse::default();
        if button != 0 {
            return response;
        }
        response.prevents_default = is_disabled;
        let mut stops = true;
        let is_virtual_press = self.pointer == Some(PressPointer::Virtual) || is_virtual;
        let is_keyboard = self.pointer == Some(PressPointer::Keyboard);
        let starts_and_ends = !self.is_pressed && is_virtual_press;
        let ends_pointer_press = self.is_pressed && !is_keyboard;
        if starts_and_ends {
            let pointer = PressPointer::Virtual;
            let stops_start = self.start(pointer, is_disabled, &mut response.callbacks);
            Self::up(pointer, is_disabled, &mut response.callbacks);
            self.end(pointer, true, is_disabled, &mut response.callbacks);
            stops = stops_start;
        } else if ends_pointer_press {
            let pointer = self.pointer.unwrap_or(PressPointer::Virtual);
            Self::up(pointer, is_disabled, &mut response.callbacks);
            self.end(pointer, true, is_disabled, &mut response.callbacks);
            self.is_over_target = false;
            let cancelled = self.cancel(is_disabled);
            response.callbacks.extend(cancelled.callbacks);
            response.stops_listening = true;
        }
        response.stops = stops;
        response
    }

    pub fn key_down(&mut self, is_repeat: bool, is_disabled: bool) -> PressResponse {
        let mut response = PressResponse {
            prevents_default: true,
            ..PressResponse::default()
        };
        let mut stops = true;
        let starts = !self.is_pressed && !is_repeat;
        if starts {
            self.is_pressed = true;
            self.pointer = Some(PressPointer::Keyboard);
            stops = self.start(PressPointer::Keyboard, is_disabled, &mut response.callbacks);
        }
        response.listens_for_release = starts;
        response.stops = stops;
        response
    }

    pub fn page_key_up(
        &mut self,
        is_repeat: bool,
        is_on_part: bool,
        is_disabled: bool,
    ) -> PressResponse {
        let mut response = PressResponse::default();
        let releases_here = !is_repeat && is_on_part && self.is_pressed;
        if releases_here {
            Self::up(PressPointer::Keyboard, is_disabled, &mut response.callbacks);
        }
        if !self.is_pressed {
            return response;
        }
        response.prevents_default = true;
        self.end(
            PressPointer::Keyboard,
            is_on_part,
            is_disabled,
            &mut response.callbacks,
        );
        response.stops_listening = true;
        self.is_pressed = false;
        response
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HoverTracker {
    pub is_hovered: bool,
}

impl HoverTracker {
    pub fn pointer_enter(
        &mut self,
        pointer_type: &str,
        ignores_mouse: bool,
        is_disabled: bool,
    ) -> bool {
        let is_emulated = ignores_mouse && pointer_type == "mouse";
        let is_touch = pointer_type == "touch";
        let is_blocked = is_emulated || is_disabled || is_touch || self.is_hovered;
        if is_blocked {
            return false;
        }
        self.is_hovered = true;
        true
    }

    pub fn pointer_leave(&mut self, pointer_type: &str, is_disabled: bool) -> bool {
        if is_disabled {
            return false;
        }
        self.end(pointer_type)
    }

    pub fn disable(&mut self, pointer_type: &str) -> bool {
        self.end(pointer_type)
    }

    fn end(&mut self, pointer_type: &str) -> bool {
        let is_touch = pointer_type == "touch";
        let is_unhovered = !self.is_hovered;
        if is_touch || is_unhovered {
            return false;
        }
        self.is_hovered = false;
        true
    }
}
