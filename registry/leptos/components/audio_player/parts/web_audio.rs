use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::js_sys::futures::JsFuture;
use leptos::web_sys::js_sys::{Array, Function, Promise, Reflect};

pub fn field_of(target: &JsValue, name: &str) -> Result<JsValue, JsValue> {
    let key = JsValue::from_str(name);
    Reflect::get(target, &key)
}

pub fn set_field(target: &JsValue, name: &str, value: &JsValue) -> Result<(), JsValue> {
    let key = JsValue::from_str(name);
    Reflect::set(target, &key, value)?;
    Ok(())
}

pub fn call(target: &JsValue, method: &str, arguments: &[JsValue]) -> Result<JsValue, JsValue> {
    let function = field_of(target, method)?.dyn_into::<Function>()?;
    let arguments: Array = arguments.iter().collect();
    Reflect::apply(&function, target, &arguments)
}

pub fn construct(class: &str, arguments: &[JsValue]) -> Result<JsValue, JsValue> {
    let constructor = field_of(&window(), class)?.dyn_into::<Function>()?;
    let arguments: Array = arguments.iter().collect();
    Reflect::construct(&constructor, &arguments)
}

pub async fn settled(value: JsValue) -> Result<JsValue, JsValue> {
    let promise = Promise::resolve(&value);
    JsFuture::from(promise).await
}
