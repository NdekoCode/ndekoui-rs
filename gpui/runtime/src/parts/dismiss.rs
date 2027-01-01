//! Closes something on a press outside of it, or on Escape.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

use gpui::{
    App, Bounds, KeystrokeEvent, MouseButton, MouseDownEvent, MouseUpEvent, Pixels, Point,
    RenderOnce, Subscription, Window, canvas, px,
};
use ndekoui_core::dismiss::{DismissTracker, OutsidePress, PointerKind, PressEnding, PressKind};
pub use ndekoui_core::dismiss::{OutsidePressEvents, PressMode};
use ndekoui_core::popup::{CloseEvent, OpenChangeReason, is_virtual_click};

use crate::callback::Callback;
use crate::component;
use crate::component::Key;
use crate::prelude::*;

const KEY: &str = "key";
const POINTER: &str = "pointer";
const MOUSE: &str = "mouse";
const FOCUS: &str = "focus";
const TOUCH: &str = "touch";
const ESCAPE: &str = "Escape";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OutsidePressFilter {
    pub primary_only: bool,
    pub backdrop_ids: Option<Vec<String>>,
}

/// The ids are the ones given to `DismissPlace`.
#[derive(Clone, PartialEq)]
pub struct DismissOptions {
    pub open: bool,
    pub popup_id: Option<String>,
    pub trigger_ids: Vec<String>,
    pub tree_ids: Vec<String>,
    pub escape_key: bool,
    pub outside_press: bool,
    pub outside_press_events: OutsidePressEvents,
    pub filter: OutsidePressFilter,
    pub on_dismiss: Option<Callback<Dismissal>>,
}

impl DismissOptions {
    pub fn new() -> Self {
        Self {
            open: false,
            popup_id: None,
            trigger_ids: Vec::new(),
            tree_ids: Vec::new(),
            escape_key: true,
            outside_press: true,
            outside_press_events: OutsidePressEvents::all(PressMode::Sloppy),
            filter: OutsidePressFilter::default(),
            on_dismiss: None,
        }
    }
}

impl Default for DismissOptions {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CloseFacts {
    pub kind: String,
    pub detail: i32,
    pub pointer_type: String,
}

impl CloseFacts {
    fn of_key() -> Self {
        Self {
            kind: KEY.to_string(),
            ..Self::default()
        }
    }

    fn of_press(click_count: usize) -> Self {
        Self {
            kind: POINTER.to_string(),
            detail: i32::try_from(click_count).unwrap_or(i32::MAX),
            pointer_type: MOUSE.to_string(),
        }
    }

