//! Base UI 1.9.0's scroll area: a viewport that scrolls with its own
//! scrollbars hidden, and scrollbars drawn over it whose thumbs follow the
//! scroll, show while the pointer is over the area or it scrolls, and drag
//! or jump the viewport. `ndekoui_core::scroll_area` holds the rules; these
//! parts measure the page, apply them and follow the pointer. Pages read
//! left to right, as Base UI without a direction provider.
//!
//! Base UI's root renders the stylesheet that hides the viewport's own
//! scrollbars just before itself; here `DisableScrollbarStyle` renders it,
//! so attributes given to the root through `attr:` reach the root only.
//!
//! ```ignore
//! use ndekoui_leptos::Orientation;
//! use ndekoui_leptos::scroll_area::{
//!     DisableScrollbarStyle, ScrollAreaCorner, ScrollAreaRoot, ScrollAreaScrollbar,
//!     ScrollAreaThumb, ScrollAreaViewport,
//! };
//!
//! view! {
//!     <DisableScrollbarStyle />
//!     <ScrollAreaRoot>
//!         <ScrollAreaViewport>{children()}</ScrollAreaViewport>
//!         <ScrollAreaScrollbar orientation=Orientation::Vertical>
//!             <ScrollAreaThumb />
//!         </ScrollAreaScrollbar>
//!         <ScrollAreaCorner />
//!     </ScrollAreaRoot>
//! }
//! ```

use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use js_sys::{Array, Function, Object, Promise, Reflect};
use leptos::context::Provider;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use ndekoui_core::Orientation;
use ndekoui_core::scroll_area::{
    BarMetrics, DISABLE_SCROLLBAR_CLASS, DISABLE_SCROLLBAR_PRECEDENCE, DISABLE_SCROLLBAR_STYLE,
    DragTrack, HiddenState, ID_PREFIX, LayoutInput, OVERFLOW_VARS, OverflowEdges, Point,
    SCROLL_END_MS, SCROLL_TIMEOUT_MS, SNAP_NONE, ScrollTracker, Size, Spacing, ThumbDrag,
    ThumbPlace, VIEWPORT_STYLE, ViewportMetrics, WheelInput, axis_offset, corner_style,
    drag_scroll, holds_primary, is_primary_press, root_style, scrollbar_style, thumb_layout,
    thumb_size_var, thumb_visibility, track_press_scroll, wheel_scroll,
};
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{
    AddEventListenerOptions, CssStyleDeclaration, Event, HtmlElement, Node, PointerEvent,
    WheelEvent,
};

use crate::use_id;

pub use ndekoui_core::scroll_area::EdgeThresholds;

const TOUCH: &str = "touch";
const HOVER: &str = ":hover";
const WHEEL: &str = "wheel";
const SCROLL_SNAP_TYPE: &str = "scroll-snap-type";
const TRANSFORM: &str = "transform";
const VIEWPORT_SUFFIX: &str = "-viewport";
const SCROLLBAR_SUFFIX: &str = "-scrollbar";
const CLIENT_X: &str = "clientX";
const CLIENT_Y: &str = "clientY";
const SCROLL_LEFT: &str = "scrollLeft";
const SCROLL_TOP: &str = "scrollTop";

/// Whether the overflow properties are registered as not inherited, once a
/// page, as Base UI does to keep deep content fast.
static OVERFLOW_VARS_REGISTERED: AtomicBool = AtomicBool::new(false);

/// What the parts of one scroll area share: Base UI's root context.
#[derive(Clone, Copy)]
pub struct ScrollAreaContext {
    root_id: StoredValue<String>,
    hovering: RwSignal<bool>,
    scrolling_x: RwSignal<bool>,
    scrolling_y: RwSignal<bool>,
    touch_modality: RwSignal<bool>,
    is_measured: RwSignal<bool>,
    corner_size: RwSignal<Size>,
    thumb_size: RwSignal<Size>,
    hidden: RwSignal<HiddenState>,
    edges: RwSignal<OverflowEdges>,
    thresholds: Signal<EdgeThresholds>,
    root: NodeRef<html::Div>,
    viewport: NodeRef<html::Div>,
    scrollbar_x: NodeRef<html::Div>,
    scrollbar_y: NodeRef<html::Div>,
    thumb_x: NodeRef<html::Div>,
    thumb_y: NodeRef<html::Div>,
    corner: NodeRef<html::Div>,
    drag: StoredValue<ThumbDrag>,
    tracker: StoredValue<ScrollTracker>,
    last_measured: StoredValue<Option<ViewportMetrics>>,
    is_programmatic: StoredValue<bool>,
    scroll_end: StoredValue<Option<TimeoutHandle>>,
    scrolling_x_end: StoredValue<Option<TimeoutHandle>>,
    scrolling_y_end: StoredValue<Option<TimeoutHandle>>,
}

