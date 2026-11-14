//! Measuring the rows a list pops out of the flow, in the page, as motion's
//! `AnimatePresence mode='popLayout'` measures them: where each one stands
//! before the page changes, and how far it moved once the page has.

use std::sync::atomic::{AtomicU64, Ordering};

use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use ndekoui_core::motion::{Point, PopMeasure};
use web_sys::{CssStyleDeclaration, Element, HtmlElement, ShadowRoot};

/// The attribute that marks the element of a row a list pops, so the list
/// finds it in the page.
const POP_ATTRIBUTE: &str = "data-ndekoui-pop";
/// The unit of the computed sizes motion reads.
const PIXELS: &str = "px";
const WIDTH: &str = "width";
const HEIGHT: &str = "height";
const DIRECTION: &str = "direction";
const POSITION: &str = "position";
const FIXED: &str = "fixed";
const RIGHT_TO_LEFT: &str = "rtl";
/// What motion takes for a scale it cannot read.
const NO_SCALING: f64 = 1.0;

/// The number of the next list that pops its rows.
static NEXT_LIST: AtomicU64 = AtomicU64::new(0);

/// A number for a list that pops its rows, so the marks of two lists stay
/// apart in the page.
pub(super) fn next_list_number() -> u64 {
    NEXT_LIST.fetch_add(1, Ordering::Relaxed)
}

/// The mark of a row a list pops: its list's number and its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct PopMark {
    pub(super) list: u64,
    pub(super) row: u64,
}

impl PopMark {
    /// Marks the row's element once it is in the page. The server render
    /// has no mark, so it matches React's.
    pub(super) fn mark(self, element: &Element) {
        let value = self.value();
        let _ = element.set_attribute(POP_ATTRIBUTE, &value);
    }

    /// The marked element, while it is in the page.
    pub(super) fn element(self) -> Option<Element> {
        let value = self.value();
        let selector = format!("[{POP_ATTRIBUTE}=\"{value}\"]");
        let found = document().query_selector(&selector);
        found.ok().flatten()
    }

    fn value(self) -> String {
        let list = self.list;
        let row = self.row;
        format!("{list}-{row}")
    }
}

/// What motion measures on a leaving element before the page changes, or
/// `None` for an element that is not an HTML one, which motion leaves in
/// the flow.
pub(super) fn measure(element: &Element) -> Option<PopMeasure> {
    let html = element.dyn_ref::<HtmlElement>()?;
    let style = computed_style_of(element)?;
    let width = style.get_property_value(WIDTH).ok()?;
    let height = style.get_property_value(HEIGHT).ok()?;
    let direction = style.get_property_value(DIRECTION).ok()?;
    let parent = html.offset_parent();
    let (parent_width, parent_height) = offset_size_of(parent.as_ref());
    let point = point_of(element);
    let measure = PopMeasure {
        width: pixels_of(&width),
        height: pixels_of(&height),
        top: f64::from(html.offset_top()),
        left: f64::from(html.offset_left()),
        parent_width,
        parent_height,
        is_rtl: direction == RIGHT_TO_LEFT,
        point,
    };
    Some(measure)
}

/// Where the element stands in the space it scrolls in, as motion measures
/// it: its place in the viewport, plus the scroll of each container up to a
/// fixed one, in its offset parent's scale. web-sys reads scroll offsets in
/// whole pixels; both readings round the same way.
pub(super) fn point_of(element: &Element) -> Point {
    let rect = element.get_bounding_client_rect();
    let mut x = rect.left();
    let mut y = rect.top();
    let mut container = parent_of(element);
    while let Some(node) = container {
        let scroll_x = f64::from(node.scroll_left());
        let scroll_y = f64::from(node.scroll_top());
        let has_scrolled_across = scroll_x != 0.0;
        let has_scrolled_down = scroll_y != 0.0;
        let has_scrolled = has_scrolled_across || has_scrolled_down;
        if has_scrolled {
            let (scale_x, scale_y) = scale_of(Some(&node));
            x += scroll_x * scale_x;
            y += scroll_y * scale_y;
        }
        let is_fixed = position_of(&node) == FIXED;
        if is_fixed {
            break;
        }
        container = parent_of(&node);
    }
    let html = element.dyn_ref::<HtmlElement>();
    let offset_parent = html.and_then(HtmlElement::offset_parent);
    let (scale_x, scale_y) = scale_of(offset_parent.as_ref());
    Point {
        x: x / scale_x,
        y: y / scale_y,
    }
}

/// The element's parent, or the host of the shadow root it sits in.
fn parent_of(element: &Element) -> Option<Element> {
    let parent = element.parent_element();
    if parent.is_some() {
        return parent;
    }
    let node = element.parent_node()?;
    let root = node.dyn_into::<ShadowRoot>().ok()?;
    let host = root.host();
    Some(host)
}

/// How much the element's transforms, and its ancestors', scale it on
/// screen: 1 when it cannot be read.
fn scale_of(element: Option<&Element>) -> (f64, f64) {
    let Some(element) = element else {
        return (NO_SCALING, NO_SCALING);
    };
    let rect = element.get_bounding_client_rect();
    let html = element.dyn_ref::<HtmlElement>();
    let Some(html) = html else {
        return (NO_SCALING, NO_SCALING);
    };
    let offset_width = f64::from(html.offset_width());
    let offset_height = f64::from(html.offset_height());
    let scale_x = rect.width() / offset_width;
    let scale_y = rect.height() / offset_height;
    let scale_x = or_no_scaling(scale_x);
    let scale_y = or_no_scaling(scale_y);
    (scale_x, scale_y)
}

/// The offset size of an offset parent, or 0 without an HTML one.
fn offset_size_of(parent: Option<&Element>) -> (f64, f64) {
    let html = parent.and_then(|parent| parent.dyn_ref::<HtmlElement>());
    let Some(html) = html else {
        return (0.0, 0.0);
    };
    let width = f64::from(html.offset_width());
    let height = f64::from(html.offset_height());
    (width, height)
}

pub(super) fn position_of(element: &Element) -> String {
    let style = computed_style_of(element);
    let Some(style) = style else {
        return String::new();
    };
    let position = style.get_property_value(POSITION);
    position.unwrap_or_default()
}

fn computed_style_of(element: &Element) -> Option<CssStyleDeclaration> {
    let window = window();
    let computed = window.get_computed_style(element);
    computed.ok().flatten()
}

/// A computed size in pixels, as JavaScript's `parseFloat` reads it: not a
/// number for `auto`.
fn pixels_of(value: &str) -> f64 {
    let number = value.strip_suffix(PIXELS);
    let parsed = number.and_then(|number| number.parse().ok());
    parsed.unwrap_or(f64::NAN)
}

/// A scale as motion keeps it: 1 for 0 or a scale it cannot read.
fn or_no_scaling(scale: f64) -> f64 {
    let is_zero = scale == 0.0;
    let is_unknown = scale.is_nan();
    let is_unusable = is_zero || is_unknown;
    if is_unusable {
        return NO_SCALING;
    }
    scale
}
