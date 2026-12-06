//! React Aria's interactions for Leptos: the page's input modality, which
//! decides whether focus shows a ring, presses by pointer, keyboard or
//! screen reader, and hovers that ignore fingers. The parts show them as
//! React Aria Components' `data-focus-visible`, `data-pressed` and
//! `data-hovered`.
//!
//! The state machines live in `ndekoui_core::aria_interactions`; this
//! module feeds them the page's events and keeps the page listeners React
//! Aria keeps: the modality's, added once, the release listeners of a press
//! under way and the pointer listener of a hover.
//!
//! ```ignore
//! use ndekoui_leptos::aria_interactions::{use_focus_ring, use_hover, use_press, PressOptions};
//!
//! let press = use_press(PressOptions { on_press: Some(Callback::new(move |_| save())), ..PressOptions::default() });
//! view! { <div on:pointerdown=move |event| press.pointer_down(&event) on:click=move |event| press.click(&event) /> }
//! ```
//!
//! Ported from `react-aria` 3.53.1 (`useFocusVisible`, `useFocusRing`,
//! `usePress`, `useHover`), Apache License 2.0, Copyright 2019 Adobe.
//! THIRD_PARTY_NOTICES.md holds the notice.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use ndekoui_core::aria_interactions::{
    ActiveElement, CLICK_WAIT_MS, ClickShape, HoverTracker, ModalityKey, ModalityTracker,
    PointerShape, PressCallback, PressResponse, PressTracker, is_press_key, is_virtual_click,
    is_virtual_pointer, key_reaches_rings, prevents_key_default,
};
pub use ndekoui_core::aria_interactions::{Modality, PressPointer};
use web_sys::{Element, Event, EventTarget, FocusOptions, HtmlElement, HtmlInputElement, Node};

use crate::listener::{BUBBLE, CAPTURE, Listener};
use crate::use_id;

/// What React Aria's ids start with.
const ID_PREFIX: &str = "react-aria-";

/// The attribute React Aria gives every pressable element.
pub const PRESSABLE_ATTRIBUTE: &str = "data-react-aria-pressable";

/// The id of the style that keeps pressables from zooming on double taps.
const PRESSABLE_STYLE_ID: &str = "react-aria-pressable-style";

/// That style's rules, as React Aria writes them.
const PRESSABLE_STYLE: &str =
    "@layer {\n  [data-react-aria-pressable] {\n    touch-action: pan-x pan-y pinch-zoom;\n  }\n}";

/// How long mouse events that follow a touch are ignored by hovers, in
/// milliseconds.
const EMULATED_MOUSE_MS: u64 = 500;

thread_local! {
    /// The page's modality (`useFocusVisible`'s globals).
    static MODALITY: RefCell<ModalityTracker> = RefCell::new(ModalityTracker::default());
    /// Rings when the modality changes hands, as React Aria's change
    /// handlers hear it.
    static MODALITY_CHANGE: ArcTrigger = ArcTrigger::new();
    /// The page listeners of the modality and of hovers, added once.
    static PAGE_LISTENERS: RefCell<Option<Vec<Listener>>> = const { RefCell::new(None) };
    /// Mouse events that follow a touch do not hover.
    static IGNORES_EMULATED_MOUSE: Cell<bool> = const { Cell::new(false) };
    /// A press that keeps the focus where it was is moving it
    /// (`ignoreFocusEvent`): the modality ignores focus events meanwhile.
    static IGNORES_FOCUS: Cell<bool> = const { Cell::new(false) };
}

/// What draws the focus: the elements a click focuses (`isFocusable`).
const FOCUSABLE_SELECTOR: &str = "input:not([disabled]):not([type=hidden]), select:not([disabled]), textarea:not([disabled]), button:not([disabled]), a[href], area[href], summary, iframe, object, embed, audio[controls], video[controls], [contenteditable]:not([contenteditable^=\"false\"]), [tabindex]";

/// Whether the page runs on a Mac (`isMac`).
pub(crate) fn is_mac() -> bool {
    let platform = window().navigator().platform().unwrap_or_default();
    let platform = platform.to_lowercase();
    platform.starts_with("mac")
}

/// Whether the page runs on Android (`isAndroid`).
pub(crate) fn is_android() -> bool {
    let agent = window().navigator().user_agent().unwrap_or_default();
    let agent = agent.to_lowercase();
    agent.contains("android")
}

/// Tells the focused parts that the modality changed hands.
fn notify_modality_change() {
    MODALITY_CHANGE.with(|trigger| trigger.notify());
}

