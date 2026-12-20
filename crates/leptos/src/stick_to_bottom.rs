use std::cell::Cell;
use std::time::Duration;

use js_sys::Reflect;
use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::tachys::html::node_ref::NodeRefContainer;
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use ndekoui_core::stick_to_bottom::{
    FrameTime, RunStep, ScrollElement, ScrollMetrics, ScrollNote, ScrollRun, StickState,
};
pub use ndekoui_core::stick_to_bottom::{ScrollBehaviour, ScrollSpring, StickBehaviours};
use web_sys::{
    AddEventListenerOptions, Element, Event, EventTarget, HtmlElement, Node, ResizeObserver,
    ResizeObserverEntry, WheelEvent,
};

const SCROLL_TOP: &str = "scrollTop";
const OVERFLOW: &str = "overflow";
const SCROLL_BEHAVIOR: &str = "scroll-behavior";
const VISIBLE: &str = "visible";
const AUTO: &str = "auto";
const SCROLL: &str = "scroll";
const SCROLL_EVENT: &str = "scroll";
const WHEEL_EVENT: &str = "wheel";
const MOUSE_DOWN: &str = "mousedown";
const MOUSE_UP: &str = "mouseup";
const CLICK: &str = "click";

const SETTLE_DELAY: Duration = Duration::from_millis(1);

thread_local! {
    static IS_MOUSE_DOWN: Cell<bool> = const { Cell::new(false) };
    static IS_FOLLOWING_MOUSE: Cell<bool> = const { Cell::new(false) };
}

#[derive(Clone, Copy)]
pub struct StickToBottom {
    state: StoredValue<StickState>,
    behaviours: Signal<StickBehaviours>,
    scroll: RwSignal<Option<HtmlElement>, LocalStorage>,
    content: RwSignal<Option<Element>, LocalStorage>,
    at_bottom: RwSignal<bool>,
    near_bottom: RwSignal<bool>,
    escaped: RwSignal<bool>,
}

#[derive(Clone, Copy)]
pub struct ScrollNode {
    element: RwSignal<Option<HtmlElement>, LocalStorage>,
}

impl<E: ElementType> NodeRefContainer<E> for ScrollNode {
    fn load(self, element: &Element) {
        let loaded = element.clone();
        let html = loaded.dyn_into::<HtmlElement>().ok();
        self.element.set(html);
    }
}

#[derive(Clone, Copy)]
pub struct ContentNode {
    element: RwSignal<Option<Element>, LocalStorage>,
}

impl<E: ElementType> NodeRefContainer<E> for ContentNode {
    fn load(self, element: &Element) {
        let loaded = element.clone();
        self.element.set(Some(loaded));
    }
}

#[derive(Clone, Copy, PartialEq)]
struct StickView {
    at_bottom: bool,
    near_bottom: bool,
    escaped: bool,
}

impl StickView {
    fn of(state: &StickState) -> Self {
        Self {
            at_bottom: state.is_at_bottom(),
            near_bottom: state.is_near_bottom(),
            escaped: state.escaped_from_lock(),
        }
    }
}

struct PageScroll<'a> {
    scroll: Option<&'a HtmlElement>,
    has_content: bool,
}

impl ScrollElement for PageScroll<'_> {
    fn metrics(&self) -> ScrollMetrics {
        let Some(scroll) = self.scroll else {
            return ScrollMetrics::default();
        };
        if !self.has_content {
            return ScrollMetrics::default();
        }
        let scroll_top = scroll_top_of(scroll);
        let scroll_height = scroll.scroll_height();
        let client_height = scroll.client_height();
        ScrollMetrics {
            scroll_top,
            scroll_height: f64::from(scroll_height),
            client_height: f64::from(client_height),
        }
    }

    fn jump_to(&mut self, scroll_top: f64) -> f64 {
        let Some(scroll) = self.scroll else {
            return 0.0;
        };
        jump(scroll, scroll_top)
    }
}

impl StickToBottom {
    pub fn scroll_node(&self) -> ScrollNode {
        ScrollNode {
            element: self.scroll,
        }
    }

    pub fn content_node(&self) -> ContentNode {
        ContentNode {
            element: self.content,
        }
    }

    pub fn is_at_bottom(&self) -> bool {
        self.at_bottom.get()
    }

