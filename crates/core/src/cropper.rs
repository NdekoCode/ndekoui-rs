use crate::js::{js_number, js_round};
use crate::motion::{MeasuredSize, Point};

const ZOOM_SENSITIVITY: f64 = 0.005;

const KEYBOARD_STEP: f64 = 10.0;

const NO_SIZE: MeasuredSize = MeasuredSize {
    width: 0.0,
    height: 0.0,
};

pub const CENTRED: Point = Point { x: 0.0, y: 0.0 };

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CropArea {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CropStep {
    Pan(Point),
    Zoom { zoom: f64, offset: Point },
    End,
}

fn clamp(value: f64, min: f64, max: f64) -> f64 {
    let raised = value.max(min);
    raised.min(max)
}

fn has_area(size: MeasuredSize) -> bool {
    size.width > 0.0 && size.height > 0.0
}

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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CropperLayout {
    image: Option<MeasuredSize>,
    pub crop_area: MeasuredSize,
    pub wrapper: MeasuredSize,
    pub min_zoom: f64,
    pub max_zoom: f64,
}

impl CropperLayout {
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

    pub fn is_ready(&self) -> bool {
        has_area(self.wrapper)
    }

    pub fn has_crop_area(&self) -> bool {
        has_area(self.crop_area)
    }

    pub fn clamp_zoom(&self, zoom: f64) -> f64 {
        clamp(zoom, self.min_zoom, self.max_zoom)
    }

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

    pub fn arrow_offset(&self, key: &str, offset: Point, zoom: f64) -> Option<Point> {
        let target = arrow_target_of(key, offset)?;
        let restricted = self.restrict(target, zoom);
        if restricted == offset {
            return None;
        }
        Some(restricted)
    }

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
    pub const IDLE: Self = Self {
        is_dragging: false,
        is_pinching: false,
        start_point: CENTRED,
        start_offset: CENTRED,
        pinch_distance: 0.0,
        pinch_zoom: 1.0,
    };

    pub fn press(&mut self, point: Point, offset: Point) {
        self.is_dragging = true;
        self.is_pinching = false;
        self.start_point = point;
        self.start_offset = offset;
    }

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

    pub fn release(&mut self) -> CropStep {
        self.is_dragging = false;
        CropStep::End
    }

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

pub fn crop_area_style_of(crop_area: MeasuredSize) -> String {
    let width = js_number(crop_area.width);
    let height = js_number(crop_area.height);
    format!("width:{width}px;height:{height}px")
}

pub fn zoom_text_of(zoom: f64) -> String {
    let percent = js_round(zoom * 100.0);
    let shown = js_number(percent);
    format!("Zoom: {shown}%")
}
