//! The page's timer, run with `document::eval`. Where Dioxus runs Rust
//! outside the webview, the browser's timer is out of reach from Rust, so
//! the page keeps time on the web, on the desktop and on mobile alike.

use dioxus::document::Eval;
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

/// Sends a tick every time the interval it receives comes round, on one
/// `setInterval`, until it receives anything else.
const TICK: &str = r#"
const delay = await dioxus.recv();
const timer = setInterval(() => {
  dioxus.send(true);
}, delay);
await dioxus.recv();
clearInterval(timer);
"#;

/// Ticks at a steady pace on the page's timer. One `setInterval` keeps the
/// rhythm, where waits chained one after the other drift by the time each
/// takes to resume. Dropping the ticker clears the interval.
pub struct Ticker {
    timer: Eval,
}

impl Ticker {
    /// Starts ticking every `delay_ms` milliseconds.
    pub fn every_ms(delay_ms: u64) -> Self {
        let timer = document::eval(TICK);
        let _ = timer.send(delay_ms);
        Self { timer }
    }

    /// Waits for the next tick, or takes one that came while nothing
    /// waited. It returns `false` once the page has stopped ticking.
    pub async fn next(&mut self) -> bool {
        let received = self.timer.recv::<bool>().await;
        received.is_ok()
    }
}

impl Drop for Ticker {
    fn drop(&mut self) {
        // Any message stops the interval, and a page already gone has
        // nothing left to stop.
        let _ = self.timer.send(false);
    }
}