/// `handleKeyboardEvent`.
fn modality_key(event: &Event) {
    let Some(event) = event.dyn_ref::<web_sys::KeyboardEvent>() else {
        return;
    };
    let key = event.key();
    let input = ModalityKey {
        key: &key,
        meta: event.meta_key(),
        alt: event.alt_key(),
        ctrl: event.ctrl_key(),
        is_mac: is_mac(),
    };
    let changed = MODALITY.with_borrow_mut(|modality| modality.key(input));
    let is_change = changed.is_some();
    let reaches_rings = reaches_rings(&key);
    if is_change && reaches_rings {
        notify_modality_change();
    }
}

/// Whether a key reaches the focused parts' rings, given what holds the
/// focus now (`isKeyboardFocusEvent`).
fn reaches_rings(key: &str) -> bool {
    let active = document().active_element();
    let input_type = active
        .as_ref()
        .and_then(|element| element.dyn_ref::<HtmlInputElement>())
        .map(HtmlInputElement::type_);
    let is_text_area = active
        .as_ref()
        .is_some_and(|element| element.tag_name() == "TEXTAREA");
    let is_editable = active
        .as_ref()
        .and_then(|element| element.dyn_ref::<HtmlElement>())
        .is_some_and(HtmlElement::is_content_editable);
    let edits_text = is_text_area || is_editable;
    let active = ActiveElement {
        input_type: input_type.as_deref(),
        edits_text,
    };
    key_reaches_rings(key, active)
}

/// `handlePointerEvent`.
fn modality_pointer(event: &Event) {
    let is_down = event.type_() == "pointerdown";
    let changed = MODALITY.with_borrow_mut(|modality| modality.pointer(is_down));
    if changed.is_some() {
        notify_modality_change();
    }
}

/// `handleClickEvent`.
fn modality_click(event: &Event) {
    let Some(click) = event.dyn_ref::<web_sys::MouseEvent>() else {
        return;
    };
    if is_virtual_click_event(click) {
        MODALITY.with_borrow_mut(|modality| modality.virtual_click());
    }
}

/// `handleFocusEvent`.
fn modality_focus(event: &Event) {
    let ignores = IGNORES_FOCUS.with(Cell::get);
    if ignores {
        return;
    }
    let target = event.target();
    let is_window = target
        .as_ref()
        .is_some_and(|target| target.dyn_ref::<web_sys::Window>().is_some());
    if is_window {
        MODALITY.with_borrow_mut(|modality| modality.window_focus());
        return;
    }
    let is_document = target
        .as_ref()
        .is_some_and(|target| target.dyn_ref::<web_sys::Document>().is_some());
    let is_untrusted = !event.is_trusted();
    if is_document || is_untrusted {
        return;
    }
    let changed = MODALITY.with_borrow_mut(|modality| modality.element_focus());
    if changed.is_some() {
        notify_modality_change();
    }
}

/// `handleWindowBlur`.
fn modality_window_blur() {
    let ignores = IGNORES_FOCUS.with(Cell::get);
    if ignores {
        return;
    }
    MODALITY.with_borrow_mut(|modality| modality.window_blur());
}

/// A touch released: the mouse events browsers emulate after it do not
/// hover for a while.
fn hover_touch_release(event: &Event) {
    let Some(event) = event.dyn_ref::<web_sys::PointerEvent>() else {
        return;
    };
    let is_touch = event.pointer_type() == "touch";
    if !is_touch {
        return;
    }
    IGNORES_EMULATED_MOUSE.with(|ignores| ignores.set(true));
    let release = || IGNORES_EMULATED_MOUSE.with(|ignores| ignores.set(false));
    set_timeout(release, Duration::from_millis(EMULATED_MOUSE_MS));
}

/// Adds the page listeners of the modality and of hovers, once, and the
/// pressables' style. Runs once mounted, never in the server render,
/// which has no page.
fn listen_to_page() {
    let is_listening = PAGE_LISTENERS.with_borrow(|listeners| listeners.is_some());
    if is_listening {
        return;
    }
    let document: EventTarget = document().into();
    let window: EventTarget = window().into();
    let listeners = vec![
        Listener::new(&document, "keydown", CAPTURE, |event| modality_key(&event)),
        Listener::new(&document, "keyup", CAPTURE, |event| modality_key(&event)),
        Listener::new(&document, "click", CAPTURE, |event| modality_click(&event)),
        Listener::new(&window, "focus", CAPTURE, |event| modality_focus(&event)),
        Listener::new(&window, "blur", BUBBLE, |_| modality_window_blur()),
        Listener::new(&document, "pointerdown", CAPTURE, |event| {
            modality_pointer(&event);
        }),
        Listener::new(&document, "pointermove", CAPTURE, |event| {
            modality_pointer(&event);
        }),
        Listener::new(&document, "pointerup", CAPTURE, |event| {
            modality_pointer(&event);
        }),
        Listener::new(&document, "pointerup", BUBBLE, |event| {
            hover_touch_release(&event);
        }),
    ];
    PAGE_LISTENERS.with_borrow_mut(|stored| *stored = Some(listeners));
    add_pressable_style();
}