impl ScrollAreaContext {
    fn new(root_id: String, thresholds: Signal<EdgeThresholds>) -> Self {
        Self {
            root_id: StoredValue::new(root_id),
            hovering: RwSignal::new(false),
            scrolling_x: RwSignal::new(false),
            scrolling_y: RwSignal::new(false),
            touch_modality: RwSignal::new(false),
            is_measured: RwSignal::new(false),
            corner_size: RwSignal::new(Size::default()),
            thumb_size: RwSignal::new(Size::default()),
            hidden: RwSignal::new(HiddenState::default()),
            edges: RwSignal::new(OverflowEdges::default()),
            thresholds,
            root: NodeRef::new(),
            viewport: NodeRef::new(),
            scrollbar_x: NodeRef::new(),
            scrollbar_y: NodeRef::new(),
            thumb_x: NodeRef::new(),
            thumb_y: NodeRef::new(),
            corner: NodeRef::new(),
            drag: StoredValue::new(ThumbDrag::new()),
            tracker: StoredValue::new(ScrollTracker::default()),
            last_measured: StoredValue::new(None),
            is_programmatic: StoredValue::new(true),
            scroll_end: StoredValue::new(None),
            scrolling_x_end: StoredValue::new(None),
            scrolling_y_end: StoredValue::new(None),
        }
    }

    fn id_with(&self, suffix: &str) -> String {
        let root_id = self.root_id.get_value();
        format!("{root_id}{suffix}")
    }

    /// Whether the content scrolls along either axis now.
    fn is_scrolling(&self) -> bool {
        let across = self.scrolling_x.get();
        let down = self.scrolling_y.get();
        across || down
    }

    fn scrolling_of(&self, orientation: Orientation) -> RwSignal<bool> {
        match orientation {
            Orientation::Horizontal => self.scrolling_x,
            Orientation::Vertical => self.scrolling_y,
        }
    }

    fn scrolling_end_of(&self, orientation: Orientation) -> StoredValue<Option<TimeoutHandle>> {
        match orientation {
            Orientation::Horizontal => self.scrolling_x_end,
            Orientation::Vertical => self.scrolling_y_end,
        }
    }

    fn scrollbar_of(&self, orientation: Orientation) -> NodeRef<html::Div> {
        match orientation {
            Orientation::Horizontal => self.scrollbar_x,
            Orientation::Vertical => self.scrollbar_y,
        }
    }

    fn thumb_of(&self, orientation: Orientation) -> NodeRef<html::Div> {
        match orientation {
            Orientation::Horizontal => self.thumb_x,
            Orientation::Vertical => self.thumb_y,
        }
    }

    /// Marks the axis as scrolling for [`SCROLL_TIMEOUT_MS`] more.
    fn start_scrolling(self, orientation: Orientation) {
        let scrolling = self.scrolling_of(orientation);
        set_if_changed(scrolling, true);
        let end = self.scrolling_end_of(orientation);
        let delay = Duration::from_millis(SCROLL_TIMEOUT_MS);
        restart_timeout(end, delay, move || {
            let _ = scrolling.try_set(false);
        });
    }

    /// Follows a scroll the user made: the axes it moved scroll for a while.
    fn handle_scroll(self, position: Point) {
        let moved = self
            .tracker
            .try_update_value(|tracker| tracker.scroll_to(position));
        let Some(moved) = moved else {
            return;
        };
        if moved.y {
            self.start_scrolling(Orientation::Vertical);
        }
        if moved.x {
            self.start_scrolling(Orientation::Horizontal);
        }
    }

    fn track_modality(self, event: &PointerEvent) {
        let is_touch = event.pointer_type() == TOUCH;
        set_if_changed(self.touch_modality, is_touch);
    }

    /// The pointer over the root: hovering unless it is a touch.
    fn on_root_pointer(self, event: &PointerEvent) {
        self.track_modality(event);
        let is_touch = event.pointer_type() == TOUCH;
        if is_touch {
            return;
        }
        let is_inside = self.contains_target(event);
        set_if_changed(self.hovering, is_inside);
    }

    fn contains_target(&self, event: &Event) -> bool {
        let Some(root) = live(self.root) else {
            return false;
        };
        let target = event.target();
        let node = target.and_then(|target| target.dyn_into::<Node>().ok());
        root.contains(node.as_ref())
    }

    /// A wheel, a pointer or a key on the viewport: the next scrolls are
    /// the user's.
    fn mark_user_scroll(self) {
        self.is_programmatic.set_value(false);
    }

    fn on_viewport_scroll(self) {
        let Some(viewport) = live(self.viewport) else {
            return;
        };
        self.compute();
        let is_touch = self.touch_modality.get_untracked();
        let is_programmatic = self.is_programmatic.get_value();
        let is_user = is_touch || !is_programmatic;
        if is_user {
            let position = scroll_point(&viewport);
            self.handle_scroll(position);
        }
        // Scrolls stay the user's until they come to rest, so that a
        // momentum scroll after the gesture still counts.
        let is_programmatic = self.is_programmatic;
        let delay = Duration::from_millis(SCROLL_END_MS);
        restart_timeout(self.scroll_end, delay, move || {
            is_programmatic.set_value(true);
        });
    }

    /// Turns the viewport's scroll snapping off for a drag, keeping what it
    /// was.
    fn disable_viewport_snap(self) {
        let Some(viewport) = live(self.viewport) else {
            return;
        };
        let style = viewport.style();
        let current = style.get_property_value(SCROLL_SNAP_TYPE);
        let current = current.unwrap_or_default();
        let saved = self.drag.try_update_value(|drag| drag.save_snap(&current));
        let has_saved = saved.unwrap_or(false);
        if has_saved {
            let _ = style.set_property(SCROLL_SNAP_TYPE, SNAP_NONE);
        }
    }

