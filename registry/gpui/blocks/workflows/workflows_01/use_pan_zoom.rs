use gpui::{PinchEvent, ScrollDelta, ScrollEvent};
use ndekoui_gpui::frames::{BoxProbe, use_box};
use ndekoui_gpui::motion::{Transition, use_moving_value};
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::EASE_OUT_STRONG;

use super::layout::{Point, Rect};

pub const MIN_ZOOM: f64 = 0.4;

pub const MAX_ZOOM: f64 = 1.6;

const FIT_MIN_ZOOM: f64 = 0.75;

const FIT_MAX_ZOOM: f64 = 1.0;

const FIT_MARGIN: f64 = 20.0;

const REVEAL_MARGIN: f64 = 16.0;

const LINE_PIXELS: f64 = 16.0;

const WHEEL_ZOOM_RATE: f64 = 0.01;

const WHEEL_ZOOM_LIMIT: f64 = 24.0;

const EASED: Transition = Transition::tween(0.22, EASE_OUT_STRONG);

pub fn percent_of(zoom: f64) -> i32 {
    let percent = (zoom * 100.0).round();
    percent as i32
}

/// Where the plane of the canvas stands in its frame.
#[derive(Clone, Copy, PartialEq)]
pub struct View {
    pub x: f64,
    pub y: f64,
    pub zoom: f64,
}

const AT_REST: View = View {
    x: 0.0,
    y: 0.0,
    zoom: 1.0,
};

/// What the view has to show.
#[derive(Clone, Copy)]
struct Scene {
    content: Rect,
    /// The share of the frame that a sheet hides, from its bottom.
    covered: f64,
    pinned: Option<Rect>,
    is_manual: bool,
    has_fitted: bool,
}

const NOTHING: Scene = Scene {
    content: Rect {
        x: 0.0,
        y: 0.0,
        width: 1.0,
        height: 1.0,
    },
    covered: 0.0,
    pinned: None,
    is_manual: false,
    has_fitted: false,
};

fn shift_of(start: f64, end: f64, min: f64, max: f64) -> f64 {
    if start < min {
        return min - start;
    }
    if end > max {
        let back = max - end;
        let until_start = min - start;
        return back.max(until_start);
    }
    0.0
}

/// Centres what fits, and starts at the margin what does not.
fn start_of(frame_size: f64, content_start: f64, content_size: f64, zoom: f64) -> f64 {
    let scaled = content_size * zoom;
    let room = frame_size - FIT_MARGIN * 2.0;
    if scaled <= room {
        return (frame_size - scaled) / 2.0 - content_start * zoom;
    }
    FIT_MARGIN - content_start * zoom
}

/// The view of a canvas: how far it is moved, how much it is enlarged, and what it follows.
#[derive(Clone, Copy, PartialEq)]
pub struct CanvasView {
    view: Signal<View>,
    is_eased: Signal<bool>,
    scene: CopyValue<Scene>,
    frame: BoxProbe,
}

impl CanvasView {
    pub fn frame(self) -> BoxProbe {
        self.frame
    }

    pub fn frame_size(self) -> Option<(f64, f64)> {
        let size = self.frame.get()?.size;
        Some((f64::from(size.width), f64::from(size.height)))
    }

    pub fn is_measured(self) -> bool {
        self.frame.get().is_some()
    }

    pub fn percent(self) -> i32 {
        percent_of(self.view.get().zoom)
    }

    /// From the corner of the frame to a place of the plane.
    pub fn to_plane(self, local: Point) -> Point {
        let view = *self.view.peek();
        Point {
            x: (local.x - view.x) / view.zoom,
            y: (local.y - view.y) / view.zoom,
        }
    }

    pub fn zoom(self) -> f64 {
        self.view.peek().zoom
    }

    fn apply(self, next: View, is_eased: bool) {
        self.is_eased.set(is_eased);
        self.view.set(View {
            x: next.x.round(),
            y: next.y.round(),
            zoom: next.zoom,
        });
    }

    fn take_over(self) {
        self.scene.with_mut(|scene| scene.is_manual = true);
    }

    fn zoomed_around(self, factor: f64, anchor: Point) -> View {
        let view = *self.view.peek();
        let zoom = (view.zoom * factor).clamp(MIN_ZOOM, MAX_ZOOM);
        let ratio = zoom / view.zoom;
        View {
            x: anchor.x - (anchor.x - view.x) * ratio,
            y: anchor.y - (anchor.y - view.y) * ratio,
            zoom,
        }
    }

    fn zoom_from_centre(self, factor: f64) {
        let Some((width, height)) = self.frame_size() else {
            return;
        };
        let centre = Point {
            x: width / 2.0,
            y: height / 2.0,
        };
        self.take_over();
        self.apply(self.zoomed_around(factor, centre), true);
    }

    pub fn zoom_step(self, factor: f64) {
        self.zoom_from_centre(factor);
    }

    pub fn zoom_to(self, zoom: f64) {
        let current = self.view.peek().zoom;
        self.zoom_from_centre(zoom / current);
    }

