//! The page's timer, run with `document::eval`. Where Dioxus runs Rust
//! outside the webview, the browser's timer is out of reach from Rust, so
//! the page keeps time on the web, on the desktop and on mobile alike.

use dioxus::prelude::*;

/// Waits the number of milliseconds it receives, then ends.
const WAIT: &str = r#"
const delay = await dioxus.recv();
await new Promise((resolve) => setTimeout(resolve, delay));
"#;

/// Waits `delay_ms` milliseconds on the page's timer.
pub async fn wait_ms(delay_ms: u64) {
    let timer = document::eval(WAIT);
    let _ = timer.send(delay_ms);
    let _ = timer.await;
}