    pub fn close_event(&self) -> CloseEvent<'_> {
        match self.kind.as_str() {
            KEY => CloseEvent::Key,
            FOCUS => CloseEvent::Focus,
            POINTER => CloseEvent::Pointer {
                pointer_type: &self.pointer_type,
                is_virtual: is_virtual_click(self.detail, &self.pointer_type),
            },
            TOUCH => CloseEvent::Touch,
            MOUSE => CloseEvent::Mouse {
                detail: self.detail,
            },
            _ => CloseEvent::Other,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Dismissal {
    pub reason: OpenChangeReason,
    pub event: CloseFacts,
}

struct Place {
    id: String,
    bounds: Bounds<Pixels>,
}

thread_local! {
    static PLACES: RefCell<BTreeMap<usize, Place>> = const { RefCell::new(BTreeMap::new()) };
    static OPEN: RefCell<Vec<Dismiss>> = const { RefCell::new(Vec::new()) };
    static LAST_PLACE: Cell<usize> = const { Cell::new(0) };
}

fn is_on(id: &str, position: Point<Pixels>) -> bool {
    PLACES.with_borrow(|places| {
        let mut named = places.values().filter(|place| place.id == id);
        named.any(|place| place.bounds.contains(&position))
    })
}

fn is_on_any(ids: &[String], position: Point<Pixels>) -> bool {
    ids.iter().any(|id| is_on(id, position))
}

/// Several places can share an id, such as a control and the list that hangs from it: one of them
/// listens for all.
fn listens_for_id(number: usize, id: &str) -> bool {
    PLACES.with_borrow(|places| {
        let mut named = places.iter().filter(|(_, place)| place.id == id);
        let first = named.next();
        first.is_some_and(|(first, _)| *first == number)
    })
}

fn opened_on(id: &str) -> Vec<Dismiss> {
    OPEN.with_borrow(|open| {
        let on_id = open.iter().filter(|dismiss| dismiss.popup_is(id));
        on_id.copied().collect()
    })
}

/// Goes in the popup of `use_dismiss`, or in its trigger, as one of its children: what is under
/// the box of its parent is inside.
pub struct DismissPlace {
    key: Key,
    id: Option<String>,
}

component!(DismissPlace);

impl DismissPlace {
    #[track_caller]
    pub fn new(id: impl Into<Option<String>>) -> Self {
        Self {
            key: Key::here(),
            id: id.into(),
        }
    }
}

impl RenderOnce for DismissPlace {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let number = use_hook(window, cx, next_place);
        use_drop(window, cx, move || {
            PLACES.with_borrow_mut(|places| places.remove(&number));
        });
        let id = self.id.unwrap_or_default();
        let measured_id = id.clone();
        canvas(
            move |bounds, _, _| {
                let place = Place {
                    id: measured_id,
                    bounds,
                };
                PLACES.with_borrow_mut(|places| places.insert(number, place));
            },
            move |_, (), window, _| listen_for(number, id, window),
        )
        .absolute()
        .inset(px(0.0))
    }
}

fn next_place() -> usize {
    let number = LAST_PLACE.get() + 1;
    LAST_PLACE.set(number);
    number
}

fn listen_for(number: usize, id: String, window: &mut Window) {
    let pressed_id = id.clone();
    window.on_mouse_event(move |event: &MouseDownEvent, phase, _, _| {
        let is_ours = phase.capture() && listens_for_id(number, &pressed_id);
        if !is_ours {
            return;
        }
        for dismiss in opened_on(&pressed_id) {
            dismiss.press(event);
        }
    });
    window.on_mouse_event(move |event: &MouseUpEvent, phase, _, _| {
        let is_ours = phase.capture() && listens_for_id(number, &id);
        if !is_ours {
            return;
        }
        for dismiss in opened_on(&id) {
            dismiss.release(event);
        }
    });
}

#[derive(Clone, Copy, PartialEq)]
struct Dismiss {
    tracker: CopyValue<DismissTracker>,
    options: CopyValue<DismissOptions>,
    keys: CopyValue<Option<Subscription>>,
}

/// The popup, and each of the `trigger_ids` and `tree_ids`, holds a `DismissPlace` with its id.
#[track_caller]
pub fn use_dismiss(window: &mut Window, cx: &mut App, options: DismissOptions) {
    let is_open = options.open;
    let hears_escape = is_open && options.escape_key;
    let dismiss = use_hook(window, cx, || Dismiss {
        tracker: CopyValue::new(DismissTracker::new()),
        options: CopyValue::new(DismissOptions::new()),
        keys: CopyValue::new(None),
    });
    dismiss.options.set(options);
    use_drop(window, cx, move || dismiss.stop());
    if is_open {
        dismiss.start();
    } else {
        dismiss.stop();
    }
    dismiss.hear_escape(hears_escape, window, cx);
}

fn button_number(button: MouseButton) -> i16 {
    match button {
        MouseButton::Left => 0,
        MouseButton::Middle => 1,
        MouseButton::Right => 2,
        MouseButton::Navigate(_) => 3,
    }
}

impl Dismiss {
    fn start(self) {
        OPEN.with_borrow_mut(|open| {
            let is_known = open.contains(&self);
            if !is_known {
                open.push(self);
            }
        });
    }

    fn stop(self) {
        OPEN.with_borrow_mut(|open| open.retain(|dismiss| *dismiss != self));
        self.tracker.with_mut(DismissTracker::close);
    }