    /// A press on a thumb, or the end of a press on its track: the thumb
    /// captures the pointer and drags.
    fn pointer_down(self, event: &PointerEvent, orientation: Orientation) {
        if !is_primary_press(event.button()) {
            return;
        }
        let may_press = self.drag.with_value(|drag| {
            let active = self.thumb_of(drag.orientation());
            drag.may_press(|pointer| holds_capture(active, pointer))
        });
        if !may_press {
            return;
        }
        let client = client_point(event);
        let viewport = live(self.viewport);
        let scroll = viewport.as_ref().map(scroll_point);
        let pointer = event.pointer_id();
        self.drag.update_value(|drag| {
            let start_scroll = scroll.unwrap_or_default();
            drag.press(pointer, orientation, client, start_scroll);
        });
        if viewport.is_some() {
            self.disable_viewport_snap();
        }
        let thumb = live(self.thumb_of(orientation));
        if let Some(thumb) = thumb {
            let _ = thumb.set_pointer_capture(pointer);
        }
    }

    /// The end of a drag: the axis stops scrolling at once and the snapping
    /// comes back.
    fn pointer_up(self, event: &PointerEvent) {
        let pointer = event.pointer_id();
        let released = self.drag.try_update_value(|drag| drag.release(pointer));
        let has_released = released.unwrap_or(false);
        if !has_released {
            return;
        }
        let orientation = self.drag.with_value(ThumbDrag::orientation);
        let scrolling = self.scrolling_of(orientation);
        set_if_changed(scrolling, false);
        let saved = self.drag.try_update_value(ThumbDrag::take_snap);
        let saved = saved.flatten();
        let viewport = live(self.viewport);
        if let (Some(saved), Some(viewport)) = (saved, viewport) {
            let style = viewport.style();
            let _ = style.set_property(SCROLL_SNAP_TYPE, &saved);
        }
        let thumb = live(self.thumb_of(orientation));
        let Some(thumb) = thumb else {
            return;
        };
        let holds = thumb.has_pointer_capture(pointer);
        if holds {
            let _ = thumb.release_pointer_capture(pointer);
        }
    }

    /// A move during a drag scrolls the viewport by the share of the track
    /// the pointer travelled. A move without the primary button means the
    /// release went missing.
    fn pointer_move(self, event: &PointerEvent) {
        let pointer = event.pointer_id();
        let is_holder = self.drag.with_value(|drag| drag.is_held_by(pointer));
        if !is_holder {
            return;
        }
        if !holds_primary(event.buttons()) {
            self.pointer_up(event);
            return;
        }
        let Some(viewport) = live(self.viewport) else {
            return;
        };
        let orientation = self.drag.with_value(ThumbDrag::orientation);
        let thumb = live(self.thumb_of(orientation));
        let scrollbar = live(self.scrollbar_of(orientation));
        let (Some(thumb), Some(scrollbar)) = (thumb, scrollbar) else {
            return;
        };
        let track = drag_track(&viewport, &scrollbar, &thumb, orientation);
        let client = client_point(event);
        let (delta, start_scroll) = self
            .drag
            .with_value(|drag| (drag.delta(client), drag.start_scroll()));
        let next = drag_scroll(start_scroll, delta, track);
        set_scroll_along(&viewport, orientation, next);
        event.prevent_default();
        self.start_scrolling(orientation);
    }

    /// A press on a track jumps the viewport so the thumb centres under the
    /// pointer, then drags from there.
    fn track_press(self, event: &PointerEvent, orientation: Orientation) {
        if !is_primary_press(event.button()) {
            return;
        }
        let thumb = live(self.thumb_of(orientation));
        let is_on_thumb = thumb
            .as_ref()
            .is_some_and(|thumb| target_is_inside(event, thumb));
        if is_on_thumb {
            return;
        }
        let Some(viewport) = live(self.viewport) else {
            return;
        };
        let scrollbar = live(self.scrollbar_of(orientation));
        let (Some(thumb), Some(scrollbar)) = (thumb, scrollbar) else {
            return;
        };
        let track = drag_track(&viewport, &scrollbar, &thumb, orientation);
        let rect = scrollbar.get_bounding_client_rect();
        let client = client_point(event);
        let pointer = match orientation {
            Orientation::Vertical => client.y - rect.top(),
            Orientation::Horizontal => client.x - rect.left(),
        };
        let next = track_press_scroll(pointer, track, orientation, false);
        let Some(next) = next else {
            return;
        };
        self.disable_viewport_snap();
        set_scroll_along(&viewport, orientation, next);
        let position = scroll_point(&viewport);
        self.handle_scroll(position);
        self.pointer_down(event, orientation);
    }

    /// A wheel over a scrollbar scrolls the viewport along its axis, and
    /// leaves the page to scroll once the viewport reaches an edge.
    fn wheel(self, event: &WheelEvent, orientation: Orientation) {
        let Some(viewport) = live(self.viewport) else {
            return;
        };
        let delta = match orientation {
            Orientation::Horizontal => event.delta_x(),
            Orientation::Vertical => event.delta_y(),
        };
        let (scroll_size, client_size) = sizes_along(&viewport, orientation);
        let input = WheelInput {
            delta,
            zooms: event.ctrl_key(),
            scroll: scroll_along(&viewport, orientation),
            scroll_size,
            client_size,
            reversed: false,
        };
        let Some(next) = wheel_scroll(input) else {
            return;
        };
        event.prevent_default();
        set_scroll_along(&viewport, orientation, next);
        let position = scroll_point(&viewport);
        self.handle_scroll(position);
    }

