use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use serde::Serialize;

const SCRIPT: &str = include_str!("object_url.js");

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

pub fn use_object_url(bytes: Option<Vec<u8>>, media_type: String) -> Option<String> {
    let url = use_signal(|| None);
    let script = use_hook(|| CopyValue::new(None));
    let ask = use_reactive((&bytes, &media_type), move |(bytes, media_type)| {
        let message = PageMessage::Bytes { bytes, media_type };
        let opened = open(script, url);
        let _ = opened.send(message);
    });
    use_effect(ask);
    use_drop(move || close(script));
    url()
}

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
