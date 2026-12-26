use leptos::prelude::*;

pub fn use_kept<Value>(value: Signal<Value>, key: Memo<String>) -> Memo<Value>
where
    Value: Clone + PartialEq + Send + Sync + 'static,
{
    Memo::new(move |_| {
        key.track();
        value.get_untracked()
    })
}