/// Puts React Aria's pressable style at the start of the page's head.
fn add_pressable_style() {
    let document = document();
    let exists = document.get_element_by_id(PRESSABLE_STYLE_ID).is_some();
    if exists {
        return;
    }
    let Some(head) = document.head() else {
        return;
    };
    let Ok(style) = document.create_element("style") else {
        return;
    };
    style.set_id(PRESSABLE_STYLE_ID);
    style.set_text_content(Some(PRESSABLE_STYLE));
    let _ = head.prepend_with_node_1(&style);
}

/// Whether focus shows a ring now: the page was not last used with a
/// pointer (`isFocusVisible`).
pub fn is_focus_visible() -> bool {
    MODALITY.with_borrow(|modality| modality.is_focus_visible())
}

/// How the page was last used (`getInteractionModality`).
pub fn interaction_modality() -> Option<Modality> {
    MODALITY.with_borrow(|modality| modality.current)
}

/// Focuses `element` without scrolling to it (`focusWithoutScrolling`). The
/// call counts as an event before the focus, so the modality stays.
pub fn focus_without_scrolling(element: &HtmlElement) {
    MODALITY.with_borrow_mut(|modality| modality.focus_call());
    let options = FocusOptions::new();
    options.set_prevent_scroll(true);
    let _ = element.focus_with_options(&options);
}

/// Whether a click came from a screen reader or a script.
fn is_virtual_click_event(click: &web_sys::MouseEvent) -> bool {
    let pointer_type = click
        .dyn_ref::<web_sys::PointerEvent>()
        .map(web_sys::PointerEvent::pointer_type)
        .unwrap_or_default();
    let moz_input_source = js_sys::Reflect::get(click, &"mozInputSource".into())
        .ok()
        .and_then(|source| source.as_f64());
    let shape = ClickShape {
        detail: click.detail(),
        pointer_type: &pointer_type,
        buttons: click.buttons(),
        moz_input_source,
        is_trusted: click.is_trusted(),
    };
    is_virtual_click(shape, is_android())
}

/// Whether a pointer event came from a screen reader.
fn is_virtual_pointer_event(event: &web_sys::PointerEvent) -> bool {
    let pointer_type = event.pointer_type();
    let shape = PointerShape {
        width: f64::from(event.width()),
        height: f64::from(event.height()),
        pressure: event.pressure(),
        detail: event.detail(),
        pointer_type: &pointer_type,
    };
    is_virtual_pointer(shape, is_android())
}

/// Whether `container` holds the node `event` targets.
fn holds_target(container: &Element, event: &Event) -> bool {
    let target = event.target();
    let node = target.and_then(|target| target.dyn_into::<Node>().ok());
    node.is_some_and(|node| container.contains(Some(&node)))
}

/// The element a handler runs on.
fn current_element(event: &Event) -> Option<Element> {
    let target = event.current_target()?;
    target.dyn_into::<Element>().ok()
}

/// A part's focus and whether it shows a ring (`useFocusRing`).
#[derive(Clone, Copy)]
pub struct FocusRing {
    is_focused: RwSignal<bool>,
    is_visible: RwSignal<bool>,
}

impl FocusRing {
    /// Whether the part holds the focus (`data-focused`).
    pub fn is_focused(&self) -> bool {
        self.is_focused.get()
    }

    /// Whether the part shows a focus ring (`data-focus-visible`).
    pub fn is_focus_visible(&self) -> bool {
        let is_focused = self.is_focused.get();
        let is_visible = self.is_visible.get();
        is_focused && is_visible
    }

    /// `focus` on the part.
    pub fn focus(&self) {
        self.change(true);
    }

    /// `blur` on the part.
    pub fn blur(&self) {
        self.change(false);
    }

    /// `onFocusChange`.
    fn change(&self, is_focused: bool) {
        self.is_focused.set(is_focused);
        self.is_visible.set(is_focus_visible());
    }
}

