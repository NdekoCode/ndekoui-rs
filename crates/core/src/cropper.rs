//! The image cropper of `@origin-space/image-cropper` 1.x, without a DOM:
//! the crop area a cropper of some size draws, the size the image takes
//! under it, how a drag, a wheel turn, a pinch or an arrow key moves and
//! zooms the image, and the part of the image the crop area covers. Each
//! flavour reads the page and applies the answers.
//!
//! Positions are in pixels from the cropper's centre. A drag reads only how
//! far the pointer went, so any fixed origin does for it.

use crate::js::{js_number, js_round};
use crate::motion::{MeasuredSize, Point};

/// How much zoom a pixel of wheel turn takes away: the cropper's
/// `zoomSensitivity`.
const ZOOM_SENSITIVITY: f64 = 0.005;

/// How far an arrow key moves the image, in pixels: the cropper's
/// `keyboardStep`.
const KEYBOARD_STEP: f64 = 10.0;

const NO_SIZE: MeasuredSize = MeasuredSize {
    width: 0.0,
    height: 0.0,
};

/// Where the image sits before it is moved: centred under the crop area.
pub const CENTRED: Point = Point { x: 0.0, y: 0.0 };

/// The part of the image the crop area covers, in the image's own pixels,
/// as the cropper's `Area`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CropArea {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// What an event asks of the cropper.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CropStep {
    /// The image moves to this offset.
    Pan(Point),
    /// The image takes this zoom and moves to this offset; the crop is
    /// reported.
    Zoom { zoom: f64, offset: Point },
    /// The gesture is over: the crop is reported.
    End,
}

/// `Math.min(Math.max(value, min), max)`, which never panics.
fn clamp(value: f64, min: f64, max: f64) -> f64 {
    let raised = value.max(min);
    raised.min(max)
}

fn has_area(size: MeasuredSize) -> bool {
    size.width > 0.0 && size.height > 0.0
}

/// The crop area a cropper of `container`'s size draws: the largest box of
/// `aspect_ratio` that leaves `padding` around it.
fn crop_area_of(container: MeasuredSize, padding: f64, aspect_ratio: f64) -> MeasuredSize {
    if !has_area(container) {
        return NO_SIZE;
    }
    let inner_width = container.width - padding * 2.0;
    let inner_height = container.height - padding * 2.0;
    let widest = inner_width.max(0.0);
    let tallest = inner_height.max(0.0);
    let is_height_bound = widest / aspect_ratio >= tallest;
    if is_height_bound {
        return MeasuredSize {
            width: tallest * aspect_ratio,
            height: tallest,
        };
    }
    MeasuredSize {
        width: widest,
        height: widest / aspect_ratio,
    }
}

/// The image at zoom 1: its own shape, just covering the crop area.
fn wrapper_of(crop_area: MeasuredSize, image: Option<MeasuredSize>) -> MeasuredSize {
    let Some(image) = image else {
        return NO_SIZE;
    };
    let can_cover = has_area(crop_area) && has_area(image);
    if !can_cover {
        return NO_SIZE;
    }
    let image_aspect = image.width / image.height;
    let crop_aspect = crop_area.width / crop_area.height;
    let is_wider = image_aspect >= crop_aspect;
    if is_wider {
        return MeasuredSize {
            width: crop_area.height * image_aspect,
            height: crop_area.height,
        };
    }
    MeasuredSize {
        width: crop_area.width,
        height: crop_area.width / image_aspect,
    }
}

/// The offset that keeps the point of the image under `anchor` there as the
/// zoom goes from `zoom` to `next_zoom`.
fn zoomed_about(anchor: Point, offset: Point, zoom: f64, next_zoom: f64) -> Point {
    let image_x = (anchor.x - offset.x) / zoom;
    let image_y = (anchor.y - offset.y) / zoom;
    Point {
        x: anchor.x - image_x * next_zoom,
        y: anchor.y - image_y * next_zoom,
    }
}

fn arrow_target_of(key: &str, offset: Point) -> Option<Point> {
    match key {
        "ArrowUp" => Some(Point {
            x: offset.x,
            y: offset.y + KEYBOARD_STEP,
        }),
        "ArrowDown" => Some(Point {
            x: offset.x,
            y: offset.y - KEYBOARD_STEP,
        }),
        "ArrowLeft" => Some(Point {
            x: offset.x + KEYBOARD_STEP,
            y: offset.y,
        }),
        "ArrowRight" => Some(Point {
            x: offset.x - KEYBOARD_STEP,
            y: offset.y,
        }),
        _ => None,
    }
}

/// Whether `key` moves the image.
pub fn is_arrow_key(key: &str) -> bool {
    let target = arrow_target_of(key, CENTRED);
    target.is_some()
}

fn distance_of(first: Point, second: Point) -> f64 {
    let across = second.x - first.x;
    let down = second.y - first.y;
    let squared = across.powi(2) + down.powi(2);
    squared.sqrt()
}

fn middle_of(first: Point, second: Point) -> Point {
    Point {
        x: (first.x + second.x) / 2.0,
        y: (first.y + second.y) / 2.0,
    }
}

