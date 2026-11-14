//! Waits through the page's own timer, run with `document::eval`. On the web
//! the gallery has no timer of its own, and where Dioxus runs Rust outside
//! the webview the browser's timer is out of reach, so the page keeps time
//! for both.

use dioxus::prelude::*;

/// Waits the number of milliseconds it receives, then ends.
const WAIT: &str = r#"
const delay = await dioxus.recv();
await new Promise((resolve) => setTimeout(resolve, delay));
"#;

/// Waits `delay_ms` milliseconds.
pub async fn wait_ms(delay_ms: u64) {
    let timer = document::eval(WAIT);
    let _ = timer.send(delay_ms);
    let _ = timer.await;
}
