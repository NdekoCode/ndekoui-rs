//! Escape and a press outside close a popup, for Leptos, as Floating UI's
//! `useDismiss` decides inside Base UI 1.9.0. `ndekoui_core::dismiss` holds
//! the rules; this part listens to the page while the popup is open.
//!
//! ```ignore
//! use_dismiss(DismissOptions {
//!     open: is_open.into(),
//!     popup: popup_element.into(),
//!     outside_press_events: Signal::stored(OutsidePressEvents::all(PressMode::Intentional)),
//!     on_dismiss: Callback::new(move |(reason, _event)| close(reason)),
//!     ..DismissOptions::new()
//! });
//! ```
//!
//! Escape closes the popup from wherever the focus is; pressed inside it,
//! the key goes no further, so a popup inside another closes alone. A press
//! outside closes it as it starts, in sloppy mode, or on the click that
//! ends it, in intentional mode. A press that starts inside and ends
//! outside, a press on a trigger or on a scrollbar, and a press on an
//! element added to the page by another script while a modal popup is open
//! close nothing.

use std::time::Duration;

use js_sys::Reflect;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use ndekoui_core::dismiss::{
    DismissTracker, OutsidePress, OutsidePressEvents, PointerKind, PressEnd, PressEnding,
    PressKind, PressMode, TOUCH_EXPIRY_MS, WEBKIT_COMPOSITION_END_MS,
};
use ndekoui_core::popup::{OpenChangeReason, is_virtual_click};
use web_sys::{Element, Event, EventTarget, HtmlElement, KeyboardEvent, MouseEvent, TouchEvent};

use crate::listener::{BUBBLE, CAPTURE, Listener, PASSIVE_CAPTURE, listen_once};

const KEYDOWN: &str = "keydown";
const COMPOSITION_START: &str = "compositionstart";
const COMPOSITION_END: &str = "compositionend";
const CLICK: &str = "click";
const POINTER_DOWN: &str = "pointerdown";
const MOUSE_DOWN: &str = "mousedown";
const POINTER_UP: &str = "pointerup";
const POINTER_CANCEL: &str = "pointercancel";
const MOUSE_UP: &str = "mouseup";
const TOUCH_START: &str = "touchstart";
const TOUCH_MOVE: &str = "touchmove";
const TOUCH_END: &str = "touchend";
const POINTER_TYPE: &str = "pointerType";
const INERT_MARKERS: &str = "[data-base-ui-inert]";
const ROOT_ELEMENTS: &str = "html,body";
const OVERFLOW_X: &str = "overflow-x";
const OVERFLOW_Y: &str = "overflow-y";
const DIRECTION: &str = "direction";
const RTL: &str = "rtl";
const SCROLLS: [&str; 2] = ["auto", "scroll"];

/// What a popup that closes on Escape and on a press outside says about
/// itself.
#[derive(Clone, Copy)]
pub struct DismissOptions {
    /// Whether the popup is open: the part listens only while it is.
    pub open: Signal<bool>,
    /// The popup's element.
    pub popup: Signal<Option<Element>, LocalStorage>,
    /// Whether Escape closes the popup, as Base UI's `escapeKey`: a dialog
    /// with another open above it leaves the key to that one.
    pub escape_key: Signal<bool>,
    /// Whether a press outside may close the popup at all.
    pub outside_press: Signal<bool>,
    /// The press mode for each pointer, as Base UI's `outsidePressEvent`.
    pub outside_press_events: Signal<OutsidePressEvents>,
    /// The popup's own answer for a press outside, such as a modal dialog
    /// that closes only on its backdrop, as Base UI's `outsidePress`.
    pub allows: Option<Callback<Event, bool>>,
    /// Whether an element is one of the popup's triggers, or inside one.
    pub is_trigger: Option<Callback<Element, bool>>,
    /// Whether an element belongs to a popup opened from this one, which
    /// counts as inside.
    pub is_inside_tree: Option<Callback<Element, bool>>,
    /// Runs when Escape or a press outside closes the popup.
    pub on_dismiss: Option<Callback<(OpenChangeReason, Event)>>,
}

