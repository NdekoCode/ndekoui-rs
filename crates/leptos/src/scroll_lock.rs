//! Base UI's page scroll lock for Leptos: while a modal popup is open, the
//! page behind it does not scroll. All the popups open at once share one
//! lock, taken a task after the first asks and released a task after the
//! last lets go, so a popup that replaces another keeps the page still.
//!
//! ```ignore
//! use_scroll_lock(Signal::derive(move || is_open.get()));
//! ```
//!
//! With scrollbars that float over the page, the lock hides the overflow
//! of the element that scrolls the page. With scrollbars that take room, it
//! keeps their gutter, so the page does not shift, and gives `<html>` the
//! `data-base-ui-scroll-locked` attribute. A page whose scroll is already
//! locked is left alone until that lock goes.

use std::cell::RefCell;
use std::time::Duration;

use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use ndekoui_core::scroll_lock::{ScrollLockCount, locked_gutter, locked_length};
use web_sys::{CssStyleDeclaration, Element, HtmlElement, MutationObserver, MutationObserverInit};

use crate::listener::{BUBBLE, Listener};

const OVERFLOW: &str = "overflow";
const OVERFLOW_X: &str = "overflow-x";
const OVERFLOW_Y: &str = "overflow-y";
const DISPLAY: &str = "display";
const HIDDEN: &str = "hidden";
const CLIP: &str = "clip";
const SCROLL: &str = "scroll";
const SCROLLBAR_GUTTER: &str = "scrollbar-gutter";
const STABLE: &str = "stable";
const SCROLL_BEHAVIOR: &str = "scroll-behavior";
const UNSET: &str = "unset";
const POSITION: &str = "position";
const RELATIVE: &str = "relative";
const HEIGHT: &str = "height";
const WIDTH: &str = "width";
const BOX_SIZING: &str = "box-sizing";
const BORDER_BOX: &str = "border-box";
const MARGIN_TOP: &str = "margin-top";
const MARGIN_BOTTOM: &str = "margin-bottom";
const MARGIN_LEFT: &str = "margin-left";
const MARGIN_RIGHT: &str = "margin-right";
const FULL_HEIGHT: &str = "100dvh";
const FULL_WIDTH: &str = "100vw";
const LOCKED_ATTRIBUTE: &str = "data-base-ui-scroll-locked";
const PRESENT: &str = "";
const RESIZE: &str = "resize";
/// The overflow values that let an element scroll or clip, as Floating
/// UI's `isOverflowElement` reads them.
const OVERFLOW_VALUES: [&str; 5] = ["auto", "scroll", "overlay", "hidden", "clip"];
/// The displays on which an overflow does nothing.
const NO_OVERFLOW_DISPLAYS: [&str; 2] = ["inline", "contents"];
/// The `<html>` styles the inset lock writes and puts back.
const HTML_STYLES: [&str; 3] = [SCROLLBAR_GUTTER, OVERFLOW_Y, OVERFLOW_X];
/// The `<body>` styles the inset lock writes and puts back.
const BODY_STYLES: [&str; 7] = [
    POSITION,
    HEIGHT,
    WIDTH,
    BOX_SIZING,
    OVERFLOW_Y,
    OVERFLOW_X,
    SCROLL_BEHAVIOR,
];

thread_local! {
    static LOCKER: RefCell<Locker> = RefCell::new(Locker::default());
}

/// The one lock of the page.
#[derive(Default)]
struct Locker {
    count: ScrollLockCount,
    restore: Option<Restore>,
}

/// What puts the page back once the lock goes.
enum Restore {
    /// The site keeps `<html>` from scrolling on its own.
    Nothing,
    /// Another lock holds the page: this one waits for it to go.
    Waiting(Waiting),
    /// The overflow hidden on the element that scrolls the page.
    Overlay(SavedStyles),
    /// The gutter kept and the body sized to the viewport.
    Inset(InsetLock),
}