    fn popup_is(&self, id: &str) -> bool {
        let options = self.options.peek();
        options.popup_id.as_deref() == Some(id)
    }

    fn hear_escape(self, hears: bool, window: &mut Window, cx: &mut App) {
        let has_keys = self.keys.peek().is_some();
        if hears == has_keys {
            return;
        }
        if !hears {
            self.keys.set(None);
            return;
        }
        let own_window = window.window_handle();
        let keys = cx.intercept_keystrokes(move |event: &KeystrokeEvent, window, _| {
            let is_ours = window.window_handle() == own_window;
            let is_escape = event.keystroke.key == "escape";
            if is_ours && is_escape {
                self.escape();
            }
        });
        self.keys.set(Some(keys));
    }

    fn escape(self) {
        let closes = self.tracker.peek().escape_closes(ESCAPE, false, true);
        if closes {
            self.dismiss(OpenChangeReason::EscapeKey, CloseFacts::of_key());
        }
    }

    fn is_inside(self, position: Point<Pixels>) -> bool {
        let options = self.options.peek();
        let popup_id = options.popup_id.as_deref();
        let is_on_popup = popup_id.is_some_and(|id| is_on(id, position));
        is_on_popup || is_on_any(&options.tree_ids, position)
    }

    fn is_allowed(self, button: MouseButton, position: Point<Pixels>) -> bool {
        let options = self.options.peek();
        let filter = &options.filter;
        let is_refused_button = filter.primary_only && button != MouseButton::Left;
        if is_refused_button {
            return false;
        }
        let Some(backdrop_ids) = &filter.backdrop_ids else {
            return true;
        };
        is_on_any(backdrop_ids, position)
    }

    fn press(self, event: &MouseDownEvent) {
        let button = button_number(event.button);
        let is_inside = self.is_inside(event.position);
        self.tracker.with_mut(|tracker| {
            tracker.pointer_captured(button, PointerKind::Mouse);
            if is_inside {
                tracker.press_started_inside(button);
            }
        });
        let press = Press {
            kind: PressKind::PointerDown,
            button: event.button,
            position: event.position,
            click_count: event.click_count,
        };
        self.check(press);
    }

    fn release(self, event: &MouseUpEvent) {
        let ending = PressEnding {
            is_cancel: false,
            is_inside: self.is_inside(event.position),
            is_allowed: self.is_allowed(event.button, event.position),
        };
        let events = self.options.peek().outside_press_events;
        self.tracker
            .with_mut(|tracker| tracker.press_ended(ending, events));
        let press = Press {
            kind: PressKind::Click,
            button: event.button,
            position: event.position,
            click_count: event.click_count,
        };
        self.check(press);
    }

    fn check(self, press: Press) {
        let options = self.options.peek();
        let is_on_trigger = is_on_any(&options.trigger_ids, press.position);
        let listens = options.outside_press;
        let events = options.outside_press_events;
        drop(options);
        if !listens {
            return;
        }
        let event = CloseFacts::of_press(press.click_count);
        let outside = OutsidePress {
            kind: press.kind,
            is_inside: self.is_inside(press.position),
            is_on_trigger,
            is_on_scrollbar: false,
            detail: event.detail,
            is_virtual: false,
            is_allowed: self.is_allowed(press.button, press.position),
        };
        let closes = self
            .tracker
            .with_mut(|tracker| tracker.closes(outside, events));
        if closes {
            self.dismiss(OpenChangeReason::OutsidePress, event);
        }
    }

    fn dismiss(self, reason: OpenChangeReason, event: CloseFacts) {
        let on_dismiss = self.options.peek().on_dismiss.clone();
        if let Some(on_dismiss) = on_dismiss {
            on_dismiss.call(Dismissal { reason, event });
        }
    }
}

struct Press {
    kind: PressKind,
    button: MouseButton,
    position: Point<Pixels>,
    click_count: usize,
}
