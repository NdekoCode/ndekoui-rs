use js_sys::{Function, Object, Promise, Reflect};
use wasm_bindgen::{JsCast, JsValue};

pub fn field_of(target: &JsValue, name: &str) -> Option<JsValue> {
    let key = JsValue::from_str(name);
    let value = Reflect::get(target, &key).ok()?;
    let is_undefined = value.is_undefined();
    let is_null = value.is_null();
    let is_missing = is_undefined || is_null;
    if is_missing {
        return None;
    }
    Some(value)
}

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