/// Follows a part's focus and whether it shows a ring. The part calls
/// [`FocusRing::focus`] and [`FocusRing::blur`] from its own `focus` and
/// `blur`.
pub fn use_focus_ring() -> FocusRing {
    Effect::new(|_| listen_to_page());
    let ring = FocusRing {
        is_focused: RwSignal::new(false),
        is_visible: RwSignal::new(is_focus_visible()),
    };
    let change = MODALITY_CHANGE.with(Clone::clone);
    Effect::new(move |_| {
        change.track();
        let is_focused = ring.is_focused.get_untracked();
        if !is_focused {
            return;
        }
        ring.is_visible.set(is_focus_visible());
    });
    ring
}

/// What a press does, and when the part ignores it (`usePress`'s props).
#[derive(Clone, Copy, Default)]
pub struct PressOptions {
    /// The part ignores presses.
    pub is_disabled: Signal<bool>,
    /// A pointer press leaves the focus where it is.
    pub prevent_focus_on_press: bool,
    /// A pointer that leaves the part cancels the press.
    pub cancels_on_exit: Signal<bool>,
    /// `onPressStart`.
    pub on_press_start: Option<Callback<PressPointer>>,
    /// `onPressUp`.
    pub on_press_up: Option<Callback<PressPointer>>,
    /// `onPressEnd`.
    pub on_press_end: Option<Callback<PressPointer>>,
    /// `onPress`.
    pub on_press: Option<Callback<PressPointer>>,
}

/// One part's press. The part passes its events to the methods of the same
/// name and shows [`Press::is_pressed`] as `data-pressed`.
#[derive(Clone, Copy)]
pub struct Press {
    options: PressOptions,
    tracker: StoredValue<PressTracker>,
    is_pressed: RwSignal<bool>,
    target: StoredValue<Option<Element>, LocalStorage>,
    release: StoredValue<Vec<Listener>, LocalStorage>,
    user_select: StoredValue<Option<String>>,
    click_wait: StoredValue<Option<TimeoutHandle>, LocalStorage>,
    kept_focus: StoredValue<Option<KeptFocus>, LocalStorage>,
}

/// Follows one part's presses.
pub fn use_press(options: PressOptions) -> Press {
    Effect::new(|_| listen_to_page());
    let press = Press {
        options,
        tracker: StoredValue::new(PressTracker::default()),
        is_pressed: RwSignal::new(false),
        target: StoredValue::new_local(None),
        release: StoredValue::new_local(Vec::new()),
        user_select: StoredValue::new(None),
        click_wait: StoredValue::new_local(None),
        kept_focus: StoredValue::new_local(None),
    };
    let is_disabled = options.is_disabled;
    Effect::new(move |_| {
        let disabled = is_disabled.get();
        let is_pressing = press.tracker.with_value(PressTracker::is_pressed);
        let cancels = disabled && is_pressing;
        if cancels {
            press.cancel();
        }
    });
    on_cleanup(move || press.finish());
    press
}

impl Press {
    /// Whether the part shows pressed (`data-pressed`).
    pub fn is_pressed(&self) -> bool {
        self.is_pressed.get()
    }

    fn is_disabled(&self) -> bool {
        self.options.is_disabled.get_untracked()
    }

    /// Runs `step` on the tracker and returns what it answered.
    fn step(&self, step: impl FnOnce(&mut PressTracker) -> PressResponse) -> PressResponse {
        let response = self.tracker.try_update_value(step);
        response.unwrap_or_default()
    }

    /// Runs the callbacks of `response` and shows the press.
    fn answer(&self, response: &PressResponse) {
        let shows_pressed = self.tracker.with_value(PressTracker::shows_pressed);
        self.is_pressed.set(shows_pressed);
        for callback in &response.callbacks {
            self.run(*callback);
        }
        if response.stops_listening {
            self.finish();
        }
    }

    fn run(&self, callback: PressCallback) {
        let (handler, pointer) = match callback {
            PressCallback::Start(pointer) => (self.options.on_press_start, pointer),
            PressCallback::Up(pointer) => (self.options.on_press_up, pointer),
            PressCallback::End(pointer) => (self.options.on_press_end, pointer),
            PressCallback::Press(pointer) => (self.options.on_press, pointer),
        };
        if let Some(handler) = handler {
            handler.run(pointer);
        }
    }

