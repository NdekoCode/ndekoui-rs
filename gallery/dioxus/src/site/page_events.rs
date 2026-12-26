use dioxus::document::Eval;
use dioxus::prelude::*;
use serde::de::DeserializeOwned;

const STOP: () = ();

pub fn use_page_events<T>(script: &'static str, on_value: impl FnMut(T) + 'static) -> Eval
where
    T: DeserializeOwned + 'static,
{
    let script_channel = use_hook(|| document::eval(script));
    use_hook(move || {
        let mut channel = script_channel;
        let mut on_value = on_value;
        spawn(async move {
            loop {
                let received = channel.recv::<T>().await;
                let Ok(value) = received else {
                    break;
                };
                on_value(value);
            }
        })
    });
    use_drop(move || {
        let _ = script_channel.send(STOP);
    });
    script_channel
}
