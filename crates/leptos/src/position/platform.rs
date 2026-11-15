//! The page as floating-ui 1.8.0's DOM platform reads it for a positioner
//! placed with `position: absolute`: the anchor's box in the positioner's
//! offset parent, the sizes, and the room each element shows in.
//!
//! Ported from floating-ui 1.8.0 (`@floating-ui/dom` and the DOM helpers
//! of `@floating-ui/utils` 0.2.12), MIT License, Copyright (c)
//! 2021-present Floating UI contributors. THIRD_PARTY_NOTICES.md holds the
//! full notice.

use js_sys::{Function, Reflect};
use leptos::wasm_bindgen::{JsCast, JsValue};
use ndekoui_core::position::{ArrowMeasures, Frame, Measures, Rect, Size};
use web_sys::{
    CssStyleDeclaration, Document, Element, EventTarget, HtmlElement, Node, ShadowRoot, Window,
};

/// floating-ui leaves a scrollbar gutter out of the viewport up to this
/// width.
const SCROLLBAR_MAX: f64 = 25.0;
const CSS: &str = "CSS";
const SUPPORTS: &str = "supports";
const SCROLL_LEFT: &str = "scrollLeft";
const SCROLL_TOP: &str = "scrollTop";

/// The offset parent of a positioned element: the window, or an element.
#[derive(Clone)]
pub(super) enum OffsetParent {
    Window,
    Element(Element),
}

/// The window and document an element lives in.
pub(super) struct Page {
    pub(super) window: Window,
    document: Document,
    html: Element,
    webkit: bool,
}

impl Page {
    pub(super) fn current() -> Option<Self> {
        let window = web_sys::window()?;
        let document = window.document()?;
        let html = document.document_element()?;
        let webkit = is_webkit(&window);
        Some(Self {
            window,
            document,
            html,
            webkit,
        })
    }

    fn style(&self, element: &Element) -> Option<CssStyleDeclaration> {
        let found = self.window.get_computed_style(element);
        found.ok().flatten()
    }

    fn property(&self, element: &Element, name: &str) -> String {
        let Some(style) = self.style(element) else {
            return String::new();
        };
        let value = style.get_property_value(name);
        value.unwrap_or_default()
    }

    /// floating-ui's `getCssDimensions`: the computed size, or the offset
    /// size when the two disagree, as with a transformed element.
    fn css_dimensions(&self, element: &Element) -> (Size, bool) {
        let width_text = self.property(element, "width");
        let height_text = self.property(element, "height");
        let width = or_zero(parse_float(&width_text));
        let height = or_zero(parse_float(&height_text));
        let Some(html_element) = element.dyn_ref::<HtmlElement>() else {
            let size = Size { width, height };
            return (size, false);
        };
        let offset_width = f64::from(html_element.offset_width());
        let offset_height = f64::from(html_element.offset_height());
        let width_differs = js_round(width) != offset_width;
        let height_differs = js_round(height) != offset_height;
        let falls_back = width_differs || height_differs;
        if falls_back {
            let size = Size {
                width: offset_width,
                height: offset_height,
            };
            return (size, true);
        }
        let size = Size { width, height };
        (size, false)
    }

    /// floating-ui's `getDimensions`.
    pub(super) fn dimensions(&self, element: &Element) -> Size {
        let (size, _) = self.css_dimensions(element);
        size
    }

    /// floating-ui's `getScale`: how much a transform scales the element.
    fn scale(&self, element: &Element) -> (f64, f64) {
        let is_html = element.dyn_ref::<HtmlElement>().is_some();
        if !is_html {
            return (1.0, 1.0);
        }
        let rect = element.get_bounding_client_rect();
        let (size, falls_back) = self.css_dimensions(element);
        let drawn_width = rounded_when(falls_back, rect.width());
        let drawn_height = rounded_when(falls_back, rect.height());
        let x = settled_scale(drawn_width / size.width);
        let y = settled_scale(drawn_height / size.height);
        (x, y)
    }

    /// floating-ui's `getBoundingClientRect` with the scale of `scale_of`
    /// taken out, for an element of the top window.
    fn client_rect(&self, element: &Element, scale_of: Option<&Element>) -> Rect {
        let rect = element.get_bounding_client_rect();
        let (scale_x, scale_y) = match scale_of {
            Some(scaled) => self.scale(scaled),
            None => (1.0, 1.0),
        };
        Rect {
            x: rect.left() / scale_x,
            y: rect.top() / scale_y,
            width: rect.width() / scale_x,
            height: rect.height() / scale_y,
        }
    }

