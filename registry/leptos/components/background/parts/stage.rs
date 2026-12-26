use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{HtmlCanvasElement, HtmlElement};

use super::frame_loop::FrameLoop;
use super::pointer::{PointerHandlers, PointerWatch};
use super::surface::{
    Inks, Surface, SurfaceWatch, create_surface, fit_surface, inks_of, is_fitted, watch_surface,
};

pub trait Scene {
    fn ink(&mut self, inks: &Inks);

    fn fit(&mut self, surface: &Surface, is_still: bool);

    fn draw(&mut self, surface: &Surface);

    fn step(&mut self, surface: &Surface, seconds: f64, now: f64) -> f64;

    fn pointer_moved(&mut self, _x: f64, _y: f64) {}

    fn pointer_left(&mut self) {}
}

pub type SharedScene = Rc<RefCell<dyn Scene>>;

#[derive(Clone, Copy)]
pub struct StageOptions {
    pub is_still: bool,
    pub is_interactive: bool,
}

#[derive(Clone)]
struct Waker {
    is_showing: Rc<Cell<bool>>,
    frame_loop: FrameLoop,
}

impl Waker {
    fn wake(&self) {
        let is_showing = self.is_showing.get();
        if is_showing {
            self.frame_loop.wake();
        }
    }
}

struct Staging {
    canvas: HtmlCanvasElement,
    surface: Rc<RefCell<Surface>>,
    scene: SharedScene,
    is_still: bool,
    follows_pointer: bool,
    waker: Waker,
    pointer: RefCell<Option<PointerWatch>>,
    inks: RefCell<Inks>,
    watch: RefCell<Option<SurfaceWatch>>,
}

pub struct Stage {
    staging: Rc<Staging>,
}

impl Stage {
    pub fn refresh(&self) {
        refresh(&self.staging);
    }

    pub fn reink(&self) {
        reink(&self.staging);
    }

    pub fn follow_showing(&self, is_showing: bool) {
        let was_showing = self.staging.waker.is_showing.get();
        let is_same = was_showing == is_showing;
        if is_same {
            return;
        }
        if is_showing {
            show(&self.staging);
            return;
        }
        hide(&self.staging);
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        let watch = self.staging.watch.take();
        drop(watch);
        hide(&self.staging);
    }
}

fn draw(staging: &Staging) {
    let surface = staging.surface.borrow();
    let mut scene = staging.scene.borrow_mut();
    scene.draw(&surface);
}

fn lay(staging: &Staging) {
    let mut surface = staging.surface.borrow_mut();
    fit_surface(&mut surface);
    drop(surface);
    let surface = staging.surface.borrow();
    let mut scene = staging.scene.borrow_mut();
    scene.fit(&surface, staging.is_still);
    scene.draw(&surface);
}

fn pointer_watch_of(staging: &Staging) -> PointerWatch {
    let host: HtmlElement = staging.canvas.clone().unchecked_into();
    let moving = staging.scene.clone();
    let move_waker = staging.waker.clone();
    let leaving = staging.scene.clone();
    let leave_waker = staging.waker.clone();
    let on_move = move |x: f64, y: f64| {
        moving.borrow_mut().pointer_moved(x, y);
        move_waker.wake();
    };
    let on_leave = move || {
        leaving.borrow_mut().pointer_left();
        leave_waker.wake();
    };
    let handlers = PointerHandlers {
        on_move: Box::new(on_move),
        on_leave: Box::new(on_leave),
    };
    PointerWatch::start(host, handlers)
}

fn show(staging: &Staging) {
    staging.waker.is_showing.set(true);
    if staging.follows_pointer {
        let watch = pointer_watch_of(staging);
        staging.pointer.replace(Some(watch));
    }
    staging.waker.frame_loop.start();
}

fn hide(staging: &Staging) {
    staging.waker.is_showing.set(false);
    let watch = staging.pointer.take();
    drop(watch);
    staging.waker.frame_loop.stop();
}

fn resized(staging: &Staging) {
    let surface = staging.surface.borrow();
    let fitted = is_fitted(&surface);
    drop(surface);
    if fitted {
        return;
    }
    lay(staging);
    staging.waker.wake();
}

fn reink(staging: &Staging) {
    let latest = inks_of(&staging.canvas);
    let is_same = *staging.inks.borrow() == latest;
    if is_same {
        return;
    }
    staging.inks.replace(latest.clone());
    let surface = staging.surface.borrow();
    let mut scene = staging.scene.borrow_mut();
    scene.ink(&latest);
    scene.draw(&surface);
    drop(scene);
    drop(surface);
    staging.waker.wake();
}

fn refresh(staging: &Staging) {
    let is_showing = staging.waker.is_showing.get();
    let is_out_of_loop = staging.is_still || !is_showing;
    if is_out_of_loop {
        draw(staging);
    }
    staging.waker.wake();
}

fn frame_loop_of(surface: &Rc<RefCell<Surface>>, scene: &SharedScene) -> FrameLoop {
    let surface = surface.clone();
    let scene = scene.clone();
    FrameLoop::new(move |seconds, now| {
        let surface = surface.borrow();
        let mut scene = scene.borrow_mut();
        scene.step(&surface, seconds, now)
    })
}

fn surface_watch_of(staging: &Rc<Staging>) -> Option<SurfaceWatch> {
    let resizing: Weak<Staging> = Rc::downgrade(staging);
    let on_resize = move || {
        let Some(staging) = resizing.upgrade() else {
            return;
        };
        resized(&staging);
    };
    let theming: Weak<Staging> = Rc::downgrade(staging);
    let on_theme = move || {
        let Some(staging) = theming.upgrade() else {
            return;
        };
        reink(&staging);
    };
    watch_surface(&staging.canvas, Rc::new(on_resize), Rc::new(on_theme))
}

pub fn mount_stage(
    canvas: HtmlCanvasElement,
    scene: SharedScene,
    options: StageOptions,
) -> Option<Stage> {
    let surface = create_surface(canvas.clone())?;
    let surface = Rc::new(RefCell::new(surface));
    let inks = inks_of(&canvas);
    let frame_loop = frame_loop_of(&surface, &scene);
    let is_showing = Rc::new(Cell::new(false));
    let waker = Waker {
        is_showing,
        frame_loop,
    };
    let is_interactive = options.is_interactive;
    let is_moving = !options.is_still;
    let follows_pointer = is_interactive && is_moving;
    let staging = Staging {
        canvas,
        surface,
        scene,
        is_still: options.is_still,
        follows_pointer,
        waker,
        pointer: RefCell::new(None),
        inks: RefCell::new(inks.clone()),
        watch: RefCell::new(None),
    };
    let staging = Rc::new(staging);
    staging.scene.borrow_mut().ink(&inks);
    lay(&staging);
    let watch = surface_watch_of(&staging);
    staging.watch.replace(watch);
    Some(Stage { staging })
}