struct Waiting {
    observer: MutationObserver,
    _callback: Closure<dyn FnMut()>,
}

/// An element's inline styles, as they were before the lock.
struct SavedStyles {
    element: HtmlElement,
    values: Vec<(&'static str, String)>,
}

impl SavedStyles {
    fn save(element: &HtmlElement, properties: &[&'static str]) -> Self {
        let style = element.style();
        let mut values = Vec::new();
        for property in properties {
            let value = style.get_property_value(property).unwrap_or_default();
            values.push((*property, value));
        }
        let element = element.clone();
        Self { element, values }
    }

    fn put_back(&self) {
        let style = self.element.style();
        for (property, value) in &self.values {
            let _ = style.set_property(property, value);
        }
    }
}

/// The lock of a page whose scrollbars take room.
struct InsetLock {
    state: std::rc::Rc<RefCell<InsetState>>,
    _resize: Listener,
}

#[derive(Default)]
struct InsetState {
    html: Option<SavedStyles>,
    body: Option<SavedStyles>,
    html_scroll_behavior: String,
    scroll_top: i32,
    scroll_left: i32,
    gutter_only: bool,
    resize_frame: Option<AnimationFrameRequestHandle>,
}

/// Locks the page's scroll while `enabled` holds.
pub fn use_scroll_lock(enabled: Signal<bool>) {
    let holds = StoredValue::new(false);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let wanted = enabled.get();
        let held = holds.get_value();
        if wanted == held {
            return;
        }
        holds.set_value(wanted);
        if wanted {
            acquire();
            return;
        }
        release();
    });
    on_cleanup(move || {
        let held = holds.try_get_value().unwrap_or_default();
        if held {
            release();
        }
    });
}

fn acquire() {
    let schedules = LOCKER.with_borrow_mut(|locker| locker.count.acquire());
    if schedules {
        set_timeout(lock, Duration::ZERO);
    }
}

fn release() {
    let schedules = LOCKER.with_borrow_mut(|locker| locker.count.release());
    if schedules {
        set_timeout(unlock, Duration::ZERO);
    }
}

fn lock() {
    let should_lock = LOCKER.with_borrow(|locker| locker.count.should_lock());
    if !should_lock {
        return;
    }
    let restore = take_lock();
    LOCKER.with_borrow_mut(|locker| {
        locker.count.locked();
        locker.restore = Some(restore);
    });
}

fn unlock() {
    let restore = LOCKER.with_borrow_mut(|locker| {
        let should_unlock = locker.count.should_unlock();
        if !should_unlock {
            return None;
        }
        locker.count.unlocked();
        locker.restore.take()
    });
    if let Some(restore) = restore {
        put_back(restore);
    }
}

fn put_back(restore: Restore) {
    match restore {
        Restore::Nothing => {}
        Restore::Waiting(waiting) => waiting.observer.disconnect(),
        Restore::Overlay(saved) => saved.put_back(),
        Restore::Inset(inset) => {
            let mut state = inset.state.borrow_mut();
            if let Some(frame) = state.resize_frame.take() {
                frame.cancel();
            }
            unlock_inset(&mut state);
        }
    }
}

/// Locks the page, as Base UI's `ScrollLocker.lock` chooses how.
fn take_lock() -> Restore {
    let Some((html, body)) = page_elements() else {
        return Restore::Nothing;
    };
    let html_overflow = computed(&html, OVERFLOW_Y);
    let site_locks_html = is_locked_overflow(&html_overflow);
    if site_locks_html {
        return Restore::Nothing;
    }
    let is_locked = is_page_locked(&html, &body);
    if is_locked {
        return wait_for_other_lock(&html, &body);
    }
    let has_overlay_scrollbars = is_ios() || !has_inset_scrollbars(&html);
    if has_overlay_scrollbars {
        let scroller = viewport_scroller(&html, &body);
        let saved = SavedStyles::save(&scroller, &[OVERFLOW_Y, OVERFLOW_X]);
        let style = scroller.style();
        let _ = style.set_property(OVERFLOW_Y, HIDDEN);
        let _ = style.set_property(OVERFLOW_X, HIDDEN);
        return Restore::Overlay(saved);
    }
    lock_inset()
}