    /// Drops the press under way (`cancel`).
    fn cancel(&self) {
        let is_disabled = self.is_disabled();
        let response = self.step(|tracker| tracker.cancel(is_disabled));
        self.answer(&response);
    }

    /// Stops listening to the page and gives the part back its text
    /// selection.
    fn finish(&self) {
        let kept = self.kept_focus.try_update_value(Option::take).flatten();
        if let Some(kept) = kept {
            kept.release();
        }
        let listeners = self.release.try_update_value(std::mem::take);
        let wait = self.click_wait.try_update_value(Option::take).flatten();
        if let Some(wait) = wait {
            wait.clear();
        }
        let target = self.target.try_get_value().flatten();
        if let Some(target) = target {
            self.restore_text_selection(&target);
        }
        let holds_listeners = listeners.as_ref().is_some_and(|held| !held.is_empty());
        if !holds_listeners {
            return;
        }
        queue_microtask(move || drop(listeners));
    }

    /// `disableTextSelection` off iOS: the part's `user-select` turns to
    /// `none` while it is pressed.
    fn disable_text_selection(&self, element: &Element) {
        let Some(element) = element.dyn_ref::<HtmlElement>() else {
            return;
        };
        let style = element.style();
        let previous = style.get_property_value("user-select").unwrap_or_default();
        self.user_select.set_value(Some(previous));
        let _ = style.set_property("user-select", "none");
    }

    /// `restoreTextSelection` off iOS.
    fn restore_text_selection(&self, element: &Element) {
        let previous = self.user_select.try_update_value(Option::take).flatten();
        let Some(previous) = previous else {
            return;
        };
        let Some(html) = element.dyn_ref::<HtmlElement>() else {
            return;
        };
        let style = html.style();
        let current = style.get_property_value("user-select").unwrap_or_default();
        if current == "none" {
            let _ = style.set_property("user-select", &previous);
        }
        let attribute = element.get_attribute("style");
        let is_empty = attribute.is_some_and(|value| value.is_empty());
        if is_empty {
            let _ = element.remove_attribute("style");
        }
    }

    /// `pointerdown` on the part.
    pub fn pointer_down(&self, event: &ev::PointerEvent) {
        let button = event.button();
        if button != 0 {
            return;
        }
        let is_virtual = is_virtual_pointer_event(event);
        let pointer_type = event.pointer_type();
        let pointer_id = event.pointer_id();
        let is_disabled = self.is_disabled();
        let response = self.step(|tracker| {
            tracker.pointer_down(button, pointer_id, &pointer_type, is_virtual, is_disabled)
        });
        if response.listens_for_release {
            self.hold(event);
        }
        if response.stops {
            event.stop_propagation();
        }
        self.answer(&response);
    }

    /// The press began: the part keeps its element, turns off its text
    /// selection, frees the pointer and listens for the release.
    fn hold(&self, event: &ev::PointerEvent) {
        let Some(element) = current_element(event) else {
            return;
        };
        self.target.set_value(Some(element.clone()));
        self.disable_text_selection(&element);
        let target = event.target();
        let pointed = target.and_then(|target| target.dyn_into::<Element>().ok());
        if let Some(pointed) = pointed {
            let pointer_id = event.pointer_id();
            let is_captured = pointed.has_pointer_capture(pointer_id);
            if is_captured {
                let _ = pointed.release_pointer_capture(pointer_id);
            }
        }
        let document: EventTarget = document().into();
        let press = *self;
        let up = Listener::new(&document, "pointerup", BUBBLE, move |event| {
            press.page_pointer_up(&event);
        });
        let cancel = Listener::new(&document, "pointercancel", BUBBLE, move |_| {
            press.cancel();
        });
        self.release.update_value(|listeners| {
            listeners.push(up);
            listeners.push(cancel);
        });
    }

    /// `pointerup` anywhere on the page while pressed.
    fn page_pointer_up(&self, event: &Event) {
        let Some(event) = event.dyn_ref::<web_sys::PointerEvent>() else {
            return;
        };
        let target = self.target.get_value();
        let is_over_part = target
            .as_ref()
            .is_some_and(|target| holds_target(target, event));
        let pointer_id = event.pointer_id();
        let button = event.button();
        let is_disabled = self.is_disabled();
        let response = self
            .step(|tracker| tracker.page_pointer_up(pointer_id, button, is_over_part, is_disabled));
        if response.awaits_click {
            self.wait_for_click();
        }
        self.answer(&response);
    }

