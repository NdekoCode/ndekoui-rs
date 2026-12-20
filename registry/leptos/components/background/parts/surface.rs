//! The canvas of a background: its 2D context sized for the screen, and
//! the colours it reads from its own computed style.

use std::cell::RefCell;
use std::rc::Rc;

use leptos::prelude::{document, window};
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::js_sys::{Array, Function, Reflect};
use leptos::web_sys::{
    HtmlCanvasElement, MediaQueryList, MutationObserver, MutationObserverInit, ResizeObserver,
};

/// A backing store above two device pixels a point costs four times the
/// fill for a picture nobody sees sharper.
const MAX_PIXEL_RATIO: f64 = 2.0;

const DARK_SCHEME: &str = "(prefers-color-scheme: dark)";

const TRANSPARENT: &str = "transparent";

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
    fill_rect: Function,
    begin_path: Function,
    close_path: Function,
    move_to: Function,
    line_to: Function,
    arc: Function,
    fill: Function,
    stroke: Function,
}

impl Pen {
    fn of(canvas: &HtmlCanvasElement) -> Option<Self> {
        let context = canvas.get_context("2d").ok().flatten()?;
        let context = JsValue::from(context);
        Some(Self {
            set_transform: method_of(&context, "setTransform")?,
            clear_rect: method_of(&context, "clearRect")?,
            fill_rect: method_of(&context, "fillRect")?,
            begin_path: method_of(&context, "beginPath")?,
            close_path: method_of(&context, "closePath")?,
            move_to: method_of(&context, "moveTo")?,
            line_to: method_of(&context, "lineTo")?,
            arc: method_of(&context, "arc")?,
            fill: method_of(&context, "fill")?,
            stroke: method_of(&context, "stroke")?,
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

    pub fn set_stroke(&self, color: &str) {
        let value = JsValue::from_str(color);
        set_property(&self.context, "strokeStyle", &value);
    }

    pub fn set_line_width(&self, width: f64) {
        let value = JsValue::from_f64(width);
        set_property(&self.context, "lineWidth", &value);
    }

    pub fn set_line_cap(&self, cap: &str) {
        let value = JsValue::from_str(cap);
        set_property(&self.context, "lineCap", &value);
    }

    pub fn set_line_join(&self, join: &str) {
        let value = JsValue::from_str(join);
        set_property(&self.context, "lineJoin", &value);
    }

    /// Draws in points: one unit is `ratio` device pixels.
    fn scale_to(&self, ratio: f64) {
        let values = [ratio, 0.0, 0.0, ratio, 0.0, 0.0];
        call_with(&self.set_transform, &self.context, &values);
    }

    pub fn clear_rect(&self, x: f64, y: f64, width: f64, height: f64) {
        let values = [x, y, width, height];
        call_with(&self.clear_rect, &self.context, &values);
    }

    pub fn fill_rect(&self, x: f64, y: f64, width: f64, height: f64) {
        let values = [x, y, width, height];
        call_with(&self.fill_rect, &self.context, &values);
    }

    pub fn begin_path(&self) {
        call_with(&self.begin_path, &self.context, &[]);
    }

    pub fn close_path(&self) {
        call_with(&self.close_path, &self.context, &[]);
    }

    pub fn move_to(&self, x: f64, y: f64) {
        call_with(&self.move_to, &self.context, &[x, y]);
    }

    pub fn line_to(&self, x: f64, y: f64) {
        call_with(&self.line_to, &self.context, &[x, y]);
    }

    pub fn arc(&self, x: f64, y: f64, radius: f64, start: f64, end: f64) {
        let values = [x, y, radius, start, end];
        call_with(&self.arc, &self.context, &values);
    }

    pub fn fill(&self) {
        call_with(&self.fill, &self.context, &[]);
    }

    pub fn stroke(&self) {
        call_with(&self.stroke, &self.context, &[]);
    }
}

pub struct Surface {
    pub canvas: HtmlCanvasElement,
    pub pen: Pen,
    /// The box of the canvas in CSS pixels: one unit drawn is one of them,
    /// whatever the screen.
    pub width: f64,
    pub height: f64,
    pub pixel_ratio: f64,
}

/// The colours a background draws with.
#[derive(Clone, Debug, PartialEq)]
pub struct Inks {
    /// The hue of the background, resolved by the browser for the current
    /// theme.
    pub hue: String,
    /// The neutral of lines: the foreground of the theme.
    pub line: String,
}

/// No colour yet: nothing drawn shows until the canvas is read.
impl Default for Inks {
    fn default() -> Self {
        Self {
            hue: TRANSPARENT.to_string(),
            line: TRANSPARENT.to_string(),
        }
    }
}

pub fn create_surface(canvas: HtmlCanvasElement) -> Option<Surface> {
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

/// Sizes the backing store to the box of the canvas and to the screen. It
/// also wipes the canvas.
pub fn fit_surface(surface: &mut Surface) {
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

pub fn is_fitted(surface: &Surface) -> bool {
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
/// tokens for the current theme. The hue rides on `color` and the neutral
/// of lines on `text-decoration-color`, which paints nothing on a canvas.
pub fn inks_of(canvas: &HtmlCanvasElement) -> Inks {
    let style = window().get_computed_style(canvas).ok().flatten();
    let Some(style) = style else {
        return Inks::default();
    };
    let hue = style.get_property_value("color").unwrap_or_default();
    let line = style
        .get_property_value("text-decoration-color")
        .unwrap_or_default();
    Inks { hue, line }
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
pub struct SurfaceWatch {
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

/// Calls `on_resize` when the box of the canvas or the density of the
/// screen changes, and `on_theme` when the page may have changed theme: a
/// class or an attribute on the root or the body, or the system setting.
pub fn watch_surface(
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