    /// Measures the viewport and the scrollbars, then sizes and places the
    /// thumbs, writes the overflow properties and updates the state:
    /// `computeThumbPosition`.
    fn compute(self) {
        let Some(viewport) = live(self.viewport) else {
            return;
        };
        let metrics = viewport_metrics(&viewport);
        let previous = self.last_measured.try_get_value();
        let Some(previous) = previous else {
            return;
        };
        self.last_measured.set_value(Some(metrics));
        let is_first = previous.is_none();
        if is_first {
            set_if_changed(self.is_measured, true);
        }
        let Some(corner_size) = self.corner_size.try_get_untracked() else {
            return;
        };
        let thumb_x = live(self.thumb_x);
        let thumb_y = live(self.thumb_y);
        let bar_x = bar_metrics(
            live(self.scrollbar_x),
            thumb_x.as_ref(),
            Orientation::Horizontal,
        );
        let bar_y = bar_metrics(
            live(self.scrollbar_y),
            thumb_y.as_ref(),
            Orientation::Vertical,
        );
        let thresholds = self.thresholds.try_get_untracked().unwrap_or_default();
        let input = LayoutInput {
            viewport: metrics,
            bar_x,
            bar_y,
            corner_size,
            thresholds,
            rtl: false,
        };
        let Some(layout) = thumb_layout(&input) else {
            return;
        };
        set_if_changed(self.thumb_size, layout.thumb_size);
        place_thumb(thumb_y.as_ref(), layout.thumb_y, Orientation::Vertical);
        place_thumb(thumb_x.as_ref(), layout.thumb_x, Orientation::Horizontal);
        let style = viewport.style();
        for (name, value) in layout.overflow_values() {
            let _ = style.set_property(name, &value);
        }
        let has_corner = live(self.corner).is_some();
        if has_corner {
            set_if_changed(self.corner_size, layout.corner_size);
        }
        set_if_changed(self.hidden, layout.hidden);
        set_if_changed(self.edges, layout.edges);
    }
}

/// A boolean data attribute: present and empty when on.
fn flag(is_on: bool) -> Option<&'static str> {
    is_on.then_some("")
}

fn set_if_changed<T: PartialEq + Send + Sync + 'static>(signal: RwSignal<T>, next: T) {
    let is_same = signal.try_with_untracked(|current| *current == next);
    let Some(is_same) = is_same else {
        return;
    };
    if !is_same {
        signal.set(next);
    }
}

/// Clears the timeout `slot` holds, then starts another.
fn restart_timeout(
    slot: StoredValue<Option<TimeoutHandle>>,
    delay: Duration,
    callback: impl FnOnce() + 'static,
) {
    let previous = slot.try_update_value(Option::take);
    let Some(previous) = previous else {
        return;
    };
    if let Some(handle) = previous {
        handle.clear();
    }
    let started = set_timeout_with_handle(callback, delay);
    slot.set_value(started.ok());
}

fn clear_timeout(slot: StoredValue<Option<TimeoutHandle>>) {
    let previous = slot.try_update_value(Option::take);
    if let Some(Some(handle)) = previous {
        handle.clear();
    }
}

/// The element a part's `node_ref` holds while it is on the page, as a ref
/// that empties when its element goes.
fn live(node: NodeRef<html::Div>) -> Option<HtmlElement> {
    let element = node.try_get_untracked().flatten()?;
    let html: HtmlElement = element.into();
    let is_on_page = html.is_connected();
    is_on_page.then_some(html)
}

fn holds_capture(thumb: NodeRef<html::Div>, pointer: i32) -> bool {
    let Some(thumb) = live(thumb) else {
        return false;
    };
    thumb.has_pointer_capture(pointer)
}

fn target_is_inside(event: &Event, element: &HtmlElement) -> bool {
    let target = event.target();
    let node = target.and_then(|target| target.dyn_into::<Node>().ok());
    element.contains(node.as_ref())
}

fn number_of(object: &JsValue, name: &str) -> f64 {
    let key = JsValue::from_str(name);
    let found = Reflect::get(object, &key);
    let value = found.ok().and_then(|value| value.as_f64());
    value.unwrap_or_default()
}

fn set_number(object: &JsValue, name: &str, value: f64) {
    let key = JsValue::from_str(name);
    let number = JsValue::from_f64(value);
    let _ = Reflect::set(object, &key, &number);
}

/// The pointer's place, with the fractions the typed getters drop.
fn client_point(event: &PointerEvent) -> Point {
    let x = number_of(event, CLIENT_X);
    let y = number_of(event, CLIENT_Y);
    Point { x, y }
}

/// The viewport's scroll position, with its fractions.
fn scroll_point(viewport: &HtmlElement) -> Point {
    let x = number_of(viewport, SCROLL_LEFT);
    let y = number_of(viewport, SCROLL_TOP);
    Point { x, y }
}

fn scroll_along(viewport: &HtmlElement, orientation: Orientation) -> f64 {
    let position = scroll_point(viewport);
    position.along(orientation)
}

fn set_scroll_along(viewport: &HtmlElement, orientation: Orientation, value: f64) {
    let name = match orientation {
        Orientation::Horizontal => SCROLL_LEFT,
        Orientation::Vertical => SCROLL_TOP,
    };
    set_number(viewport, name, value);
}

/// The content's and the viewport's lengths along `orientation`.
fn sizes_along(viewport: &HtmlElement, orientation: Orientation) -> (f64, f64) {
    match orientation {
        Orientation::Horizontal => {
            let content = f64::from(viewport.scroll_width());
            let shown = f64::from(viewport.client_width());
            (content, shown)
        }
        Orientation::Vertical => {
            let content = f64::from(viewport.scroll_height());
            let shown = f64::from(viewport.client_height());
            (content, shown)
        }
    }
}

