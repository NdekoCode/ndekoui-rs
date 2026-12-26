use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::Element;
use leptos::web_sys::js_sys::{Array, Function, Object, Reflect};

pub fn set_value(object: &Object, name: &str, value: &JsValue) {
    let key = JsValue::from_str(name);
    let _ = Reflect::set(object, &key, value);
}

fn method_of(object: &JsValue, name: &str) -> Option<Function> {
    let key = JsValue::from_str(name);
    let found = Reflect::get(object, &key).ok()?;
    found.dyn_into::<Function>().ok()
}

pub fn animate(element: &Element, keyframes: &Array, options: &Object) -> Option<JsValue> {
    let animate = method_of(element, "animate")?;
    animate.call2(element, keyframes, options).ok()
}

pub fn cancel(animation: &JsValue) {
    let Some(cancel) = method_of(animation, "cancel") else {
        return;
    };
    let _ = cancel.call0(animation);
}