    fn refit(self, is_eased: bool) {
        let Some((width, height)) = self.frame_size() else {
            return;
        };
        self.scene.with_mut(|scene| scene.has_fitted = true);
        let content = self.scene.get().content;
        let across = (width - FIT_MARGIN * 2.0) / content.width;
        let down = (height - FIT_MARGIN * 2.0) / content.height;
        let zoom = across.min(down).clamp(FIT_MIN_ZOOM, FIT_MAX_ZOOM);
        let fitted = View {
            x: start_of(width, content.x, content.width, zoom),
            y: start_of(height, content.y, content.height, zoom),
            zoom,
        };
        self.apply(fitted, is_eased);
    }

    pub fn fit(self) {
        self.scene.with_mut(|scene| scene.is_manual = false);
        self.refit(true);
    }

    pub fn set_scene(self, content: Rect, covered: f64) {
        self.scene.with_mut(|scene| {
            scene.content = content;
            scene.covered = covered;
        });
    }

    fn bring(self, area: Rect, is_eased: bool) {
        let Some((width, height)) = self.frame_size() else {
            return;
        };
        let view = *self.view.peek();
        let left = area.x * view.zoom + view.x;
        let top = area.y * view.zoom + view.y;
        let right = left + area.width * view.zoom;
        let bottom = top + area.height * view.zoom;
        let covered = self.scene.get().covered;
        let visible_height = height * (1.0 - covered);
        let across = shift_of(left, right, REVEAL_MARGIN, width - REVEAL_MARGIN);
        let down = shift_of(top, bottom, REVEAL_MARGIN, visible_height - REVEAL_MARGIN);
        let is_in_sight = across == 0.0 && down == 0.0;
        if is_in_sight {
            return;
        }
        let moved = View {
            x: view.x + across,
            y: view.y + down,
            zoom: view.zoom,
        };
        self.apply(moved, is_eased);
    }

    /// The frame or what it shows changed: fits the view again, unless the person moved it.
    pub fn settle(self) {
        let scene = self.scene.get();
        let is_first = !scene.has_fitted;
        let is_free = is_first || !scene.is_manual;
        if is_free {
            self.refit(!is_first);
        }
        if let Some(pinned) = scene.pinned {
            self.bring(pinned, !is_first);
        }
    }

    pub fn reveal(self, area: Rect) {
        if self.scene.get().has_fitted {
            self.bring(area, true);
        }
    }

    pub fn pin(self, area: Option<Rect>) {
        self.scene.with_mut(|scene| scene.pinned = area);
        if let Some(area) = area {
            self.reveal(area);
        }
    }

    pub fn pan_by(self, across: f64, down: f64) {
        let view = *self.view.peek();
        self.take_over();
        let moved = View {
            x: view.x + across,
            y: view.y + down,
            zoom: view.zoom,
        };
        self.apply(moved, false);
    }

    fn zoom_at(self, position: gpui::Point<Pixels>, factor: f64) {
        let Some(frame) = self.frame.get() else {
            return;
        };
        let place = position - frame.origin;
        let anchor = Point {
            x: f64::from(place.x),
            y: f64::from(place.y),
        };
        self.take_over();
        self.apply(self.zoomed_around(factor, anchor), false);
    }

    /// The wheel moves the plane, and enlarges it with Ctrl or Cmd held.
    pub fn take_wheel(self, event: &ScrollEvent) {
        let (across, down) = match event.delta {
            ScrollDelta::Pixels(delta) => (f64::from(delta.x), f64::from(delta.y)),
            ScrollDelta::Lines(delta) => (
                f64::from(delta.x) * LINE_PIXELS,
                f64::from(delta.y) * LINE_PIXELS,
            ),
        };
        if !is_zoom_wheel(event) {
            self.pan_by(across, down);
            return;
        }
        let delta = down.clamp(-WHEEL_ZOOM_LIMIT, WHEEL_ZOOM_LIMIT);
        let exponent = delta * WHEEL_ZOOM_RATE;
        self.zoom_at(event.position, exponent.exp());
    }

    pub fn take_pinch(self, event: &PinchEvent) {
        self.zoom_at(event.position, 1.0 + f64::from(event.delta));
    }
}

pub fn is_zoom_wheel(event: &ScrollEvent) -> bool {
    event.modifiers.control || event.modifiers.platform
}

#[track_caller]
pub fn use_pan_zoom(window: &mut Window, cx: &mut App) -> CanvasView {
    let view = use_signal(window, cx, || AT_REST);
    let is_eased = use_signal(window, cx, || false);
    let scene = use_hook(window, cx, || CopyValue::new(NOTHING));
    let frame = use_box(window, cx);
    CanvasView {
        view,
        is_eased,
        scene,
        frame,
    }
}

/// The view as it is drawn now, on its way to where it goes.
#[track_caller]
pub fn use_shown_view(window: &mut Window, cx: &mut App, canvas: CanvasView) -> View {
    let target = canvas.view.get();
    let glides = canvas.is_eased.get() && !prefers_reduced_motion(cx);
    let course = match glides {
        true => EASED,
        false => Transition::Instant,
    };
    View {
        x: use_moving_value(window, cx, target.x, &course, 0.0),
        y: use_moving_value(window, cx, target.y, &course, 0.0),
        zoom: use_moving_value(window, cx, target.zoom, &course, 0.0),
    }
}