impl DismissOptions {
    /// Base UI's defaults: closed, Escape and sloppy presses outside close.
    pub fn new() -> Self {
        Self {
            open: Signal::stored(false),
            popup: Signal::stored_local(None),
            escape_key: Signal::stored(true),
            outside_press: Signal::stored(true),
            outside_press_events: Signal::stored(OutsidePressEvents::all(PressMode::Sloppy)),
            allows: None,
            is_trigger: None,
            is_inside_tree: None,
            on_dismiss: None,
        }
    }
}

impl Default for DismissOptions {
    fn default() -> Self {
        Self::new()
    }
}

/// The options and the press state, shared by every listener.
#[derive(Clone, Copy)]
struct Dismissal {
    options: DismissOptions,
    tracker: StoredValue<DismissTracker>,
}

/// Closes the popup that `options` describe on Escape and on a press
/// outside, while it is open.
pub fn use_dismiss(options: DismissOptions) {
    let tracker = StoredValue::new(DismissTracker::new());
    let dismissal = Dismissal { options, tracker };
    let listeners = StoredValue::new_local(Vec::new());
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let is_open = options.open.get();
        let popup = options.popup.get();
        let listens_outside = options.outside_press.get();
        listeners.update_value(Vec::clear);
        if !is_open {
            tracker.update_value(DismissTracker::close);
            return;
        }
        let Some(popup) = popup else {
            return;
        };
        let attached = dismissal.attach(&popup, listens_outside);
        listeners.set_value(attached);
    });
    on_cleanup(move || {
        let _ = listeners.try_update_value(Vec::clear);
    });
}

impl Dismissal {
    fn attach(self, popup: &Element, listens_outside: bool) -> Vec<Listener> {
        let document: EventTarget = document().into();
        let popup_target: &EventTarget = popup.as_ref();
        let mut listeners = vec![
            Listener::new(popup_target, KEYDOWN, BUBBLE, move |event| {
                self.escape(&event, true)
            }),
            Listener::new(&document, KEYDOWN, BUBBLE, move |event| {
                self.escape(&event, false)
            }),
            Listener::new(&document, COMPOSITION_START, BUBBLE, move |_| {
                self.tracker
                    .update_value(DismissTracker::composition_started)
            }),
            Listener::new(&document, COMPOSITION_END, BUBBLE, move |_| {
                self.composition_ended()
            }),
        ];
        if !listens_outside {
            return listeners;
        }
        let presses = [CLICK, POINTER_DOWN, MOUSE_DOWN];
        for kind in presses {
            let listener = Listener::new(&document, kind, CAPTURE, move |event| {
                self.press_captured(event)
            });
            listeners.push(listener);
        }
        let ends = [POINTER_UP, POINTER_CANCEL, MOUSE_UP];
        for kind in ends {
            let listener = Listener::new(&document, kind, CAPTURE, move |event| {
                self.press_ended(&event)
            });
            listeners.push(listener);
        }
        let touches = [TOUCH_START, TOUCH_MOVE, TOUCH_END];
        for kind in touches {
            let listener = Listener::new(&document, kind, PASSIVE_CAPTURE, move |event| {
                self.touch_captured(event)
            });
            listeners.push(listener);
        }
        let starts = [POINTER_DOWN, MOUSE_DOWN];
        for kind in starts {
            let started = Listener::new(popup_target, kind, CAPTURE, move |event| {
                self.press_started_inside(&event)
            });
            listeners.push(started);
            let prevented = Listener::new(popup_target, kind, BUBBLE, move |event| {
                self.inside_press_done(&event)
            });
            listeners.push(prevented);
        }
        listeners
    }

    fn is_open(self) -> bool {
        self.options.open.get_untracked()
    }

    fn events(self) -> OutsidePressEvents {
        self.options.outside_press_events.get_untracked()
    }

    fn dismiss(self, reason: OpenChangeReason, event: &Event) {
        let Some(on_dismiss) = self.options.on_dismiss else {
            return;
        };
        let event = event.clone();
        on_dismiss.run((reason, event));
    }

