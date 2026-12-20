use std::sync::atomic::{AtomicU64, Ordering};

use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use ndekoui_core::motion::{Point, PopMeasure};
use web_sys::{CssStyleDeclaration, Element, HtmlElement, ShadowRoot};

const POP_ATTRIBUTE: &str = "data-ndekoui-pop";
const PIXELS: &str = "px";
const WIDTH: &str = "width";
const HEIGHT: &str = "height";
const DIRECTION: &str = "direction";
const POSITION: &str = "position";
const FIXED: &str = "fixed";
const RIGHT_TO_LEFT: &str = "rtl";
const NO_SCALING: f64 = 1.0;

static NEXT_LIST: AtomicU64 = AtomicU64::new(0);

pub(super) fn next_list_number() -> u64 {
    NEXT_LIST.fetch_add(1, Ordering::Relaxed)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct PopMark {
    pub(super) list: u64,
    pub(super) row: u64,
}

impl PopMark {
    pub(super) fn mark(self, element: &Element) {
        let value = self.value();
        let _ = element.set_attribute(POP_ATTRIBUTE, &value);
    }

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

fn pixels_of(value: &str) -> f64 {
    let number = value.strip_suffix(PIXELS);
    let parsed = number.and_then(|number| number.parse().ok());
    parsed.unwrap_or(f64::NAN)
}

fn or_no_scaling(scale: f64) -> f64 {
    let is_zero = scale == 0.0;
    let is_unknown = scale.is_nan();
    let is_unusable = is_zero || is_unknown;
    if is_unusable {
        return NO_SCALING;
    }
    scale
}
