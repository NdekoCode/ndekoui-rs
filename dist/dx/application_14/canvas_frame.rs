use super::layout::{Box, FlowLayout, Point};
use super::viewport::{Insets, Rect, Size, View, grid_offset_of, home_of, shift_into, shown_of};

const GRID_CELL: f64 = 20.0;

const REVEAL_MARGIN: f64 = 20.0;

const PAN_STEP: f64 = 56.0;

const SAFE_MARGIN: f64 = 16.0;

const GRID_STYLE: &str =
    "width:calc((100% + 64px) / 0.4);height:calc((100% + 64px) / 0.4);background-size:20px 20px";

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

pub type RawRect = (f64, f64, f64, f64);

pub type RawMeasure = (f64, Vec<(String, f64, f64, f64, f64)>, Option<RawRect>);

pub const MEASURE_FUNCTION: &str = r#"
function measureOf(frame, withCard) {
  const bounds = frame.getBoundingClientRect();
  const relative = (box) => [
    box.left - bounds.left,
    box.top - bounds.top,
    box.right - bounds.left,
    box.bottom - bounds.top,
  ];
  const panel = frame.parentElement;
  const found = panel ? panel.querySelectorAll("[data-canvas-overlay]") : [];
  const overlays = [...found].map((overlay) => [
    overlay.dataset.canvasOverlay,
    ...relative(overlay.getBoundingClientRect()),
  ]);
  const card = withCard ? frame.querySelector("[data-approval-card]") : null;
  const cardBox = card ? relative(card.getBoundingClientRect()) : null;
  return [bounds.height, overlays, cardBox];
}
"#;

struct Overlay {
    name: String,
    rect: Rect,
}

pub struct Measure {
    height: f64,
    overlays: Vec<Overlay>,
    card: Option<Rect>,
}

fn rect_of(raw: RawRect) -> Rect {
    let (left, top, right, bottom) = raw;
    Rect {
        left,
        top,
        right,
        bottom,
    }
}

fn overlay_of(raw: (String, f64, f64, f64, f64)) -> Overlay {
    let (name, left, top, right, bottom) = raw;
    Overlay {
        name,
        rect: rect_of((left, top, right, bottom)),
    }
}

pub fn measure_of(raw: RawMeasure) -> Measure {
    let (height, overlays, card) = raw;
    Measure {
        height,
        overlays: overlays.into_iter().map(overlay_of).collect(),
        card: card.map(rect_of),
    }
}

fn shown_overlay_of(measure: &Measure, name: &str) -> Option<Rect> {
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
    if let Some(top) = shown_overlay_of(measure, "top") {
        insets.top = top.bottom + SAFE_MARGIN;
    }
    if let Some(bottom) = shown_overlay_of(measure, "bottom") {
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

pub fn box_with_card(area: &Box, measure: &Measure, view: View) -> Box {
    let Some(card) = measure.card else {
        return area.clone();
    };
    let right = (card.right - view.x) / view.zoom;
    let bottom = (card.bottom - view.y) / view.zoom;
    let width = area.width.max(right - area.x);
    let height = area.height.max(bottom - area.y);
    Box {
        width,
        height,
        ..area.clone()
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

pub fn plane_style_of(width: f64, height: f64, view: Option<View>) -> String {
    let size = format!("width:{width}px;height:{height}px");
    let Some(view) = view else {
        return size;
    };
    let x = rounded(view.x);
    let y = rounded(view.y);
    let zoom = view.zoom;
    format!("{size};transform:translate({x}px, {y}px) scale({zoom});--zoom:{zoom}")
}

pub fn grid_style_of(view: Option<View>) -> String {
    let Some(view) = view else {
        return GRID_STYLE.to_string();
    };
    let at = View {
        x: rounded(view.x),
        y: rounded(view.y),
        zoom: view.zoom,
    };
    let offset = grid_offset_of(at, GRID_CELL);
    let zoom = view.zoom;
    format!(
        "{GRID_STYLE};transform:translate({}px, {}px) scale({zoom})",
        offset.x, offset.y
    )
}