fn viewport_metrics(viewport: &HtmlElement) -> ViewportMetrics {
    let position = scroll_point(viewport);
    ViewportMetrics {
        scroll_width: f64::from(viewport.scroll_width()),
        scroll_height: f64::from(viewport.scroll_height()),
        client_width: f64::from(viewport.client_width()),
        client_height: f64::from(viewport.client_height()),
        scroll_left: position.x,
        scroll_top: position.y,
    }
}

/// An element's length along `orientation` and its thickness across it.
fn lengths_of(element: &HtmlElement, orientation: Orientation) -> (f64, f64) {
    let width = f64::from(element.offset_width());
    let height = f64::from(element.offset_height());
    match orientation {
        Orientation::Horizontal => (width, height),
        Orientation::Vertical => (height, width),
    }
}

fn computed_style_of(element: &HtmlElement) -> Option<CssStyleDeclaration> {
    let computed = window().get_computed_style(element);
    computed.ok().flatten()
}

/// The padding or the margins at both ends of an axis: `getOffset`.
fn spacing_of(element: &HtmlElement, spacing: Spacing, orientation: Orientation) -> f64 {
    let Some(style) = computed_style_of(element) else {
        return 0.0;
    };
    let (start, end) = spacing_properties(spacing, orientation);
    let start = style.get_property_value(start).unwrap_or_default();
    let end = style.get_property_value(end).unwrap_or_default();
    axis_offset(&start, &end, spacing, orientation)
}

fn spacing_properties(spacing: Spacing, orientation: Orientation) -> (&'static str, &'static str) {
    match (spacing, orientation) {
        (Spacing::Padding, Orientation::Horizontal) => {
            ("padding-inline-start", "padding-inline-end")
        }
        (Spacing::Padding, Orientation::Vertical) => ("padding-block-start", "padding-block-end"),
        (Spacing::Margin, Orientation::Horizontal) => ("margin-inline-start", "margin-inline-end"),
        (Spacing::Margin, Orientation::Vertical) => ("margin-block-start", "margin-block-end"),
    }
}

fn bar_metrics(
    scrollbar: Option<HtmlElement>,
    thumb: Option<&HtmlElement>,
    orientation: Orientation,
) -> Option<BarMetrics> {
    let scrollbar = scrollbar?;
    let (length, thickness) = lengths_of(&scrollbar, orientation);
    let padding = spacing_of(&scrollbar, Spacing::Padding, orientation);
    let thumb_margin = thumb.map(|thumb| spacing_of(thumb, Spacing::Margin, orientation));
    let metrics = BarMetrics {
        length,
        thickness,
        padding,
        thumb_margin,
    };
    Some(metrics)
}

fn drag_track(
    viewport: &HtmlElement,
    scrollbar: &HtmlElement,
    thumb: &HtmlElement,
    orientation: Orientation,
) -> DragTrack {
    let padding = spacing_of(scrollbar, Spacing::Padding, orientation);
    let thumb_margin = spacing_of(thumb, Spacing::Margin, orientation);
    let (thumb_length, _) = lengths_of(thumb, orientation);
    let (track_length, _) = lengths_of(scrollbar, orientation);
    let (scroll_size, client_size) = sizes_along(viewport, orientation);
    DragTrack {
        track_length,
        thumb_length,
        padding,
        thumb_margin,
        scroll_size,
        client_size,
    }
}

/// Moves a thumb to its place, shrunk past an edge through its own size
/// property.
fn place_thumb(thumb: Option<&HtmlElement>, place: Option<ThumbPlace>, orientation: Orientation) {
    let (Some(thumb), Some(place)) = (thumb, place) else {
        return;
    };
    let style = thumb.style();
    let size_var = thumb_size_var(orientation);
    let size_value = place.size_value();
    let _ = style.set_property(size_var, &size_value);
    let transform = place.transform(orientation);
    let _ = style.set_property(TRANSFORM, &transform);
}

/// Registers the overflow properties as lengths that do not inherit, once
/// a page and never in WebKit, whose `inherit` then fails: Base UI's
/// `removeCSSVariableInheritance`.
fn register_overflow_vars() {
    let was_registered = OVERFLOW_VARS_REGISTERED.swap(true, Ordering::Relaxed);
    if was_registered {
        return;
    }
    let global = js_sys::global();
    let css = Reflect::get(&global, &JsValue::from_str("CSS"));
    let Some(css) = css.ok().filter(|css| !css.is_undefined()) else {
        return;
    };
    let is_webkit = supports(&css, "-webkit-backdrop-filter:none");
    if is_webkit {
        return;
    }
    let register = Reflect::get(&css, &JsValue::from_str("registerProperty"));
    let Some(register) = register
        .ok()
        .and_then(|value| value.dyn_into::<Function>().ok())
    else {
        return;
    };
    for name in OVERFLOW_VARS {
        let definition = Object::new();
        let _ = Reflect::set(&definition, &"name".into(), &name.into());
        let _ = Reflect::set(&definition, &"syntax".into(), &"<length>".into());
        let _ = Reflect::set(&definition, &"inherits".into(), &false.into());
        let _ = Reflect::set(&definition, &"initialValue".into(), &"0px".into());
        // A property registered already throws, which changes nothing.
        let _ = register.call1(&css, &definition);
    }
}