    fn node_scroll(&self, parent: &OffsetParent) -> (f64, f64) {
        match parent {
            OffsetParent::Window => {
                let x = self.window.scroll_x().unwrap_or(0.0);
                let y = self.window.scroll_y().unwrap_or(0.0);
                (x, y)
            }
            OffsetParent::Element(element) => element_scroll(element),
        }
    }

    /// floating-ui's `getWindowScrollBarX`: where the page starts across,
    /// which a scrollbar on the left moves.
    fn window_scroll_bar_x(&self, html_left: Option<f64>) -> f64 {
        let (scroll_left, _) = element_scroll(&self.html);
        let left = match html_left {
            Some(left) => left,
            None => self.html.get_bounding_client_rect().left(),
        };
        left + scroll_left
    }

    /// floating-ui's `getHTMLOffset`.
    fn html_offset(&self, scroll: (f64, f64)) -> (f64, f64) {
        let html_rect = self.html.get_bounding_client_rect();
        let bar = self.window_scroll_bar_x(Some(html_rect.left()));
        let x = html_rect.left() + scroll.0 - bar;
        let y = html_rect.top() + scroll.1;
        (x, y)
    }

    /// Whether the offset parent's scroll counts: the body's only when
    /// the root scrolls on its own.
    fn counts_scroll(&self, parent: &OffsetParent) -> bool {
        let is_body = match parent {
            OffsetParent::Window => false,
            OffsetParent::Element(element) => node_name(element) == "body",
        };
        let root_scrolls = self.is_overflow_element(&self.html);
        !is_body || root_scrolls
    }

    /// floating-ui's `getRectRelativeToOffsetParent`, for an absolute
    /// positioner.
    pub(super) fn rect_relative_to(&self, element: &Element, parent: &OffsetParent) -> Rect {
        let parent_element = match parent {
            OffsetParent::Element(found) => Some(found),
            OffsetParent::Window => None,
        };
        let rect = self.client_rect(element, parent_element);
        let mut scroll = (0.0, 0.0);
        let counts_scroll = self.counts_scroll(parent);
        if counts_scroll {
            scroll = self.node_scroll(parent);
        }
        let mut offsets = (0.0, 0.0);
        let mut html_offset = (0.0, 0.0);
        match parent_element {
            Some(found) => {
                let parent_rect = self.client_rect(found, Some(found));
                offsets.0 = parent_rect.x + f64::from(found.client_left());
                offsets.1 = parent_rect.y + f64::from(found.client_top());
            }
            None => {
                offsets.0 = self.window_scroll_bar_x(None);
                html_offset = self.html_offset(scroll);
            }
        }
        let x = rect.x + scroll.0 - offsets.0 - html_offset.0;
        let y = rect.y + scroll.1 - offsets.1 - html_offset.1;
        Rect {
            x,
            y,
            width: rect.width,
            height: rect.height,
        }
    }

    /// floating-ui's `convertOffsetParentRelativeRectToViewportRelativeRect`
    /// as a frame, for an absolute positioner.
    pub(super) fn frame_of(&self, parent: &OffsetParent) -> Frame {
        let is_root = match parent {
            OffsetParent::Element(element) => element == &self.html,
            OffsetParent::Window => false,
        };
        if is_root {
            return Frame::default();
        }
        let mut scroll = (0.0, 0.0);
        let counts_scroll = self.counts_scroll(parent);
        if counts_scroll {
            scroll = self.node_scroll(parent);
        }
        let mut scale = (1.0, 1.0);
        let mut offsets = (0.0, 0.0);
        let mut html_offset = (0.0, 0.0);
        match parent {
            OffsetParent::Element(element) => {
                let rect = element.get_bounding_client_rect();
                scale = self.scale(element);
                offsets.0 = rect.x() + f64::from(element.client_left());
                offsets.1 = rect.y() + f64::from(element.client_top());
            }
            OffsetParent::Window => {
                html_offset = self.html_offset(scroll);
            }
        }
        let origin_x = -scroll.0 * scale.0 + offsets.0 + html_offset.0;
        let origin_y = -scroll.1 * scale.1 + offsets.1 + html_offset.1;
        Frame {
            origin_x,
            origin_y,
            scale_x: scale.0,
            scale_y: scale.1,
        }
    }

