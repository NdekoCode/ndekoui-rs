//! Reaches the browser APIs that web-sys keeps behind its unstable APIs, such
//! as view transitions, through `js_sys::Reflect`. The gallery then builds
//! without the unstable flag and without an extern block of its own.

use js_sys::{Function, Object, Promise, Reflect};
use wasm_bindgen::{JsCast, JsValue};

/// A method of `target`, when the browser has it.
pub fn method_of(target: &JsValue, name: &str) -> Option<Function> {
    let key = JsValue::from_str(name);
    let value = Reflect::get(target, &key).ok()?;
    value.dyn_into::<Function>().ok()
}

pub fn promise_of(target: &JsValue, name: &str) -> Option<Promise> {
    let key = JsValue::from_str(name);
    let value = Reflect::get(target, &key).ok()?;
    value.dyn_into::<Promise>().ok()
}

pub fn set_field(object: &Object, name: &str, value: &JsValue) -> Option<()> {
    let key = JsValue::from_str(name);
    let is_set = Reflect::set(object, &key, value).ok()?;
    is_set.then_some(())
}
