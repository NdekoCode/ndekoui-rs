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

const ID_PREFIX: &str = "react-aria-";

pub const PRESSABLE_ATTRIBUTE: &str = "data-react-aria-pressable";

const PRESSABLE_STYLE_ID: &str = "react-aria-pressable-style";

const PRESSABLE_STYLE: &str =
    "@layer {\n  [data-react-aria-pressable] {\n    touch-action: pan-x pan-y pinch-zoom;\n  }\n}";

const EMULATED_MOUSE_MS: u64 = 500;

thread_local! {
    static MODALITY: RefCell<ModalityTracker> = RefCell::new(ModalityTracker::default());
    static MODALITY_CHANGE: ArcTrigger = ArcTrigger::new();
    static PAGE_LISTENERS: RefCell<Option<Vec<Listener>>> = const { RefCell::new(None) };
    static IGNORES_EMULATED_MOUSE: Cell<bool> = const { Cell::new(false) };
    static IGNORES_FOCUS: Cell<bool> = const { Cell::new(false) };
}

const FOCUSABLE_SELECTOR: &str = "input:not([disabled]):not([type=hidden]), select:not([disabled]), textarea:not([disabled]), button:not([disabled]), a[href], area[href], summary, iframe, object, embed, audio[controls], video[controls], [contenteditable]:not([contenteditable^=\"false\"]), [tabindex]";

pub(crate) fn is_mac() -> bool {
    let platform = window().navigator().platform().unwrap_or_default();
    let platform = platform.to_lowercase();
    platform.starts_with("mac")
}

pub(crate) fn is_android() -> bool {
    let agent = window().navigator().user_agent().unwrap_or_default();
    let agent = agent.to_lowercase();
    agent.contains("android")
}

fn notify_modality_change() {
    MODALITY_CHANGE.with(|trigger| trigger.notify());
}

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

fn modality_pointer(event: &Event) {
    let is_down = event.type_() == "pointerdown";
    let changed = MODALITY.with_borrow_mut(|modality| modality.pointer(is_down));
    if changed.is_some() {
        notify_modality_change();
    }
}

fn modality_click(event: &Event) {
    let Some(click) = event.dyn_ref::<web_sys::MouseEvent>() else {
        return;
    };
    if is_virtual_click_event(click) {
        MODALITY.with_borrow_mut(|modality| modality.virtual_click());
    }
}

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

fn modality_window_blur() {
    let ignores = IGNORES_FOCUS.with(Cell::get);
    if ignores {
        return;
    }
    MODALITY.with_borrow_mut(|modality| modality.window_blur());
}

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

pub fn is_focus_visible() -> bool {
    MODALITY.with_borrow(|modality| modality.is_focus_visible())
}

pub fn interaction_modality() -> Option<Modality> {
    MODALITY.with_borrow(|modality| modality.current)
}

pub fn focus_without_scrolling(element: &HtmlElement) {
    MODALITY.with_borrow_mut(|modality| modality.focus_call());
    let options = FocusOptions::new();
    options.set_prevent_scroll(true);
    let _ = element.focus_with_options(&options);
}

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

fn holds_target(container: &Element, event: &Event) -> bool {
    let target = event.target();
    let node = target.and_then(|target| target.dyn_into::<Node>().ok());
    node.is_some_and(|node| container.contains(Some(&node)))
}

fn current_element(event: &Event) -> Option<Element> {
    let target = event.current_target()?;
    target.dyn_into::<Element>().ok()
}

#[derive(Clone, Copy)]
pub struct FocusRing {
    is_focused: RwSignal<bool>,
    is_visible: RwSignal<bool>,
}

impl FocusRing {
    pub fn is_focused(&self) -> bool {
        self.is_focused.get()
    }

    pub fn is_focus_visible(&self) -> bool {
        let is_focused = self.is_focused.get();
        let is_visible = self.is_visible.get();
        is_focused && is_visible
    }

    pub fn focus(&self) {
        self.change(true);
    }

    pub fn blur(&self) {
        self.change(false);
    }

    fn change(&self, is_focused: bool) {
        self.is_focused.set(is_focused);
        self.is_visible.set(is_focus_visible());
    }
}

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