    fn position_of(&self, element: &Element) -> String {
        self.property(element, "position")
    }

    fn is_static(&self, element: &Element) -> bool {
        self.position_of(element) == "static"
    }

    /// floating-ui's `isOverflowElement`.
    pub(super) fn is_overflow_element(&self, element: &Element) -> bool {
        let Some(style) = self.style(element) else {
            return false;
        };
        let overflow = style.get_property_value("overflow").unwrap_or_default();
        let overflow_y = style.get_property_value("overflow-y").unwrap_or_default();
        let overflow_x = style.get_property_value("overflow-x").unwrap_or_default();
        let display = style.get_property_value("display").unwrap_or_default();
        let joined = format!("{overflow}{overflow_y}{overflow_x}");
        let clips = ["auto", "scroll", "overlay", "hidden", "clip"]
            .iter()
            .any(|word| joined.contains(word));
        let is_inline = display == "inline";
        let is_contents = display == "contents";
        clips && !is_inline && !is_contents
    }

    /// floating-ui's `isContainingBlock`: a transform, a filter, a will-change
    /// or a containment makes the element hold its positioned descendants.
    fn is_containing_block(&self, element: &Element) -> bool {
        let Some(style) = self.style(element) else {
            return false;
        };
        let read = |name: &str| style.get_property_value(name).unwrap_or_default();
        let transforms = ["transform", "translate", "scale", "rotate", "perspective"]
            .iter()
            .any(|name| is_not_none(&read(name)));
        let filters = ["backdrop-filter", "filter"]
            .iter()
            .any(|name| is_not_none(&read(name)));
        let filters_count = filters && !self.webkit;
        let will_change = read("will-change");
        let changes = [
            "transform",
            "translate",
            "scale",
            "rotate",
            "perspective",
            "filter",
        ]
        .iter()
        .any(|word| will_change.contains(word));
        let contain = read("contain");
        let contains = ["paint", "layout", "strict", "content"]
            .iter()
            .any(|word| contain.contains(word));
        transforms || filters_count || changes || contains
    }

    /// floating-ui's `isTopLayer`.
    fn is_top_layer(&self, element: &Element) -> bool {
        let is_popover = element.matches(":popover-open").unwrap_or(false);
        if is_popover {
            return true;
        }
        element.matches(":modal").unwrap_or(false)
    }

    /// floating-ui's `getParentNode`, without slots.
    fn parent_node(&self, node: &Node) -> Node {
        let is_html = node_name(node) == "html";
        if is_html {
            return node.clone();
        }
        if let Some(parent) = node.parent_node() {
            return host_or_node(parent);
        }
        if let Some(root) = node.dyn_ref::<ShadowRoot>() {
            return root.host().into();
        }
        self.html.clone().into()
    }

    /// floating-ui's `getContainingBlock`.
    fn containing_block(&self, element: &Element) -> Option<Element> {
        let mut current = self.parent_node(element);
        loop {
            let found = current.dyn_ref::<HtmlElement>()?;
            let is_last = is_last_traversable(found);
            if is_last {
                return None;
            }
            let found: &Element = found;
            let is_containing = self.is_containing_block(found);
            if is_containing {
                return Some(found.clone());
            }
            let is_top_layer = self.is_top_layer(found);
            if is_top_layer {
                return None;
            }
            current = self.parent_node(found);
        }
    }

    /// floating-ui's `getTrueOffsetParent`.
    fn true_offset_parent(&self, element: &Element) -> Option<Element> {
        let html_element = element.dyn_ref::<HtmlElement>()?;
        let is_fixed = self.position_of(element) == "fixed";
        if is_fixed {
            return None;
        }
        let raw = html_element.offset_parent()?;
        let is_root = raw == self.html;
        if is_root {
            let body = self.document.body()?;
            return Some(body.into());
        }
        Some(raw)
    }