    /// Escape, seen on the popup (`stops`: the key goes no further) or on
    /// the page.
    fn escape(self, event: &Event, stops: bool) {
        if !self.is_open() {
            return;
        }
        let Some(key_event) = event.dyn_ref::<KeyboardEvent>() else {
            return;
        };
        let key = key_event.key();
        let is_composing = key_event.is_composing();
        let listens = self.options.escape_key.get_untracked();
        let closes = self
            .tracker
            .with_value(|tracker| tracker.escape_closes(&key, is_composing, listens));
        if !closes {
            return;
        }
        self.dismiss(OpenChangeReason::EscapeKey, event);
        event.prevent_default();
        if stops {
            event.stop_propagation();
        }
    }

    fn composition_ended(self) {
        let mut ended = 0;
        self.tracker.update_value(|tracker| {
            ended = tracker.composition_ended();
        });
        let wait = composition_wait();
        let tracker = self.tracker;
        set_timeout(
            move || {
                let _ = tracker.try_update_value(|tracker| tracker.composition_settled(ended));
            },
            wait,
        );
    }

    /// A press seen by the page before its target: its check runs once
    /// the event reaches the target.
    fn press_captured(self, event: Event) {
        let kind = event.type_();
        let press = match kind.as_str() {
            POINTER_DOWN => {
                self.pointer_captured(&event);
                PressKind::PointerDown
            }
            MOUSE_DOWN => {
                let mut checks = false;
                self.tracker.update_value(|tracker| {
                    checks = tracker.mouse_captured();
                });
                if !checks {
                    return;
                }
                PressKind::MouseDown
            }
            _ => {
                self.tracker.update_value(DismissTracker::click_captured);
                PressKind::Click
            }
        };
        let Some(target) = event.target() else {
            return;
        };
        listen_once(&target, &kind, move |reached| self.check(&reached, press));
    }

    fn pointer_captured(self, event: &Event) {
        let Some(pointer_event) = event.dyn_ref::<web_sys::PointerEvent>() else {
            return;
        };
        let button = pointer_event.button();
        let pointer_type = pointer_event.pointer_type();
        let pointer = PointerKind::of_pointer_type(&pointer_type);
        self.tracker
            .update_value(|tracker| tracker.pointer_captured(button, pointer));
    }

    /// Whether the event's target is inside the popup, one of its
    /// triggers, or a popup opened from it.
    fn is_inside(self, target: Option<&Element>) -> bool {
        let Some(target) = target else {
            return false;
        };
        let popup = self.options.popup.get_untracked();
        let in_popup = popup.is_some_and(|popup| popup.contains(Some(target)));
        if in_popup {
            return true;
        }
        let on_trigger = self.is_on_trigger(target);
        if on_trigger {
            return true;
        }
        let Some(is_inside_tree) = self.options.is_inside_tree else {
            return false;
        };
        is_inside_tree.run(target.clone())
    }

    fn is_on_trigger(self, target: &Element) -> bool {
        let Some(is_trigger) = self.options.is_trigger else {
            return false;
        };
        is_trigger.run(target.clone())
    }

    fn allows(self, event: &Event) -> bool {
        let Some(allows) = self.options.allows else {
            return true;
        };
        let event = event.clone();
        allows.run(event)
    }

    /// Checks an event that reached its target, and closes the popup when
    /// the rules say so.
    fn check(self, event: &Event, kind: PressKind) {
        if !self.is_open() {
            return;
        }
        let target = element_target(event);
        let is_inside = self.is_inside(target.as_ref());
        let on_trigger = target
            .as_ref()
            .is_some_and(|target| self.is_on_trigger(target));
        let is_foreign = self.is_foreign(target.as_ref());
        let is_on_scrollbar = is_on_scrollbar(event, target.as_ref());
        let detail = click_count(event);
        let pointer_type = pointer_type_of(event);
        let is_virtual = is_virtual_click(detail, &pointer_type);
        let is_allowed = self.allows(event);
        let press = OutsidePress {
            kind,
            is_inside,
            // An element another script added while a modal popup is open
            // is left alone, as a trigger is.
            is_on_trigger: on_trigger || is_foreign,
            is_on_scrollbar,
            detail,
            is_virtual,
            is_allowed,
        };
        let events = self.events();
        let mut closes = false;
        self.tracker.update_value(|tracker| {
            closes = tracker.closes(press, events);
        });
        if closes {
            self.dismiss(OpenChangeReason::OutsidePress, event);
        }
    }