/// Waits until another lock lets the page go, then locks it.
fn wait_for_other_lock(html: &HtmlElement, body: &HtmlElement) -> Restore {
    let watched_html = html.clone();
    let watched_body = body.clone();
    let callback = Closure::<dyn FnMut()>::new(move || {
        let still_locked = is_page_locked(&watched_html, &watched_body);
        if still_locked {
            return;
        }
        let waiting = LOCKER.with_borrow_mut(|locker| {
            locker.count.unlocked();
            locker.restore.take()
        });
        if let Some(Restore::Waiting(waiting)) = waiting {
            waiting.observer.disconnect();
        }
        lock();
    });
    let Ok(observer) = MutationObserver::new(callback.as_ref().unchecked_ref()) else {
        return Restore::Nothing;
    };
    let options = MutationObserverInit::new();
    options.set_attributes(true);
    let _ = observer.observe_with_options(html, &options);
    let _ = observer.observe_with_options(body, &options);
    let waiting = Waiting {
        observer,
        _callback: callback,
    };
    Restore::Waiting(waiting)
}

fn lock_inset() -> Restore {
    let is_webkit = is_webkit();
    let is_zoomed = visual_viewport_scale() != 1.0;
    let skips = is_webkit && is_zoomed;
    if skips {
        return Restore::Nothing;
    }
    let state = std::rc::Rc::new(RefCell::new(InsetState::default()));
    lock_inset_scroll(&mut state.borrow_mut());
    let resized = state.clone();
    let resize = Listener::new(&window(), RESIZE, BUBBLE, move |_| {
        let mut current = resized.borrow_mut();
        unlock_inset(&mut current);
        let relocked = resized.clone();
        let frame = request_animation_frame_with_handle(move || {
            let mut state = relocked.borrow_mut();
            state.resize_frame = None;
            lock_inset_scroll(&mut state);
        });
        current.resize_frame = frame.ok();
    });
    let inset = InsetLock {
        state,
        _resize: resize,
    };
    Restore::Inset(inset)
}