#[derive(Clone, Copy, Default)]
pub struct PressOptions {
    pub is_disabled: Signal<bool>,
    pub prevent_focus_on_press: bool,
    pub cancels_on_exit: Signal<bool>,
    pub on_press_start: Option<Callback<PressPointer>>,
    pub on_press_up: Option<Callback<PressPointer>>,
    pub on_press_end: Option<Callback<PressPointer>>,
    pub on_press: Option<Callback<PressPointer>>,
}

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
    pub fn is_pressed(&self) -> bool {
        self.is_pressed.get()
    }

    fn is_disabled(&self) -> bool {
        self.options.is_disabled.get_untracked()
    }

    fn step(&self, step: impl FnOnce(&mut PressTracker) -> PressResponse) -> PressResponse {
        let response = self.tracker.try_update_value(step);
        response.unwrap_or_default()
    }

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

    fn cancel(&self) {
        let is_disabled = self.is_disabled();
        let response = self.step(|tracker| tracker.cancel(is_disabled));
        self.answer(&response);
    }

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

    fn disable_text_selection(&self, element: &Element) {
        let Some(element) = element.dyn_ref::<HtmlElement>() else {
            return;
        };
        let style = element.style();
        let previous = style.get_property_value("user-select").unwrap_or_default();
        self.user_select.set_value(Some(previous));
        let _ = style.set_property("user-select", "none");
    }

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

    pub fn pointer_up(&self, event: &ev::PointerEvent) {
        let button = event.button();
        let pointer_type = event.pointer_type();
        let is_disabled = self.is_disabled();
        let response =
            self.step(|tracker| tracker.pointer_up_here(button, &pointer_type, is_disabled));
        self.answer(&response);
    }

    pub fn pointer_enter(&self, event: &ev::PointerEvent) {
        let pointer_id = event.pointer_id();
        let is_disabled = self.is_disabled();
        let response = self.step(|tracker| tracker.pointer_enter(pointer_id, is_disabled));
        self.answer(&response);
    }

    pub fn pointer_leave(&self, event: &ev::PointerEvent) {
        let pointer_id = event.pointer_id();
        let cancels = self.options.cancels_on_exit.get_untracked();
        let is_disabled = self.is_disabled();
        let response = self.step(|tracker| tracker.pointer_leave(pointer_id, cancels, is_disabled));
        self.answer(&response);
    }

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

    fn listen_for_key_up(&self) {
        let document: EventTarget = document().into();
        let press = *self;
        let listener = Listener::new(&document, "keyup", CAPTURE, move |event| {
            press.page_key_up(&event);
        });
        self.release
            .update_value(|listeners| listeners.push(listener));
    }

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

    pub fn drag_start(&self) {
        self.cancel();
    }
}

#[derive(Clone, Copy)]
pub struct Hover {
    is_disabled: Signal<bool>,
    tracker: StoredValue<HoverTracker>,
    is_hovered: RwSignal<bool>,
    target: StoredValue<Option<Element>, LocalStorage>,
    pointer_type: StoredValue<String>,
    over: StoredValue<Option<Listener>, LocalStorage>,
}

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
    pub fn is_hovered(&self) -> bool {
        self.is_hovered.get()
    }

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

    pub fn pointer_leave(&self, event: &ev::PointerEvent) {
        let is_disabled = self.is_disabled.get_untracked();
        if is_disabled {
            return;
        }
        let pointer_type = event.pointer_type();
        self.end(&pointer_type, false);
    }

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

#[derive(Clone)]
struct KeptFocus {
    listeners: Rc<RefCell<Vec<Listener>>>,
    frame: Rc<Cell<Option<AnimationFrameRequestHandle>>>,
}

impl KeptFocus {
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

fn is_within(element: &Element, node: Option<EventTarget>) -> bool {
    let node = node.and_then(|node| node.dyn_into::<Node>().ok());
    node.is_some_and(|node| element.contains(Some(&node)))
}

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

fn refocus(active: &Element) {
    let Some(active) = active.dyn_ref::<HtmlElement>() else {
        return;
    };
    focus_without_scrolling(active);
}

pub(crate) fn use_aria_id() -> String {
    let id = use_id();
    format!("{ID_PREFIX}{id}")
}
