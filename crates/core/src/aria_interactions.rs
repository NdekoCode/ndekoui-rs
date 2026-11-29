//! React Aria's interaction states without the page: the input modality
//! that decides whether focus shows a ring ([`ModalityTracker`]), presses
//! with a pointer, the keyboard or a screen reader ([`PressTracker`]) and
//! hovers ([`HoverTracker`]). The flavours feed them the page's events and
//! run the callbacks they return; these give React Aria Components'
//! `data-focus-visible`, `data-pressed` and `data-hovered`.
//!
//! Ported from `react-aria` 3.53.1 (`useFocusVisible`, `usePress`,
//! `useHover`), Apache License 2.0, Copyright 2019 Adobe.
//! THIRD_PARTY_NOTICES.md holds the notice.

/// How the page was last used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modality {
    /// Keys.
    Keyboard,
    /// A mouse, a pen or a finger.
    Pointer,
    /// A screen reader or a script.
    Virtual,
}

/// The page's input modality, shared by every part (`useFocusVisible`'s
/// globals). Focus shows a ring unless the page was last used with a
/// pointer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModalityTracker {
    /// The last modality, none before any input.
    pub current: Option<Modality>,
    has_event_before_focus: bool,
    has_blurred_window_recently: bool,
}

/// A key event as the modality tracker reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModalityKey<'a> {
    /// `KeyboardEvent.key`.
    pub key: &'a str,
    /// Meta held.
    pub meta: bool,
    /// Alt held.
    pub alt: bool,
    /// Control held.
    pub ctrl: bool,
    /// The page runs on a Mac, where Alt types characters.
    pub is_mac: bool,
}

impl ModalityKey<'_> {
    /// Whether the key moves the modality to the keyboard: not a modifier
    /// alone, nor a shortcut with Meta, Control or, off the Mac, Alt.
    fn is_valid(&self) -> bool {
        let is_alt_shortcut = self.alt && !self.is_mac;
        let has_shortcut_modifier = self.meta || is_alt_shortcut || self.ctrl;
        let is_modifier_key = matches!(self.key, "Control" | "Shift" | "Meta");
        let is_shortcut = has_shortcut_modifier || is_modifier_key;
        !is_shortcut
    }
}

/// The `<input>` types that take no typed text (`nonTextInputTypes`).
const NON_TEXT_INPUT_TYPES: [&str; 9] = [
    "checkbox", "radio", "range", "color", "file", "image", "button", "submit", "reset",
];

/// The keys that still show a focus ring when the focus is in a text input
/// (`FOCUS_VISIBLE_INPUT_KEYS`).
const TEXT_INPUT_RING_KEYS: [&str; 2] = ["Tab", "Escape"];

/// What holds the page's focus when a key goes down or up, as React Aria
/// reads `document.activeElement`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActiveElement<'a> {
    /// The `type` of an `<input>`, none for another element.
    pub input_type: Option<&'a str>,
    /// A `<textarea>`, or an element whose content is editable.
    pub edits_text: bool,
}

impl ActiveElement<'_> {
    /// Whether the element takes typed text.
    pub fn takes_text(&self) -> bool {
        let is_text_input = self.input_type.is_some_and(is_text_input_type);
        is_text_input || self.edits_text
    }
}

/// Whether an `<input>` of this `type` takes typed text.
pub fn is_text_input_type(input_type: &str) -> bool {
    !NON_TEXT_INPUT_TYPES.contains(&input_type)
}

/// Whether a key that moved the modality to the keyboard reaches the
/// focused parts' rings (`isKeyboardFocusEvent`). A key typed into a text
/// input, other than Tab or Escape, leaves them as they are: typing does
/// not show a ring that a pointer hid.
pub fn key_reaches_rings(key: &str, active: ActiveElement<'_>) -> bool {
    let takes_text = active.takes_text();
    if !takes_text {
        return true;
    }
    TEXT_INPUT_RING_KEYS.contains(&key)
}

impl ModalityTracker {
    /// Whether focus shows a ring now.
    pub fn is_focus_visible(&self) -> bool {
        self.current != Some(Modality::Pointer)
    }