/// Keeps the scrollbar's gutter and sizes the body to the viewport, as Base
/// UI's `preventScrollInsetScrollbars` does.
fn lock_inset_scroll(state: &mut InsetState) {
    let Some((html, body)) = page_elements() else {
        return;
    };
    let window = window();
    let page_gutter = computed(&html, SCROLLBAR_GUTTER);
    let gutter = locked_gutter(&page_gutter);
    state.scroll_top = html.scroll_top();
    state.scroll_left = html.scroll_left();
    state.html = Some(SavedStyles::save(&html, &HTML_STYLES));
    state.html_scroll_behavior = inline(&html, SCROLL_BEHAVIOR);
    state.body = Some(SavedStyles::save(&body, &BODY_STYLES));
    let is_scrollable_y = html.scroll_height() > html.client_height();
    let is_scrollable_x = html.scroll_width() > html.client_width();
    let scrolls_y = has_constant_scroll(&html, &body, OVERFLOW_Y);
    let scrolls_x = has_constant_scroll(&html, &body, OVERFLOW_X);
    let inner_width = window_length(window.inner_width());
    let inner_height = window_length(window.inner_height());
    let body_width = f64::from(body.client_width());
    let body_height = f64::from(body.client_height());
    let scrollbar_width = (inner_width - body_width).max(0.0);
    let scrollbar_height = (inner_height - body_height).max(0.0);
    let margin_y = pixels(&body, MARGIN_TOP) + pixels(&body, MARGIN_BOTTOM);
    let margin_x = pixels(&body, MARGIN_LEFT) + pixels(&body, MARGIN_RIGHT);
    let scroller = viewport_scroller(&html, &body);
    state.gutter_only = supports_stable_gutter(&html, &scroller);
    // Writes only from here: the reads above stay free of layout changes.
    let html_style = html.style();
    if state.gutter_only {
        let _ = html_style.set_property(SCROLLBAR_GUTTER, gutter);
        let scroller_style = scroller.style();
        let _ = scroller_style.set_property(OVERFLOW_Y, HIDDEN);
        let _ = scroller_style.set_property(OVERFLOW_X, HIDDEN);
        return;
    }
    let _ = html_style.set_property(SCROLLBAR_GUTTER, gutter);
    let _ = html_style.set_property(OVERFLOW_Y, HIDDEN);
    let _ = html_style.set_property(OVERFLOW_X, HIDDEN);
    let keeps_scroll_y = is_scrollable_y || scrolls_y;
    if keeps_scroll_y {
        let _ = html_style.set_property(OVERFLOW_Y, SCROLL);
    }
    let keeps_scroll_x = is_scrollable_x || scrolls_x;
    if keeps_scroll_x {
        let _ = html_style.set_property(OVERFLOW_X, SCROLL);
    }
    let height = locked_length(FULL_HEIGHT, margin_y, scrollbar_height);
    let width = locked_length(FULL_WIDTH, margin_x, scrollbar_width);
    let body_style = body.style();
    let _ = body_style.set_property(POSITION, RELATIVE);
    let _ = body_style.set_property(HEIGHT, &height);
    let _ = body_style.set_property(WIDTH, &width);
    let _ = body_style.set_property(BOX_SIZING, BORDER_BOX);
    let _ = body_style.set_property(OVERFLOW_Y, HIDDEN);
    let _ = body_style.set_property(OVERFLOW_X, HIDDEN);
    let _ = body_style.set_property(SCROLL_BEHAVIOR, UNSET);
    body.set_scroll_top(state.scroll_top);
    body.set_scroll_left(state.scroll_left);
    let _ = html.set_attribute(LOCKED_ATTRIBUTE, PRESENT);
    let _ = html_style.set_property(SCROLL_BEHAVIOR, UNSET);
}

fn unlock_inset(state: &mut InsetState) {
    let Some((html, _)) = page_elements() else {
        return;
    };
    if let Some(saved) = &state.html {
        saved.put_back();
    }
    if let Some(saved) = &state.body {
        saved.put_back();
    }
    if state.gutter_only {
        return;
    }
    html.set_scroll_top(state.scroll_top);
    html.set_scroll_left(state.scroll_left);
    let _ = html.remove_attribute(LOCKED_ATTRIBUTE);
    let style = html.style();
    let _ = style.set_property(SCROLL_BEHAVIOR, &state.html_scroll_behavior);
}

/// Whether `scrollbar-gutter: stable` keeps the page's width when its
/// overflow goes from `scroll` to `hidden`.
fn supports_stable_gutter(html: &HtmlElement, scroller: &HtmlElement) -> bool {
    let supported = supports(SCROLLBAR_GUTTER, STABLE);
    if !supported {
        return false;
    }
    let scroller_style = scroller.style();
    let html_style = html.style();
    let scroller_overflow = inline(scroller, OVERFLOW_Y);
    let html_gutter = inline(html, SCROLLBAR_GUTTER);
    let _ = html_style.set_property(SCROLLBAR_GUTTER, STABLE);
    let _ = scroller_style.set_property(OVERFLOW_Y, SCROLL);
    let before = scroller.offset_width();
    let _ = scroller_style.set_property(OVERFLOW_Y, HIDDEN);
    let after = scroller.offset_width();
    let _ = scroller_style.set_property(OVERFLOW_Y, &scroller_overflow);
    let _ = html_style.set_property(SCROLLBAR_GUTTER, &html_gutter);
    before == after
}

