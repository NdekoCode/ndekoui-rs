use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::Element;
use leptos::web_sys::js_sys::{Array, Function, Object, Reflect};

/// Writes `value` under `name` on a JavaScript object, such as a keyframe
/// or the options of an animation.
pub fn set_value(object: &Object, name: &str, value: &JsValue) {
    let key = JsValue::from_str(name);
    let _ = Reflect::set(object, &key, value);
}

fn method_of(object: &JsValue, name: &str) -> Option<Function> {
    let key = JsValue::from_str(name);
    let found = Reflect::get(object, &key).ok()?;
    found.dyn_into::<Function>().ok()
}

/// `element.animate(keyframes, options)`, the Web Animations call. It is
/// `None` when the page has no such API or refuses them.
pub fn animate(element: &Element, keyframes: &Array, options: &Object) -> Option<JsValue> {
    let animate = method_of(element, "animate")?;
    animate.call2(element, keyframes, options).ok()
}

/// Stops an animation `animate` gave back and drops its effect.
pub fn cancel(animation: &JsValue) {
    let Some(cancel) = method_of(animation, "cancel") else {
        return;
    };
    let _ = cancel.call0(animation);
}
