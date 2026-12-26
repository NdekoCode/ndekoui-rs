use std::rc::Rc;

use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_dioxus::time::Frames;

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

fn positive_modulo(value: f64, size: f64) -> f64 {
    let remainder = value % size;
    (remainder + size) % size
}

pub fn grid_offset_of(view: View, cell: f64) -> Point {
    let scaled = cell * view.zoom;
    let x = positive_modulo(view.x, scaled);
    let y = positive_modulo(view.y, scaled);
    Point {
        x: x - scaled,
        y: y - scaled,
    }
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

type Listener = Rc<dyn Fn()>;

fn listeners_of(state: &ViewState) -> Vec<Listener> {
    let mut listeners = Vec::new();
    for (_, listener) in &state.listeners {
        listeners.push(listener.clone());
    }
    listeners
}

struct ViewState {
    view: View,
    target: View,
    origin: View,
    glide: Option<Task>,
    listeners: Vec<(u64, Listener)>,
    next_listener: u64,
}

#[derive(Clone, Copy, PartialEq)]
pub struct ViewStore {
    state: CopyValue<ViewState>,
}

impl ViewStore {
    pub fn get(self) -> View {
        let state = self.state.read();
        state.view
    }

    pub fn rest(self) -> View {
        let state = self.state.read();
        state.target
    }

    pub fn jump(self, next: View) {
        self.stop();
        let mut state = self.state;
        {
            let mut written = state.write();
            written.view = next;
            written.target = next;
        }
        self.notify();
    }

    pub fn glide(self, next: View) {
        self.stop();
        let mut state = self.state;
        {
            let mut written = state.write();
            written.origin = written.view;
            written.target = next;
        }
        let task = spawn(glide_loop(self));
        state.write().glide = Some(task);
        self.notify();
    }

    pub fn subscribe(self, listener: impl Fn() + 'static) -> impl Fn() + Clone + 'static {
        let listener: Listener = Rc::new(listener);
        let mut state = self.state;
        let id = {
            let mut written = state.write();
            let id = written.next_listener;
            written.next_listener += 1;
            written.listeners.push((id, listener));
            id
        };
        move || self.unsubscribe(id)
    }

    pub fn stop(self) {
        let mut state = self.state;
        let taken = state.write().glide.take();
        let Some(task) = taken else {
            return;
        };
        task.cancel();
    }

    fn unsubscribe(self, id: u64) {
        let mut state = self.state;
        let Ok(mut written) = state.try_write() else {
            return;
        };
        written.listeners.retain(|(own_id, _)| *own_id != id);
    }

    fn notify(self) {
        let listeners = {
            let state = self.state.read();
            listeners_of(&state)
        };
        for listener in listeners {
            listener();
        }
    }
}

async fn glide_loop(store: ViewStore) {
    let mut frames = Frames::start();
    while let Some(elapsed) = frames.next().await {
        let share_of_time = elapsed / GLIDE_MS;
        let progress = share_of_time.min(1.0);
        let share = eased_out(progress);
        let mut state = store.state;
        {
            let mut written = state.write();
            written.view = view_between(written.origin, written.target, share);
        }
        store.notify();
        if progress >= 1.0 {
            break;
        }
    }
    let mut state = store.state;
    state.write().glide = None;
}

pub fn create_view_store() -> ViewStore {
    let state = ViewState {
        view: REST_VIEW,
        target: REST_VIEW,
        origin: REST_VIEW,
        glide: None,
        listeners: Vec::new(),
        next_listener: 0,
    };
    ViewStore {
        state: CopyValue::new(state),
    }
}
