//! Puts a scene on a canvas: sizes the canvas for the screen, reads its
//! colours, and runs the frames of the scene only while the canvas shows.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use leptos::prelude::{
    AnimationFrameRequestHandle, document, request_animation_frame_with_handle, window,
};
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::js_sys::{Array, Function, Reflect};
use leptos::web_sys::{
    HtmlCanvasElement, MediaQueryList, MutationObserver, MutationObserverInit, ResizeObserver,
};
use ndekoui_leptos::effect::{Timer, start_timeout};

/// A backing store above two device pixels costs four times the fill for a
/// picture nobody sees sharper.
const MAX_PIXEL_RATIO: f64 = 2.0;

const FRAMES_PER_SECOND: f64 = 24.0;

const FRAME_MS: f64 = 1000.0 / FRAMES_PER_SECOND;

/// The timer between two frames ends this long before the next one is due,
/// so the frame lands on the refresh that is due.
const REFRESH_LEAD_MS: f64 = 5.0;

const TIMER_MS: f64 = FRAME_MS - REFRESH_LEAD_MS;

/// A frame that comes late, after a long task, moves the picture no further
/// than this long would.
const MAX_STEP_S: f64 = 0.05;

const DARK_SCHEME: &str = "(prefers-color-scheme: dark)";

const TRANSPARENT: &str = "transparent";

/// What a frame answers while the picture still moves.
pub const NEXT_FRAME: f64 = 0.0;

/// What a frame answers once the picture has come to rest.
pub const AT_REST: f64 = f64::INFINITY;

/// The method `name` of `object`, when it has one.
fn method_of(object: &JsValue, name: &str) -> Option<Function> {
    let key = JsValue::from_str(name);
    let found = Reflect::get(object, &key).ok()?;
    found.dyn_into::<Function>().ok()
}

/// Calls `function` on `object` with numbers.
fn call_with(function: &Function, object: &JsValue, values: &[f64]) {
    let arguments = Array::new();
    for value in values {
        let argument = JsValue::from_f64(*value);
        arguments.push(&argument);
    }
    let _ = function.apply(object, &arguments);
}

fn set_property(object: &JsValue, name: &str, value: &JsValue) {
    let key = JsValue::from_str(name);
    let _ = Reflect::set(object, &key, value);
}

/// A canvas's 2D context, reached through its methods by name, as the
/// crates bind no canvas drawing.
pub struct Pen {
    context: JsValue,
    set_transform: Function,
    clear_rect: Function,
    begin_path: Function,
    rect: Function,
    fill: Function,
}

impl Pen {
    fn of(canvas: &HtmlCanvasElement) -> Option<Self> {
        let context = canvas.get_context("2d").ok().flatten()?;
        let context = JsValue::from(context);
        Some(Self {
            set_transform: method_of(&context, "setTransform")?,
            clear_rect: method_of(&context, "clearRect")?,
            begin_path: method_of(&context, "beginPath")?,
            rect: method_of(&context, "rect")?,
            fill: method_of(&context, "fill")?,
            context,
        })
    }

    pub fn set_alpha(&self, alpha: f64) {
        let value = JsValue::from_f64(alpha);
        set_property(&self.context, "globalAlpha", &value);
    }

    pub fn set_fill(&self, color: &str) {
        let value = JsValue::from_str(color);
        set_property(&self.context, "fillStyle", &value);
    }

    /// Draws in points: one unit is `ratio` device pixels.
    fn scale_to(&self, ratio: f64) {
        let values = [ratio, 0.0, 0.0, ratio, 0.0, 0.0];
        call_with(&self.set_transform, &self.context, &values);
    }

    fn clear_rect(&self, x: f64, y: f64, width: f64, height: f64) {
        let values = [x, y, width, height];
        call_with(&self.clear_rect, &self.context, &values);
    }

    pub fn begin_path(&self) {
        call_with(&self.begin_path, &self.context, &[]);
    }

    pub fn rect(&self, x: f64, y: f64, width: f64, height: f64) {
        let values = [x, y, width, height];
        call_with(&self.rect, &self.context, &values);
    }

    pub fn fill(&self) {
        call_with(&self.fill, &self.context, &[]);
    }
}

pub struct Surface {
    canvas: HtmlCanvasElement,
    pub pen: Pen,
    pub width: f64,
    pub height: f64,
    pixel_ratio: f64,
}

/// The colours a scene draws with.
#[derive(Clone, Debug, PartialEq)]
pub struct Inks {
    pub hue: String,
    pub neutral: String,
}