fn page_elements() -> Option<(HtmlElement, HtmlElement)> {
    let document = document();
    let root = document.document_element()?;
    let html = root.dyn_into::<HtmlElement>().ok()?;
    let body = document.body()?;
    Some((html, body))
}

/// The element that scrolls the page: `<html>` when it sets an overflow,
/// `<body>` otherwise.
fn viewport_scroller(html: &HtmlElement, body: &HtmlElement) -> HtmlElement {
    let html_overflows = is_overflow_element(html);
    if html_overflows {
        return html.clone();
    }
    body.clone()
}

fn is_page_locked(html: &HtmlElement, body: &HtmlElement) -> bool {
    let scroller = viewport_scroller(html, body);
    let overflow = computed(&scroller, OVERFLOW_Y);
    is_locked_overflow(&overflow)
}

fn is_locked_overflow(overflow: &str) -> bool {
    let is_hidden = overflow.contains(HIDDEN);
    let is_clip = overflow.contains(CLIP);
    is_hidden || is_clip
}

fn is_overflow_element(element: &Element) -> bool {
    let overflow = computed(element, OVERFLOW);
    let overflow_y = computed(element, OVERFLOW_Y);
    let overflow_x = computed(element, OVERFLOW_X);
    let display = computed(element, DISPLAY);
    let values = format!("{overflow}{overflow_y}{overflow_x}");
    let overflows = OVERFLOW_VALUES.iter().any(|value| values.contains(value));
    let shows_overflow = !NO_OVERFLOW_DISPLAYS.contains(&display.as_str());
    overflows && shows_overflow
}

fn has_constant_scroll(html: &HtmlElement, body: &HtmlElement, property: &str) -> bool {
    let html_scrolls = computed(html, property) == SCROLL;
    let body_scrolls = computed(body, property) == SCROLL;
    html_scrolls || body_scrolls
}

fn has_inset_scrollbars(html: &HtmlElement) -> bool {
    let inner_width = window_length(window().inner_width());
    let client_width = f64::from(html.client_width());
    inner_width - client_width > 0.0
}

fn computed_style(element: &Element) -> Option<CssStyleDeclaration> {
    window().get_computed_style(element).ok().flatten()
}

fn computed(element: &Element, property: &str) -> String {
    let Some(style) = computed_style(element) else {
        return String::new();
    };
    style.get_property_value(property).unwrap_or_default()
}

fn inline(element: &HtmlElement, property: &str) -> String {
    let style = element.style();
    style.get_property_value(property).unwrap_or_default()
}

fn pixels(element: &Element, property: &str) -> f64 {
    let value = computed(element, property);
    let number = value.trim_end_matches("px");
    number.parse().unwrap_or_default()
}

fn window_length(
    length: Result<leptos::wasm_bindgen::JsValue, leptos::wasm_bindgen::JsValue>,
) -> f64 {
    let Ok(length) = length else {
        return 0.0;
    };
    length.as_f64().unwrap_or_default()
}

fn supports(property: &str, value: &str) -> bool {
    web_sys::css::supports_with_value(property, value).unwrap_or_default()
}

/// Whether the page runs in WebKit, as Floating UI's `isWebKit` tells it.
fn is_webkit() -> bool {
    supports("-webkit-backdrop-filter", "none")
}

/// Whether the page runs on an iPhone, an iPad or an iPod.
fn is_ios() -> bool {
    let navigator = window().navigator();
    let platform = navigator.platform().unwrap_or_default();
    let is_mobile_device = platform.starts_with("iP");
    let is_ipad_as_mac = platform == "MacIntel" && navigator.max_touch_points() > 1;
    is_mobile_device || is_ipad_as_mac
}

fn visual_viewport_scale() -> f64 {
    let Some(viewport) = window().visual_viewport() else {
        return 1.0;
    };
    viewport.scale()
}