    /// A key went down or up. Returns the modality when it changed hands to
    /// the keyboard, which focused parts listen to.
    pub fn key(&mut self, key: ModalityKey<'_>) -> Option<Modality> {
        self.has_event_before_focus = true;
        if !key.is_valid() {
            return None;
        }
        self.current = Some(Modality::Keyboard);
        Some(Modality::Keyboard)
    }

    /// A pointer went down, moved or went up. Returns the modality for a
    /// press, which focused parts listen to.
    pub fn pointer(&mut self, is_down: bool) -> Option<Modality> {
        self.current = Some(Modality::Pointer);
        if !is_down {
            return None;
        }
        self.has_event_before_focus = true;
        Some(Modality::Pointer)
    }

    /// A click came from a screen reader or a script.
    pub fn virtual_click(&mut self) {
        self.has_event_before_focus = true;
        self.current = Some(Modality::Virtual);
    }

    /// The part is about to call `focus()` itself, which React Aria counts
    /// as an event before focus.
    pub fn focus_call(&mut self) {
        self.has_event_before_focus = true;
    }

    /// An element of the page took the focus. A focus with no key, pointer
    /// or call before it came from a screen reader: returns that modality,
    /// which focused parts listen to.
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

    /// The window took the focus back.
    pub fn window_focus(&mut self) {
        self.has_blurred_window_recently = true;
    }

    /// The window lost the focus.
    pub fn window_blur(&mut self) {
        self.has_event_before_focus = false;
        self.has_blurred_window_recently = true;
    }
}

/// What pressed a part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PressPointer {
    /// A mouse.
    Mouse,
    /// A pen.
    Pen,
    /// A finger.
    Touch,
    /// Enter or Space.
    Keyboard,
    /// A screen reader or a script.
    Virtual,
}

impl PressPointer {
    /// The pointer of `PointerEvent.pointerType`.
    pub fn from_pointer_type(pointer_type: &str) -> Self {
        match pointer_type {
            "pen" => Self::Pen,
            "touch" => Self::Touch,
            _ => Self::Mouse,
        }
    }
}

/// A press callback for the part to run, in the order returned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PressCallback {
    /// `onPressStart`; the part shows pressed.
    Start(PressPointer),
    /// `onPressUp`: released over the part.
    Up(PressPointer),
    /// `onPressEnd`; the part stops showing pressed.
    End(PressPointer),
    /// `onPress`: a whole press on the part.
    Press(PressPointer),
}

/// The callbacks an event led to, and whether the event stops there.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PressResponse {
    /// The callbacks to run, in order.
    pub callbacks: Vec<PressCallback>,
    /// The event stops propagating.
    pub stops: bool,
    /// The default action is prevented.
    pub prevents_default: bool,
    /// The part listens to the page for the release (`pointerup` and
    /// `pointercancel`, or `keyup`).
    pub listens_for_release: bool,
    /// The part stops listening to the page.
    pub stops_listening: bool,
    /// The pointer went up over the part: the press waits for the click
    /// that follows, and the part clicks itself when none comes within
    /// [`CLICK_WAIT_MS`].
    pub awaits_click: bool,
}

/// How long a press released over its part waits for the browser's click
/// before the part clicks itself, in milliseconds.
pub const CLICK_WAIT_MS: u64 = 80;

/// One part's press (`usePress`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PressTracker {
    is_pressed: bool,
    is_over_target: bool,
    did_fire_press_start: bool,
    pointer: Option<PressPointer>,
    active_pointer_id: Option<i32>,
}

/// What `isVirtualPointerEvent` reads of a pointer event.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointerShape<'a> {
    /// `PointerEvent.width`.
    pub width: f64,
    /// `PointerEvent.height`.
    pub height: f64,
    /// `PointerEvent.pressure`.
    pub pressure: f32,
    /// `UIEvent.detail`.
    pub detail: i32,
    /// `PointerEvent.pointerType`.
    pub pointer_type: &'a str,
}

