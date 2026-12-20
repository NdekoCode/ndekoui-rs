use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{DomRect, Element, EventTarget, HtmlElement, Node};

use super::layout::{Box, FlowLayout, Point};
use super::viewport::{Insets, Rect, Size, View, grid_offset_of, home_of, shift_into, shown_of};

pub const GRID_CELL: f64 = 20.0;

/// What is kept in view around a step the canvas pans to, so the edge that leaves it shows too.
const REVEAL_MARGIN: f64 = 20.0;

const PAN_STEP: f64 = 56.0;

/// `ARROW_OFFSET[key]`: an arrow key moves the view that way, so what is on the canvas slides the other way.
pub fn arrow_offset_of(key: &str) -> Option<Point> {
    match key {
        "ArrowLeft" => Some(Point {
            x: PAN_STEP,
            y: 0.0,
        }),
        "ArrowRight" => Some(Point {
            x: -PAN_STEP,
            y: 0.0,
        }),
        "ArrowUp" => Some(Point {
            x: 0.0,
            y: PAN_STEP,
        }),
        "ArrowDown" => Some(Point {
            x: 0.0,
            y: -PAN_STEP,
        }),
        _ => None,
    }
}

const SAFE_MARGIN: f64 = 16.0;

/// A press on one of these is a press on the interface, not on the empty canvas behind it.
const SOLID: &str = "button, a, input, textarea, select, label, [data-solid]";

pub fn flow_size_of(layout: &FlowLayout) -> Size {
    Size {
        width: layout.width,
        height: layout.height,
    }
}

/// A layer drawn outside the frame (the menu of a step, the palette of a plus) still sends its
/// presses to the frame. Taken for the canvas, its item would lose its click to a pan.
pub fn is_on_background(frame: &Element, target: Option<EventTarget>) -> bool {
    let Some(target) = target else {
        return false;
    };
    let Some(element) = target.dyn_ref::<Element>() else {
        return false;
    };
    let node: &Node = element;
    if !frame.contains(Some(node)) {
        return false;
    }
    let solid = element.closest(SOLID);
    matches!(solid, Ok(None))
}

fn overlay_of(frame: &HtmlElement, name: &str) -> Option<DomRect> {
    let panel = frame.parent_element()?;
    let selector = format!("[data-canvas-overlay=\"{name}\"]");
    let overlay = panel.query_selector(&selector).ok()??;
    Some(overlay.get_bounding_client_rect())
}

/// An overlay with no height covers nothing.
fn covering(rect: Option<DomRect>) -> Option<DomRect> {
    let rect = rect?;
    if rect.height() > 0.0 {
        return Some(rect);
    }
    None
}

/// The tool bar and the row of buttons cover the frame: a view that shows the whole flow leaves them their room.
pub fn insets_of(frame: &HtmlElement) -> Insets {
    let bounds = frame.get_bounding_client_rect();
    let top_box = overlay_of(frame, "top");
    let bottom_box = overlay_of(frame, "bottom");
    let mut insets = Insets {
        top: SAFE_MARGIN,
        bottom: SAFE_MARGIN,
    };
    if let Some(top_box) = covering(top_box) {
        insets.top = top_box.bottom() - bounds.top() + SAFE_MARGIN;
    }
    if let Some(bottom_box) = covering(bottom_box) {
        insets.bottom = bounds.bottom() - bottom_box.top() + SAFE_MARGIN;
    }
    insets
}

/// Only what floats above or under a span counts: a card beside it hides nothing of it.
fn clear_span_of(frame: &HtmlElement, left: f64, right: f64) -> (f64, f64) {
    let bounds = frame.get_bounding_client_rect();
    let middle = bounds.height() / 2.0;
    let mut top = SAFE_MARGIN;
    let mut bottom = bounds.height() - SAFE_MARGIN;
    let Some(panel) = frame.parent_element() else {
        return (top, bottom);
    };
    let Ok(overlays) = panel.query_selector_all("[data-canvas-overlay]") else {
        return (top, bottom);
    };
    for index in 0..overlays.length() {
        let Some(node) = overlays.item(index) else {
            continue;
        };
        let Ok(overlay) = node.dyn_into::<Element>() else {
            continue;
        };
        let rect = overlay.get_bounding_client_rect();
        let box_left = rect.left() - bounds.left();
        let box_right = rect.right() - bounds.left();
        let box_top = rect.top() - bounds.top();
        let box_bottom = rect.bottom() - bounds.top();
        let is_empty = rect.width() == 0.0 || rect.height() == 0.0;
        let is_beside = box_right < left || box_left > right;
        if is_empty || is_beside {
            continue;
        }
        let box_middle = (box_top + box_bottom) / 2.0;
        let is_above = box_middle < middle;
        if is_above {
            top = top.max(box_bottom + SAFE_MARGIN);
        } else {
            bottom = bottom.min(box_top - SAFE_MARGIN);
        }
    }
    (top, bottom)
}

/// How far the view moves so a step shows clear of what floats over the frame. None when it already does.
pub fn reveal_shift_of(
    frame: &HtmlElement,
    size: Size,
    view: View,
    step_box: &Box,
) -> Option<Point> {
    let around = Rect {
        left: step_box.x - REVEAL_MARGIN,
        top: step_box.y - REVEAL_MARGIN,
        right: step_box.x + step_box.width + REVEAL_MARGIN,
        bottom: step_box.y + step_box.height + REVEAL_MARGIN,
    };
    let shown = shown_of(view, around);
    let most_right = size.width - SAFE_MARGIN;
    let shift_x = shift_into(shown.left, shown.right, SAFE_MARGIN, most_right);
    let moved_left = shown.left + shift_x;
    let moved_right = shown.right + shift_x;
    let (clear_top, clear_bottom) = clear_span_of(frame, moved_left, moved_right);
    let shift_y = shift_into(shown.top, shown.bottom, clear_top, clear_bottom);
    let is_in_view = shift_x == 0.0 && shift_y == 0.0;
    if is_in_view {
        return None;
    }
    Some(Point {
        x: shift_x,
        y: shift_y,
    })
}

pub fn write_view(view: View, plane: Option<&HtmlElement>, grid: Option<&HtmlElement>) {
    let x = view.x.round();
    let y = view.y.round();
    if let Some(plane) = plane {
        let zoom = view.zoom.to_string();
        let style = plane.style();
        let transform = format!("translate({x}px, {y}px) scale({zoom})");
        let _ = style.set_property("transform", &transform);
        let _ = style.set_property("--zoom", &zoom);
    }
    if let Some(grid) = grid {
        let rounded = View {
            x,
            y,
            zoom: view.zoom,
        };
        let offset = grid_offset_of(rounded, GRID_CELL);
        let transform = format!(
            "translate({}px, {}px) scale({})",
            offset.x, offset.y, view.zoom
        );
        let _ = grid.style().set_property("transform", &transform);
    }
}

pub fn home_view_of(frame: &HtmlElement, size: Size, layout: &FlowLayout) -> View {
    let flow = flow_size_of(layout);
    let insets = insets_of(frame);
    home_of(size, flow, layout.trunk_x, insets)
}