fn supports(css: &JsValue, condition: &str) -> bool {
    let supports = Reflect::get(css, &JsValue::from_str("supports"));
    let Some(supports) = supports
        .ok()
        .and_then(|value| value.dyn_into::<Function>().ok())
    else {
        return false;
    };
    let answer = supports.call1(css, &JsValue::from_str(condition));
    let answer = answer.ok().and_then(|answer| answer.as_bool());
    answer.unwrap_or(false)
}

/// The animations running in the viewport's subtree that end.
fn finite_animations(viewport: &HtmlElement) -> Vec<JsValue> {
    let get = Reflect::get(viewport, &JsValue::from_str("getAnimations"));
    let Some(get) = get.ok().and_then(|value| value.dyn_into::<Function>().ok()) else {
        return Vec::new();
    };
    let options = Object::new();
    let _ = Reflect::set(&options, &"subtree".into(), &true.into());
    let found = get.call1(viewport, &options);
    let Some(animations) = found.ok().and_then(|value| value.dyn_into::<Array>().ok()) else {
        return Vec::new();
    };
    animations.iter().filter(ends).collect()
}

/// Whether an animation ends: neither its duration nor its iterations are
/// infinite, as Base UI's `getFiniteAnimations` keeps them.
fn ends(animation: &JsValue) -> bool {
    let effect = Reflect::get(animation, &JsValue::from_str("effect"));
    let effect = effect.ok().filter(|effect| effect.is_object());
    let Some(effect) = effect else {
        return true;
    };
    let get_timing = Reflect::get(&effect, &JsValue::from_str("getTiming"));
    let get_timing = get_timing
        .ok()
        .and_then(|value| value.dyn_into::<Function>().ok());
    let Some(get_timing) = get_timing else {
        return true;
    };
    let Ok(timing) = get_timing.call0(&effect) else {
        return true;
    };
    let duration = Reflect::get(&timing, &JsValue::from_str("duration"));
    let iterations = Reflect::get(&timing, &JsValue::from_str("iterations"));
    let is_endless = |value: Result<JsValue, JsValue>| {
        let number = value.ok().and_then(|value| value.as_f64());
        number == Some(f64::INFINITY)
    };
    let runs_forever = is_endless(duration);
    let repeats_forever = is_endless(iterations);
    !runs_forever && !repeats_forever
}

/// Measures again once the animations in the viewport's subtree settle,
/// since a transform can move the content without a resize.
fn compute_after_animations(context: ScrollAreaContext) {
    let Some(viewport) = live(context.viewport) else {
        return;
    };
    let animations = finite_animations(&viewport);
    if animations.is_empty() {
        return;
    }
    let finished: Array = animations
        .iter()
        .map(|animation| Reflect::get(animation, &JsValue::from_str("finished")))
        .filter_map(Result::ok)
        .collect();
    let settled = Promise::all_settled(&finished);
    spawn_local(async move {
        let _ = JsFuture::from(settled).await;
        context.compute();
    });
}

/// What the viewport keeps on the page while it is drawn: a resize
/// observer, and the wait for its animations. Dropping it stops both.
struct ViewportWatch {
    observer: web_sys::ResizeObserver,
    _on_resize: Closure<dyn FnMut(Array)>,
    animations_wait: Option<TimeoutHandle>,
}

impl ViewportWatch {
    fn start(context: ScrollAreaContext, viewport: &HtmlElement) -> Option<Self> {
        let has_reported = Cell::new(false);
        let on_resize = Closure::<dyn FnMut(Array)>::new(move |_: Array| {
            let is_first = !has_reported.replace(true);
            if is_first && context.has_same_sizes() {
                return;
            }
            context.compute();
        });
        let callback = on_resize.as_ref().unchecked_ref();
        let observer = web_sys::ResizeObserver::new(callback).ok()?;
        observer.observe(viewport);
        let wait =
            set_timeout_with_handle(move || compute_after_animations(context), Duration::ZERO);
        let watch = Self {
            observer,
            _on_resize: on_resize,
            animations_wait: wait.ok(),
        };
        Some(watch)
    }
}

impl Drop for ViewportWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
        if let Some(handle) = self.animations_wait {
            handle.clear();
        }
    }
}

impl ScrollAreaContext {
    /// Whether the viewport still has the sizes the last pass measured.
    fn has_same_sizes(&self) -> bool {
        let Some(viewport) = live(self.viewport) else {
            return false;
        };
        let last = self.last_measured.try_get_value().flatten();
        let Some(last) = last else {
            return false;
        };
        let now = viewport_metrics(&viewport);
        last.same_sizes(&now)
    }
}

/// A non-passive `wheel` listener on a scrollbar, so it can keep the wheel
/// from the page. Dropping it removes it.
struct WheelListener {
    scrollbar: HtmlElement,
    on_wheel: Closure<dyn FnMut(Event)>,
}

impl WheelListener {
    fn attach(
        scrollbar: HtmlElement,
        context: ScrollAreaContext,
        orientation: Orientation,
    ) -> Self {
        let on_wheel = Closure::<dyn FnMut(Event)>::new(move |event: Event| {
            let Some(wheel) = event.dyn_ref::<WheelEvent>() else {
                return;
            };
            context.wheel(wheel, orientation);
        });
        let options = AddEventListenerOptions::new();
        options.set_passive(false);
        let callback = on_wheel.as_ref().unchecked_ref();
        let _ = scrollbar.add_event_listener_with_callback_and_add_event_listener_options(
            WHEEL, callback, &options,
        );
        Self {
            scrollbar,
            on_wheel,
        }
    }
}