/// No colour yet: nothing drawn shows until the canvas is read.
impl Default for Inks {
    fn default() -> Self {
        Self {
            hue: TRANSPARENT.to_string(),
            neutral: TRANSPARENT.to_string(),
        }
    }
}

/// What a stage draws on its canvas. The stage decides when; the scene
/// only knows how.
pub trait Scene {
    fn ink(&mut self, inks: &Inks);

    /// The box changed: what depends on its size is built again. `is_still`
    /// is the reduced motion setting.
    fn fit(&mut self, surface: &Surface, is_still: bool);

    fn draw(&mut self, surface: &Surface);

    /// Moves the picture on by `seconds` and draws it. It answers how long
    /// it can wait for its next frame: `NEXT_FRAME` or `AT_REST`.
    fn step(&mut self, surface: &Surface, seconds: f64) -> f64;
}

pub type SharedScene = Rc<RefCell<dyn Scene>>;

fn create_surface(canvas: HtmlCanvasElement) -> Option<Surface> {
    let pen = Pen::of(&canvas)?;
    Some(Surface {
        canvas,
        pen,
        width: 0.0,
        height: 0.0,
        pixel_ratio: 1.0,
    })
}

fn known_ratio_of(ratio: f64) -> f64 {
    if ratio > 0.0 {
        return ratio;
    }
    1.0
}

fn pixel_ratio_of() -> f64 {
    let device_pixel_ratio = window().device_pixel_ratio();
    let known_ratio = known_ratio_of(device_pixel_ratio);
    known_ratio.min(MAX_PIXEL_RATIO)
}

fn fit_surface(surface: &mut Surface) {
    let pixel_ratio = pixel_ratio_of();
    let width = f64::from(surface.canvas.client_width());
    let height = f64::from(surface.canvas.client_height());
    let device_width = width * pixel_ratio;
    let device_height = height * pixel_ratio;
    surface.width = width;
    surface.height = height;
    surface.pixel_ratio = pixel_ratio;
    let device_width = device_width.round() as u32;
    let device_height = device_height.round() as u32;
    surface.canvas.set_width(device_width);
    surface.canvas.set_height(device_height);
    surface.pen.scale_to(pixel_ratio);
}

fn is_fitted(surface: &Surface) -> bool {
    let client_width = f64::from(surface.canvas.client_width());
    let client_height = f64::from(surface.canvas.client_height());
    let has_width = surface.width == client_width;
    let has_height = surface.height == client_height;
    let has_ratio = surface.pixel_ratio == pixel_ratio_of();
    let has_size = has_width && has_height;
    has_size && has_ratio
}

pub fn wipe_surface(surface: &Surface) {
    surface.pen.set_alpha(1.0);
    surface
        .pen
        .clear_rect(0.0, 0.0, surface.width, surface.height);
}

/// A canvas cannot take a colour from a class, so it reads its colours from
/// its own computed style, where the browser has already resolved the
/// tokens for the current theme: the hue rides on `color`, the neutral on
/// `text-decoration-color`, which paints nothing on a canvas.
fn inks_of(canvas: &HtmlCanvasElement) -> Inks {
    let style = window().get_computed_style(canvas).ok().flatten();
    let Some(style) = style else {
        return Inks::default();
    };
    let hue = style.get_property_value("color").unwrap_or_default();
    let neutral = style
        .get_property_value("text-decoration-color")
        .unwrap_or_default();
    Inks { hue, neutral }
}

fn density_query_of() -> String {
    let ratio = window().device_pixel_ratio();
    format!("(resolution: {ratio}dppx)")
}

fn query_of(query: &str) -> Option<MediaQueryList> {
    window().match_media(query).ok().flatten()
}

fn theme_watch() -> MutationObserverInit {
    let options = MutationObserverInit::new();
    options.set_attributes(true);
    let class = JsValue::from_str("class");
    let theme = JsValue::from_str("data-theme");
    let filter = Array::of2(&class, &theme);
    options.set_attribute_filter(&filter);
    options
}

type SharedQuery = Rc<RefCell<Option<MediaQueryList>>>;

/// The query names one density: once the screen has left it, a new query
/// watches the next one, with the same handler.
fn density_changed(density: &SharedQuery, on_resize: &dyn Fn()) {
    let query = density_query_of();
    let fresh = query_of(&query);
    let old = density.replace(fresh);
    if let Some(old) = old {
        let handler = old.onchange();
        old.set_onchange(None);
        let kept = density.borrow();
        if let Some(fresh) = &*kept {
            fresh.set_onchange(handler.as_ref());
        }
    }
    on_resize();
}

