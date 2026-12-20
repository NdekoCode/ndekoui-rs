use dioxus::document::Eval;
use dioxus::prelude::*;

use super::data::ENTRIES;

const ANCHOR_PREFIX: &str = "changelog-";

/// Sends the address's hash now and at each change, until it receives anything.
const FOLLOW_HASH: &str = r#"
const send = () => dioxus.send(window.location.hash);
send();
window.addEventListener("hashchange", send);
await dioxus.recv();
window.removeEventListener("hashchange", send);
"#;

/// Answers the address of the page with the anchor it receives as its hash.
const LINK: &str = r#"
const anchor = await dioxus.recv();
const { origin, pathname } = window.location;
dioxus.send(`${origin}${pathname}#${anchor}`);
"#;

pub fn anchor_of(entry_id: &str) -> String {
    format!("{ANCHOR_PREFIX}{entry_id}")
}

fn entry_id_of_hash(hash: &str) -> Option<&'static str> {
    let anchor = hash.replacen('#', "", 1);
    let found = ENTRIES.iter().find(|entry| anchor_of(entry.id) == anchor);
    found.map(|entry| entry.id)
}

/// The address of the page with the entry as its hash, read by a script since Dioxus desktop
/// and mobile run Rust outside the webview.
pub async fn link_of(entry_id: &str) -> Option<String> {
    let mut script = document::eval(LINK);
    let anchor = anchor_of(entry_id);
    let _ = script.send(anchor);
    let answer = script.recv::<String>().await;
    answer.ok()
}

async fn follow_hash(mut script: Eval, mut hash: Signal<String>) {
    loop {
        let received = script.recv::<String>().await;
        let Ok(next) = received else {
            return;
        };
        hash.set(next);
    }
}

/// Tells the script to stop following the hash.
fn stop_following(mut script: CopyValue<Option<Eval>>) {
    let Ok(mut current) = script.try_write() else {
        return;
    };
    let Some(running) = current.take() else {
        return;
    };
    let _ = running.send(true);
}

/// The entry the address links to, followed as its hash changes. None on the server and while
/// the page is first drawn, as React's server snapshot.
pub fn use_linked_entry() -> Option<&'static str> {
    let hash = use_signal(String::new);
    let mut script = use_hook(|| CopyValue::new(None::<Eval>));
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let running = document::eval(FOLLOW_HASH);
        spawn(follow_hash(running, hash));
        script.set(Some(running));
    });
    use_drop(move || stop_following(script));
    let current = hash();
    entry_id_of_hash(&current)
}