impl Drop for WheelListener {
    fn drop(&mut self) {
        let callback = self.on_wheel.as_ref().unchecked_ref();
        let _ = self
            .scrollbar
            .remove_event_listener_with_callback(WHEEL, callback);
    }
}

/// What a scrollbar hands its thumb.
#[derive(Clone, Copy)]
struct ScrollbarContext {
    orientation: Orientation,
}

/// The stylesheet that hides the viewport's own scrollbars, which Base UI
/// renders just before each root. Render it before `ScrollAreaRoot`.
#[component]
pub fn DisableScrollbarStyle() -> impl IntoView {
    view! {
        <style data-precedence=DISABLE_SCROLLBAR_PRECEDENCE data-href=DISABLE_SCROLLBAR_CLASS>
            {DISABLE_SCROLLBAR_STYLE}
        </style>
    }
}

/// The scroll area's root: a `presentation` box that places the
/// scrollbars, follows the pointer over it and gives its parts their
/// shared state. `overflow_edge_threshold` sets how far content must hide
/// past an edge to count as overflowing it. Other attributes reach it
/// through `attr:`.
#[component]
pub fn ScrollAreaRoot(
    #[prop(into, optional)] overflow_edge_threshold: MaybeProp<EdgeThresholds>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] style: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let thresholds = Signal::derive(move || {
        let given = overflow_edge_threshold.get();
        let thresholds = given.unwrap_or_default();
        thresholds.normalized()
    });
    let generated = use_id();
    let root_id = format!("{ID_PREFIX}{generated}");
    let context = ScrollAreaContext::new(root_id, thresholds);
    on_cleanup(move || {
        clear_timeout(context.scroll_end);
        clear_timeout(context.scrolling_x_end);
        clear_timeout(context.scrolling_y_end);
    });
    let root_style = move || {
        let corner = context.corner_size.get();
        let own = root_style(corner);
        with_caller_style(own, style.get())
    };

    view! {
        <Provider value=context>
            <div
                role="presentation"
                node_ref=context.root
                class=move || class.get()
                style=root_style
                data-scrolling=move || flag(context.is_scrolling())
                data-has-overflow-x=move || flag(!context.hidden.get().x)
                data-has-overflow-y=move || flag(!context.hidden.get().y)
                data-overflow-x-start=move || flag(context.edges.get().x_start)
                data-overflow-x-end=move || flag(context.edges.get().x_end)
                data-overflow-y-start=move || flag(context.edges.get().y_start)
                data-overflow-y-end=move || flag(context.edges.get().y_end)
                on:pointerenter=move |event| context.on_root_pointer(&event)
                on:pointermove=move |event| context.on_root_pointer(&event)
                on:pointerdown=move |event| context.track_modality(&event)
                on:pointerleave=move |_| set_if_changed(context.hovering, false)
            >
                {children()}
            </div>
        </Provider>
    }
}

/// The part's own style, then the caller's.
fn with_caller_style(own: String, caller: Option<String>) -> String {
    let Some(caller) = caller else {
        return own;
    };
    format!("{own};{caller}")
}

/// The caller's classes, then the one that hides the native scrollbars.
fn viewport_class(caller: Option<String>) -> String {
    let caller = caller.unwrap_or_default();
    if caller.is_empty() {
        return DISABLE_SCROLLBAR_CLASS.to_string();
    }
    format!("{caller} {DISABLE_SCROLLBAR_CLASS}")
}

/// The scrolling container, with its native scrollbars hidden. It is in
/// the tab order while its content overflows, so a keyboard can scroll it.
/// Other attributes reach it through `attr:`.
#[component]
pub fn ScrollAreaViewport(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let context = expect_context::<ScrollAreaContext>();
    let data_id = context.id_with(VIEWPORT_SUFFIX);
    // A layout pass whenever the scrollbars show or hide, mount or leave,
    // or the thresholds change.
    Effect::new(move |_| {
        context.hidden.track();
        context.thresholds.track();
        context.scrollbar_x.track();
        context.scrollbar_y.track();
        context.thumb_x.track();
        context.thumb_y.track();
        context.corner.track();
        queue_microtask(move || context.compute());
    });
    Effect::new(move |_| {
        let Some(viewport) = context.viewport.get() else {
            return;
        };
        let viewport: HtmlElement = viewport.into();
        register_overflow_vars();
        // `pointerenter` does not fire for a pointer already over the
        // viewport when it mounts.
        let is_hovered = viewport.matches(HOVER).unwrap_or(false);
        if is_hovered {
            set_if_changed(context.hovering, true);
        }
        let watch = ViewportWatch::start(context, &viewport);
        // Owned by this run of the effect, so it stops when the effect runs
        // again or goes away.
        StoredValue::new_local(watch);
    });
    let classes = move || viewport_class(class.get());
    let tab_index = move || context.hidden.get().viewport_tab_index();

    view! {
        <div
            data-id=data_id
            tabindex=tab_index
            class=classes
            style=VIEWPORT_STYLE
            node_ref=context.viewport
            data-scrolling=move || flag(context.is_scrolling())
            data-has-overflow-x=move || flag(!context.hidden.get().x)
            data-has-overflow-y=move || flag(!context.hidden.get().y)
            data-overflow-x-start=move || flag(context.edges.get().x_start)
            data-overflow-x-end=move || flag(context.edges.get().x_end)
            data-overflow-y-start=move || flag(context.edges.get().y_start)
            data-overflow-y-end=move || flag(context.edges.get().y_end)
            on:scroll=move |_| context.on_viewport_scroll()
            on:wheel=move |_| context.mark_user_scroll()
            on:pointermove=move |_| context.mark_user_scroll()
            on:pointerenter=move |_| context.mark_user_scroll()
            on:keydown=move |_| context.mark_user_scroll()
        >
            {children()}
        </div>
    }
}

