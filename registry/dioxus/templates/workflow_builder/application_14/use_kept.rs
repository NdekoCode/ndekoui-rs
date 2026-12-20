use dioxus::prelude::*;

/// The value kept for `key`, or None when the key changed since.
fn kept_value_of<Value: Clone>(kept: &Option<(String, Value)>, key: &str) -> Option<Value> {
    let (kept_key, value) = kept.as_ref()?;
    if kept_key != key {
        return None;
    }
    Some(value.clone())
}

/// The value as it was when its key last changed. What reads it draws again only when the key does:
/// the instructions of a step typed key by key leave the canvas as it was. `make` runs only when
/// the key changes, so what is worked out of the value is worked out once per key too.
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
