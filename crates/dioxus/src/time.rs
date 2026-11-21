//! The page's clock and timer. The clock reads `Date.now()` on the web and
//! the system's clock elsewhere. The timer runs with `document::eval`:
//! where Dioxus runs Rust outside the webview, the browser's timer is out
//! of reach from Rust, so the page keeps time on the web, on the desktop
//! and on mobile alike.

use dioxus::document::Eval;
use dioxus::prelude::*;

/// Waits the number of milliseconds it receives, then ends.
const WAIT: &str = r#"
const delay = await dioxus.recv();
await new Promise((resolve) => setTimeout(resolve, delay));
"#;

/// The time in milliseconds since the epoch, as `Date.now()` reads it. Off
/// the web, as on the desktop or the server, it reads the system's clock,
/// which the webview's clock follows.
pub fn now_ms() -> f64 {
    clock_now_ms()
}

#[cfg(target_arch = "wasm32")]
fn clock_now_ms() -> f64 {
    js_sys::Date::now()
}

#[cfg(not(target_arch = "wasm32"))]
fn clock_now_ms() -> f64 {
    use std::time::{SystemTime, UNIX_EPOCH};

    let since_epoch = SystemTime::now().duration_since(UNIX_EPOCH);
    let elapsed = since_epoch.unwrap_or_default();
    let milliseconds = elapsed.as_secs_f64() * 1000.0;
    milliseconds.floor()
}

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
