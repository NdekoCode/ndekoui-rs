//! Follows the page from Rust on every platform Dioxus draws on. A script run
//! with `document::eval` adds the browser's listeners, sends a value each time
//! the page changes, and removes its listeners once the component that started
//! it goes away. Dioxus desktop and mobile run Rust outside the webview, where
//! the browser's `window` is out of reach.

use dioxus::document::Eval;
use dioxus::prelude::*;
use serde::de::DeserializeOwned;

/// What a script receives when its component goes away: `null`.
const STOP: () = ();

/// Runs `script` for as long as the calling component lives, and hands
/// `on_value` each value the script sends. Returns the script's channel, for
/// a component that also sends it messages.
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