/// Watches the box of a canvas, the density of the screen and the theme of
/// the page until it is dropped.
struct SurfaceWatch {
    size: ResizeObserver,
    theme: MutationObserver,
    scheme: Option<MediaQueryList>,
    density: SharedQuery,
    _on_size: Closure<dyn FnMut()>,
    _on_theme: Closure<dyn FnMut()>,
    _on_scheme: Closure<dyn FnMut()>,
    _on_density: Closure<dyn FnMut()>,
}

impl Drop for SurfaceWatch {
    fn drop(&mut self) {
        self.size.disconnect();
        self.theme.disconnect();
        if let Some(scheme) = &self.scheme {
            scheme.set_onchange(None);
        }
        let density = self.density.borrow();
        if let Some(density) = &*density {
            density.set_onchange(None);
        }
    }
}

fn watch_surface(
    canvas: &HtmlCanvasElement,
    on_resize: Rc<dyn Fn()>,
    on_theme: Rc<dyn Fn()>,
) -> Option<SurfaceWatch> {
    let resized = on_resize.clone();
    let on_size = Closure::<dyn FnMut()>::new(move || resized());
    let size_handler = on_size.as_ref().unchecked_ref();
    let size = ResizeObserver::new(size_handler).ok()?;
    let themed = on_theme.clone();
    let on_theme_change = Closure::<dyn FnMut()>::new(move || themed());
    let theme_handler = on_theme_change.as_ref().unchecked_ref();
    let theme = MutationObserver::new(theme_handler).ok()?;
    let on_scheme = Closure::<dyn FnMut()>::new(move || on_theme());
    let scheme = query_of(DARK_SCHEME);
    let density_query = density_query_of();
    let density = query_of(&density_query);
    let density: SharedQuery = Rc::new(RefCell::new(density));
    let watched = density.clone();
    let on_density = Closure::<dyn FnMut()>::new(move || density_changed(&watched, &*on_resize));
    size.observe(canvas);
    let options = theme_watch();
    let root = document().document_element();
    if let Some(root) = &root {
        let _ = theme.observe_with_options(root, &options);
    }
    let body = document().body();
    if let Some(body) = &body {
        let _ = theme.observe_with_options(body, &options);
    }
    if let Some(scheme) = &scheme {
        let scheme_handler = on_scheme.as_ref().unchecked_ref();
        scheme.set_onchange(Some(scheme_handler));
    }
    let first = density.borrow();
    if let Some(first) = &*first {
        let density_handler = on_density.as_ref().unchecked_ref();
        first.set_onchange(Some(density_handler));
    }
    drop(first);
    Some(SurfaceWatch {
        size,
        theme,
        scheme,
        density,
        _on_size: on_size,
        _on_theme: on_theme_change,
        _on_scheme: on_scheme,
        _on_density: on_density,
    })
}

/// The page's clock in milliseconds, as `performance.now()` reads it.
fn clock_now() -> f64 {
    let performance = window().performance();
    performance.map(|clock| clock.now()).unwrap_or_default()
}

struct Pending {
    frame: Option<AnimationFrameRequestHandle>,
    timer: Option<Timer>,
    is_started: bool,
    last_frame_at: f64,
}

/// Draws one frame, `seconds` after the last one, and answers how many
/// milliseconds it can wait for the next.
type FrameHandler = Box<dyn FnMut(f64) -> f64>;

struct Looping {
    pending: RefCell<Pending>,
    on_frame: RefCell<FrameHandler>,
}

/// Frames at twenty-four a second at most. Between two frames there is one
/// timer and no animation frame, so a fast screen does not run extra rounds
/// of main-thread work. Stopped or at rest, the loop holds no timer and asks
/// for no frame.
struct FrameLoop {
    looping: Rc<Looping>,
}

impl FrameLoop {
    fn new(on_frame: impl FnMut(f64) -> f64 + 'static) -> Self {
        let pending = Pending {
            frame: None,
            timer: None,
            is_started: false,
            last_frame_at: 0.0,
        };
        let on_frame: FrameHandler = Box::new(on_frame);
        let looping = Looping {
            pending: RefCell::new(pending),
            on_frame: RefCell::new(on_frame),
        };
        let looping = Rc::new(looping);
        Self { looping }
    }

    fn start(&self) {
        let mut pending = self.looping.pending.borrow_mut();
        if pending.is_started {
            return;
        }
        let now = clock_now();
        pending.is_started = true;
        pending.last_frame_at = now - FRAME_MS;
        drop(pending);
        schedule(&self.looping, NEXT_FRAME);
    }

