use leptos::prelude::{document, window};
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::js_sys::{Array, Function, Reflect};
use leptos::web_sys::{Element, HtmlCanvasElement, MutationObserver, MutationObserverInit};

const MAX_PIXEL_RATIO: f64 = 2.0;

pub fn pixel_ratio_of() -> f64 {
    let screen_ratio = window().device_pixel_ratio();
    let known_ratio = known_ratio_of(screen_ratio);
    known_ratio.min(MAX_PIXEL_RATIO)
}

fn known_ratio_of(ratio: f64) -> f64 {
    if ratio > 0.0 {
        return ratio;
    }
    1.0
}

fn method_of(object: &JsValue, name: &str) -> Option<Function> {
    let key = JsValue::from_str(name);
    let found = Reflect::get(object, &key).ok()?;
    found.dyn_into::<Function>().ok()
}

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

pub struct Pen {
    context: JsValue,
    clear_rect: Function,
    begin_path: Function,
    move_to: Function,
    arc: Function,
    fill: Function,
}

impl Pen {
    pub fn clear(&self, size: f64) {
        call_with(&self.clear_rect, &self.context, &[0.0, 0.0, size, size]);
    }

    pub fn set_alpha(&self, alpha: f64) {
        let value = JsValue::from_f64(alpha);
        set_property(&self.context, "globalAlpha", &value);
    }

    pub fn set_fill(&self, color: &str) {
        let value = JsValue::from_str(color);
        set_property(&self.context, "fillStyle", &value);
    }

    pub fn begin_path(&self) {
        call_with(&self.begin_path, &self.context, &[]);
    }

    pub fn move_to(&self, x: f64, y: f64) {
        call_with(&self.move_to, &self.context, &[x, y]);
    }

    pub fn arc(&self, x: f64, y: f64, radius: f64, start: f64, end: f64) {
        call_with(&self.arc, &self.context, &[x, y, radius, start, end]);
    }

    pub fn fill(&self) {
        call_with(&self.fill, &self.context, &[]);
    }
}

pub fn pen_of(canvas: &HtmlCanvasElement, size: f64) -> Option<Pen> {
    let ratio = pixel_ratio_of();
    let scaled = size * ratio;
    let pixels = scaled.round() as u32;
    if canvas.width() != pixels {
        canvas.set_width(pixels);
        canvas.set_height(pixels);
    }
    let context = canvas.get_context("2d").ok().flatten()?;
    let context = JsValue::from(context);
    let set_transform = method_of(&context, "setTransform")?;
    call_with(
        &set_transform,
        &context,
        &[ratio, 0.0, 0.0, ratio, 0.0, 0.0],
    );
    Some(Pen {
        clear_rect: method_of(&context, "clearRect")?,
        begin_path: method_of(&context, "beginPath")?,
        move_to: method_of(&context, "moveTo")?,
        arc: method_of(&context, "arc")?,
        fill: method_of(&context, "fill")?,
        context,
    })
}

pub fn token_of(element: &Element, token: &str) -> String {
    let styles = window().get_computed_style(element).ok().flatten();
    let Some(styles) = styles else {
        return String::new();
    };
    let value = styles.get_property_value(token).unwrap_or_default();
    let trimmed = value.trim();
    if !trimmed.is_empty() {
        return trimmed.to_string();
    }
    styles.get_property_value("color").unwrap_or_default()
}

pub struct ThemeWatch {
    observer: MutationObserver,
    _on_change: Closure<dyn FnMut()>,
}

impl Drop for ThemeWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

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