/// Whether a pointer event came from a screen reader
/// (`isVirtualPointerEvent`): a pointer of no size off Android, or
/// TalkBack's one-pixel mouse that presses nothing.
pub fn is_virtual_pointer(shape: PointerShape<'_>, is_android: bool) -> bool {
    let has_no_size = shape.width == 0.0 && shape.height == 0.0;
    let is_sizeless = has_no_size && !is_android;
    let is_one_pixel = shape.width == 1.0 && shape.height == 1.0;
    let presses_nothing = shape.pressure == 0.0 && shape.detail == 0;
    let is_mouse = shape.pointer_type == "mouse";
    let is_talkback = is_one_pixel && presses_nothing && is_mouse;
    is_sizeless || is_talkback
}

/// What `isVirtualClick` reads of a click.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClickShape<'a> {
    /// `UIEvent.detail`: 0 for a click no pointer made.
    pub detail: i32,
    /// `PointerEvent.pointerType`, empty when the click carries none.
    pub pointer_type: &'a str,
    /// `MouseEvent.buttons`.
    pub buttons: u16,
    /// Firefox's `mozInputSource`, when the browser has it.
    pub moz_input_source: Option<f64>,
    /// `Event.isTrusted`.
    pub is_trusted: bool,
}

/// Whether a click came from a screen reader or a script
/// (`isVirtualClick`).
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

/// Whether a press key's default action is prevented on a part that is a
/// `div` or a `type="button"` button: always, but Enter on a Mac, which
/// opens the context menu there (`shouldPreventDefaultKeyboard`).
pub fn prevents_key_default(key: &str, is_mac: bool) -> bool {
    let is_mac_enter = is_mac && key == "Enter";
    !is_mac_enter
}

/// Whether `key` presses a button: Enter or Space.
pub fn is_press_key(key: &str, code: &str) -> bool {
    let is_enter = key == "Enter";
    let is_space_key = matches!(key, " " | "Spacebar");
    let is_space_code = code == "Space";
    is_enter || is_space_key || is_space_code
}

impl PressTracker {
    /// Whether the part shows pressed (`isPressed`, `data-pressed`).
    pub fn shows_pressed(&self) -> bool {
        self.did_fire_press_start
    }

    /// Whether a press is under way, shown or not.
    pub fn is_pressed(&self) -> bool {
        self.is_pressed
    }

    /// `triggerPressStart`: whether the event stops.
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

    /// `triggerPressEnd`.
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

    /// `triggerPressUp`.
    fn up(pointer: PressPointer, is_disabled: bool, callbacks: &mut Vec<PressCallback>) {
        if is_disabled {
            return;
        }
        callbacks.push(PressCallback::Up(pointer));
    }

    /// Drops the press under way (`cancel`): pointer cancelled, left with
    /// `shouldCancelOnPointerExit`, released elsewhere, or the part was
    /// disabled.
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

    /// A pointer went down on the part. `is_virtual` tells a screen
    /// reader's pointer (`isVirtualPointerEvent`).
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

    /// The pressing pointer came back over the part.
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

    /// The pressing pointer left the part.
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

    /// A pointer went up on the part while no press of its own is under
    /// way: a press that began elsewhere ends here.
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

    /// The pressing pointer went up anywhere on the page. Released over the
    /// part, the press waits for the click that follows; elsewhere it is
    /// cancelled.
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

    /// A click reached the part. `is_virtual` tells a screen reader's or a
    /// script's click (`isVirtualClick`).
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

    /// Enter or Space went down on the part (`is_press_key`).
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

    /// Enter or Space went up anywhere on the page while the part listened.
    /// `is_on_part` tells whether the key went up on the part.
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

/// One part's hover (`useHover`): a mouse or a pen over it, never a
/// finger.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HoverTracker {
    /// The part shows hovered (`data-hovered`).
    pub is_hovered: bool,
}

impl HoverTracker {
    /// A pointer came over the part. `ignores_mouse` is set for half a
    /// second after a touch, whose emulated mouse events do not hover.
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

    /// The pointer left the part, or went over something outside it.
    /// Returns whether the hover ended; a disabled part ends its hover
    /// through [`HoverTracker::disable`] instead.
    pub fn pointer_leave(&mut self, pointer_type: &str, is_disabled: bool) -> bool {
        if is_disabled {
            return false;
        }
        self.end(pointer_type)
    }

    /// The part was disabled: its hover ends. Returns whether it did.
    pub fn disable(&mut self, pointer_type: &str) -> bool {
        self.end(pointer_type)
    }

    /// `triggerHoverEnd`.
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