    /// floating-ui's `getOffsetParent`, for an HTML element.
    pub(super) fn offset_parent_of(&self, element: &Element) -> OffsetParent {
        let is_top_layer = self.is_top_layer(element);
        if is_top_layer {
            return OffsetParent::Window;
        }
        let mut parent = self.true_offset_parent(element);
        while let Some(found) = parent.clone() {
            let is_table = is_table_element(&found);
            let is_static = self.is_static(&found);
            let skips = is_table && is_static;
            if !skips {
                break;
            }
            parent = self.true_offset_parent(&found);
        }
        if let Some(found) = &parent {
            let is_last = is_last_traversable(found);
            let is_static = self.is_static(found);
            let is_containing = self.is_containing_block(found);
            let is_window = is_last && is_static && !is_containing;
            if is_window {
                return OffsetParent::Window;
            }
            return OffsetParent::Element(found.clone());
        }
        match self.containing_block(element) {
            Some(block) => OffsetParent::Element(block),
            None => OffsetParent::Window,
        }
    }

    /// floating-ui's `getNearestOverflowAncestor`.
    fn nearest_overflow_ancestor(&self, node: &Node) -> Option<Element> {
        let parent = self.parent_node(node);
        let is_last = is_last_traversable(&parent);
        if is_last {
            let body = self.document.body()?;
            return Some(body.into());
        }
        if let Some(element) = parent.dyn_ref::<HtmlElement>() {
            let clips = self.is_overflow_element(element);
            if clips {
                return Some(element.clone().into());
            }
        }
        self.nearest_overflow_ancestor(&parent)
    }

    /// floating-ui's `getOverflowAncestors`, in the top window: the
    /// scrolling elements around `node`, then the window and its visual
    /// viewport.
    pub(super) fn overflow_ancestors(&self, node: &Node) -> Vec<EventTarget> {
        let mut list = Vec::new();
        let mut current = node.clone();
        loop {
            let Some(scrollable) = self.nearest_overflow_ancestor(&current) else {
                return list;
            };
            let body: Option<Element> = self.document.body().map(Element::from);
            let is_body = body.as_ref() == Some(&scrollable);
            if !is_body {
                list.push(scrollable.clone().into());
                current = scrollable.into();
                continue;
            }
            list.push(self.window.clone().into());
            if let Some(viewport) = self.window.visual_viewport() {
                list.push(viewport.into());
            }
            let body_clips = self.is_overflow_element(&scrollable);
            if body_clips {
                list.push(scrollable.into());
            }
            return list;
        }
    }

    /// floating-ui's `getClippingElementAncestors`.
    fn clipping_ancestors(&self, element: &Element) -> Vec<Element> {
        let ancestors = self.overflow_ancestors(element);
        let mut result: Vec<Element> = ancestors
            .into_iter()
            .filter_map(|target| target.dyn_into::<Element>().ok())
            .filter(|found| node_name(found) != "body")
            .collect();
        let is_fixed = self.position_of(element) == "fixed";
        let mut last_position = fixed_or_empty(is_fixed);
        let mut current: Node = element.clone().into();
        if is_fixed {
            current = self.parent_node(element);
        }
        loop {
            let Some(found) = current.dyn_ref::<Element>() else {
                return result;
            };
            let is_last = is_last_traversable(found);
            if is_last {
                return result;
            }
            let position = self.position_of(found);
            let is_containing = self.is_containing_block(found);
            let follows_fixed = last_position == "fixed";
            let follows_absolute = last_position == "absolute";
            let is_static = position == "static";
            let escapes = follows_fixed || (follows_absolute && is_static);
            let drops = !is_containing && escapes;
            if drops {
                result.retain(|ancestor| ancestor != found);
            } else {
                last_position = position;
            }
            current = self.parent_node(found);
        }
    }

    /// floating-ui's `getInnerBoundingClientRect`.
    fn inner_rect(&self, element: &Element) -> Rect {
        let rect = self.client_rect(element, Some(element));
        let top = rect.y + f64::from(element.client_top());
        let left = rect.x + f64::from(element.client_left());
        let (scale_x, scale_y) = self.scale(element);
        let width = f64::from(element.client_width()) * scale_x;
        let height = f64::from(element.client_height()) * scale_y;
        Rect {
            x: left * scale_x,
            y: top * scale_y,
            width,
            height,
        }
    }