    fn stop(&self) {
        self.looping.pending.borrow_mut().is_started = false;
        clear_pending(&self.looping);
    }

    fn wake(&self) {
        let pending = self.looping.pending.borrow();
        let is_frame_coming = pending.frame.is_some();
        let is_started = pending.is_started;
        drop(pending);
        if !is_started || is_frame_coming {
            return;
        }
        schedule(&self.looping, NEXT_FRAME);
    }
}

fn clear_pending(looping: &Looping) {
    let mut pending = looping.pending.borrow_mut();
    let frame = pending.frame.take();
    let timer = pending.timer.take();
    drop(pending);
    if let Some(frame) = frame {
        frame.cancel();
    }
    if let Some(timer) = timer {
        timer.clear();
    }
}

fn ask_for_frame(looping: &Rc<Looping>) {
    let ticking = looping.clone();
    let requested = request_animation_frame_with_handle(move || tick(&ticking));
    let mut pending = looping.pending.borrow_mut();
    pending.timer = None;
    pending.frame = requested.ok();
}

fn schedule(looping: &Rc<Looping>, wait: f64) {
    clear_pending(looping);
    let now = clock_now();
    let last_frame_at = looping.pending.borrow().last_frame_at;
    let since_frame = now - last_frame_at;
    let until_cap = TIMER_MS - since_frame;
    let delay = wait.max(until_cap);
    if delay <= 0.0 {
        ask_for_frame(looping);
        return;
    }
    let asking = looping.clone();
    let delay_ms = delay as u64;
    let timer = start_timeout(move || ask_for_frame(&asking), delay_ms);
    looping.pending.borrow_mut().timer = Some(timer);
}

fn tick(looping: &Rc<Looping>) {
    let now = clock_now();
    let mut pending = looping.pending.borrow_mut();
    pending.frame = None;
    let elapsed_ms = now - pending.last_frame_at;
    let elapsed = elapsed_ms / 1000.0;
    let forward = elapsed.max(0.0);
    let seconds = forward.min(MAX_STEP_S);
    pending.last_frame_at = now;
    drop(pending);
    let mut on_frame = looping.on_frame.borrow_mut();
    let wait = on_frame(seconds);
    drop(on_frame);
    let is_resting = wait == AT_REST;
    let is_started = looping.pending.borrow().is_started;
    if is_resting || !is_started {
        return;
    }
    schedule(looping, wait);
}

struct Staging {
    canvas: HtmlCanvasElement,
    surface: Rc<RefCell<Surface>>,
    scene: SharedScene,
    is_still: bool,
    frame_loop: FrameLoop,
    inks: RefCell<Inks>,
    watch: RefCell<Option<SurfaceWatch>>,
}

/// A scene on its canvas. Dropping it ends everything it runs.
pub struct Stage {
    staging: Rc<Staging>,
}

impl Stage {
    /// The canvas began or stopped showing: on screen, in a visible tab.
    /// Under reduced motion the picture never moves.
    pub fn follow_showing(&self, is_showing: bool) {
        let is_moving = !self.staging.is_still;
        let runs = is_showing && is_moving;
        if runs {
            self.staging.frame_loop.start();
            return;
        }
        self.staging.frame_loop.stop();
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        let watch = self.staging.watch.take();
        drop(watch);
        self.staging.frame_loop.stop();
    }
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

fn resized(staging: &Staging) {
    let surface = staging.surface.borrow();
    let fitted = is_fitted(&surface);
    drop(surface);
    if fitted {
        return;
    }
    lay(staging);
    staging.frame_loop.wake();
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
    staging.frame_loop.wake();
}

fn frame_loop_of(surface: &Rc<RefCell<Surface>>, scene: &SharedScene) -> FrameLoop {
    let surface = surface.clone();
    let scene = scene.clone();
    FrameLoop::new(move |seconds| {
        let surface = surface.borrow();
        let mut scene = scene.borrow_mut();
        scene.step(&surface, seconds)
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

/// Puts `scene` on `canvas` and draws its first picture, or gives `None`
/// when the canvas has no 2D context. The stage starts still:
/// `follow_showing` runs its frames.
pub fn mount_stage(canvas: HtmlCanvasElement, scene: SharedScene, is_still: bool) -> Option<Stage> {
    let surface = create_surface(canvas.clone())?;
    let surface = Rc::new(RefCell::new(surface));
    let inks = inks_of(&canvas);
    let frame_loop = frame_loop_of(&surface, &scene);
    let staging = Staging {
        canvas,
        surface,
        scene,
        is_still,
        frame_loop,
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
