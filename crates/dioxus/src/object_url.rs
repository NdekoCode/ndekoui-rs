//! A `blob:` URL for bytes, as `URL.createObjectURL(new Blob([bytes],
//! { type }))` makes one in React, revoked once the bytes change or the part
//! that asked for it goes.
//!
//! A script makes the URL in the page, since Dioxus desktop and mobile run
//! Rust outside the webview, and sends it back.
//!
//! ```ignore
//! let url = use_object_url(bytes, media_type);
//! rsx! { img { src: url, alt: "" } }
//! ```

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use serde::Serialize;

/// The script that makes and revokes the URLs in the page.
const SCRIPT: &str = include_str!("object_url.js");

/// What Rust tells the script.
#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum PageMessage {
    #[serde(rename_all = "camelCase")]
    Bytes {
        bytes: Option<Vec<u8>>,
        media_type: String,
    },
    Close,
}

/// A `blob:` URL for `bytes` of `media_type`, made in the page once the
/// part has mounted, so the server render has none. It is revoked when the
/// bytes or the type change, and when the part goes. No bytes give no URL.
pub fn use_object_url(bytes: Option<Vec<u8>>, media_type: String) -> Option<String> {
    let url = use_signal(|| None);
    let script = use_hook(|| CopyValue::new(None));
    // Effects run once the page has the render, and never on the server.
    let ask = use_reactive((&bytes, &media_type), move |(bytes, media_type)| {
        let message = PageMessage::Bytes { bytes, media_type };
        let opened = open(script, url);
        let _ = opened.send(message);
    });
    use_effect(ask);
    use_drop(move || close(script));
    url()
}

/// The script of this part, started on its first message.
fn open(script: CopyValue<Option<Eval>>, url: Signal<Option<String>>) -> Eval {
    let started = *script.peek();
    if let Some(started) = started {
        return started;
    }
    let started = document::eval(SCRIPT);
    let mut stored = script;
    stored.set(Some(started));
    spawn(listen(started, url));
    started
}

fn close(script: CopyValue<Option<Eval>>) {
    let started = script.try_peek();
    let Ok(started) = started else {
        return;
    };
    let Some(started) = *started else {
        return;
    };
    let _ = started.send(PageMessage::Close);
}

/// Reads each URL the script makes, for as long as the part lives.
async fn listen(mut script: Eval, url: Signal<Option<String>>) {
    loop {
        let received = script.recv::<Option<String>>().await;
        match received {
            Ok(made) => set_url(url, made),
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

fn set_url(url: Signal<Option<String>>, made: Option<String>) {
    let mut url = url;
    let _ = url.try_write().map(|mut current| *current = made);
}
