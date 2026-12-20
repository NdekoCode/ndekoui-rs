use leptos::prelude::*;

/// The value as it was when its key last changed. What reads it draws again only when the key does:
/// the instructions of a step typed key by key leave the canvas as it was.
pub fn use_kept<Value>(value: Signal<Value>, key: Memo<String>) -> Memo<Value>
where
    Value: Clone + PartialEq + Send + Sync + 'static,
{
    Memo::new(move |_| {
        key.track();
        value.get_untracked()
    })
}
