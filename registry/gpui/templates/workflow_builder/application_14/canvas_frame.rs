use gpui::{Bounds, canvas, fill, point, size};
use ndekoui_gpui::prelude::*;

use super::layout::{Box, FlowLayout, NODE_HEIGHT, NODE_WIDTH, Point};
use super::viewport::{Insets, Rect, Size, View, home_of, shift_into, shown_of};

const GRID_CELL: f64 = 20.0;

const DOT_SIZE: f32 = 2.0;

/// Between a step and the card that asks for an approval.
const CARD_GAP: f64 = 8.0;

/// From this width of the canvas, the card stands beside its step.
pub const CARD_BESIDE_FROM_PX: f64 = 672.0;

const REVEAL_MARGIN: f64 = 20.0;

const PAN_STEP: f64 = 56.0;

const SAFE_MARGIN: f64 = 16.0;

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

pub fn flow_size_of(layout: &FlowLayout) -> Size {
    Size {
        width: layout.width,
        height: layout.height,
    }
}

/// What stands over the canvas and hides a part of it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OverlayName {
    Top,
    Card,
    Bottom,
    Map,
}

#[derive(Clone, Copy)]
pub struct Overlay {
    pub name: OverlayName,
    pub rect: Rect,
}

/// The frame and its overlays, from the corner of the frame.
pub struct Measure {
    pub height: f64,
    pub overlays: Vec<Overlay>,
}

fn shown_overlay_of(measure: &Measure, name: OverlayName) -> Option<Rect> {
    let overlay = measure
        .overlays
        .iter()
        .find(|overlay| overlay.name == name)?;
    let rect = overlay.rect;
    let height = rect.bottom - rect.top;
    if height > 0.0 {
        return Some(rect);
    }
    None
}

pub fn insets_of(measure: &Measure) -> Insets {
    let mut insets = Insets {
        top: SAFE_MARGIN,
        bottom: SAFE_MARGIN,
    };
    if let Some(top) = shown_overlay_of(measure, OverlayName::Top) {
        insets.top = top.bottom + SAFE_MARGIN;
    }
    if let Some(bottom) = shown_overlay_of(measure, OverlayName::Bottom) {
        insets.bottom = measure.height - bottom.top + SAFE_MARGIN;
    }
    insets
}

fn is_empty(rect: Rect) -> bool {
    let has_no_width = rect.right - rect.left == 0.0;
    let has_no_height = rect.bottom - rect.top == 0.0;
    has_no_width || has_no_height
}

fn clear_span_of(measure: &Measure, left: f64, right: f64) -> (f64, f64) {
    let middle = measure.height / 2.0;
    let mut top = SAFE_MARGIN;
    let mut bottom = measure.height - SAFE_MARGIN;
    for overlay in &measure.overlays {
        let rect = overlay.rect;
        let is_beside = rect.right < left || rect.left > right;
        if is_empty(rect) || is_beside {
            continue;
        }
        let rect_middle = (rect.top + rect.bottom) / 2.0;
        let is_above = rect_middle < middle;
        if is_above {
            top = top.max(rect.bottom + SAFE_MARGIN);
        } else {
            bottom = bottom.min(rect.top - SAFE_MARGIN);
        }
    }
    (top, bottom)
}

pub fn reveal_shift_of(measure: &Measure, size: Size, view: View, area: &Box) -> Option<Point> {
    let around = Rect {
        left: area.x - REVEAL_MARGIN,
        top: area.y - REVEAL_MARGIN,
        right: area.x + area.width + REVEAL_MARGIN,
        bottom: area.y + area.height + REVEAL_MARGIN,
    };
    let shown = shown_of(view, around);
    let most_right = size.width - SAFE_MARGIN;
    let shift_x = shift_into(shown.left, shown.right, SAFE_MARGIN, most_right);
    let moved_left = shown.left + shift_x;
    let moved_right = shown.right + shift_x;
    let (clear_top, clear_bottom) = clear_span_of(measure, moved_left, moved_right);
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

/// The step with the card that asks for an approval. The card keeps its size at every zoom.
pub fn box_with_card(area: &Box, card: Size, frame: Size, view: View) -> Box {
    let place = card_place_of(frame.width >= CARD_BESIDE_FROM_PX);
    let right = place.x + card.width / view.zoom;
    let bottom = place.y + card.height / view.zoom;
    Box {
        width: area.width.max(right),
        height: area.height.max(bottom),
        ..area.clone()
    }
}

/// Where the card stands, from the corner of its step: beside it, or under it.
pub fn card_place_of(is_beside: bool) -> Point {
    if is_beside {
        return Point {
            x: NODE_WIDTH + CARD_GAP,
            y: 0.0,
        };
    }
    Point {
        x: 0.0,
        y: NODE_HEIGHT + CARD_GAP,
    }
}

pub fn home_view_of(measure: &Measure, size: Size, layout: &FlowLayout) -> View {
    let flow = flow_size_of(layout);
    let insets = insets_of(measure);
    home_of(size, flow, layout.trunk_x, insets)
}

fn rounded(value: f64) -> f64 {
    let lifted = value + 0.5;
    lifted.floor()
}

/// The plane of the canvas, in whole pixels so that its texts stay sharp.
pub fn plane_place_of(view: View) -> Look {
    let x = rounded(view.x) as f32;
    let y = rounded(view.y) as f32;
    let zoom = view.zoom as f32;
    Look::new()
        .translate(px(x), px(y))
        .scale(zoom)
        .var("zoom", zoom)
}

/// A dot in the corner of each cell. They follow the plane.
pub fn dot_grid(view: View) -> impl IntoElement {
    let color = theme().foreground.opacity(0.16);
    let zoom = view.zoom as f32;
    let cell = GRID_CELL as f32 * zoom;
    let first_x = (rounded(view.x) as f32).rem_euclid(cell);
    let first_y = (rounded(view.y) as f32).rem_euclid(cell);
    let paint_dots = move |bounds: Bounds<Pixels>, (), window: &mut Window, _: &mut App| {
        let dot = size(px(DOT_SIZE * zoom), px(DOT_SIZE * zoom));
        let columns = (f32::from(bounds.size.width) / cell).ceil() as usize + 1;
        let rows = (f32::from(bounds.size.height) / cell).ceil() as usize + 1;
        for index in 0..columns * rows {
            let column = (index % columns) as f32;
            let row = (index / columns) as f32;
            let across = first_x + (column - 1.0) * cell;
            let down = first_y + (row - 1.0) * cell;
            let place = bounds.origin + point(px(across), px(down));
            let quad = fill(Bounds::new(place, dot), color);
            window.paint_quad(quad.corner_radii(dot.width / 2.0));
        }
    };
    canvas(|_, _, _| (), paint_dots).absolute().inset_0()
}