    /// floating-ui's `getViewportRect`, for an absolute positioner.
    fn viewport_rect(&self) -> Rect {
        let mut width = f64::from(self.html.client_width());
        let mut height = f64::from(self.html.client_height());
        let mut x = 0.0;
        let mut y = 0.0;
        if let Some(viewport) = self.window.visual_viewport() {
            width = viewport.width();
            height = viewport.height();
            let is_layout_relative = !self.webkit;
            if is_layout_relative {
                x = viewport.offset_left();
                y = viewport.offset_top();
            }
        }
        let bar = self.window_scroll_bar_x(None);
        let has_no_left_bar = bar <= 0.0;
        if has_no_left_bar {
            let gutter = self.scrollbar_gutter();
            let fits = gutter <= SCROLLBAR_MAX;
            if fits {
                width -= gutter;
            }
        }
        Rect {
            x,
            y,
            width,
            height,
        }
    }

    /// The width a stable scrollbar gutter takes from the root.
    fn scrollbar_gutter(&self) -> f64 {
        let Some(body) = self.document.body() else {
            return 0.0;
        };
        let body: Element = body.into();
        let is_standard = self.document.compat_mode() == "CSS1Compat";
        let margin_left = parse_float(&self.property(&body, "margin-left"));
        let margin_right = parse_float(&self.property(&body, "margin-right"));
        let margins = or_zero(margin_left + margin_right);
        let margin_inline = standard_margin(is_standard, margins);
        let html_width = f64::from(self.html.client_width());
        let body_width = f64::from(body.client_width());
        let reserved = (html_width - body_width - margin_inline).abs();
        let gutter = self.property(&self.html, "scrollbar-gutter");
        let has_both_edges = gutter == "stable both-edges";
        if has_both_edges {
            return reserved / 2.0;
        }
        reserved
    }

    /// floating-ui's `getClippingRect` with the clipping ancestors and the
    /// viewport: the room `element` shows in.
    pub(super) fn clipping_rect(&self, element: &Element) -> Rect {
        let is_top_layer = self.is_top_layer(element);
        let mut ancestors = Vec::new();
        if !is_top_layer {
            ancestors = self.clipping_ancestors(element);
        }
        let mut rects: Vec<Rect> = ancestors
            .iter()
            .map(|found| self.inner_rect(found))
            .collect();
        rects.push(self.viewport_rect());
        let first = rects[0];
        let mut top = first.y;
        let mut right = first.x + first.width;
        let mut bottom = first.y + first.height;
        let mut left = first.x;
        for rect in rects.iter().skip(1) {
            top = rect.y.max(top);
            right = (rect.x + rect.width).min(right);
            bottom = (rect.y + rect.height).min(bottom);
            left = rect.x.max(left);
        }
        Rect {
            x: left,
            y: top,
            width: right - left,
            height: bottom - top,
        }
    }

    /// The size adaptive origin counts from: the root's client size for the
    /// window, or the offset parent's size.
    fn container_of(&self, parent: &OffsetParent) -> Size {
        match parent {
            OffsetParent::Window => Size {
                width: f64::from(self.html.client_width()),
                height: f64::from(self.html.client_height()),
            },
            OffsetParent::Element(element) => self.dimensions(element),
        }
    }

    fn has_transition(&self, element: &Element) -> bool {
        let duration = self.property(element, "transition-duration");
        let is_none = duration == "0s";
        let is_empty = duration.is_empty();
        !is_none && !is_empty
    }

    fn is_rtl(&self, element: &Element) -> bool {
        self.property(element, "direction") == "rtl"
    }

    fn arrow_measures(&self, arrow: &Element) -> ArrowMeasures {
        let size = self.dimensions(arrow);
        let client = Size {
            width: f64::from(arrow.client_width()),
            height: f64::from(arrow.client_height()),
        };
        let rect = arrow.get_bounding_client_rect();
        let drawn = Size {
            width: rect.width(),
            height: rect.height(),
        };
        ArrowMeasures {
            size,
            client,
            drawn,
        }
    }

    /// Everything a placement reads from the page.
    pub(super) fn measure(
        &self,
        anchor: &Element,
        positioner: &Element,
        arrow: Option<&Element>,
    ) -> Measures {
        let parent = self.offset_parent_of(positioner);
        let anchor_rect = self.rect_relative_to(anchor, &parent);
        let positioner_size = self.dimensions(positioner);
        let positioner_client = Size {
            width: f64::from(positioner.client_width()),
            height: f64::from(positioner.client_height()),
        };
        let arrow = arrow.map(|found| self.arrow_measures(found));
        Measures {
            anchor: anchor_rect,
            positioner: positioner_size,
            positioner_client,
            arrow,
            frame: self.frame_of(&parent),
            boundary: self.clipping_rect(positioner),
            anchor_boundary: self.clipping_rect(anchor),
            container: self.container_of(&parent),
            has_transition: self.has_transition(positioner),
            rtl: self.is_rtl(positioner),
            device_pixel_ratio: self.window.device_pixel_ratio(),
        }
    }
}

