use dioxus::prelude::*;

fn kept_value_of<Value: Clone>(kept: &Option<(String, Value)>, key: &str) -> Option<Value> {
    let (kept_key, value) = kept.as_ref()?;
    if kept_key != key {
        return None;
    }
    Some(value.clone())
}

pub fn use_kept<Value: Clone + 'static>(key: String, make: impl FnOnce() -> Value) -> Value {
    let mut kept = use_hook(|| CopyValue::new(None::<(String, Value)>));
    let held = kept_value_of(&kept.read(), &key);
    if let Some(value) = held {
        return value;
    }
    let value = make();
    kept.set(Some((key, value.clone())));
    value
}