    /// Whether the target sits in a part of the page that no modal popup
    /// marked, which another script added after the popup opened.
    fn is_foreign(self, target: Option<&Element>) -> bool {
        let Some(target) = target else {
            return false;
        };
        let markers = document().query_selector_all(INERT_MARKERS);
        let Ok(markers) = markers else {
            return false;
        };
        let has_markers = markers.length() > 0;
        if !has_markers {
            return false;
        }
        let is_root = target.matches(ROOT_ELEMENTS).unwrap_or_default();
        if is_root {
            return false;
        }
        let popup = self.options.popup.get_untracked();
        let holds_popup = popup.is_some_and(|popup| target.contains(Some(&popup)));
        if holds_popup {
            return false;
        }
        let top = top_level_ancestor(target);
        for index in 0..markers.length() {
            let marker = markers.item(index);
            let holds_marker = top.contains(marker.as_ref());
            if holds_marker {
                return false;
            }
        }
        true
    }

    fn press_started_inside(self, event: &Event) {
        if !self.is_open() {
            return;
        }
        let Some(mouse_event) = event.dyn_ref::<MouseEvent>() else {
            return;
        };
        let button = mouse_event.button();
        self.tracker
            .update_value(|tracker| tracker.press_started_inside(button));
    }

    fn inside_press_done(self, event: &Event) {
        if !self.is_open() {
            return;
        }
        let is_prevented = event.default_prevented();
        if !is_prevented {
            return;
        }
        self.tracker
            .update_value(DismissTracker::inside_press_prevented);
    }

    fn press_ended(self, event: &Event) {
        let kind = event.type_();
        let is_cancel = kind == POINTER_CANCEL;
        let target = element_target(event);
        let is_inside = self.is_inside(target.as_ref());
        let is_allowed = self.allows(event);
        let ending = PressEnding {
            is_cancel,
            is_inside,
            is_allowed,
        };
        let events = self.events();
        let mut ended = PressEnd::Nothing;
        self.tracker.update_value(|tracker| {
            ended = tracker.press_ended(ending, events);
        });
        let PressEnd::SuppressBriefly(suppression) = ended else {
            return;
        };
        let tracker = self.tracker;
        set_timeout(
            move || {
                let _ =
                    tracker.try_update_value(|tracker| tracker.brief_suppression_over(suppression));
            },
            Duration::ZERO,
        );
    }

    /// A touch seen by the page before its target: it is followed once it
    /// reaches the target.
    fn touch_captured(self, event: Event) {
        let kind = event.type_();
        let is_start = kind == TOUCH_START;
        if is_start {
            self.tracker.update_value(DismissTracker::touch_captured);
        }
        let Some(target) = event.target() else {
            return;
        };
        listen_once(&target, &kind, move |reached| self.touch_reached(&reached));
    }

    fn touch_reached(self, event: &Event) {
        let Some(touch_event) = event.dyn_ref::<TouchEvent>() else {
            return;
        };
        let target = element_target(event);
        let is_inside = self.is_inside(target.as_ref());
        let events = self.events();
        let kind = event.type_();
        match kind.as_str() {
            TOUCH_START => self.touch_started(touch_event, is_inside, events),
            TOUCH_MOVE => {
                let Some((x, y)) = first_touch(touch_event) else {
                    return;
                };
                let mut checks = false;
                self.tracker.update_value(|tracker| {
                    checks = tracker.touch_moved(x, y, is_inside, events);
                });
                if checks {
                    self.check(event, PressKind::TouchMove);
                }
            }
            _ => {
                let mut checks = false;
                self.tracker.update_value(|tracker| {
                    checks = tracker.touch_ended(is_inside, events);
                });
                if checks {
                    self.check(event, PressKind::TouchEnd);
                }
            }
        }
    }

    fn touch_started(self, event: &TouchEvent, is_inside: bool, events: OutsidePressEvents) {
        if !self.is_open() {
            return;
        }
        let Some((x, y)) = first_touch(event) else {
            return;
        };
        let mut expiry = None;
        self.tracker.update_value(|tracker| {
            expiry = tracker.touch_started(x, y, is_inside, events);
        });
        let Some(touch) = expiry else {
            return;
        };
        let tracker = self.tracker;
        let wait = Duration::from_millis(TOUCH_EXPIRY_MS.unsigned_abs().into());
        set_timeout(
            move || {
                let _ = tracker.try_update_value(|tracker| tracker.touch_expired(touch));
            },
            wait,
        );
    }
}