/// What a cropper measures and is given: the image's own size, the crop
/// area its size and padding draw, the image under it at zoom 1, and the
/// bounds of the zoom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CropperLayout {
    image: Option<MeasuredSize>,
    /// The crop area, centred in the cropper.
    pub crop_area: MeasuredSize,
    /// The image at zoom 1, centred under the crop area.
    pub wrapper: MeasuredSize,
    pub min_zoom: f64,
    pub max_zoom: f64,
}

impl CropperLayout {
    /// The layout of a cropper of `container`'s size, once it is measured,
    /// over an image of its own size `image`, once it has loaded.
    pub fn new(
        container: Option<MeasuredSize>,
        image: Option<MeasuredSize>,
        crop_padding: f64,
        aspect_ratio: f64,
        min_zoom: f64,
        max_zoom: f64,
    ) -> Self {
        let measured = container.unwrap_or(NO_SIZE);
        let crop_area = crop_area_of(measured, crop_padding, aspect_ratio);
        let wrapper = wrapper_of(crop_area, image);
        Self {
            image,
            crop_area,
            wrapper,
            min_zoom,
            max_zoom,
        }
    }

    /// Whether the crop area and the image under it are both measured.
    pub fn is_ready(&self) -> bool {
        has_area(self.wrapper)
    }

    /// Whether the cropper draws its crop area.
    pub fn has_crop_area(&self) -> bool {
        has_area(self.crop_area)
    }

    /// `zoom` within the cropper's bounds.
    pub fn clamp_zoom(&self, zoom: f64) -> f64 {
        clamp(zoom, self.min_zoom, self.max_zoom)
    }

    /// `offset` kept where the image still covers the crop area at `zoom`.
    pub fn restrict(&self, offset: Point, zoom: f64) -> Point {
        if !self.is_ready() {
            return CENTRED;
        }
        let spare_width = self.wrapper.width * zoom - self.crop_area.width;
        let spare_height = self.wrapper.height * zoom - self.crop_area.height;
        let max_x = (spare_width / 2.0).max(0.0);
        let max_y = (spare_height / 2.0).max(0.0);
        Point {
            x: clamp(offset.x, -max_x, max_x),
            y: clamp(offset.y, -max_y, max_y),
        }
    }

    /// The part of the image the crop area covers with the image at
    /// `offset` and `zoom`, as the cropper's `calculateCropData`.
    pub fn crop_of(&self, offset: Point, zoom: f64) -> Option<CropArea> {
        let image = self.image?;
        if !self.is_ready() {
            return None;
        }
        let scaled_width = self.wrapper.width * zoom;
        let scaled_height = self.wrapper.height * zoom;
        let left = offset.x + (self.crop_area.width - scaled_width) / 2.0;
        let top = offset.y + (self.crop_area.height - scaled_height) / 2.0;
        let base_scale = image.width / self.wrapper.width;
        let is_unscaled = base_scale.is_nan() || base_scale == 0.0;
        if is_unscaled {
            return None;
        }
        let source_x = -left * base_scale / zoom;
        let source_y = -top * base_scale / zoom;
        let source_width = self.crop_area.width * base_scale / zoom;
        let source_height = self.crop_area.height * base_scale / zoom;
        let x = clamp(js_round(source_x), 0.0, image.width);
        let y = clamp(js_round(source_y), 0.0, image.height);
        let width = clamp(js_round(source_width), 0.0, image.width - x);
        let height = clamp(js_round(source_height), 0.0, image.height - y);
        let is_empty = width <= 0.0 || height <= 0.0;
        if is_empty {
            return None;
        }
        let area = CropArea {
            x: x as u32,
            y: y as u32,
            width: width as u32,
            height: height as u32,
        };
        Some(area)
    }

    /// Where an arrow key moves the image, when it moves it.
    pub fn arrow_offset(&self, key: &str, offset: Point, zoom: f64) -> Option<Point> {
        let target = arrow_target_of(key, offset)?;
        let restricted = self.restrict(target, zoom);
        if restricted == offset {
            return None;
        }
        Some(restricted)
    }

    /// How a wheel turn of `delta_y` at `anchor` zooms the image, when the
    /// zoom changes.
    pub fn wheel(&self, anchor: Point, delta_y: f64, offset: Point, zoom: f64) -> Option<CropStep> {
        if !self.is_ready() {
            return None;
        }
        let target = zoom + delta_y * -ZOOM_SENSITIVITY;
        let next_zoom = self.clamp_zoom(target);
        if next_zoom == zoom {
            return None;
        }
        let moved = zoomed_about(anchor, offset, zoom, next_zoom);
        let restricted = self.restrict(moved, next_zoom);
        let step = CropStep::Zoom {
            zoom: next_zoom,
            offset: restricted,
        };
        Some(step)
    }
}

/// A drag or a pinch under way, as the cropper keeps it between events.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CropGesture {
    is_dragging: bool,
    is_pinching: bool,
    start_point: Point,
    start_offset: Point,
    pinch_distance: f64,
    pinch_zoom: f64,
}