    /// Clicks the part when the browser sends no click after the release.
    fn wait_for_click(&self) {
        let clicked = Rc::new(Cell::new(false));
        let heard = Rc::clone(&clicked);
        let document: EventTarget = document().into();
        let listener = Listener::new(&document, "click", CAPTURE, move |_| heard.set(true));
        self.release
            .update_value(|listeners| listeners.push(listener));
        let press = *self;
        let fallback = move || press.click_unclicked(clicked.get());
        let delay = Duration::from_millis(CLICK_WAIT_MS);
        let handle = set_timeout_with_handle(fallback, delay).ok();
        self.click_wait.set_value(handle);
    }

    /// The wait for the click ran out with the press still under way.
    fn click_unclicked(&self, was_clicked: bool) {
        self.click_wait.set_value(None);
        let is_pressing = self.tracker.with_value(PressTracker::is_pressed);
        if !is_pressing {
            return;
        }
        if was_clicked {
            self.cancel();
            return;
        }
        let target = self.target.get_value();
        let Some(target) = target.and_then(|target| target.dyn_into::<HtmlElement>().ok()) else {
            return;
        };
        focus_without_scrolling(&target);
        target.click();
    }

    /// `mousedown` on the part: a press that leaves the focus where it is
    /// keeps the browser from moving it.
    pub fn mouse_down(&self, event: &ev::MouseEvent) {
        let is_main_button = event.button() == 0;
        if !is_main_button {
            return;
        }
        if self.options.prevent_focus_on_press {
            let target = event.target();
            let element = target.and_then(|target| target.dyn_into::<Element>().ok());
            let kept = keep_focus(element);
            self.kept_focus.set_value(kept);
        }
        event.stop_propagation();
    }

    /// `pointerup` on the part.
    pub fn pointer_up(&self, event: &ev::PointerEvent) {
        let button = event.button();
        let pointer_type = event.pointer_type();
        let is_disabled = self.is_disabled();
        let response =
            self.step(|tracker| tracker.pointer_up_here(button, &pointer_type, is_disabled));
        self.answer(&response);
    }

    /// `pointerenter` on the part.
    pub fn pointer_enter(&self, event: &ev::PointerEvent) {
        let pointer_id = event.pointer_id();
        let is_disabled = self.is_disabled();
        let response = self.step(|tracker| tracker.pointer_enter(pointer_id, is_disabled));
        self.answer(&response);
    }

    /// `pointerleave` on the part.
    pub fn pointer_leave(&self, event: &ev::PointerEvent) {
        let pointer_id = event.pointer_id();
        let cancels = self.options.cancels_on_exit.get_untracked();
        let is_disabled = self.is_disabled();
        let response = self.step(|tracker| tracker.pointer_leave(pointer_id, cancels, is_disabled));
        self.answer(&response);
    }

    /// `click` on the part.
    pub fn click(&self, event: &ev::MouseEvent) {
        let button = event.button();
        let is_virtual = is_virtual_click_event(event);
        let is_disabled = self.is_disabled();
        let response = self.step(|tracker| tracker.click(button, is_virtual, is_disabled));
        if response.prevents_default {
            event.prevent_default();
        }
        if response.stops {
            event.stop_propagation();
        }
        self.answer(&response);
    }

    /// `keydown` on the part.
    pub fn key_down(&self, event: &ev::KeyboardEvent) {
        let key = event.key();
        let code = event.code();
        let is_press = is_press_key(&key, &code);
        if !is_press {
            return;
        }
        let is_repeat = event.repeat();
        let is_disabled = self.is_disabled();
        let response = self.step(|tracker| tracker.key_down(is_repeat, is_disabled));
        let prevents = prevents_key_default(&key, is_mac());
        let should_prevent = response.prevents_default && prevents;
        if should_prevent {
            event.prevent_default();
        }
        if response.listens_for_release {
            let element = current_element(event);
            self.target.set_value(element);
            self.listen_for_key_up();
        }
        if response.stops {
            event.stop_propagation();
        }
        self.answer(&response);
    }

    /// Listens for the release of the press key anywhere on the page.
    fn listen_for_key_up(&self) {
        let document: EventTarget = document().into();
        let press = *self;
        let listener = Listener::new(&document, "keyup", CAPTURE, move |event| {
            press.page_key_up(&event);
        });
        self.release
            .update_value(|listeners| listeners.push(listener));
    }