/// floating-ui's `isWebKit`: whether the browser takes
/// `-webkit-backdrop-filter`.
fn is_webkit(window: &Window) -> bool {
    let key = JsValue::from_str(CSS);
    let Ok(css) = Reflect::get(window, &key) else {
        return false;
    };
    let supports_key = JsValue::from_str(SUPPORTS);
    let Ok(supports) = Reflect::get(&css, &supports_key) else {
        return false;
    };
    let Some(supports) = supports.dyn_ref::<Function>() else {
        return false;
    };
    let property = JsValue::from_str("-webkit-backdrop-filter");
    let value = JsValue::from_str("none");
    let answer = supports.call2(&css, &property, &value);
    let Ok(answer) = answer else {
        return false;
    };
    answer.as_bool().unwrap_or(false)
}

/// floating-ui's `getNodeScroll` for an element, with the fractions
/// `scrollLeft` and `scrollTop` keep.
fn element_scroll(element: &Element) -> (f64, f64) {
    let left = number_property(element, SCROLL_LEFT);
    let top = number_property(element, SCROLL_TOP);
    (left, top)
}

/// A number property of a JavaScript object, 0 without one.
fn number_property(object: &JsValue, name: &str) -> f64 {
    let key = JsValue::from_str(name);
    let value = Reflect::get(object, &key);
    let Ok(value) = value else {
        return 0.0;
    };
    value.as_f64().unwrap_or(0.0)
}

/// The host of a shadow root, or the node itself.
fn host_or_node(node: Node) -> Node {
    match node.dyn_ref::<ShadowRoot>() {
        Some(root) => root.host().into(),
        None => node,
    }
}

/// floating-ui's `getNodeName`: the lower-case tag.
fn node_name(node: &Node) -> String {
    node.node_name().to_lowercase()
}

/// floating-ui's `isLastTraversableNode`.
fn is_last_traversable(node: &Node) -> bool {
    let name = node_name(node);
    matches!(name.as_str(), "html" | "body" | "#document")
}

fn is_table_element(element: &Element) -> bool {
    let name = node_name(element);
    matches!(name.as_str(), "table" | "td" | "th")
}

fn is_not_none(value: &str) -> bool {
    let is_empty = value.is_empty();
    let is_none = value == "none";
    !is_empty && !is_none
}

fn fixed_or_empty(is_fixed: bool) -> String {
    if is_fixed {
        return "fixed".to_string();
    }
    String::new()
}

fn standard_margin(is_standard: bool, margins: f64) -> f64 {
    if is_standard {
        return margins;
    }
    0.0
}

fn rounded_when(rounds: bool, length: f64) -> f64 {
    if rounds {
        return js_round(length);
    }
    length
}

/// A scale of 0, NaN or infinity counts as none.
fn settled_scale(scale: f64) -> f64 {
    let is_zero = scale == 0.0;
    let is_finite = scale.is_finite();
    let is_unusable = is_zero || !is_finite;
    if is_unusable {
        return 1.0;
    }
    scale
}

fn or_zero(value: f64) -> f64 {
    if value.is_nan() {
        return 0.0;
    }
    value
}

/// `Math.round`: a half goes up.
fn js_round(value: f64) -> f64 {
    let floor = value.floor();
    let fraction = value - floor;
    let goes_up = fraction >= 0.5;
    if goes_up {
        return floor + 1.0;
    }
    floor
}

/// JavaScript's `parseFloat`: the number a text starts with, NaN without
/// one.
fn parse_float(text: &str) -> f64 {
    let trimmed = text.trim_start();
    let numeric: String = trimmed
        .chars()
        .take_while(|character| is_number_character(*character))
        .collect();
    let mut end = numeric.len();
    while end > 0 {
        let prefix = &numeric[..end];
        if let Ok(value) = prefix.parse::<f64>() {
            return value;
        }
        end -= 1;
    }
    f64::NAN
}

fn is_number_character(character: char) -> bool {
    let is_digit = character.is_ascii_digit();
    let is_mark = matches!(character, '.' | '-' | '+' | 'e' | 'E');
    is_digit || is_mark
}
