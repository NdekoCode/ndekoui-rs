use ndekoui_gpui::prelude::*;
use ndekoui_gpui::state::{Task, spawn};
use ndekoui_gpui::time::Frames;

use super::layout::Point;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub x: f64,
    pub y: f64,
    pub zoom: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Insets {
    pub top: f64,
    pub bottom: f64,
}

pub const MIN_ZOOM: f64 = 0.4;

pub const MAX_ZOOM: f64 = 1.6;

const ZOOM_STEP: f64 = 0.1;

const HOME_MIN_ZOOM: f64 = 0.8;

const KEPT_IN_FRAME: f64 = 72.0;

const GLIDE_MS: f64 = 320.0;

const STEP_SLACK: f64 = 0.001;

const REST_VIEW: View = View {
    x: 0.0,
    y: 0.0,
    zoom: 1.0,
};

fn clamped_zoom(zoom: f64) -> f64 {
    let capped = MAX_ZOOM.min(zoom);
    MIN_ZOOM.max(capped)
}

pub fn fit_of(frame: Size, flow: Size, insets: Insets) -> View {
    let free_height = frame.height - insets.top - insets.bottom;
    let zoom_across = frame.width / flow.width;
    let zoom_down = free_height / flow.height;
    let smaller = zoom_across.min(zoom_down);
    let fitting = smaller.min(1.0);
    let zoom = clamped_zoom(fitting);
    let spare_width = frame.width - flow.width * zoom;
    let spare_height = free_height - flow.height * zoom;
    let offset_down = (spare_height / 2.0).max(0.0);
    View {
        x: spare_width / 2.0,
        y: insets.top + offset_down,
        zoom,
    }
}

pub fn home_of(frame: Size, flow: Size, trunk_x: f64, insets: Insets) -> View {
    let fit = fit_of(frame, flow, insets);
    if fit.zoom >= HOME_MIN_ZOOM {
        return fit;
    }
    let middle = frame.width / 2.0;
    let x = middle - trunk_x * HOME_MIN_ZOOM;
    View {
        x,
        y: insets.top,
        zoom: HOME_MIN_ZOOM,
    }
}

pub fn zoomed_around(view: View, zoom: f64, anchor: Point) -> View {
    let next = clamped_zoom(zoom);
    let ratio = next / view.zoom;
    let x = anchor.x - (anchor.x - view.x) * ratio;
    let y = anchor.y - (anchor.y - view.y) * ratio;
    View { x, y, zoom: next }
}

pub fn stepped_zoom(zoom: f64, direction: i8) -> f64 {
    let tenths = zoom / ZOOM_STEP;
    if direction == 1 {
        let reached = (tenths + STEP_SLACK).floor();
        let above = (reached + 1.0) * ZOOM_STEP;
        return clamped_zoom(above);
    }
    let reached = (tenths - STEP_SLACK).ceil();
    let under = (reached - 1.0) * ZOOM_STEP;
    clamped_zoom(under)
}

fn clamped_between(value: f64, least: f64, most: f64) -> f64 {
    let capped = most.min(value);
    least.max(capped)
}

pub fn clamped_to(view: View, frame: Size, flow: Size) -> View {
    let least_x = KEPT_IN_FRAME - flow.width * view.zoom;
    let least_y = KEPT_IN_FRAME - flow.height * view.zoom;
    let most_x = frame.width - KEPT_IN_FRAME;
    let most_y = frame.height - KEPT_IN_FRAME;
    let x = clamped_between(view.x, least_x, most_x);
    let y = clamped_between(view.y, least_y, most_y);
    View {
        x,
        y,
        zoom: view.zoom,
    }
}

pub fn shown_of(view: View, rect: Rect) -> Rect {
    Rect {
        left: view.x + rect.left * view.zoom,
        top: view.y + rect.top * view.zoom,
        right: view.x + rect.right * view.zoom,
        bottom: view.y + rect.bottom * view.zoom,
    }
}

pub fn shift_into(start: f64, end: f64, least: f64, most: f64) -> f64 {
    if start < least {
        return least - start;
    }
    if end > most {
        return most - end;
    }
    0.0
}

fn eased_out(progress: f64) -> f64 {
    let rest = 1.0 - progress;
    1.0 - rest * rest * rest * rest
}

fn between(from: f64, to: f64, share: f64) -> f64 {
    from + (to - from) * share
}

fn view_between(origin: View, target: View, share: f64) -> View {
    View {
        x: between(origin.x, target.x, share),
        y: between(origin.y, target.y, share),
        zoom: between(origin.zoom, target.zoom, share),
    }
}

/// The view of the canvas: how it is drawn now, and where it goes.
#[derive(Clone, Copy, PartialEq)]
pub struct ViewStore {
    view: Signal<View>,
    target: Signal<View>,
    glide: CopyValue<Option<Task>>,
}

impl ViewStore {
    /// The view as it is drawn now.
    pub fn get(self) -> View {
        self.view.get()
    }

    /// The view once the glide is over. An effect that reads it and then moves the view is not
    /// called again by its own move.
    pub fn rest(self) -> View {
        *self.target.peek()
    }

    /// The same, for what is drawn from it.
    pub fn shown_rest(self) -> View {
        self.target.get()
    }

    pub fn jump(self, next: View) {
        self.stop();
        self.target.set(next);
        self.view.set(next);
    }

    pub fn glide(self, next: View) {
        self.stop();
        let origin = *self.view.peek();
        self.target.set(next);
        let task = spawn(glide_loop(self.view, origin, next));
        self.glide.set(Some(task));
    }

    fn stop(self) {
        let running = self.glide.get();
        self.glide.set(None);
        if let Some(task) = running {
            task.cancel();
        }
    }
}

async fn glide_loop(view: Signal<View>, origin: View, target: View) {
    let mut frames = Frames::start();
    while let Some(elapsed) = frames.next().await {
        let share_of_time = elapsed / GLIDE_MS;
        let progress = share_of_time.min(1.0);
        let share = eased_out(progress);
        view.set(view_between(origin, target, share));
        if progress >= 1.0 {
            return;
        }
    }
}

#[track_caller]
pub fn use_view_store(window: &mut Window, cx: &mut App) -> ViewStore {
    ViewStore {
        view: use_signal(window, cx, || REST_VIEW),
        target: use_signal(window, cx, || REST_VIEW),
        glide: use_hook(window, cx, || CopyValue::new(None)),
    }
}