/// A scrollbar along one side of the viewport, drawn only while the
/// content overflows that way unless `keep_mounted`. It shows its thumb's
/// size through a custom property, scrolls the viewport under a wheel and
/// jumps it on a press. Other attributes reach it through `attr:`.
#[component]
pub fn ScrollAreaScrollbar(
    #[prop(default = Orientation::Vertical)] orientation: Orientation,
    #[prop(optional)] keep_mounted: bool,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let context = expect_context::<ScrollAreaContext>();
    let node = context.scrollbar_of(orientation);
    Effect::new(move |_| {
        let Some(scrollbar) = node.get() else {
            return;
        };
        let scrollbar: HtmlElement = scrollbar.into();
        let listener = WheelListener::attach(scrollbar, context, orientation);
        StoredValue::new_local(listener);
    });
    let data_id = context.id_with(SCROLLBAR_SUFFIX);
    let should_render = move || {
        let is_hidden = context.hidden.get().hides(orientation);
        keep_mounted || !is_hidden
    };
    let bar_style = move || {
        let thumb_size = context.thumb_size.get();
        let is_measured = context.is_measured.get();
        let shows_track = is_measured || keep_mounted;
        scrollbar_style(orientation, thumb_size, shows_track)
    };
    let scrolling = context.scrolling_of(orientation);
    let scrollbar = ScrollbarContext { orientation };

    move || {
        if !should_render() {
            return None;
        }
        let data_id = data_id.clone();
        let children = children.clone();
        let element = view! {
            <div
                data-id=data_id
                aria-hidden="true"
                class=move || class.get()
                style=bar_style
                node_ref=node
                data-orientation=orientation.as_str()
                data-hovering=move || flag(context.hovering.get())
                data-scrolling=move || flag(scrolling.get())
                data-has-overflow-x=move || flag(!context.hidden.get().x)
                data-has-overflow-y=move || flag(!context.hidden.get().y)
                data-overflow-x-start=move || flag(context.edges.get().x_start)
                data-overflow-x-end=move || flag(context.edges.get().x_end)
                data-overflow-y-start=move || flag(context.edges.get().y_start)
                data-overflow-y-end=move || flag(context.edges.get().y_end)
                on:pointerdown=move |event| context.track_press(&event, orientation)
                // Native scrollbars never take the focus when pressed.
                on:mousedown=move |event| event.prevent_default()
                on:pointerup=move |event| context.pointer_up(&event)
                on:pointercancel=move |event| context.pointer_up(&event)
            >
                <Provider value=scrollbar>{children()}</Provider>
            </div>
        };
        Some(element)
    }
}

/// The thumb of the scrollbar around it, which the scroll moves and which
/// drags the viewport. Other attributes reach it through `attr:`.
#[component]
pub fn ScrollAreaThumb(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let context = expect_context::<ScrollAreaContext>();
    let ScrollbarContext { orientation } = expect_context::<ScrollbarContext>();
    let node = context.thumb_of(orientation);
    let scrolling = context.scrolling_of(orientation);
    let visibility = move || thumb_visibility(context.is_measured.get());
    let on_pointer_down = move |event: PointerEvent| context.pointer_down(&event, orientation);
    let on_pointer_move = move |event: PointerEvent| context.pointer_move(&event);
    let on_pointer_up = move |event: PointerEvent| context.pointer_up(&event);
    let classes = move || class.get();

    match orientation {
        Orientation::Vertical => view! {
            <div
                node_ref=node
                class=classes
                data-orientation=orientation.as_str()
                data-scrolling=move || flag(scrolling.get())
                style:visibility=visibility
                style:height="var(--scroll-area-thumb-height)"
                on:pointerdown=on_pointer_down
                on:pointermove=on_pointer_move
                on:pointerup=on_pointer_up
                on:pointercancel=on_pointer_up
            ></div>
        }
        .into_any(),
        Orientation::Horizontal => view! {
            <div
                node_ref=node
                class=classes
                data-orientation=orientation.as_str()
                data-scrolling=move || flag(scrolling.get())
                style:visibility=visibility
                style:width="var(--scroll-area-thumb-width)"
                on:pointerdown=on_pointer_down
                on:pointermove=on_pointer_move
                on:pointerup=on_pointer_up
                on:pointercancel=on_pointer_up
            ></div>
        }
        .into_any(),
    }
}

/// The corner between the two scrollbars, drawn only while both are.
/// Other attributes reach it through `attr:`.
#[component]
pub fn ScrollAreaCorner(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let context = expect_context::<ScrollAreaContext>();
    let style = move || corner_style(context.corner_size.get());
    move || {
        let is_hidden = context.hidden.get().corner;
        if is_hidden {
            return None;
        }
        let element = view! {
            <div
                node_ref=context.corner
                aria-hidden="true"
                class=move || class.get()
                style=style
            ></div>
        };
        Some(element)
    }
}
