use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::Element;
use leptos::web_sys::js_sys::{Function, JSON, Object, Reflect};

pub fn method_of(object: &JsValue, name: &str) -> Option<Function> {
    let key = JsValue::from_str(name);
    let found = Reflect::get(object, &key).ok()?;
    found.dyn_into::<Function>().ok()
}

pub fn call_method(object: &JsValue, name: &str, argument: &JsValue) {
    let Some(method) = method_of(object, name) else {
        return;
    };
    let _ = method.call1(object, argument);
}

pub fn animate(
    element: &Element,
    keyframes: &str,
    options: &str,
    forever: bool,
) -> Option<JsValue> {
    let keyframes = JSON::parse(keyframes).ok()?;
    let options = JSON::parse(options).ok()?;
    let options: Object = options.dyn_into().ok()?;
    if forever {
        let key = JsValue::from_str("iterations");
        let iterations = JsValue::from_f64(f64::INFINITY);
        let _ = Reflect::set(&options, &key, &iterations);
    }
    let animate = method_of(element, "animate")?;
    animate.call2(element, &keyframes, &options).ok()
}

pub fn elements_in(root: &Element, selector: &str) -> Vec<Element> {
    let Ok(found) = root.query_selector_all(selector) else {
        return Vec::new();
    };
    let mut elements = Vec::new();
    for index in 0..found.length() {
        let node = found.item(index);
        let element = node.and_then(|node| node.dyn_into::<Element>().ok());
        if let Some(element) = element {
            elements.push(element);
        }
    }
    elements
}

pub fn cancel_all(animations: &[JsValue]) {
    for animation in animations {
        call_method(animation, "cancel", &JsValue::UNDEFINED);
    }
}