    /// `keyup` anywhere on the page while a key presses the part.
    fn page_key_up(&self, event: &Event) {
        let Some(event) = event.dyn_ref::<web_sys::KeyboardEvent>() else {
            return;
        };
        let key = event.key();
        let code = event.code();
        let is_press = is_press_key(&key, &code);
        if !is_press {
            return;
        }
        let target = self.target.get_value();
        let is_on_part = target
            .as_ref()
            .is_some_and(|target| holds_target(target, event));
        let is_repeat = event.repeat();
        let is_disabled = self.is_disabled();
        let response = self.step(|tracker| tracker.page_key_up(is_repeat, is_on_part, is_disabled));
        let prevents = prevents_key_default(&key, is_mac());
        let should_prevent = response.prevents_default && prevents;
        if should_prevent {
            event.prevent_default();
        }
        self.answer(&response);
    }

    /// `dragstart` on the part.
    pub fn drag_start(&self) {
        self.cancel();
    }
}

/// One part's hover (`useHover`). The part passes its pointer events to
/// the methods of the same name and shows [`Hover::is_hovered`] as
/// `data-hovered`.
#[derive(Clone, Copy)]
pub struct Hover {
    is_disabled: Signal<bool>,
    tracker: StoredValue<HoverTracker>,
    is_hovered: RwSignal<bool>,
    target: StoredValue<Option<Element>, LocalStorage>,
    pointer_type: StoredValue<String>,
    over: StoredValue<Option<Listener>, LocalStorage>,
}

/// Follows one part's hover, which ends while `is_disabled` holds.
pub fn use_hover(is_disabled: Signal<bool>) -> Hover {
    Effect::new(|_| listen_to_page());
    let hover = Hover {
        is_disabled,
        tracker: StoredValue::new(HoverTracker::default()),
        is_hovered: RwSignal::new(false),
        target: StoredValue::new_local(None),
        pointer_type: StoredValue::new(String::new()),
        over: StoredValue::new_local(None),
    };
    Effect::new(move |_| {
        let disabled = is_disabled.get();
        if !disabled {
            return;
        }
        let pointer_type = hover.pointer_type.get_value();
        hover.end(&pointer_type, true);
    });
    on_cleanup(move || {
        let listener = hover.over.try_update_value(Option::take).flatten();
        let Some(listener) = listener else {
            return;
        };
        queue_microtask(move || drop(listener));
    });
    hover
}

impl Hover {
    /// Whether the part shows hovered (`data-hovered`).
    pub fn is_hovered(&self) -> bool {
        self.is_hovered.get()
    }

    /// `pointerenter` on the part.
    pub fn pointer_enter(&self, event: &ev::PointerEvent) {
        let pointer_type = event.pointer_type();
        let ignores_mouse = IGNORES_EMULATED_MOUSE.with(Cell::get);
        let is_emulated = ignores_mouse && pointer_type == "mouse";
        if is_emulated {
            return;
        }
        self.pointer_type.set_value(pointer_type.clone());
        let is_disabled = self.is_disabled.get_untracked();
        let started = self
            .tracker
            .try_update_value(|tracker| tracker.pointer_enter(&pointer_type, false, is_disabled))
            .unwrap_or(false);
        if !started {
            return;
        }
        let element = current_element(event);
        self.target.set_value(element);
        self.listen_for_leaving();
        self.is_hovered.set(true);
    }

    /// While hovered, a pointer over anything outside the part ends the
    /// hover, as when the part moves away from under it.
    fn listen_for_leaving(&self) {
        let document: EventTarget = document().into();
        let hover = *self;
        let listener = Listener::new(&document, "pointerover", CAPTURE, move |event| {
            hover.page_pointer_over(&event);
        });
        let previous = self
            .over
            .try_update_value(|over| over.replace(listener))
            .flatten();
        queue_microtask(move || drop(previous));
    }

    fn page_pointer_over(&self, event: &Event) {
        let target = self.target.get_value();
        let Some(target) = target else {
            return;
        };
        let is_inside = holds_target(&target, event);
        if is_inside {
            return;
        }
        let pointer_type = event
            .dyn_ref::<web_sys::PointerEvent>()
            .map(web_sys::PointerEvent::pointer_type)
            .unwrap_or_default();
        self.end(&pointer_type, false);
    }

    /// `pointerleave` on the part.
    pub fn pointer_leave(&self, event: &ev::PointerEvent) {
        let is_disabled = self.is_disabled.get_untracked();
        if is_disabled {
            return;
        }
        let pointer_type = event.pointer_type();
        self.end(&pointer_type, false);
    }