impl CropGesture {
    /// No drag and no pinch.
    pub const IDLE: Self = Self {
        is_dragging: false,
        is_pinching: false,
        start_point: CENTRED,
        start_offset: CENTRED,
        pinch_distance: 0.0,
        pinch_zoom: 1.0,
    };

    /// A press at `point` starts dragging the image from `offset`.
    pub fn press(&mut self, point: Point, offset: Point) {
        self.is_dragging = true;
        self.is_pinching = false;
        self.start_point = point;
        self.start_offset = offset;
    }

    /// Where the dragged image goes with the pointer at `point`.
    pub fn drag(&self, point: Point, zoom: f64, layout: &CropperLayout) -> Option<CropStep> {
        let is_free_drag = self.is_dragging && !self.is_pinching;
        if !is_free_drag {
            return None;
        }
        let target = Point {
            x: self.start_offset.x + point.x - self.start_point.x,
            y: self.start_offset.y + point.y - self.start_point.y,
        };
        let restricted = layout.restrict(target, zoom);
        Some(CropStep::Pan(restricted))
    }

    /// The mouse button goes up: the drag ends and the crop is reported.
    pub fn release(&mut self) -> CropStep {
        self.is_dragging = false;
        CropStep::End
    }

    /// Fingers touch the cropper: one starts a drag, two a pinch.
    pub fn touch_start(&mut self, points: &[Point], offset: Point, zoom: f64) {
        match points {
            [point] => self.press(*point, offset),
            [first, second] => self.start_pinch(*first, *second, offset, zoom),
            _ => {}
        }
    }

    fn start_pinch(&mut self, first: Point, second: Point, offset: Point, zoom: f64) {
        self.is_dragging = false;
        self.is_pinching = true;
        self.pinch_distance = distance_of(first, second);
        self.pinch_zoom = zoom;
        self.start_offset = offset;
    }

    /// The fingers move: one drags the image, two zoom it about their
    /// middle.
    pub fn touch_move(
        &self,
        points: &[Point],
        zoom: f64,
        layout: &CropperLayout,
    ) -> Option<CropStep> {
        match points {
            [point] => self.drag(*point, zoom, layout),
            [first, second] => self.pinch(*first, *second, zoom, layout),
            _ => None,
        }
    }

    fn pinch(
        &self,
        first: Point,
        second: Point,
        zoom: f64,
        layout: &CropperLayout,
    ) -> Option<CropStep> {
        if !self.is_pinching {
            return None;
        }
        let scale = distance_of(first, second) / self.pinch_distance;
        let target = self.pinch_zoom * scale;
        let next_zoom = layout.clamp_zoom(target);
        if next_zoom == zoom {
            return None;
        }
        let middle = middle_of(first, second);
        let moved = zoomed_about(middle, self.start_offset, self.pinch_zoom, next_zoom);
        let restricted = layout.restrict(moved, next_zoom);
        let step = CropStep::Zoom {
            zoom: next_zoom,
            offset: restricted,
        };
        Some(step)
    }

    /// Fingers leave the cropper, `points` still on it: a pinch left with
    /// one finger drags on from there, and the last finger up ends the
    /// gesture, which reports the crop.
    pub fn touch_end(&mut self, points: &[Point], offset: Point) -> Option<CropStep> {
        let ends_pinch = self.is_pinching && points.len() < 2;
        if ends_pinch {
            self.is_pinching = false;
            if let [point] = points {
                self.press(*point, offset);
                return None;
            }
            self.is_dragging = false;
            return Some(CropStep::End);
        }
        let ends_drag = self.is_dragging && points.is_empty();
        if !ends_drag {
            return None;
        }
        self.is_dragging = false;
        Some(CropStep::End)
    }
}

/// The inline style of the box that holds the image: its size at zoom 1,
/// centred, moved by `offset` and scaled by `zoom`, as the cropper writes
/// it.
pub fn wrapper_style_of(wrapper: MeasuredSize, offset: Point, zoom: f64) -> String {
    let width = js_number(wrapper.width);
    let height = js_number(wrapper.height);
    let x = js_number(offset.x);
    let y = js_number(offset.y);
    let scale = js_number(zoom);
    let half_width = js_number(wrapper.width / 2.0);
    let half_height = js_number(wrapper.height / 2.0);
    format!(
        "width:{width}px;height:{height}px;transform:translate3d({x}px, {y}px, 0px) scale({scale});position:absolute;left:calc(50% - {half_width}px);top:calc(50% - {half_height}px);will-change:transform"
    )
}

/// The inline style of the crop area: its size.
pub fn crop_area_style_of(crop_area: MeasuredSize) -> String {
    let width = js_number(crop_area.width);
    let height = js_number(crop_area.height);
    format!("width:{width}px;height:{height}px")
}

/// What the cropper announces of its zoom, as `Zoom: 150%`.
pub fn zoom_text_of(zoom: f64) -> String {
    let percent = js_round(zoom * 100.0);
    let shown = js_number(percent);
    format!("Zoom: {shown}%")
}