fn element_target(event: &Event) -> Option<Element> {
    let target = event.target()?;
    target.dyn_into::<Element>().ok()
}

/// The child of `<body>` or `<html>` that holds `element`.
fn top_level_ancestor(element: &Element) -> Element {
    let mut current = element.clone();
    loop {
        let Some(parent) = current.parent_element() else {
            return current;
        };
        let is_root = parent.matches(ROOT_ELEMENTS).unwrap_or_default();
        if is_root {
            return current;
        }
        current = parent;
    }
}

/// Whether the press landed on a scrollbar of its target, as Floating UI
/// reads it: touches never do.
fn is_on_scrollbar(event: &Event, target: Option<&Element>) -> bool {
    let Some(target) = target.and_then(|target| target.dyn_ref::<HtmlElement>()) else {
        return false;
    };
    let Some(mouse_event) = event.dyn_ref::<MouseEvent>() else {
        return false;
    };
    let Ok(Some(style)) = window().get_computed_style(target) else {
        return false;
    };
    let is_page = target.matches(ROOT_ELEMENTS).unwrap_or_default();
    let overflow_x = style.get_property_value(OVERFLOW_X).unwrap_or_default();
    let overflow_y = style.get_property_value(OVERFLOW_Y).unwrap_or_default();
    let is_scrollable_x = is_page || SCROLLS.contains(&overflow_x.as_str());
    let is_scrollable_y = is_page || SCROLLS.contains(&overflow_y.as_str());
    let client_width = target.client_width();
    let client_height = target.client_height();
    let overflows_x = target.scroll_width() > client_width;
    let overflows_y = target.scroll_height() > client_height;
    let can_scroll_x = is_scrollable_x && client_width > 0 && overflows_x;
    let can_scroll_y = is_scrollable_y && client_height > 0 && overflows_y;
    let direction = style.get_property_value(DIRECTION).unwrap_or_default();
    let is_rtl = direction == RTL;
    let offset_x = mouse_event.offset_x();
    let offset_y = mouse_event.offset_y();
    let scrollbar_width = target.offset_width() - client_width;
    let on_left_scrollbar = offset_x <= scrollbar_width;
    let on_right_scrollbar = offset_x > client_width;
    let on_side_scrollbar = if_rtl(is_rtl, on_left_scrollbar, on_right_scrollbar);
    let pressed_vertical = can_scroll_y && on_side_scrollbar;
    let pressed_horizontal = can_scroll_x && offset_y > client_height;
    pressed_vertical || pressed_horizontal
}

fn if_rtl(is_rtl: bool, rtl: bool, ltr: bool) -> bool {
    if is_rtl {
        return rtl;
    }
    ltr
}

/// The click count of a mouse event, 0 for any other event.
fn click_count(event: &Event) -> i32 {
    let Some(mouse_event) = event.dyn_ref::<MouseEvent>() else {
        return 0;
    };
    mouse_event.detail()
}

/// The `pointerType` of a click, which some browsers send as a pointer
/// event and others as a mouse event.
pub(crate) fn pointer_type_of(event: &Event) -> String {
    let key = JsValue::from_str(POINTER_TYPE);
    let found = Reflect::get(event, &key);
    let value = found.ok().and_then(|value| value.as_string());
    value.unwrap_or_default()
}

fn first_touch(event: &TouchEvent) -> Option<(f64, f64)> {
    let touch = event.touches().get(0)?;
    let x = f64::from(touch.client_x());
    let y = f64::from(touch.client_y());
    Some((x, y))
}

/// How long the end of a composition takes to settle: WebKit sends it
/// before the key that ends it.
fn composition_wait() -> Duration {
    let is_webkit = web_sys::css::supports_with_value("-webkit-backdrop-filter", "none");
    let is_webkit = is_webkit.unwrap_or_default();
    if is_webkit {
        let wait = WEBKIT_COMPOSITION_END_MS.unsigned_abs();
        return Duration::from_millis(wait.into());
    }
    Duration::ZERO
}