    /// `triggerHoverEnd`.
    fn end(&self, pointer_type: &str, is_disabling: bool) {
        self.pointer_type.set_value(String::new());
        let had_target = self
            .target
            .try_update_value(Option::take)
            .flatten()
            .is_some();
        if !had_target {
            return;
        }
        let ended = self
            .tracker
            .try_update_value(|tracker| {
                if is_disabling {
                    return tracker.disable(pointer_type);
                }
                tracker.pointer_leave(pointer_type, false)
            })
            .unwrap_or(false);
        if !ended {
            return;
        }
        let listener = self.over.try_update_value(Option::take).flatten();
        queue_microtask(move || drop(listener));
        self.is_hovered.set(false);
    }
}

/// The focus kept where it was while a click moves it (`preventFocus`):
/// the focus events of the move are stopped, and the element that had the
/// focus takes it back, until the next frame.
#[derive(Clone)]
struct KeptFocus {
    listeners: Rc<RefCell<Vec<Listener>>>,
    frame: Rc<Cell<Option<AnimationFrameRequestHandle>>>,
}

impl KeptFocus {
    /// Stops keeping the focus (`cleanup`).
    fn release(&self) {
        let frame = self.frame.take();
        if let Some(frame) = frame {
            frame.cancel();
        }
        let listeners = self.listeners.take();
        queue_microtask(move || drop(listeners));
        IGNORES_FOCUS.with(|ignores| ignores.set(false));
    }
}

/// Whether `node` is `element` or inside it.
fn is_within(element: &Element, node: Option<EventTarget>) -> bool {
    let node = node.and_then(|node| node.dyn_into::<Node>().ok());
    node.is_some_and(|node| element.contains(Some(&node)))
}

/// Keeps the focus where it is while a press on `target` would move it to
/// the nearest focusable element around `target`, as React Aria's
/// `preventFocus` does. None when the focus is already there.
fn keep_focus(target: Option<Element>) -> Option<KeptFocus> {
    let focusable = target.and_then(|target| target.closest(FOCUSABLE_SELECTOR).ok().flatten());
    let active = document().active_element()?;
    let is_already_there = focusable.as_ref() == Some(&active);
    if is_already_there {
        return None;
    }
    IGNORES_FOCUS.with(|ignores| ignores.set(true));
    let kept = KeptFocus {
        listeners: Rc::new(RefCell::new(Vec::new())),
        frame: Rc::new(Cell::new(None)),
    };
    let is_refocusing = Rc::new(Cell::new(false));
    let window: EventTarget = window().into();
    let mut listeners = Vec::new();
    for kind in ["blur", "focusout"] {
        let active = active.clone();
        let refocusing = Rc::clone(&is_refocusing);
        let release = kept.clone();
        let has_target = focusable.is_some();
        let listener = Listener::new(&window, kind, CAPTURE, move |event| {
            let is_from_active = is_within(&active, event.target());
            let stops = is_from_active || refocusing.get();
            if !stops {
                return;
            }
            event.stop_immediate_propagation();
            let is_focus_out = kind == "focusout";
            let refocuses = is_focus_out && !has_target && !refocusing.get();
            if refocuses {
                refocusing.set(true);
                refocus(&active);
                release.release();
            }
        });
        listeners.push(listener);
    }
    for kind in ["focus", "focusin"] {
        let active = active.clone();
        let refocusing = Rc::clone(&is_refocusing);
        let release = kept.clone();
        let focusable = focusable.clone();
        let listener = Listener::new(&window, kind, CAPTURE, move |event| {
            let is_to_target = focusable
                .as_ref()
                .is_some_and(|focusable| is_within(focusable, event.target()));
            let stops = is_to_target || refocusing.get();
            if !stops {
                return;
            }
            event.stop_immediate_propagation();
            let is_focus_in = kind == "focusin";
            let refocuses = is_focus_in && !refocusing.get();
            if refocuses {
                refocusing.set(true);
                refocus(&active);
                release.release();
            }
        });
        listeners.push(listener);
    }
    kept.listeners.replace(listeners);
    let release = kept.clone();
    let frame = request_animation_frame_with_handle(move || release.release()).ok();
    kept.frame.set(frame);
    Some(kept)
}

/// Gives the focus back to `active` without scrolling.
fn refocus(active: &Element) {
    let Some(active) = active.dyn_ref::<HtmlElement>() else {
        return;
    };
    focus_without_scrolling(active);
}

/// An id for one part, as React Aria writes it (`react-aria-` first).
pub(crate) fn use_aria_id() -> String {
    let id = use_id();
    format!("{ID_PREFIX}{id}")
}
