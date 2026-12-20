use std::cell::RefCell;
use std::f64::consts::PI;

use leptos::prelude::*;
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::js_sys::{Array, Function, Reflect};
use leptos::web_sys::{
    CssStyleDeclaration, HtmlCanvasElement, MutationObserver, MutationObserverInit,
};

const PLACEHOLDER_WIDTH: u32 = 1200;

const PLACEHOLDER_HEIGHT: u32 = 800;

const WASH_ALPHA: f64 = 0.35;

const FULL_TURN: f64 = PI * 2.0;

const PNG: &str = "image/png";

struct Circle {
    x: f64,
    y: f64,
    radius: f64,
    alpha: f64,
}

const BRAND_CIRCLE: Circle = Circle {
    x: 840.0,
    y: 280.0,
    radius: 150.0,
    alpha: 0.45,
};

const INFO_CIRCLE: Circle = Circle {
    x: 360.0,
    y: 640.0,
    radius: 260.0,
    alpha: 0.3,
};

/// The placeholder drawn for one theme of the page, as the theme's classes
/// name it.
struct DrawnImage {
    key: String,
    url: Option<String>,
}

thread_local! {
    /// The placeholder last drawn, kept while the theme stays, for every
    /// cropper of the page.
    static DRAWN_IMAGE: RefCell<Option<DrawnImage>> = const { RefCell::new(None) };
}

fn token_of(styles: &CssStyleDeclaration, name: &str) -> String {
    let value = styles.get_property_value(name).unwrap_or_default();
    value.trim().to_string()
}

/// Calls `method` of `object` with `arguments`, as the crates bind no
/// canvas drawing, and hands back what it returns.
fn call(object: &JsValue, method: &str, arguments: &Array) -> Option<JsValue> {
    let key = JsValue::from_str(method);
    let found = Reflect::get(object, &key).ok()?;
    let function = found.dyn_into::<Function>().ok()?;
    Reflect::apply(&function, object, arguments).ok()
}

fn numbers_of(values: &[f64]) -> Array {
    let arguments = Array::new();
    for value in values {
        let number = JsValue::from_f64(*value);
        arguments.push(&number);
    }
    arguments
}

fn set_property(object: &JsValue, name: &str, value: &JsValue) {
    let key = JsValue::from_str(name);
    let _ = Reflect::set(object, &key, value);
}

fn set_alpha(context: &JsValue, alpha: f64) {
    let value = JsValue::from_f64(alpha);
    set_property(context, "globalAlpha", &value);
}

fn set_fill(context: &JsValue, color: &str) {
    let value = JsValue::from_str(color);
    set_property(context, "fillStyle", &value);
}

fn add_stop(gradient: &JsValue, offset: f64, color: &str) {
    let at = JsValue::from_f64(offset);
    let shade = JsValue::from_str(color);
    let arguments = Array::of2(&at, &shade);
    let _ = call(gradient, "addColorStop", &arguments);
}

fn fill_circle(context: &JsValue, circle: &Circle, color: &str) {
    set_alpha(context, circle.alpha);
    set_fill(context, color);
    let none = Array::new();
    let _ = call(context, "beginPath", &none);
    let arc = numbers_of(&[circle.x, circle.y, circle.radius, 0.0, FULL_TURN]);
    let _ = call(context, "arc", &arc);
    let _ = call(context, "fill", &none);
}

/// Draws the placeholder in the page's card, brand and info colours, as a
/// PNG data URL.
fn draw_placeholder_image() -> Option<String> {
    let root = document().document_element()?;
    let computed = window().get_computed_style(&root);
    let styles = computed.ok().flatten()?;
    let base = token_of(&styles, "--card");
    let brand = token_of(&styles, "--primary");
    let info = token_of(&styles, "--info");
    let created = document().create_element("canvas").ok()?;
    let canvas = created.dyn_into::<HtmlCanvasElement>().ok()?;
    canvas.set_width(PLACEHOLDER_WIDTH);
    canvas.set_height(PLACEHOLDER_HEIGHT);
    let asked = canvas.get_context("2d");
    let found = asked.ok().flatten()?;
    let context = JsValue::from(found);
    let width = f64::from(PLACEHOLDER_WIDTH);
    let height = f64::from(PLACEHOLDER_HEIGHT);
    let whole = numbers_of(&[0.0, 0.0, width, height]);
    set_fill(&context, &base);
    let _ = call(&context, "fillRect", &whole);
    let wash = call(&context, "createLinearGradient", &whole)?;
    add_stop(&wash, 0.0, &brand);
    add_stop(&wash, 1.0, &info);
    set_alpha(&context, WASH_ALPHA);
    set_property(&context, "fillStyle", &wash);
    let _ = call(&context, "fillRect", &whole);
    fill_circle(&context, &BRAND_CIRCLE, &brand);
    fill_circle(&context, &INFO_CIRCLE, &info);
    canvas.to_data_url_with_type(PNG).ok()
}

/// The URL drawn for the theme `key`, when the last drawing was for it.
fn cached_url_of(drawn: Option<&DrawnImage>, key: &str) -> Option<Option<String>> {
    let drawn = drawn?;
    let is_current = drawn.key == key;
    if !is_current {
        return None;
    }
    Some(drawn.url.clone())
}

/// The placeholder for the page's theme, drawn again only when the theme's
/// classes change.
fn placeholder_snapshot() -> Option<String> {
    let root = document().document_element()?;
    let key = root.class_name();
    let cached = DRAWN_IMAGE.with_borrow(|drawn| cached_url_of(drawn.as_ref(), &key));
    if let Some(url) = cached {
        return url;
    }
    let url = draw_placeholder_image();
    let drawn = DrawnImage {
        key,
        url: url.clone(),
    };
    DRAWN_IMAGE.set(Some(drawn));
    url
}

fn follow_snapshot(image: RwSignal<Option<String>>) {
    let url = placeholder_snapshot();
    let is_same = image.with_untracked(|current| *current == url);
    if is_same {
        return;
    }
    let _ = image.try_set(url);
}

/// Watches the theme of the page until it is dropped.
struct ThemeWatch {
    observer: MutationObserver,
    _on_change: Closure<dyn FnMut()>,
}

impl Drop for ThemeWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

fn watch_theme(on_change: impl FnMut() + 'static) -> Option<ThemeWatch> {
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
    let watch = ThemeWatch {
        observer,
        _on_change: callback,
    };
    Some(watch)
}

/// The placeholder image the croppers show, drawn in the page's theme: none
/// on the server and until the page has loaded, then a PNG data URL, drawn
/// again when the theme changes.
pub fn use_placeholder_image() -> Signal<Option<String>> {
    let image = RwSignal::new(None::<String>);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        follow_snapshot(image);
        let watch = watch_theme(move || follow_snapshot(image));
        // Owned by this effect, so the watch is dropped, which stops it,
        // when the cropper goes away.
        StoredValue::new_local(watch);
    });
    image.into()
}
