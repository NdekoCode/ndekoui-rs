use leptos::prelude::{document, window};
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::js_sys::{Array, Function, Reflect};
use leptos::web_sys::{Element, HtmlCanvasElement, MutationObserver, MutationObserverInit};

/// A backing store above two device pixels a point costs four times the
/// fill for a picture nobody sees sharper.
const MAX_PIXEL_RATIO: f64 = 2.0;

fn known_ratio_of(ratio: f64) -> f64 {
    if ratio > 0.0 {
        return ratio;
    }
    1.0
}

fn pixel_ratio_of() -> f64 {
    let screen_ratio = window().device_pixel_ratio();
    let known_ratio = known_ratio_of(screen_ratio);
    known_ratio.min(MAX_PIXEL_RATIO)
}

/// A canvas's 2D context, reached through its methods and properties by
/// name, as the crates bind no canvas drawing.
#[derive(Clone)]
pub struct Pen {
    context: JsValue,
}

impl Pen {
    /// Calls `method` with `arguments` and hands back what it returns.
    pub fn call_with(&self, method: &str, arguments: &Array) -> Option<JsValue> {
        let key = JsValue::from_str(method);
        let found = Reflect::get(&self.context, &key).ok()?;
        let function = found.dyn_into::<Function>().ok()?;
        Reflect::apply(&function, &self.context, arguments).ok()
    }

    /// Calls `method` with numbers.
    pub fn call(&self, method: &str, values: &[f64]) {
        let arguments = Array::new();
        for value in values {
            let number = JsValue::from_f64(*value);
            arguments.push(&number);
        }
        let _ = self.call_with(method, &arguments);
    }

    pub fn set_number(&self, property: &str, value: f64) {
        let key = JsValue::from_str(property);
        let number = JsValue::from_f64(value);
        let _ = Reflect::set(&self.context, &key, &number);
    }

    pub fn set_text(&self, property: &str, value: &str) {
        let key = JsValue::from_str(property);
        let text = JsValue::from_str(value);
        let _ = Reflect::set(&self.context, &key, &text);
    }
}

/// Sizes the backing store of a canvas for the screen and hands back a pen
/// that draws in CSS pixels.
pub fn pen_of(canvas: &HtmlCanvasElement, width: f64, height: f64) -> Option<Pen> {
    let ratio = pixel_ratio_of();
    let pixel_width = (width * ratio).round() as u32;
    let pixel_height = (height * ratio).round() as u32;
    if canvas.width() != pixel_width {
        canvas.set_width(pixel_width);
    }
    if canvas.height() != pixel_height {
        canvas.set_height(pixel_height);
    }
    let asked = canvas.get_context("2d");
    let found = asked.ok().flatten()?;
    let context = JsValue::from(found);
    let pen = Pen { context };
    pen.call("setTransform", &[ratio, 0.0, 0.0, ratio, 0.0, 0.0]);
    Some(pen)
}

/// The value of a theme token where the element stands, or its text colour
/// when the token is not set.
pub fn token_of(element: &Element, token: &str) -> String {
    let computed = window().get_computed_style(element);
    let Some(styles) = computed.ok().flatten() else {
        return String::new();
    };
    let value = styles.get_property_value(token).unwrap_or_default();
    let trimmed = value.trim();
    if !trimmed.is_empty() {
        return trimmed.to_string();
    }
    styles.get_property_value("color").unwrap_or_default()
}

/// Watches the theme of the page until it is dropped.
pub struct ThemeWatch {
    observer: MutationObserver,
    _on_change: Closure<dyn FnMut()>,
}

impl Drop for ThemeWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

/// A canvas holds the colours it was drawn with: it is told when the theme
/// of the page changes.
pub fn watch_theme(on_change: impl FnMut() + 'static) -> Option<ThemeWatch> {
    let callback = Closure::<dyn FnMut()>::new(on_change);
    let function = callback.as_ref().unchecked_ref();
    let observer = MutationObserver::new(function).ok()?;
    let options = MutationObserverInit::new();
    options.set_attributes(true);
    let class = JsValue::from_str("class");
    let style = JsValue::from_str("style");
    let theme = JsValue::from_str("data-theme");
    let filter = Array::of3(&class, &style, &theme);
    options.set_attribute_filter(&filter);
    let root = document().document_element()?;
    observer.observe_with_options(&root, &options).ok()?;
    Some(ThemeWatch {
        observer,
        _on_change: callback,
    })
}