    pub fn is_near_bottom(&self) -> bool {
        self.near_bottom.get()
    }

    pub fn escaped_from_lock(&self) -> bool {
        self.escaped.get()
    }

    pub fn scroll_to_bottom(&self) {
        self.scroll_to_bottom_with(ScrollBehaviour::SMOOTH);
    }

    pub fn scroll_to_bottom_with(&self, behaviour: ScrollBehaviour) {
        let now = js_sys::Date::now();
        let started = self.act(|state, element| state.scroll_to_bottom(behaviour, now, element));
        let Some(Some(run)) = started else {
            return;
        };
        self.play(run);
    }

    pub fn stop_scroll(&self) {
        self.act(|state, _| state.stop_scroll());
    }

    fn act<R>(self, action: impl FnOnce(&mut StickState, &mut PageScroll<'_>) -> R) -> Option<R> {
        let scroll = self.scroll.try_get_untracked().flatten();
        let content = self.content.try_get_untracked().flatten();
        let has_content = content.is_some();
        let mut element = PageScroll {
            scroll: scroll.as_ref(),
            has_content,
        };
        let acted = self.state.try_update_value(|state| {
            let result = action(state, &mut element);
            let view = StickView::of(state);
            (result, view)
        });
        let (result, view) = acted?;
        self.show(view);
        Some(result)
    }

    fn show(self, view: StickView) {
        set_if_changed(self.at_bottom, view.at_bottom);
        set_if_changed(self.near_bottom, view.near_bottom);
        set_if_changed(self.escaped, view.escaped);
    }

    fn play(self, run: ScrollRun) {
        request_animation_frame(move || self.play_frame(run));
    }

    fn play_frame(self, mut run: ScrollRun) {
        let is_selecting = self.is_selecting();
        let now = js_sys::Date::now();
        let tick = performance_now();
        let time = FrameTime {
            now,
            tick,
            is_selecting,
        };
        let behaviours = self.behaviours.try_get_untracked();
        let behaviours = behaviours.unwrap_or_default();
        let played = self.act(|state, element| run.frame(state, time, behaviours.resize, element));
        let Some(step) = played else {
            return;
        };
        match step {
            RunStep::Next => self.play(run),
            RunStep::Again(next) => self.play(next),
            RunStep::Done(_) => request_animation_frame(move || self.rest()),
        }
    }

    fn rest(self) {
        self.act(|state, _| state.rest_after_run());
    }

    fn scrolled(self, event: Event) {
        let scroll = self.scroll.try_get_untracked().flatten();
        let Some(scroll) = scroll else {
            return;
        };
        let target = event.target();
        let is_from_list = is_target(target.as_ref(), &scroll);
        if !is_from_list {
            return;
        }
        let noted = self.act(|state, element| state.note_scroll(element));
        let Some(note) = noted else {
            return;
        };
        set_timeout(move || self.settle(note), SETTLE_DELAY);
    }

    fn settle(self, note: ScrollNote) {
        let is_selecting = self.is_selecting();
        self.act(|state, element| state.settle_scroll(note, is_selecting, element));
    }

    fn wheeled(self, event: WheelEvent) {
        let scroll = self.scroll.try_get_untracked().flatten();
        let Some(scroll) = scroll else {
            return;
        };
        let target = event.target();
        let target = target.and_then(|target| target.dyn_into::<Element>().ok());
        let Some(target) = target else {
            return;
        };
        let Some(scroller) = scrolling_ancestor(target) else {
            return;
        };
        let scroll_element: &Element = scroll.as_ref();
        let is_list = scroller == *scroll_element;
        if !is_list {
            return;
        }
        let delta_y = event.delta_y();
        self.act(|state, element| state.wheel(delta_y, element));
    }

    fn resized(self, height: f64) {
        let now = js_sys::Date::now();
        let behaviours = self.behaviours.try_get_untracked();
        let behaviours = behaviours.unwrap_or_default();
        let resized = self.act(|state, element| state.resize(height, behaviours, now, element));
        let Some(resize) = resized else {
            return;
        };
        if let Some(run) = resize.run {
            self.play(run);
        }
        let difference = resize.difference;
        request_animation_frame(move || {
            set_timeout(move || self.forget(difference), SETTLE_DELAY);
        });
    }

    fn forget(self, difference: f64) {
        self.act(|state, _| state.forget_resize(difference));
    }

    fn is_selecting(self) -> bool {
        let scroll = self.scroll.try_get_untracked().flatten();
        let Some(scroll) = scroll else {
            return false;
        };
        let is_mouse_down = IS_MOUSE_DOWN.with(Cell::get);
        if !is_mouse_down {
            return false;
        }
        selection_touches(&scroll)
    }
}

pub fn use_stick_to_bottom(behaviours: impl Into<Signal<StickBehaviours>>) -> StickToBottom {
    let behaviours = behaviours.into();
    let state = StickState::new(true);
    let view = StickView::of(&state);
    let stick = StickToBottom {
        state: StoredValue::new(state),
        behaviours,
        scroll: RwSignal::new_local(None),
        content: RwSignal::new_local(None),
        at_bottom: RwSignal::new(view.at_bottom),
        near_bottom: RwSignal::new(view.near_bottom),
        escaped: RwSignal::new(view.escaped),
    };
    Effect::new(move |_| {
        let Some(scroll) = stick.scroll.get() else {
            return;
        };
        follow_mouse_button();
        let_scroll(&scroll);
        let listeners = ScrollListeners::start(&scroll, stick);
        StoredValue::new_local(listeners);
    });
    Effect::new(move |_| {
        let Some(content) = stick.content.get() else {
            return;
        };
        let watch = ContentWatch::start(&content, stick);
        StoredValue::new_local(watch);
    });
    stick
}

fn set_if_changed(signal: RwSignal<bool>, value: bool) {
    let current = signal.try_get_untracked();
    let is_same = current == Some(value);
    if is_same {
        return;
    }
    signal.try_set(value);
}

fn scroll_top_of(element: &HtmlElement) -> f64 {
    let key = JsValue::from_str(SCROLL_TOP);
    let value = Reflect::get(element, &key).ok();
    let number = value.and_then(|value| value.as_f64());
    number.unwrap_or(0.0)
}

fn set_scroll_top(element: &HtmlElement, scroll_top: f64) {
    let key = JsValue::from_str(SCROLL_TOP);
    let value = JsValue::from_f64(scroll_top);
    let _ = Reflect::set(element, &key, &value);
}

fn computed_property(element: &Element, name: &str) -> String {
    let style = window().get_computed_style(element);
    let Ok(Some(style)) = style else {
        return String::new();
    };
    let value = style.get_property_value(name);
    value.unwrap_or_default()
}

fn smooth_behaviour_of(element: &HtmlElement) -> Option<String> {
    let behaviour = computed_property(element, SCROLL_BEHAVIOR);
    let is_auto = behaviour == AUTO;
    if is_auto {
        return None;
    }
    Some(behaviour)
}

fn jump(element: &HtmlElement, scroll_top: f64) -> f64 {
    let smooth = smooth_behaviour_of(element);
    let style = element.style();
    if smooth.is_some() {
        let _ = style.set_property(SCROLL_BEHAVIOR, AUTO);
    }
    set_scroll_top(element, scroll_top);
    let reached = scroll_top_of(element);
    if let Some(behaviour) = smooth {
        let _ = style.set_property(SCROLL_BEHAVIOR, &behaviour);
    }
    reached
}

fn let_scroll(element: &HtmlElement) {
    let overflow = computed_property(element, OVERFLOW);
    let is_visible = overflow == VISIBLE;
    if !is_visible {
        return;
    }
    let style = element.style();
    let _ = style.set_property(OVERFLOW, AUTO);
}

fn is_target(target: Option<&EventTarget>, element: &HtmlElement) -> bool {
    let element_target: &EventTarget = element.as_ref();
    target == Some(element_target)
}

fn is_scrolling(element: &Element) -> bool {
    let overflow = computed_property(element, OVERFLOW);
    let is_scroll = overflow == SCROLL;
    let is_auto = overflow == AUTO;
    is_scroll || is_auto
}

fn scrolling_ancestor(target: Element) -> Option<Element> {
    let mut element = target;
    loop {
        let scrolls = is_scrolling(&element);
        if scrolls {
            return Some(element);
        }
        element = element.parent_element()?;
    }
}

fn selection_touches(scroll: &HtmlElement) -> bool {
    let selection = window().get_selection();
    let Ok(Some(selection)) = selection else {
        return false;
    };
    let has_range = selection.range_count() > 0;
    if !has_range {
        return false;
    }
    let Ok(range) = selection.get_range_at(0) else {
        return false;
    };
    let Ok(common) = range.common_ancestor_container() else {
        return false;
    };
    let list: &Node = scroll.as_ref();
    let holds_list = common.contains(Some(list));
    let is_inside_list = list.contains(Some(&common));
    holds_list || is_inside_list
}

fn performance_now() -> f64 {
    let performance = window().performance();
    let now = performance.map(|performance| performance.now());
    now.unwrap_or(0.0)
}

fn follow_mouse_button() {
    let is_following = IS_FOLLOWING_MOUSE.with(Cell::get);
    if is_following {
        return;
    }
    IS_FOLLOWING_MOUSE.with(|cell| cell.set(true));
    let document = document();
    note_mouse_button(&document, MOUSE_DOWN, true);
    note_mouse_button(&document, MOUSE_UP, false);
    note_mouse_button(&document, CLICK, false);
}

fn note_mouse_button(document: &web_sys::Document, kind: &str, is_down: bool) {
    let listener = Closure::<dyn FnMut()>::new(move || {
        IS_MOUSE_DOWN.with(|cell| cell.set(is_down));
    });
    let callback = listener.as_ref().unchecked_ref();
    let _ = document.add_event_listener_with_callback(kind, callback);
    listener.forget();
}

struct ScrollListeners {
    element: HtmlElement,
    on_scroll: Closure<dyn FnMut(Event)>,
    on_wheel: Closure<dyn FnMut(WheelEvent)>,
}

impl ScrollListeners {
    fn start(element: &HtmlElement, stick: StickToBottom) -> Self {
        let on_scroll = Closure::<dyn FnMut(Event)>::new(move |event| stick.scrolled(event));
        let on_wheel = Closure::<dyn FnMut(WheelEvent)>::new(move |event| stick.wheeled(event));
        let options = AddEventListenerOptions::new();
        options.set_passive(true);
        let scroll_callback = on_scroll.as_ref().unchecked_ref();
        let _ = element.add_event_listener_with_callback_and_add_event_listener_options(
            SCROLL_EVENT,
            scroll_callback,
            &options,
        );
        let wheel_callback = on_wheel.as_ref().unchecked_ref();
        let _ = element.add_event_listener_with_callback_and_add_event_listener_options(
            WHEEL_EVENT,
            wheel_callback,
            &options,
        );
        Self {
            element: element.clone(),
            on_scroll,
            on_wheel,
        }
    }
}

impl Drop for ScrollListeners {
    fn drop(&mut self) {
        let scroll_callback = self.on_scroll.as_ref().unchecked_ref();
        let _ = self
            .element
            .remove_event_listener_with_callback(SCROLL_EVENT, scroll_callback);
        let wheel_callback = self.on_wheel.as_ref().unchecked_ref();
        let _ = self
            .element
            .remove_event_listener_with_callback(WHEEL_EVENT, wheel_callback);
    }
}

struct ContentWatch {
    observer: ResizeObserver,
    _on_resize: Closure<dyn FnMut(js_sys::Array)>,
}

impl ContentWatch {
    fn start(content: &Element, stick: StickToBottom) -> Option<Self> {
        let on_resize = Closure::<dyn FnMut(js_sys::Array)>::new(move |entries| {
            let Some(height) = content_height_of(&entries) else {
                return;
            };
            stick.resized(height);
        });
        let callback = on_resize.as_ref().unchecked_ref();
        let observer = ResizeObserver::new(callback).ok()?;
        observer.observe(content);
        let watch = Self {
            observer,
            _on_resize: on_resize,
        };
        Some(watch)
    }
}

impl Drop for ContentWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

fn content_height_of(entries: &js_sys::Array) -> Option<f64> {
    let first_entry = entries.get(0);
    let entry = first_entry.dyn_into::<ResizeObserverEntry>().ok()?;
    let content_rect = entry.content_rect();
    let height = content_rect.height();
    Some(height)
}
